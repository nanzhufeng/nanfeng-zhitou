package com.nanzhufeng.zhitou.poc

import java.io.File
import java.io.FileOutputStream

/** Configuration-file safety receipts: scope digest/id/status/hash, never a URI, grant or secret. */
internal class ConfigurationExportJournal(private val dataRoot: File) {
    data class Receipt(val backupId: String, val status: String, val bytes: Long = 0, val sha256: String = "", val at: Long = System.currentTimeMillis())
    private val closed = setOf("completed", "cancelled", "failed")
    private fun folder(owner: String): File {
        require(Regex("[0-9a-f]{32}-[0-9a-f]{32}").matches(owner))
        val expected = File(dataRoot.canonicalFile, "identity-mobile-v1/configuration-file-state/$owner")
        require(expected.canonicalFile == expected.absoluteFile)
        return expected
    }
    private fun validate(id: String) { require(Regex("[0-9a-fA-F]{32}").matches(id)) }
    private fun ids(owner: String): List<String> {
        val parent = folder(owner)
        if (!parent.exists()) return emptyList()
        require(parent.isDirectory)
        val files = parent.listFiles() ?: throw IllegalStateException("configuration_receipt_directory_unreadable")
        val values = files.mapNotNull { file ->
            file.name.takeIf { it.endsWith(".pending") || it.endsWith(".receipt") }?.substringBefore('.')
        }.filter { Regex("[0-9a-fA-F]{32}").matches(it) }.distinct()
        require(values.size <= 64)
        return values
    }
    @Synchronized fun read(owner: String, id: String): Receipt? {
        validate(id);val parent = folder(owner)
        val pending = File(parent, "$id.pending");val file = File(parent, "$id.receipt")
        if (pending.exists()) return Receipt(id, "unknown", at = pending.lastModified())
        if (!file.exists()) return null
        return try {
            require(file.canonicalFile == file.absoluteFile && file.length() <= 256)
            val fields = file.readText(Charsets.US_ASCII).split('\n')
            require(fields.size == 7 && fields[0] == "1" && fields[1] == id)
            require(fields[2] in closed + "unknown")
            val bytes = fields[3].toLong();require(bytes in 0..(1024L * 1024))
            require(fields[4].isEmpty() || Regex("[0-9a-f]{64}").matches(fields[4]))
            require(fields[2] != "completed" || bytes > 0 && fields[4].length == 64)
            Receipt(id, fields[2], bytes, fields[4], fields[5].toLong())
        } catch (_: Exception) { Receipt(id, "unknown", at = file.lastModified()) }
    }
    @Synchronized fun latest(owner: String): Receipt? {
        val receipts = ids(owner).mapNotNull { read(owner, it) }
        return receipts.filter { it.status !in closed }.maxByOrNull { it.at } ?: receipts.maxByOrNull { it.at }
    }
    @Synchronized fun begin(owner: String, id: String) {
        validate(id);require(ids(owner).none { read(owner, it)?.status !in closed })
        val parent = folder(owner);require(parent.isDirectory || parent.mkdirs())
        val marker = File(parent, "$id.pending");require(marker.createNewFile())
        FileOutputStream(marker).use { it.write(byteArrayOf(1));it.fd.sync() }
    }
    @Synchronized fun finish(owner: String, value: Receipt) {
        validate(value.backupId);require(value.status in closed + "unknown")
        val parent = folder(owner);require(parent.isDirectory)
        val target = File(parent, "${value.backupId}.receipt")
        require(target.canonicalFile == target.absoluteFile)
        val temporary = File.createTempFile("receipt-", ".tmp", parent)
        try {
            val text = listOf("1", value.backupId, value.status, value.bytes.toString(), value.sha256, value.at.toString(), "").joinToString("\n")
            FileOutputStream(temporary).use { it.write(text.toByteArray(Charsets.US_ASCII));it.fd.sync() }
            // The persistent pending marker remains until the closed outcome has been published.
            require(!target.exists() || target.delete());require(temporary.renameTo(target))
            if (value.status in closed) require(File(parent, "${value.backupId}.pending").delete())
        } finally { temporary.delete() }
    }
}
