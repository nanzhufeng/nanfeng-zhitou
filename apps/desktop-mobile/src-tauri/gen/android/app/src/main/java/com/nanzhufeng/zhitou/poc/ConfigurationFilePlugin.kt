package com.nanzhufeng.zhitou.poc
import android.app.Activity
import android.content.Intent
import android.os.SystemClock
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
import java.util.UUID

@InvokeArg class ConfigurationFileArgs {var owner="";var id="";var path="";var bytes:Long=0;var sha256="";var epoch:Long=-1;var candidateId=""}
@TauriPlugin class ConfigurationFilePlugin(private val activity:Activity):Plugin(activity){
 private val journal=ConfigurationExportJournal(activity.dataDir)
 private var choosing:Pair<Invoke,ConfigurationFileArgs>?=null
 private var saving:Triple<Invoke,String,ConfigurationFileExport>?=null
 private data class Candidate(val owner:String,val id:String,val raw:ByteArray,val expires:Long)
 private var candidate:Candidate?=null
 private fun clearCandidate(){candidate?.raw?.fill(0);candidate=null}
 private fun args(invoke:Invoke):ConfigurationFileArgs? {
  val a=try{invoke.parseArgs(ConfigurationFileArgs::class.java)}catch(_:Exception){null}
  if(a==null||!Regex("[0-9a-f]{32}-[0-9a-f]{32}").matches(a.owner)||a.epoch<0||AssetAccessController.leaseEpoch(activity)!=a.epoch){invoke.reject("CONFIGURATION_ACCESS_CHANGED");return null};return a
 }
 private fun current(owner:String):Candidate? {val c=candidate?:return null;if(c.owner!=owner||SystemClock.elapsedRealtime()>=c.expires){clearCandidate();return null};return c}
 @Command fun status(invoke:Invoke){val a=args(invoke)?:return
  try{val r=if(a.id.isEmpty())journal.latest(a.owner) else journal.read(a.owner,a.id);val result=if(r==null)JSObject().put("status","empty") else JSObject().put("status",r.status).put("id",r.backupId).put("bytes",r.bytes).put("sha256",r.sha256)
   current(a.owner)?.let{result.put("candidate_id",it.id)};invoke.resolve(result)
  }catch(_:Exception){invoke.reject("CONFIGURATION_FILE_RECEIPT_UNREADABLE")}
 }
 @Command fun save(invoke:Invoke){val a=args(invoke)?:return;if(saving!=null||choosing!=null){invoke.reject("CONFIGURATION_FILE_BUSY");return}
  var source:ConfigurationFileExport?=null;var begun=false
  try{source=ConfigurationFileExport.capture(activity.dataDir,a.owner,a.id,a.path,a.bytes,a.sha256);require(AssetAccessController.leaseEpoch(activity)==a.epoch);journal.begin(a.owner,a.id);begun=true;saving=Triple(invoke,a.owner,source)
   startActivityForResult(invoke,Intent(Intent.ACTION_CREATE_DOCUMENT).apply{addCategory(Intent.CATEGORY_OPENABLE);type="application/octet-stream";putExtra(Intent.EXTRA_TITLE,"${a.id}.nfzcfg");putExtra(Intent.EXTRA_LOCAL_ONLY,true);addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)},"saved")
  }catch(_:Exception){source?.close();saving=null;if(begun)try{journal.finish(a.owner,ConfigurationExportJournal.Receipt(a.id,"failed"))}catch(_:Exception){};invoke.reject("CONFIGURATION_SAVE_NOT_STARTED")}
 }
 @ActivityCallback fun saved(invoke:Invoke,result:ActivityResult){val job=saving?:return;if(job.first!==invoke){invoke.reject("CONFIGURATION_STALE_CALLBACK");return};saving=null;val source=job.third;var status="unknown";var hash=""
  try{if(result.resultCode!=Activity.RESULT_OK){status="cancelled"}else{val uri=result.data?.data;require(uri?.scheme=="content");hash=activity.contentResolver.openOutputStream(uri!!,"w")?.use{source.copyTo(it)}?:throw IllegalArgumentException();status="completed"}}catch(_:Exception){status="unknown"}finally{source.close()}
  try{journal.finish(job.second,ConfigurationExportJournal.Receipt(source.id,status,if(status=="completed")source.bytes else 0,hash))}catch(_:Exception){status="unknown"}
  invoke.resolve(JSObject().put("status",status).put("id",source.id).apply{if(status=="completed")put("bytes",source.bytes).put("sha256",hash)})
 }
 @Command fun choose(invoke:Invoke){val a=args(invoke)?:return;if(saving!=null||choosing!=null){invoke.reject("CONFIGURATION_FILE_BUSY");return};clearCandidate();choosing=invoke to a
  try{startActivityForResult(invoke,Intent(Intent.ACTION_OPEN_DOCUMENT).apply{addCategory(Intent.CATEGORY_OPENABLE);type="*/*";putExtra(Intent.EXTRA_LOCAL_ONLY,true);putExtra(Intent.EXTRA_ALLOW_MULTIPLE,false);addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)},"selected")}catch(_:Exception){choosing=null;invoke.reject("CONFIGURATION_OPEN_NOT_STARTED")}
 }
 @ActivityCallback fun selected(invoke:Invoke,result:ActivityResult){val job=choosing?:return;if(job.first!==invoke){invoke.reject("CONFIGURATION_STALE_CALLBACK");return};choosing=null
  if(result.resultCode!=Activity.RESULT_OK){invoke.resolve(JSObject().put("status","cancelled"));return}
  var raw:ByteArray?=null
  try{val uri=result.data?.data;require(uri?.scheme=="content");val name=activity.contentResolver.query(uri!!,arrayOf(OpenableColumns.DISPLAY_NAME,OpenableColumns.SIZE),null,null,null)?.use{require(it.moveToFirst());if(!it.isNull(1))require(it.getLong(1) in 1..(1024L*1024));it.getString(0)}?:throw IllegalArgumentException();require(name.length<=160&&name.endsWith(".nfzcfg",true))
   raw=activity.contentResolver.openInputStream(uri)?.use{input->val output=ByteArrayOutputStream();val buffer=ByteArray(16384);try{while(true){val n=input.read(buffer);if(n<0)break;require(output.size()+n<=1024*1024);output.write(buffer,0,n)};output.toByteArray()}finally{buffer.fill(0)}}?:throw IllegalArgumentException();require(raw!!.isNotEmpty());val id=UUID.randomUUID().toString().replace("-","");candidate=Candidate(job.second.owner,id,raw!!,SystemClock.elapsedRealtime()+10*60*1000);raw=null
   // No raw bytes or URI cross back under the old lease. Reauthentication precedes read.
   invoke.resolve(JSObject().put("status","selected"))
  }catch(_:Exception){clearCandidate();invoke.reject("CONFIGURATION_SELECTED_FILE_INVALID")}finally{raw?.fill(0)}
 }
 @Command fun read(invoke:Invoke){val a=args(invoke)?:return;val c=current(a.owner);if(c==null||c.id!=a.candidateId){invoke.resolve(JSObject().put("status","empty"));return};val array=JSArray();for(b in c.raw)array.put(b.toInt() and 255);require(AssetAccessController.leaseEpoch(activity)==a.epoch);invoke.resolve(JSObject().put("status","ready").put("candidate_id",c.id).put("raw",array))}
 @Command fun discard(invoke:Invoke){val a=args(invoke)?:return;val c=current(a.owner);if(c!=null&&c.id==a.candidateId)clearCandidate();invoke.resolve(JSObject().put("status","discarded"))}
 override fun onDestroy(activity:AppCompatActivity){clearCandidate();choosing?.first?.reject("CONFIGURATION_OPEN_INTERRUPTED");choosing=null;saving?.third?.close();saving?.first?.reject("CONFIGURATION_SAVE_UNKNOWN");saving=null}
}
