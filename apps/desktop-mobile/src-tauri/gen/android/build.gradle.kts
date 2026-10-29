buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        classpath("com.android.tools.build:gradle:8.11.0")
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:1.9.25")
    }
}

allprojects {
    repositories {
        google()
        mavenCentral()
    }
}

tasks.register("clean").configure {
    delete("build")
}

// Project contract: instrumentation on connected devices is prohibited in all environments.
gradle.taskGraph.whenReady {
    check(allTasks.none { it.name.startsWith("connected", ignoreCase = true) && it.name.endsWith("AndroidTest", ignoreCase = true) }) {
        "南枫智投禁止 connected*AndroidTest；只允许明确指定的隔离模拟器普通应用验收。"
    }
}
