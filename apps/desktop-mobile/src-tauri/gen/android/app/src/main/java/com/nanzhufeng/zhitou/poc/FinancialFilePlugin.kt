package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.graphics.BitmapFactory
import android.util.Base64
import android.webkit.WebView
import android.os.SystemClock
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.provider.DocumentsContract
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.util.UUID
import java.io.File
import java.io.ByteArrayOutputStream

@InvokeArg
class FinancialFileArgs { var owner: String = ""; var kind: String = ""; var candidateId: String = "" }
@InvokeArg
class BackupExportArgs { var owner: String = ""; var backupId: String = ""; var path: String = ""; var epoch: String = ""; var bytes: Long = 0; var sha256: String = "" }
@InvokeArg
class PdfPageArgs { var owner: String="";var documentBase64:String="";var page:Int=0;var epoch:String="" }

@TauriPlugin
class FinancialFilePlugin(private val activity: Activity) : Plugin(activity) {
    private val shareDirectory = File(activity.cacheDir, "account-shares")
    private val shareTtl = 10 * 60 * 1000L

    @InvokeArg
    class AccountShareArgs { var png: String = "" }

    override fun load(webView: WebView) {
        val expireBefore = System.currentTimeMillis() - shareTtl
        shareDirectory.listFiles()?.filter {
            it.isFile && shareName.matches(it.name) && it.lastModified() < expireBefore
        }?.forEach { it.delete() }
    }

    @Command
    fun shareAccountImage(invoke: Invoke) {
        val epoch = AssetAccessController.leaseEpoch(activity)
        if (epoch < 0) { invoke.reject("ASSET_ACCESS_LOCKED"); return }
        val png = try { invoke.parseArgs(AccountShareArgs::class.java).png }
            catch (_: Exception) { invoke.reject("invalid_share_image"); return }
        if (png.length > 1_500_000 || !png.startsWith("iVBORw0KGgo")) {
            invoke.reject("invalid_share_image"); return
        }
        var staged: File? = null
        try {
            val bytes = Base64.decode(png, Base64.DEFAULT)
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
            if (bounds.outMimeType != "image/png" || bounds.outWidth !in 1..1600 || bounds.outHeight !in 1..2000) {
                invoke.reject("invalid_share_image"); return
            }
            if (!shareDirectory.isDirectory && !shareDirectory.mkdirs()) throw IllegalStateException()
            val file = File(shareDirectory, "nf-account-${UUID.randomUUID()}.png")
            staged = file
            file.writeBytes(bytes)
            val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "image/png"
                putExtra(Intent.EXTRA_STREAM, uri)
                clipData = ClipData.newRawUri("南枫智投账户分析", uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            activity.runOnUiThread {
                try {
                    if (AssetAccessController.leaseEpoch(activity) != epoch) throw SecurityException()
                    activity.startActivity(Intent.createChooser(send, "分享账户分析图"))
                    main.postDelayed({ file.delete() }, shareTtl)
                    invoke.resolve(JSObject().put("status", "chooser_opened"))
                } catch (_: Exception) {
                    file.delete()
                    invoke.reject("share_image_unavailable")
                }
            }
        } catch (_: Exception) {
            staged?.delete()
            invoke.reject("share_image_unavailable")
        }
    }

    private val shareName = Regex("nf-account-[0-9a-f-]{36}\\.png")
    private val pdfRenderer=BrokerPdfRenderer(activity)
    @Command fun pdfPage(invoke:Invoke) {
        val value=try {invoke.parseArgs(PdfPageArgs::class.java)}catch(_:Exception){invoke.reject("PDF_VIEW_UNAVAILABLE");return}
        val epoch=AssetAccessController.leaseEpoch(activity)
        if(epoch<0||value.epoch!=epoch.toString()||!Regex("[0-9a-fA-F]{32}-[0-9a-fA-F]{32}").matches(value.owner)||value.page !in 0..63||value.documentBase64.length>2800000){invoke.reject("PDF_VIEW_UNAVAILABLE");return}
        val raw=try{android.util.Base64.decode(value.documentBase64,android.util.Base64.NO_WRAP)}catch(_:Exception){invoke.reject("PDF_VIEW_UNAVAILABLE");return};value.documentBase64=""
        pdfRenderer.render(raw,value.page,epoch){result->if(result==null)invoke.reject("PDF_VIEW_FAILED_OR_SCOPE_CHANGED")else invoke.resolve(result)}
    }
    private val candidates = FinancialFileCandidate()
    private var current: Pair<Invoke, FinancialFileArgs>? = null
    private var export: Pair<Invoke, BackupFileExport>? = null
    private var exportReceipt: Pair<String, JSObject>? = null
    private val exportJournal = BackupExportJournal(activity.dataDir)
    private val main = Handler(Looper.getMainLooper())
    private val expiry = Runnable { candidates.expire(SystemClock.elapsedRealtime()) }
    private fun args(invoke: Invoke): FinancialFileArgs? {
        val value = try { invoke.parseArgs(FinancialFileArgs::class.java) } catch (_: Exception) { null }
        if (value == null || !Regex("[0-9a-fA-F]{32}-[0-9a-fA-F]{32}").matches(value.owner) ||
            FinancialFileCandidate.limit(value.kind) == null || AssetAccessController.leaseEpoch(activity) < 0) {
            invoke.reject("ASSET_ACCESS_LOCKED"); return null
        }
        return value
    }
    @Command fun choose(invoke: Invoke) {
        val value = args(invoke) ?: return
        if (current != null || export != null) { invoke.reject("file_selection_busy"); return }
        main.removeCallbacks(expiry); candidates.clear(); current = invoke to value
        try {
            startActivityForResult(invoke, Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                // Android providers use several MIME types for CSV. Validate the name and
                // bound bytes after selection; a narrow .csv WebView filter disables valid files.
                type = "*/*"
                putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                putExtra(Intent.EXTRA_ALLOW_MULTIPLE, false)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }, "selected")
        } catch (_: Exception) { current = null; invoke.reject("file_selection_unavailable") }
    }
    @ActivityCallback fun selected(invoke: Invoke, result: ActivityResult) {
        val job = current ?: return
        if (job.first !== invoke) { invoke.reject("stale_file_selection"); return }
        current = null
        if (result.resultCode != Activity.RESULT_OK) { invoke.resolve(JSObject().put("status", "cancelled")); return }
        val uri = result.data?.data
        if (uri == null || uri.scheme != "content") { invoke.reject("invalid_file"); return }
        try {
            val name = activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) it.getString(0) else null
            } ?: throw IllegalArgumentException()
            if (!FinancialFileCandidate.accepts(job.second.kind, name)) throw IllegalArgumentException()
            val limit = FinancialFileCandidate.limit(job.second.kind) ?: throw IllegalArgumentException()
            val raw = activity.contentResolver.openInputStream(uri)?.use { input ->
                val output = ByteArrayOutputStream()
                val buffer = ByteArray(16_384)
                while (true) {
                    val count = input.read(buffer)
                    if (count < 0) break
                    if (output.size() + count > limit) throw IllegalArgumentException()
                    output.write(buffer, 0, count)
                }
                buffer.fill(0); output.toByteArray()
            }
                ?: throw IllegalArgumentException()
            if (raw.isEmpty() || raw.size > limit) { raw.fill(0); throw IllegalArgumentException() }
            candidates.save(FinancialFileCandidate.Candidate(UUID.randomUUID().toString(), job.second.owner,
                job.second.kind, name, raw, SystemClock.elapsedRealtime() + 300_000))
            main.postDelayed(expiry, 300_000)
            // Do not return the source, name or identity across the selector's background lock.
            invoke.resolve(JSObject().put("status", "staged"))
        } catch (_: Exception) { candidates.clear(); invoke.reject("invalid_source_or_too_large") }
    }
    @Command fun read(invoke: Invoke) {
        val value = args(invoke) ?: return
        val epoch = AssetAccessController.leaseEpoch(activity)
        val candidate = candidates.read(value.owner, value.kind, SystemClock.elapsedRealtime())
        if (candidate == null) { invoke.resolve(JSObject().put("status", "empty")); return }
        val raw = JSArray(); candidate.raw.forEach { raw.put(it.toInt() and 255) }
        if (epoch < 0 || AssetAccessController.leaseEpoch(activity) != epoch) { invoke.reject("ASSET_ACCESS_CHANGED"); return }
        invoke.resolve(JSObject().put("status", "ready").put("candidateId", candidate.id).put("name", candidate.name).put("raw", raw))
    }
    @Command fun discard(invoke: Invoke) {
        val value = args(invoke) ?: return
        candidates.discard(value.owner, value.candidateId)
        invoke.resolve(JSObject().put("status", "discarded"))
    }
    private fun exportArgs(invoke: Invoke): BackupExportArgs? {
        val value = try { invoke.parseArgs(BackupExportArgs::class.java) } catch (_: Exception) { null }
        val epoch = AssetAccessController.leaseEpoch(activity)
        if (value == null || !Regex("[0-9a-fA-F]{32}-[0-9a-fA-F]{32}").matches(value.owner) ||
            epoch < 0 || value.epoch != epoch.toString()) {
            invoke.reject("ASSET_ACCESS_CHANGED"); return null
        }
        return value
    }
    @Command fun exportBackup(invoke: Invoke) {
        val value = exportArgs(invoke) ?: return
        if (current != null || export != null) { invoke.reject("backup_export_busy"); return }
        var source: BackupFileExport? = null
        var begun = false
        try {
            exportJournal.begin(value.owner, value.backupId);begun = true
            val captured = BackupFileExport.capture(activity.dataDir, value.owner, value.backupId, value.path, value.bytes, value.sha256)
            source = captured
            if (AssetAccessController.leaseEpoch(activity).toString() != value.epoch) {
                source.close();throw IllegalArgumentException()
            }
            export = invoke to captured
            exportReceipt = captured.owner to JSObject().put("status", "pending").put("backupId", captured.backupId)
            startActivityForResult(invoke, Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "application/octet-stream"
                putExtra(Intent.EXTRA_TITLE, captured.fileName)
                putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            }, "backupSaved")
        } catch (_: Exception) {
            source?.close(); export = null
            if (begun) {
                try { exportJournal.finish(value.owner, BackupExportJournal.Receipt(value.backupId, "failed")) } catch (_: Exception) { }
                exportReceipt = value.owner to JSObject().put("status", "failed").put("backupId", value.backupId)
            }
            invoke.reject("backup_export_failed")
        }
    }
    @ActivityCallback fun backupSaved(invoke: Invoke, result: ActivityResult) {
        val job = export ?: return
        if (job.first !== invoke) { invoke.reject("stale_backup_export"); return }
        export = null
        val source = job.second
        val receipt = JSObject().put("backupId", source.backupId)
        if (result.resultCode != Activity.RESULT_OK) {
            source.close();receipt.put("status", "cancelled")
        } else {
            val uri = result.data?.data
            try {
                require(uri?.scheme == "content")
                val digest = activity.contentResolver.openOutputStream(uri!!, "w")?.use { source.copyTo(it) }
                    ?: throw IllegalArgumentException()
                receipt.put("status", "completed").put("fileName", source.fileName)
                    .put("bytes", source.bytes).put("sha256", digest)
            } catch (_: Exception) {
                source.close()
                val cleaned = try { uri != null && DocumentsContract.deleteDocument(activity.contentResolver, uri) } catch (_: Exception) { false }
                receipt.put("status", if (cleaned) "failed" else "unknown")
            }
        }
        try {
            exportJournal.finish(source.owner, BackupExportJournal.Receipt(source.backupId, receipt.getString("status") ?: "unknown",
                if (receipt.getString("status") == "completed") source.bytes else 0,
                receipt.getString("sha256") ?: ""))
        } catch (_: Exception) { receipt.put("status", "unknown") }
        exportReceipt = source.owner to receipt
        // The chooser has locked the identity and keys. Return only a closed status;
        // the same owner must explicitly reauthenticate to read the full receipt.
        invoke.resolve(JSObject().put("status", receipt.getString("status")))
    }
    @Command fun backupExportStatus(invoke: Invoke) {
        val value = exportArgs(invoke) ?: return
        try {
            val stored = if (value.backupId.isEmpty()) exportJournal.latest(value.owner) else exportJournal.read(value.owner, value.backupId)
            val receipt = stored?.let {
                JSObject().put("status", it.status).put("backupId", it.backupId).apply {
                    if (it.status == "completed") put("fileName", "${it.backupId}.nfzbkp").put("bytes", it.bytes).put("sha256", it.sha256)
                }
            }
            invoke.resolve(receipt ?: JSObject().put("status", "empty"))
        } catch (_: Exception) { invoke.reject("backup_export_receipt_unreadable") }
    }
    override fun onDestroy(activity: AppCompatActivity) {
        main.removeCallbacks(expiry); current?.first?.reject("file_selection_cancelled"); current = null; candidates.clear()
        export?.second?.close();export?.first?.reject("backup_export_interrupted");export = null;exportReceipt = null
    }
}
