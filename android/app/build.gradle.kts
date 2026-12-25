plugins { id("com.android.application") }

// tools/build_android.sh places libmain.so and libSDL3.so in src/main/jniLibs/<abi>.
android {
    namespace = "com.ruinsofdawn.game"
    compileSdk = 36
    defaultConfig {
        applicationId = "com.ruinsofdawn.game"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }
    signingConfigs {
        // Set RUINS_KEYSTORE, RUINS_KEYSTORE_PASSWORD and RUINS_KEY_ALIAS to sign a store build.
        System.getenv("RUINS_KEYSTORE")?.let { path ->
            create("release") {
                storeFile = file(path)
                storePassword = System.getenv("RUINS_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("RUINS_KEY_ALIAS")
                keyPassword = System.getenv("RUINS_KEYSTORE_PASSWORD")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            // Without a store key the APK is signed with the debug key so it can be sideloaded.
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    androidResources { localeFilters += listOf("en", "es") }
    lint { abortOnError = false }
}
