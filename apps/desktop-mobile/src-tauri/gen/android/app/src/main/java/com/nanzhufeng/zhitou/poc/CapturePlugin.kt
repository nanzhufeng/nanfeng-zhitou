package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.webkit.WebView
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
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.chinese.ChineseTextRecognizerOptions
import java.io.File
import java.io.FileOutputStream
import java.security.MessageDigest
import java.util.UUID
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

@InvokeArg
class CaptureArgs { var source: String = "image" }

@TauriPlugin
class CapturePlugin(private val activity: Activity) : Plugin(activity) {
    private class Job(val invoke: Invoke, val source: String) {
        val answered = AtomicBoolean(false)
        var camera: File? = null
        var cameraUri: Uri? = null
        var snapshot: File? = null
    }
    private val worker = Executors.newSingleThreadExecutor()
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var current: Job? = null

    override fun load(webView: WebView) {
        // Only this adapter's abandoned, UUID-named plaintext staging files.
        for ((directory, pattern) in listOf(
            File(activity.cacheDir, "ocr-capture") to Regex("[0-9a-f-]{36}\\.input"),
            File(activity.cacheDir, "camera") to Regex("nf-ocr-[0-9a-f-]{36}\\.jpg")
        )) {
            directory.listFiles()?.filter { it.isFile && pattern.matches(it.name) }?.forEach { it.delete() }
        }
    }

    @Command
    fun capture(invoke: Invoke) {
        val source = try { invoke.parseArgs(CaptureArgs::class.java).source }
            catch (_: Exception) { invoke.reject("invalid_source"); return }
        if (source != "image" && source != "camera") { invoke.reject("invalid_source"); return }
        val job = Job(invoke, source)
        synchronized(this) {
            if (current != null) { invoke.reject("capture_busy"); return }
            current = job
        }
        try {
            val intent = if (source == "image") {
                Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "image/*"
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    putExtra(Intent.EXTRA_ALLOW_MULTIPLE, false)
                    putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                }
            } else {
                val directory = File(activity.cacheDir, "camera")
                if (!directory.isDirectory && !directory.mkdirs()) throw IllegalStateException()
                val file = File(directory, "nf-ocr-${UUID.randomUUID()}.jpg")
                if (!file.createNewFile()) throw IllegalStateException()
                job.camera = file
                val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
                job.cameraUri = uri
                Intent(MediaStore.ACTION_IMAGE_CAPTURE).apply {
                    putExtra(MediaStore.EXTRA_OUTPUT, uri)
                    clipData = ClipData.newRawUri("OCR capture", uri)
                    addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
            }
            startActivityForResult(invoke, intent, "captureResult")
        } catch (_: android.content.ActivityNotFoundException) {
            finish(job, status("unavailable"))
        } catch (_: SecurityException) {
            finish(job, status("permission_denied"))
        } catch (_: Exception) {
            finish(job, status("failed"))
        }
    }

    @ActivityCallback
    fun captureResult(invoke: Invoke, result: ActivityResult) {
        val job = current ?: return
        if (job.invoke !== invoke) { invoke.reject("stale_capture"); return }
        if (result.resultCode == Activity.RESULT_CANCELED) { finish(job, status("cancelled")); return }
        if (result.resultCode != Activity.RESULT_OK) { finish(job, status("failed")); return }
        val uri = job.cameraUri ?: result.data?.data
        if (uri == null || uri.scheme != "content") { finish(job, status("invalid_image")); return }
        // Timing out answers the request, but holds the single worker slot until
        // processing completes. It cannot queue unlimited abandoned bitmaps.
        main.postDelayed({ answer(job, status("timed_out")) }, 30_000)
        worker.execute { recognize(job, uri) }
    }

    private fun recognize(job: Job, uri: Uri) {
        var bitmap: Bitmap? = null
        try {
            val directory = File(activity.cacheDir, "ocr-capture")
            if (!directory.isDirectory && !directory.mkdirs()) throw IllegalStateException()
            val file = File(directory, "${UUID.randomUUID()}.input")
            if (!file.createNewFile()) throw IllegalStateException()
            job.snapshot = file
            val digest = MessageDigest.getInstance("SHA-256")
            var size = 0L
            activity.contentResolver.openInputStream(uri)?.use { input ->
                FileOutputStream(file).use { output ->
                    val buffer = ByteArray(16_384)
                    while (true) {
                        val count = input.read(buffer)
                        if (count < 0) break
                        size += count
                        if (size > 10L * 1024 * 1024) { finish(job, status("too_large")); return }
                        if (job.answered.get()) { finish(job, status("cancelled")); return }
                        output.write(buffer, 0, count); digest.update(buffer, 0, count)
                    }
                    output.fd.sync()
                }
            } ?: throw SecurityException()
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(file.absolutePath, bounds)
            if (bounds.outWidth <= 0 || bounds.outHeight <= 0 ||
                bounds.outMimeType !in listOf("image/png", "image/jpeg", "image/webp")) {
                finish(job, status("invalid_image")); return
            }
            if (bounds.outWidth.toLong() * bounds.outHeight > 48_000_000) { finish(job, status("too_large")); return }
            var sample = 1
            while ((bounds.outWidth.toLong() / sample) * (bounds.outHeight / sample) > 4_000_000) sample *= 2
            val decoded = BitmapFactory.decodeFile(file.absolutePath, BitmapFactory.Options().apply { inSampleSize = sample })
                ?: throw IllegalArgumentException()
            bitmap = decoded
            val orientation = try { ExifInterface(file.absolutePath).getAttributeInt(ExifInterface.TAG_ORIENTATION, 1).coerceIn(1, 8) }
                catch (_: Exception) { 1 }
            val matrix = Matrix().apply {
                when (orientation) {
                    2 -> setScale(-1f, 1f)
                    3 -> setRotate(180f)
                    4 -> setScale(1f, -1f)
                    5 -> { setRotate(90f); postScale(-1f, 1f) }
                    6 -> setRotate(90f)
                    7 -> { setRotate(-90f); postScale(-1f, 1f) }
                    8 -> setRotate(-90f)
                }
            }
            if (orientation != 1) {
                bitmap = Bitmap.createBitmap(decoded, 0, 0, decoded.width, decoded.height, matrix, true)
                if (bitmap !== decoded) decoded.recycle()
            }
            val image = bitmap ?: throw IllegalArgumentException()
            if (image.width.toLong() * image.height > 4_000_000) { image.recycle(); finish(job, status("too_large")); return }
            val recognizer = TextRecognition.getClient(ChineseTextRecognizerOptions.Builder().build())
            val sha256 = digest.digest().joinToString("") { "%02x".format(it.toInt() and 255) }
            try {
                recognizer.process(InputImage.fromBitmap(image, 0)).addOnCompleteListener { task ->
                    try {
                        if (!task.isSuccessful) { finish(job, status("recognition_failed")); return@addOnCompleteListener }
                        val text = task.result
                        if (text.text.isBlank()) { finish(job, status("no_text")); return@addOnCompleteListener }
                        val lines = text.textBlocks.flatMap { it.lines }
                        if (text.text.length > 50_000 || lines.size > 1000) { finish(job, status("too_large")); return@addOnCompleteListener }
                        val items = JSArray()
                        for (line in lines) {
                            val item = JSObject().put("text", line.text)
                            val box = line.boundingBox
                            item.put("bounds", if (box == null) org.json.JSONObject.NULL else JSArray(listOf(box.left, box.top, box.right, box.bottom)))
                            val score = line.confidence
                            item.put("confidence", if (score.isFinite() && score in 0f..1f) score else org.json.JSONObject.NULL)
                            items.put(item)
                        }
                        val evidence = JSObject()
                            .put("source", job.source).put("mimeType", bounds.outMimeType).put("sha256", sha256).put("bytes", size)
                            .put("originalWidth", bounds.outWidth).put("originalHeight", bounds.outHeight)
                            .put("width", image.width).put("height", image.height).put("exifOrientation", orientation)
                            .put("engine", "mlkit-chinese-bundled-16.0.1").put("text", text.text).put("lines", items)
                        finish(job, JSObject().put("status", "ready").put("snapshotName", file.name).put("evidence", evidence), true)
                    } catch (_: Exception) {
                        finish(job, status("recognition_failed"))
                    } finally {
                        image.recycle(); recognizer.close()
                    }
                }
            } catch (error: Exception) { recognizer.close(); throw error }
        } catch (_: SecurityException) {
            bitmap?.recycle(); finish(job, status("permission_denied"))
        } catch (_: Exception) {
            bitmap?.recycle(); finish(job, status("invalid_image"))
        }
    }

    private fun status(value: String) = JSObject().put("status", value)
    private fun answer(job: Job, result: JSObject): Boolean {
        if (!job.answered.compareAndSet(false, true)) return false
        job.invoke.resolve(result)
        return true
    }
    private fun finish(job: Job, result: JSObject, keepSnapshot: Boolean = false) {
        val delivered = answer(job, result)
        if (!keepSnapshot || !delivered) job.snapshot?.delete()
        job.cameraUri?.let { activity.revokeUriPermission(it, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION) }
        job.camera?.delete()
        synchronized(this) { if (current === job) current = null }
    }
    override fun onDestroy(activity: AppCompatActivity) {
        current?.let { answer(it, status("cancelled")) }
        worker.shutdownNow()
    }
}
