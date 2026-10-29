package com.nanzhufeng.zhitou.poc

import android.Manifest
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import app.tauri.plugin.JSObject
import org.json.JSONArray

/** Generic OS transport only. No owner, business ID, amount, title or credentials enter the OS. */
object LocalNotificationController {
    private const val channel = "local-session-generic-v1"
    private const val clickAction = "com.nanzhufeng.zhitou.LOCAL_GENERIC_CLICK"
    private val submitted = linkedSetOf<String>()
    private val activated = linkedSetOf<String>()
    private val issued = linkedSetOf<String>()
    private var sequence = 0
    private var epoch = -1L
    private fun manager(context: Context) = context.getSystemService(NotificationManager::class.java)
        ?: throw IllegalStateException("ANDROID_NOTIFICATION_UNAVAILABLE")
    private fun allowed(context: Context): Boolean {
        val runtime = Build.VERSION.SDK_INT < 33 || context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
        val os = manager(context)
        return runtime && os.areNotificationsEnabled() && (os.getNotificationChannel(channel)?.importance != NotificationManager.IMPORTANCE_NONE)
    }
    @Synchronized fun stop(context: Context) {
        for (id in submitted) manager(context).cancel(id, 0)
        submitted.clear(); epoch = -1L
    }
    @Synchronized fun clicked(context: Context, intent: Intent?) {
        if (intent?.action != clickAction) return
        val id = intent.data?.lastPathSegment ?: return
        // A queued generic receipt may arrive after pause revoked the lease. It
        // acknowledges only an issued opaque OS token; it grants no new lease,
        // restores no authorization and cannot navigate private business.
        if (id !in issued) return
        activated.add(id); manager(context).cancel(id, 0)
        // Never unlock assets or read/navigate private business from an Intent.
    }
    @Synchronized fun command(activity: Activity, args: LocalNotificationArgs): JSObject {
        if (args.action == "stop") {
            if (epoch >= 0L && args.generation != epoch.toString()) throw IllegalStateException("ASSET_ACCESS_CHANGED")
            stop(activity); return JSObject().put("stopped", true) as JSObject
        }
        val lease = AssetAccessController.leaseEpoch(activity)
        if (lease < 0L || args.generation != lease.toString()) throw IllegalStateException("ASSET_ACCESS_CHANGED")
        if (epoch != lease) { stop(activity); epoch = lease }
        when (args.action) {
            "request_permission" -> {
                if (Build.VERSION.SDK_INT >= 33 && activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
                    activity.runOnUiThread {
                        if (AssetAccessController.leaseEpoch(activity) == lease && args.generation == lease.toString())
                            activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 7401)
                    }
                }
                return JSObject().put("requested", true) as JSObject
            }
            "status" -> {
                if (args.ids.size > 33 || args.ids.toSet().size != args.ids.size || args.ids.any { !it.matches(Regex("[0-9a-f]{32}")) })
                    throw IllegalArgumentException("ANDROID_NOTIFICATION_INVALID")
                val active = manager(activity).activeNotifications.filter { it.tag in submitted && it.tag in args.ids }.map { it.tag }
                return JSObject().put("permission", if (allowed(activity)) "allowed" else "denied")
                    .put("active", JSONArray(active)).put("activated", JSONArray(activated.filter { it in args.ids })) as JSObject
            }
            "cancel" -> {
                if (!args.id.matches(Regex("[0-9a-f]{32}"))) throw IllegalStateException("ANDROID_NOTIFICATION_INVALID")
                manager(activity).cancel(args.id, 0)
                return JSObject().put("cancelled", true) as JSObject
            }
            "submit" -> {
                if (!args.id.matches(Regex("[0-9a-f]{32}")) || args.id in issued || submitted.size >= 33 || issued.size >= 128) throw IllegalStateException("ANDROID_NOTIFICATION_INVALID")
                if (!allowed(activity)) throw IllegalStateException("ANDROID_NOTIFICATION_PERMISSION_REQUIRED")
                val os = manager(activity)
                os.createNotificationChannel(NotificationChannel(channel, "本地通用提醒", NotificationManager.IMPORTANCE_DEFAULT))
                if (!allowed(activity)) throw IllegalStateException("ANDROID_NOTIFICATION_PERMISSION_REQUIRED")
                val intent = Intent(activity, MainActivity::class.java).setAction(clickAction)
                    .setData(Uri.parse("nanfeng-zhitou://generic/" + args.id)).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP)
                val pending = PendingIntent.getActivity(activity, ++sequence, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
                val notification = Notification.Builder(activity, channel).setSmallIcon(android.R.drawable.ic_dialog_info)
                    .setContentTitle("南枫智投").setContentText(if (args.probe) "本机通用提醒入口验证；不含业务内容。" else "有本地事项待查看，请在应用内验证后核对。")
                    .setVisibility(Notification.VISIBILITY_SECRET).setAutoCancel(true).setContentIntent(pending)
                    .setTimeoutAfter(if (args.probe) 60000L else 300000L).build()
                // Record before the OS call. An uncertain submission must never be replayed automatically.
                submitted.add(args.id)
                issued.add(args.id)
                if (AssetAccessController.leaseEpoch(activity) != lease) throw IllegalStateException("ASSET_ACCESS_CHANGED")
                os.notify(args.id, 0, notification)
                return JSObject().put("submitted", true) as JSObject
            }
            else -> throw IllegalArgumentException("ANDROID_NOTIFICATION_INVALID")
        }
    }
}
