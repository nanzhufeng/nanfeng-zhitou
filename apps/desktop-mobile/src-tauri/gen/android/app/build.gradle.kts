import java.util.Properties
import java.util.Base64
import java.io.File
import java.net.URI

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

// Release signing never falls back to Android Debug or a repository-local secret file.
val releaseSigningNames = listOf("STORE_FILE", "STORE_PASSWORD", "KEY_ALIAS", "KEY_PASSWORD")
val releaseSigningEnvironment = releaseSigningNames.associateWith { System.getenv("NANFENG_ZHITOU_ANDROID_$it") }
val anyReleaseEnvironment = releaseSigningEnvironment.values.any { !it.isNullOrBlank() }
val userSigningProperties = Properties().apply {
    val source = File(System.getProperty("user.home"), ".gradle/gradle.properties")
    if (source.exists()) source.inputStream().use { load(it) }
}
val releaseSigning = if (anyReleaseEnvironment) {
    require(releaseSigningEnvironment.values.all { !it.isNullOrBlank() }) { "Incomplete Nanfeng Zhitou Android signing environment" }
    releaseSigningEnvironment.mapValues { it.value!! }
} else {
    val fallback = releaseSigningNames.associateWith { userSigningProperties.getProperty("nanfengZhitouAndroid.$it") }
    require(!fallback.values.any { !it.isNullOrBlank() } || fallback.values.all { !it.isNullOrBlank() }) { "Incomplete app-specific user signing properties" }
    if (fallback.values.all { !it.isNullOrBlank() }) fallback.mapValues { it.value!! } else null
}
val releaseRequested = gradle.startParameter.taskNames.any { it.contains("release", ignoreCase = true) }
require(!releaseRequested || releaseSigning != null) { "Formal Android release signing is not configured" }

// Public client configuration only. Never embed an OAuth client secret or Supabase service-role key.
fun cloudConfig(name: String): String = (System.getenv("NANFENG_ZHITOU_$name")
    ?: userSigningProperties.getProperty("nanfengZhitouCloud.$name", "")).trim()
fun quotedConfig(value: String) = "\"" + value.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "").replace("\r", "") + "\""
val cloudPublicKey = cloudConfig("SUPABASE_PUBLISHABLE_KEY")
val cloudUrl = cloudConfig("SUPABASE_URL")
val googleWebClientId = cloudConfig("GOOGLE_WEB_CLIENT_ID")
val cloudConfigurationComplete = runCatching {
    val uri = URI(cloudUrl)
    uri.scheme == "https" && !uri.host.isNullOrBlank() && uri.userInfo == null &&
        uri.rawQuery == null && uri.rawFragment == null && uri.path.orEmpty() in listOf("", "/") &&
        uri.port in listOf(-1, 443) && cloudPublicKey.isNotBlank() &&
        googleWebClientId.matches(Regex("[0-9]+-[a-z0-9]+\\.apps\\.googleusercontent\\.com"))
}.getOrDefault(false)
require(!releaseRequested || cloudConfigurationComplete) { "Nanfeng Zhitou Google cloud public configuration is incomplete; refusing an unusable release" }
require(cloudPublicKey.isEmpty() || cloudPublicKey.startsWith("sb_publishable_") || runCatching {
    val payload = String(Base64.getUrlDecoder().decode(cloudPublicKey.split('.')[1]))
    Regex("\"role\"\\s*:\\s*\"anon\"").containsMatchIn(payload)
}.getOrDefault(false)) { "Only a public Supabase publishable/anon key may be embedded" }

android {
    compileSdk = 36
    namespace = "com.nanzhufeng.zhitou.poc"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "com.nanzhufeng.zhitou.poc"
        minSdk = 24
        targetSdk = 36
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
        buildConfigField("String", "NANFENG_CLOUD_URL", quotedConfig(cloudUrl))
        buildConfigField("String", "NANFENG_CLOUD_PUBLISHABLE_KEY", quotedConfig(cloudPublicKey))
        buildConfigField("String", "NANFENG_GOOGLE_WEB_CLIENT_ID", quotedConfig(googleWebClientId))
    }
    signingConfigs {
        if (releaseSigning != null) create("nanfengRelease") {
            storeFile = file(releaseSigning.getValue("STORE_FILE"))
            storePassword = releaseSigning.getValue("STORE_PASSWORD")
            keyAlias = releaseSigning.getValue("KEY_ALIAS")
            keyPassword = releaseSigning.getValue("KEY_PASSWORD")
        }
    }
    buildTypes {
        getByName("debug") {
            applicationIdSuffix = ".debug"
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            isDebuggable = false
            isJniDebuggable = false
            if (releaseSigning != null) signingConfig = signingConfigs.getByName("nanfengRelease")
            isMinifyEnabled = true
            proguardFiles(
                *fileTree(".") { include("**/*.pro") }
                    .plus(getDefaultProguardFile("proguard-android-optimize.txt"))
                    .toList().toTypedArray()
            )
        }
    }
    kotlinOptions {
        jvmTarget = "1.8"
    }
    buildFeatures {
        buildConfig = true
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.credentials:credentials:1.5.0")
    implementation("androidx.credentials:credentials-play-services-auth:1.5.0")
    implementation("com.google.android.libraries.identity.googleid:googleid:1.1.1")
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    implementation("com.google.mlkit:text-recognition-chinese:16.0.1")
    testImplementation("junit:junit:4.13.2")
}

apply(from = "tauri.build.gradle.kts")
