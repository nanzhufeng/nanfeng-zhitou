package com.nanzhufeng.zhitou.poc
import java.io.File
import java.io.FileInputStream
import java.io.OutputStream
import java.nio.file.Files
import java.security.MessageDigest

/** A captured encrypted configuration package FD, with no material or credentials. */
internal class ConfigurationFileExport private constructor(val id:String,val bytes:Long,private val hash:String,private val input:FileInputStream):AutoCloseable {
 companion object {
  fun capture(root:File,owner:String,id:String,path:String,bytes:Long,hash:String):ConfigurationFileExport {
   require(Regex("[0-9a-f]{32}-[0-9a-f]{32}").matches(owner));require(Regex("[0-9a-f]{32}").matches(id));require(Regex("[0-9a-f]{64}").matches(hash))
   val relative="identity-mobile-v1/private/configuration-backups/$owner/$id.nfzcfg"
   val expected=File(root.canonicalFile,relative);val raw=File(root.absoluteFile,relative).toPath().toAbsolutePath().normalize();val supplied=File(path).toPath().toAbsolutePath()
   require(supplied==supplied.normalize()&&supplied==raw);require(File(path).canonicalFile==expected.absoluteFile)
   var entry=expected
   while(entry!=root.canonicalFile){require(!Files.isSymbolicLink(entry.toPath()));entry=entry.parentFile?:throw IllegalArgumentException()}
   require(expected.isFile&&bytes in 1..(1024L*1024)&&expected.length()==bytes)
   val input=FileInputStream(expected);try{require(input.channel.size()==bytes)}catch(e:Exception){input.close();throw e}
   return ConfigurationFileExport(id,bytes,hash,input)
  }
 }
 fun copyTo(output:OutputStream):String {val digest=MessageDigest.getInstance("SHA-256");val buffer=ByteArray(16384);var count=0L
  try {while(true){val n=input.read(buffer);if(n<0)break;count+=n;require(count<=bytes);digest.update(buffer,0,n);output.write(buffer,0,n)};require(count==bytes);output.flush();val actual=digest.digest().joinToString(""){"%02x".format(it)};require(actual==hash);return actual}finally{buffer.fill(0);close()}
 }
 override fun close(){input.close()}
}
