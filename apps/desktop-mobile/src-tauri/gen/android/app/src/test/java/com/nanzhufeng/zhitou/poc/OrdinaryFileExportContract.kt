package com.nanzhufeng.zhitou.poc
import java.nio.file.Files
import java.io.File
import java.io.ByteArrayOutputStream
import java.security.MessageDigest
fun main() {
    val root = Files.createTempDirectory("ordinary-file-contract-").toFile().canonicalFile
    fun denied(work:()->Unit) { var failed=false;try{work()}catch(_:Exception){failed=true};check(failed) }
    try {
        val id="a".repeat(32);val owner="b".repeat(32);val raw="ordinary exact bytes".toByteArray();val hash=MessageDigest.getInstance("SHA-256").digest(raw).joinToString(""){"%02x".format(it)}
        val file=File(root,"ordinary-backups/$owner/$id.nfzpublic");check(file.parentFile.mkdirs());file.writeBytes(raw)
        val output=ByteArrayOutputStream();check(OrdinaryFileExport.capture(root,id,file.path,raw.size.toLong(),hash).copyTo(output)==hash);check(output.toByteArray().contentEquals(raw))
        val nativeRoot=File(System.getProperty("java.io.tmpdir"),root.name)
        val nativeFile=File(nativeRoot,"ordinary-backups/$owner/$id.nfzpublic")
        check(nativeFile.canonicalFile==file.canonicalFile)
        check(nativeFile.toPath().toAbsolutePath().normalize()!=file.toPath().toAbsolutePath().normalize())
        val aliasOutput=ByteArrayOutputStream();check(OrdinaryFileExport.capture(nativeRoot,id,nativeFile.path,raw.size.toLong(),hash).copyTo(aliasOutput)==hash);check(aliasOutput.toByteArray().contentEquals(raw))
        denied{OrdinaryFileExport.capture(root,id,File(root,"ordinary-backups/$owner/../$owner/$id.nfzpublic").path,raw.size.toLong(),hash)}
        val foreign=File(root,"outside/$owner/$id.nfzpublic");check(foreign.parentFile.mkdirs());foreign.writeBytes(raw);denied{OrdinaryFileExport.capture(root,id,foreign.path,raw.size.toLong(),hash)}
        denied{OrdinaryFileExport.capture(root,id,file.path,raw.size.toLong()+1,hash)}
        denied{OrdinaryFileExport.capture(root,"../outside",file.path,raw.size.toLong(),hash)}
        val financial=File(root,"identity-mobile-v1/finance/backups/$owner/$id.nfzpublic");check(financial.parentFile.mkdirs());financial.writeBytes(raw)
        denied{OrdinaryFileExport.capture(root,id,financial.path,raw.size.toLong(),hash)}
        val captured=OrdinaryFileExport.capture(root,id,file.path,raw.size.toLong(),hash);file.writeBytes(ByteArray(raw.size){42});denied{captured.copyTo(ByteArrayOutputStream())}
        val journal=OrdinaryExportJournal(root);val scope="c".repeat(64);journal.begin(scope,id);check(journal.read(scope,id)?.status=="unknown");denied{journal.begin(scope,"d".repeat(32))}
        check(journal.latest("e".repeat(64))==null)
        journal.finish(scope,OrdinaryExportJournal.Receipt(id,"cancelled"));check(journal.latest(scope)?.status=="cancelled")
        journal.begin(scope,"d".repeat(32));check(OrdinaryExportJournal(root).latest(scope)?.status=="unknown")
        val badScope="f".repeat(64);File(root,"ordinary-export-state/$badScope").writeText("not a directory")
        denied{journal.latest(badScope)}
        println("OrdinaryFileExport: exact public bytes/hash, wrong path/length/content rejection, scope isolation, cancel and cold unknown passed")
    } finally { root.deleteRecursively() }
}
