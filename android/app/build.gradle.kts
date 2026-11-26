plugins {
    id("com.android.application") version "9.3.2"
    id("org.jetbrains.kotlin.android") version "2.4.10"
}

android {
    namespace = "org.rustyoushi.extension"
    compileSdk = 37

    defaultConfig {
        applicationId = "eu.kanade.tachiyomi.extension.all.rustyoushi"
        minSdk = 26
        targetSdk = 36
        versionCode = 106001
        versionName = "1.6.1"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    compileOnly("org.jetbrains.kotlin:kotlin-stdlib:2.4.10")
    compileOnly("com.github.keiyoushi:extensions-lib:42255ee5fa") { isTransitive = false }
    compileOnly("com.squareup.okhttp3:okhttp:5.4.0")
    compileOnly("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0")
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}
