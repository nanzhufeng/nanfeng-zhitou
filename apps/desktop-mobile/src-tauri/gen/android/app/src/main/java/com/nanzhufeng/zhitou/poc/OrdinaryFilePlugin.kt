package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.content.Intent
import android.provider.OpenableColumns
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.JSArray
import app.tauri.plugin.Plugin
import java.io.ByteArrayOutputStream
import java.security.MessageDigest

@InvokeArg class OrdinaryFileArgs { var namespace = "";var id = "";var path = "";var bytes: Long = 0;var sha256 = "" }
@TauriPlugin class OrdinaryFilePlugin(private val activity: Activity) : Plugin(activity) {
    private val journal = OrdinaryExportJournal(activity.dataDir)
    private var choosing: Invoke? = null
    private var saving: Triple<Invoke, String, OrdinaryFileExport>? = null
    private fun args(invoke: Invoke): Pair<OrdinaryFileArgs,String>? {
        val a = try { invoke.parseArgs(OrdinaryFileArgs::class.java) } catch (_: Exception) { invoke.reject("ordinary_file_request_parse_failed");return null }
        if (a == null || a.namespace.isEmpty() || a.namespace.toByteArray(Charsets.UTF_8).size > 256 || a.namespace.any { it.isISOControl() }) { invoke.reject("ordinary_scope_invalid");return null }
        return a to MessageDigest.getInstance("SHA-256").digest(a.namespace.toByteArray(Charsets.UTF_8)).joinToString("") { "%02x".format(it) }
    }
    @Command fun status(invoke: Invoke) {
        val (a, owner) = args(invoke) ?: return
        try { val r = if (a.id.isEmpty()) journal.latest(owner) else journal.read(owner,a.id)
            invoke.resolve(if (r == null) JSObject().put("status","empty") else JSObject().put("status",r.status).put("id",r.backupId).put("bytes",r.bytes).put("sha256",r.sha256))
        } catch (_: Exception) { invoke.reject("ordinary_export_receipt_unreadable") }
    }
    @Command fun save(invoke: Invoke) {
        val (a,owner) = args(invoke) ?: return
        if (saving != null || choosing != null) { invoke.reject("ordinary_file_busy");return }
        var source: OrdinaryFileExport? = null;var begun = false;var failure = "ordinary_save_fd_capture_failed"
        try {
            source = OrdinaryFileExport.capture(activity.dataDir,a.id,a.path,a.bytes,a.sha256)
            failure = "ordinary_save_journal_begin_failed";journal.begin(owner,a.id);begun = true;saving = Triple(invoke,owner,source)
            failure = "ordinary_save_chooser_start_failed"
            startActivityForResult(invoke,Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE);type = "application/octet-stream"
                putExtra(Intent.EXTRA_TITLE,"${a.id}.nfzpublic");putExtra(Intent.EXTRA_LOCAL_ONLY,true)
                addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            },"saved")
        } catch (error: Exception) {
            source?.close();saving = null
            if (begun) try { journal.finish(owner,OrdinaryExportJournal.Receipt(a.id,"failed")) } catch (_: Exception) { }
            val fdCodes=setOf("ordinary_fd_id_invalid","ordinary_fd_parent_missing","ordinary_fd_owner_invalid","ordinary_fd_absolute_path_mismatch","ordinary_fd_canonical_path_mismatch","ordinary_fd_not_regular","ordinary_fd_length_mismatch","ordinary_fd_hash_invalid","ordinary_fd_handle_size_changed")
            invoke.reject(if(failure=="ordinary_save_fd_capture_failed"&&error.message in fdCodes) error.message else failure)
        }
    }
    @ActivityCallback fun saved(invoke: Invoke,result: ActivityResult) {
        val job = saving ?: return
        if (job.first !== invoke) { invoke.reject("ordinary_stale_save");return };saving = null
        val source = job.third;var status = "unknown";var hash = ""
        try {
            if (result.resultCode != Activity.RESULT_OK) { status = "cancelled" } else {
                val uri = result.data?.data;require(uri?.scheme == "content")
                hash = activity.contentResolver.openOutputStream(uri!!,"w")?.use { source.copyTo(it) } ?: throw IllegalArgumentException()
                status = "completed"
            }
        } catch (_: Exception) { status = "unknown" } finally { source.close() }
        try { journal.finish(job.second,OrdinaryExportJournal.Receipt(source.id,status,if(status == "completed") source.bytes else 0,hash)) } catch (_: Exception) { status = "unknown" }
        invoke.resolve(JSObject().put("status",status).put("id",source.id).apply {
            if (status == "completed") put("bytes",source.bytes).put("sha256",hash)
        })
    }
    @Command fun choose(invoke: Invoke) {
        args(invoke) ?: return
        if (saving != null || choosing != null) { invoke.reject("ordinary_file_busy");return }
        choosing = invoke
        try { startActivityForResult(invoke,Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE);type = "*/*";putExtra(Intent.EXTRA_LOCAL_ONLY,true);putExtra(Intent.EXTRA_ALLOW_MULTIPLE,false);addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        },"selected") } catch (_: Exception) { choosing = null;invoke.reject("ordinary_open_unavailable") }
    }
    @ActivityCallback fun selected(invoke: Invoke,result: ActivityResult) {
        if (choosing !== invoke) { invoke.reject("ordinary_stale_open");return };choosing = null
        if (result.resultCode != Activity.RESULT_OK) { invoke.resolve(JSObject().put("status","cancelled"));return }
        var raw: ByteArray? = null
        try {
            val uri = result.data?.data;require(uri?.scheme == "content")
            val name = activity.contentResolver.query(uri!!,arrayOf(OpenableColumns.DISPLAY_NAME,OpenableColumns.SIZE),null,null,null)?.use {
                require(it.moveToFirst());if(!it.isNull(1)) require(it.getLong(1) in 1..(64L*1024*1024));it.getString(0)
            } ?: throw IllegalArgumentException()
            require(name.length <= 160 && name.endsWith(".nfzpublic",true))
            raw = activity.contentResolver.openInputStream(uri)?.use { input ->
                val output = ByteArrayOutputStream();val buffer = ByteArray(16384)
                try { while(true) { val n = input.read(buffer);if(n<0)break;require(output.size()+n<=64*1024*1024);output.write(buffer,0,n) };output.toByteArray() } finally { buffer.fill(0) }
            } ?: throw IllegalArgumentException()
            require(raw!!.isNotEmpty());val bytes = JSArray();for(b in raw!!) bytes.put(b.toInt() and 255)
            invoke.resolve(JSObject().put("status","ready").put("name",name).put("raw",bytes))
        } catch (_: Exception) { invoke.reject("ordinary_file_invalid_or_unreadable") } finally { raw?.fill(0) }
    }
    override fun onDestroy(activity: AppCompatActivity) {
        choosing?.reject("ordinary_open_interrupted");choosing = null
        saving?.third?.close();saving?.first?.reject("ordinary_save_unknown");saving = null
    }
}
