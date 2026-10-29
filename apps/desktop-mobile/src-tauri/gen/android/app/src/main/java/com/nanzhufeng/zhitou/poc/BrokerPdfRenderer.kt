package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.content.*
import android.os.*
import android.system.OsConstants
import android.util.Base64
import app.tauri.plugin.JSObject

internal class BrokerPdfRenderer(private val activity: Activity) {
    private var busy = false
    fun render(raw: ByteArray,page: Int,epoch: Long,done:(JSObject?)->Unit) {
        if (busy || Build.VERSION.SDK_INT < 27 || raw.size !in 1..2*1024*1024) { raw.fill(0);done(null);return }
        busy=true
        val handler=Handler(Looper.getMainLooper())
        var allocated:SharedMemory?=null
        val input:SharedMemory
        try {
            allocated=SharedMemory.create("pdf-input",raw.size)
            val mapping=allocated.mapReadWrite();try { mapping.put(raw) } finally { SharedMemory.unmap(mapping);raw.fill(0) }
            require(allocated.setProtect(OsConstants.PROT_READ));input=allocated
        } catch(_:Exception) { allocated?.close();raw.fill(0);busy=false;done(null);return }
        var finished=false;var bound=false
        lateinit var connection:ServiceConnection
        fun finish(result:JSObject?) {
            if(finished)return;finished=true;busy=false
            handler.removeCallbacksAndMessages(input)
            if(bound)try {activity.unbindService(connection)}catch(_:Exception){}
            activity.stopService(Intent(activity,BrokerPdfRenderService::class.java));input.close()
            done(if(AssetAccessController.leaseEpoch(activity)==epoch)result else null)
        }
        val receiver=Messenger(Handler(Looper.getMainLooper()) { message ->
            if(message.what!=2){finish(null);return@Handler true}
            val memory=message.data.getParcelable<SharedMemory>("png")
            var decoded:ByteArray?=null
            try {
                require(memory!=null&&message.data.getInt("bytes")==memory.size&&memory.size in 1..4*1024*1024)
                require(message.data.getInt("width") in 1..1280&&message.data.getInt("height") in 1..1800&&message.data.getInt("pages") in 1..64&&message.data.getInt("page")==page)
                val bytes=ByteArray(memory!!.size);decoded=bytes;val mapped=memory.mapReadOnly();try {mapped.get(bytes)}finally{SharedMemory.unmap(mapped)}
                BrokerPdfPng.validate(bytes,message.data.getInt("width"),message.data.getInt("height"))
                val value=JSObject().put("pngBase64",Base64.encodeToString(bytes,Base64.NO_WRAP)).put("width",message.data.getInt("width")).put("height",message.data.getInt("height")).put("pages",message.data.getInt("pages")).put("page",message.data.getInt("page"))
                bytes.fill(0);finish(value)
            }catch(_:Exception){finish(null)}finally{decoded?.fill(0);memory?.close()}
            true
        })
        connection=object:ServiceConnection {
            override fun onServiceConnected(name:ComponentName,binder:IBinder) {
                if(finished)return
                try {Messenger(binder).send(Message.obtain(null,1).apply {replyTo=receiver;data=Bundle().apply {putParcelable("pdf",input);putInt("page",page)}})}catch(_:Exception){finish(null)}
            }
            override fun onServiceDisconnected(name:ComponentName){finish(null)}
        }
        try {bound=activity.bindService(Intent(activity,BrokerPdfRenderService::class.java),connection,Context.BIND_AUTO_CREATE);if(!bound)finish(null)}catch(_:Exception){finish(null)}
        handler.postAtTime({finish(null)},input,SystemClock.uptimeMillis()+10000)
    }
}
