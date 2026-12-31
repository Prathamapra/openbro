plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "dev.openbro.browser"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.openbro.browser"
        minSdk = 24
        targetSdk = 35
        versionCode = 1
        versionName = System.getenv("OPENBRO_VERSION") ?: "1.0.0"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.appcompat:appcompat:1.7.0")
    // Official Mozilla Gecko rendering engine for Android
    implementation("org.mozilla.geckoview:geckoview:136.0.20250303152148")
}
