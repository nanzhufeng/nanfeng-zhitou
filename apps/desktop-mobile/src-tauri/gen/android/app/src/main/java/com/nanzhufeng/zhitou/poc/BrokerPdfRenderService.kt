package com.nanzhufeng.zhitou.poc

import android.app.Service
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.*
import android.system.Os
import android.system.OsConstants
import java.io.ByteArrayOutputStream
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

/** Isolated, no-key/no-filesystem PDF renderer. Input/output are transient shared memory. */
class BrokerPdfRenderService : Service() {
    private val worker = Executors.newSingleThreadExecutor()
    private val timer = Executors.newSingleThreadScheduledExecutor()
    private val messenger = Messenger(Handler(Looper.getMainLooper()) { message ->
        if (message.what != 1) return@Handler false
        val reply = message.replyTo ?: return@Handler true
        // Looper recycles Message after this callback. The worker owns the captured
        // request data, never the pooled Message or its subsequently cleared fields.
        val requestData = message.data
        val pageIndex = requestData.getInt("page")
        val isolated = Process.myUid() != applicationInfo.uid
        if (!isolated) { reply.send(Message.obtain(null, 3)); return@Handler true }
        val deadline = timer.schedule({ Process.killProcess(Process.myPid()) }, 8, TimeUnit.SECONDS)
        val memoryLimit=timer.scheduleAtFixedRate({val usage=Debug.MemoryInfo();Debug.getMemoryInfo(usage);if(usage.totalPrivateDirty>256*1024)Process.killProcess(Process.myPid())},0,100,TimeUnit.MILLISECONDS)
        worker.execute {
            var input: SharedMemory? = null
            var output: SharedMemory? = null
            try {
                input = requestData.getParcelable("pdf")
                require(input != null && input!!.size in 1..2*1024*1024)
                val parcel = Parcel.obtain()
                val descriptor = try { input!!.writeToParcel(parcel, 0); parcel.setDataPosition(0); parcel.readFileDescriptor() ?: error("fd") } finally { parcel.recycle() }
                descriptor.use { safeDescriptor ->
                require(Os.lseek(safeDescriptor.fileDescriptor,0,OsConstants.SEEK_END)==input!!.size.toLong())
                require(Os.lseek(safeDescriptor.fileDescriptor,0,OsConstants.SEEK_SET)==0L)
                PdfRenderer(safeDescriptor).use { renderer ->
                    require(renderer.pageCount in 1..64)
                    val index = pageIndex
                    require(index in 0 until renderer.pageCount)
                    renderer.openPage(index).use { page ->
                        require(page.width in 1..16384 && page.height in 1..16384)
                        val scale = minOf(1.5, 1280.0/page.width, 1800.0/page.height)
                        val bitmap = Bitmap.createBitmap(maxOf(1,(page.width*scale).toInt()),maxOf(1,(page.height*scale).toInt()),Bitmap.Config.ARGB_8888)
                        try {
                            bitmap.eraseColor(Color.WHITE)
                            page.render(bitmap,null,null,PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                            val bytes = ByteArrayOutputStream().use { stream -> bitmap.compress(Bitmap.CompressFormat.PNG,90,stream); stream.toByteArray() }
                            require(bytes.size <= 4*1024*1024)
                            output = SharedMemory.create("pdf-page",bytes.size)
                            val mapping = output!!.mapReadWrite(); try { mapping.put(bytes) } finally { SharedMemory.unmap(mapping); bytes.fill(0) }
                            require(output!!.setProtect(OsConstants.PROT_READ))
                            val result = Bundle().apply { putParcelable("png",output);putInt("bytes",output!!.size);putInt("width",bitmap.width);putInt("height",bitmap.height);putInt("pages",renderer.pageCount);putInt("page",index) }
                            reply.send(Message.obtain(null,2).apply { data=result })
                        } finally { bitmap.recycle() }
                    }
                }
                }
            } catch (_: Throwable) { try { reply.send(Message.obtain(null,3)) } catch (_: Exception) {} }
            finally { output?.close();input?.close();deadline.cancel(false);memoryLimit.cancel(false);stopSelf() }
        }
        true
    })
    override fun onBind(intent: Intent) = messenger.binder
    override fun onDestroy() { worker.shutdownNow();timer.shutdownNow();super.onDestroy() }
}
