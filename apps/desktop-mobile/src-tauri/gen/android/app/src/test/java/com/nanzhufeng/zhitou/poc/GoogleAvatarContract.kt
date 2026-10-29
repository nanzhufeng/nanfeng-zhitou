package com.nanzhufeng.zhitou.poc
// Host-only URL policy contract; no device, Android service, account or network.
fun main() {
 val accepted=listOf("https://lh3.googleusercontent.com/a/avatar=s96-c", "https://googleusercontent.com/photo", "https://LH3.GOOGLEUSERCONTENT.COM/a?sz=96")
 val rejected=listOf("http://lh3.googleusercontent.com/a", "https://lh3.googleusercontent.com.evil.invalid/a", "https://evilgoogleusercontent.com/a", "https://user@lh3.googleusercontent.com/a", "https://lh3.googleusercontent.com:444/a", "https://lh3.googleusercontent.com/a#fragment", "file:///avatar.png", "data:image/png;base64,YQ==", "https://lh3.googleusercontent.com/"+"x".repeat(4096))
 accepted.forEach { check(GoogleAvatarStore.validSource(it)) { it } }
 rejected.forEach { check(!GoogleAvatarStore.validSource(it)) { it.take(80) } }
 check(GoogleAvatarStore.MAX_BYTES==2*1024*1024)
 println("PASS avatar URL policy: ${accepted.size+rejected.size} cases; 2MiB download cap")
}
