package com.nanzhufeng.zhitou.poc

import java.io.File
import java.io.FileInputStream
import java.io.OutputStream
import java.security.MessageDigest

/** Capability for one already authorized encrypted package, with no recovery secrets. */
internal class BackupFileExport private constructor(
    val owner: String, val backupId: String, val fileName: String,
    private val input: FileInputStream, val bytes: Long, private val expectedSha256: String
) : AutoCloseable {
    companion object {
        fun capture(files: File, owner: String, backupId: String, path: String, expectedBytes: Long, expectedSha256: String): BackupFileExport {
            require(Regex("[0-9a-fA-F]{32}-[0-9a-fA-F]{32}").matches(owner))
            require(Regex("[0-9a-fA-F]{32}").matches(backupId))
            val expected = File(files.canonicalFile, "identity-mobile-v1/finance/backups/$owner/$backupId.nfzbkp")
            require(File(path).canonicalFile == expected.absoluteFile)
            require(expected.isFile && expected.length() in 1..(64L * 1024 * 1024))
            require(expectedBytes == expected.length() && Regex("[0-9a-f]{64}").matches(expectedSha256))
            val stream = FileInputStream(expected)
            try { require(stream.channel.size() == expectedBytes) } catch (error: Exception) { stream.close();throw error }
            return BackupFileExport(owner, backupId, expected.name, stream, expectedBytes, expectedSha256)
        }
    }
    fun copyTo(output: OutputStream): String {
        val digest = MessageDigest.getInstance("SHA-256")
        val buffer = ByteArray(16_384)
        var count = 0L
        try {
            while (true) {
                val read = input.read(buffer)
                if (read < 0) break
                count += read
                require(count <= bytes)
                output.write(buffer, 0, read)
                digest.update(buffer, 0, read)
            }
            require(count == bytes)
            output.flush()
            val actual = digest.digest().joinToString("") { "%02x".format(it) }
            require(actual == expectedSha256)
            return actual
        } finally { buffer.fill(0); close() }
    }
    override fun close() { input.close() }
}
