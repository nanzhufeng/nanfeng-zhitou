package com.nanzhufeng.zhitou.poc
// Host-only URL policy contract; no device, Android service, account or network.
fun main() {
 val accepted=listOf("https://lh3.googleusercontent.com/a/avatar=s96-c", "https://googleusercontent.com/photo", "https://LH3.GOOGLEUSERCONTENT.COM/a?sz=96")
 val rejected=listOf("http://lh3.googleusercontent.com/a", "https://lh3.googleusercontent.com.evil.invalid/a", "https://evilgoogleusercontent.com/a", "https://user@lh3.googleusercontent.com/a", "https://lh3.googleusercontent.com:444/a", "https://lh3.googleusercontent.com/a#fragment", "file:///avatar.png", "data:image/png;base64,YQ==", "https://lh3.googleusercontent.com/"+"x".repeat(4096))
 accepted.forEach { check(GoogleAvatarStore.validSource(it)) { it } }
 rejected.forEach { check(!GoogleAvatarStore.validSource(it)) { it.take(80) } }
 check(GoogleAvatarStore.MAX_BYTES==2*1024*1024)
 val root = java.nio.file.Files.createTempDirectory("nanfeng-avatar-contract-").toFile()
 try {
  val cache = GoogleAvatarCache(root)
  val first = "https://lh3.googleusercontent.com/a/one=s96-c"
  val second = "https://lh3.googleusercontent.com/a/two=s96-c"
  val png = java.util.Base64.getDecoder().decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aX1cAAAAASUVORK5CYII=")
  cache.file("owner-one",first).writeBytes(png)
  check(cache.read("owner-one",first)?.exact == true)
  check(cache.read("owner-one",null)?.bytes?.contentEquals(png) == true)
  check(cache.read("owner-one",second)?.exact == false)
  check(cache.read("owner-two",first) == null)
  cache.file("owner-one",second).writeText("corrupt")
  check(cache.read("owner-one",second)?.bytes?.contentEquals(png) == true)
  val savedFile = cache.file("owner-one",first)
  check(savedFile.renameTo(java.io.File(savedFile.path + ".bak")))
  check(cache.read("owner-one",null)?.bytes?.contentEquals(png) == true)
  cache.file("owner-two",second).writeBytes(png)
  cache.activate("owner-two")
  check(cache.read("owner-one",null) == null)
  check(cache.read("owner-two",null) != null)
  cache.clear("owner-two")
  check(cache.read("owner-two",null) == null)
  println("PASS private avatar cache: missing URL, changed URL, corrupt file, account isolation, switch cleanup and logout")
 } finally { root.deleteRecursively() }
 println("PASS avatar URL policy: ${accepted.size+rejected.size} cases; 2MiB download cap")
}
