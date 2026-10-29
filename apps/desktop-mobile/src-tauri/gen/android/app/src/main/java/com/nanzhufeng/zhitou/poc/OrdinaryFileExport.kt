package com.nanzhufeng.zhitou.poc

import java.io.File
import java.io.FileInputStream
import java.io.OutputStream
import java.security.MessageDigest
import java.nio.file.Files

/** One verified public package FD; independent from identity and asset leases. */
internal class OrdinaryFileExport private constructor(val id: String, val bytes: Long, private val hash: String, private val input: FileInputStream) : AutoCloseable {
    companion object {
        fun capture(root: File, id: String, path: String, bytes: Long, hash: String): OrdinaryFileExport {
            require(Regex("[0-9a-f]{32}").matches(id)) { "ordinary_fd_id_invalid" }
            val file = File(path)
            val folder = file.parentFile ?: throw IllegalArgumentException("ordinary_fd_parent_missing")
            require(Regex("[0-9a-f]{32}").matches(folder.name)) { "ordinary_fd_owner_invalid" }
            val expected = File(root.canonicalFile, "ordinary-backups/${folder.name}/$id.nfzpublic")
            val expectedPath = expected.toPath().toAbsolutePath().normalize()
            val expectedRaw = File(root.absoluteFile, "ordinary-backups/${folder.name}/$id.nfzpublic").toPath().toAbsolutePath().normalize()
            val suppliedRaw = file.toPath().toAbsolutePath()
            require(suppliedRaw == suppliedRaw.normalize() && suppliedRaw == expectedRaw) { "ordinary_fd_absolute_path_mismatch" }
            require(!Files.isSymbolicLink(file.toPath()) && !Files.isSymbolicLink(folder.toPath())) { "ordinary_fd_not_regular" }
            require(file.canonicalFile.toPath() == expectedPath) { "ordinary_fd_canonical_path_mismatch" }
            require(file.isFile) { "ordinary_fd_not_regular" }
            require(bytes in 1..(64L * 1024 * 1024) && file.length() == bytes) { "ordinary_fd_length_mismatch" }
            require(Regex("[0-9a-f]{64}").matches(hash)) { "ordinary_fd_hash_invalid" }
            val input = FileInputStream(file)
            try { require(input.channel.size() == bytes) { "ordinary_fd_handle_size_changed" } } catch (e: Exception) { input.close(); throw e }
            return OrdinaryFileExport(id, bytes, hash, input)
        }
    }
    fun copyTo(output: OutputStream): String {
        val digest = MessageDigest.getInstance("SHA-256"); val buffer = ByteArray(16384); var count = 0L
        try {
            while (true) { val n = input.read(buffer); if (n < 0) break; count += n; require(count <= bytes); digest.update(buffer,0,n);output.write(buffer,0,n) }
            require(count == bytes);output.flush()
            val actual = digest.digest().joinToString("") { "%02x".format(it) };require(actual == hash);return actual
        } finally { buffer.fill(0);close() }
    }
    override fun close() { input.close() }
}
