// Root Gradle configuration for the Mise Android shell (mirrors Ironside's Android shell template):
// - `:ironside-shell` (`com.android.library`) -> JNI + Kotlin host rendering the Mise mobile UI
// - `:app` (`com.android.application`) -> runnable Mise Android APK (arm64-v8a)

plugins {
    id("com.android.application") version "8.7.2" apply false
    id("com.android.library") version "8.7.2" apply false
    id("org.jetbrains.kotlin.android") version "2.0.21" apply false
}
