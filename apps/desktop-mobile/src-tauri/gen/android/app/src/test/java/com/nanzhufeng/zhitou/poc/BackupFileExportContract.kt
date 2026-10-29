package com.nanzhufeng.zhitou.poc

import java.nio.file.Files
import java.io.File
import java.io.ByteArrayOutputStream
import java.security.MessageDigest

fun main() {
    val root = Files.createTempDirectory("backup-export-contract").toFile()
    val owner = "1".repeat(32) + "-" + "2".repeat(32)
    val id = "3".repeat(32)
    val path = File(root, "identity-mobile-v1/finance/backups/$owner/$id.nfzbkp")
    val raw = byteArrayOf(0, 1, 127, -128, -1)
    val expectedHash = MessageDigest.getInstance("SHA-256").digest(raw).joinToString("") { "%02x".format(it) }
    try {
        path.parentFile.mkdirs();path.writeBytes(raw)
        val output = ByteArrayOutputStream()
        val source = BackupFileExport.capture(root, owner, id, path.path, 5L, expectedHash)
        check(source.bytes == 5L)
        val hash = source.copyTo(output)
        check(output.toByteArray().contentEquals(raw))
        check(hash == MessageDigest.getInstance("SHA-256").digest(raw).joinToString("") { "%02x".format(it) })
        check(path.readBytes().contentEquals(raw))
        // Tauri's Android app_local_data_dir is Context.dataDir, not filesDir.
        check(runCatching { BackupFileExport.capture(File(root,"files"), owner, id, path.path, 5L, expectedHash) }.isFailure)
        check(runCatching { BackupFileExport.capture(root, "4".repeat(32)+"-"+"5".repeat(32), id, path.path, 5L, expectedHash) }.isFailure)
        check(runCatching { BackupFileExport.capture(root, owner, "../"+id, path.path, 5L, expectedHash) }.isFailure)
        check(runCatching { BackupFileExport.capture(root, owner, id, File(root,"current.db").path, 5L, expectedHash) }.isFailure)
        // Cancel closes the already authorized package without copying anything.
        BackupFileExport.capture(root, owner, id, path.path, 5L, expectedHash).close()
        check(path.readBytes().contentEquals(raw))
        check(FinancialFileCandidate.accepts("backup", "$id.nfzbkp"))
        check(!FinancialFileCandidate.accepts("backup", "$id.csv"))
        val changed = BackupFileExport.capture(root, owner, id, path.path, 5L, expectedHash)
        path.writeBytes(byteArrayOf(5, 4, 3, 2, 1))
        check(runCatching { changed.copyTo(ByteArrayOutputStream()) }.isFailure)
        path.writeBytes(raw)
        check(runCatching { BackupFileExport.capture(root, owner, id, path.path, 6L, expectedHash) }.isFailure)
        val journal = BackupExportJournal(root)
        journal.begin(owner, id)
        check(BackupExportJournal(root).read(owner, id)?.status == "unknown")
        check(runCatching { BackupExportJournal(root).begin(owner, "4".repeat(32)) }.isFailure)
        check(BackupExportJournal(root).latest("5".repeat(32)+"-"+"6".repeat(32)) == null)
        journal.finish(owner, BackupExportJournal.Receipt(id, "cancelled"))
        check(BackupExportJournal(root).read(owner, id)?.status == "cancelled")
        journal.begin(owner, id)
        journal.finish(owner, BackupExportJournal.Receipt(id, "completed", 5, expectedHash))
        check(BackupExportJournal(root).read(owner, id)?.sha256 == expectedHash)
        println("BackupFileExport: exact encrypted bytes/hash, owner/path rejection and cancel passed")
    } finally { root.deleteRecursively() }
}
