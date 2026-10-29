package com.nanzhufeng.zhitou.poc
import java.nio.file.Files
import java.io.File
import java.io.ByteArrayOutputStream
import java.security.MessageDigest
fun main(){
 val root=Files.createTempDirectory("configuration-file-contract-").toFile().canonicalFile
 fun denied(work:()->Unit){var failed=false;try{work()}catch(_:Exception){failed=true};check(failed)}
 try{val owner="a".repeat(32)+"-"+"b".repeat(32);val id="c".repeat(32);val raw="configuration exact encrypted fixture bytes".toByteArray();val hash=MessageDigest.getInstance("SHA-256").digest(raw).joinToString(""){"%02x".format(it)}
  val file=File(root,"identity-mobile-v1/private/configuration-backups/$owner/$id.nfzcfg");check(file.parentFile.mkdirs());file.writeBytes(raw)
  val out=ByteArrayOutputStream();check(ConfigurationFileExport.capture(root,owner,id,file.path,raw.size.toLong(),hash).copyTo(out)==hash);check(out.toByteArray().contentEquals(raw))
  val aliasRoot=File(System.getProperty("java.io.tmpdir"),root.name);val aliasFile=File(aliasRoot,"identity-mobile-v1/private/configuration-backups/$owner/$id.nfzcfg");check(aliasFile.canonicalFile==file.canonicalFile);val aliasOut=ByteArrayOutputStream();ConfigurationFileExport.capture(aliasRoot,owner,id,aliasFile.path,raw.size.toLong(),hash).copyTo(aliasOut);check(aliasOut.toByteArray().contentEquals(raw))
  denied{ConfigurationFileExport.capture(root,owner,id,File(file.parentFile,"../$owner/$id.nfzcfg").path,raw.size.toLong(),hash)}
  denied{ConfigurationFileExport.capture(root,"d".repeat(32)+"-"+"e".repeat(32),id,file.path,raw.size.toLong(),hash)}
  denied{ConfigurationFileExport.capture(root,owner,id,file.path,1024L*1024+1,hash)}
  denied{ConfigurationFileExport.capture(root,owner,id,file.path,raw.size.toLong()+1,hash)}
  val captured=ConfigurationFileExport.capture(root,owner,id,file.path,raw.size.toLong(),hash);file.writeBytes(ByteArray(raw.size){42});denied{captured.copyTo(ByteArrayOutputStream())}
  val journal=ConfigurationExportJournal(root);journal.begin(owner,id);check(journal.latest(owner)?.status=="unknown");denied{journal.begin(owner,"d".repeat(32))};check(journal.latest("e".repeat(32)+"-"+"f".repeat(32))==null)
  journal.finish(owner,ConfigurationExportJournal.Receipt(id,"cancelled"));check(journal.latest(owner)?.status=="cancelled");journal.begin(owner,"d".repeat(32));check(ConfigurationExportJournal(root).latest(owner)?.status=="unknown")
  val badOwner="1".repeat(32)+"-"+"2".repeat(32);File(root,"identity-mobile-v1/configuration-file-state/$badOwner").writeText("not a directory");denied{journal.latest(badOwner)}
  println("ConfigurationFileExport: exact bytes/SHA, trusted raw/canonical root alias, bounded paths/owner/length/content rejection, separate journal/cancel/cold unknown passed")
 }finally{root.deleteRecursively()}
}
