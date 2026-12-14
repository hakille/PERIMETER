plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "com.hakille.perimeter"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.hakille.perimeter"
        minSdk = 26
        targetSdk = 35
        // RÈGLE DE LIVRAISON : incrémenter versionCode (et versionName)
        // à CHAQUE APK livrée à Amadou, sinon Android peut refuser la
        // mise à jour par-dessus l'app installée.
        versionCode = 2
        versionName = "0.6.1"
    }

    // Signature debug STABLE : keystore persistant du projet, hors GitHub
    // (voir .local-signing/README.md à la racine de perimeter-unified).
    // Sans lui, chaque environnement de build génère sa propre clé debug
    // et Android refuse la mise à jour (« Appli non installée », vécu le
    // 2026-12-14). Clé DEBUG uniquement — jamais la clé Play Store.
    signingConfigs {
        getByName("debug") {
            val stableKeystore = rootProject.file("../../.local-signing/perimeter-debug.keystore")
            if (stableKeystore.exists()) {
                storeFile = stableKeystore
                storePassword = "android"
                keyAlias = "androiddebugkey"
                keyPassword = "android"
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.10.00")
    implementation(composeBom)
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.6")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.6")
    implementation("androidx.activity:activity-compose:1.9.2")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    debugImplementation("androidx.compose.ui:ui-tooling")
    // Tests JVM du codec BLE/GATT pur (PerimeterBleCodec.kt, aucun Android).
    testImplementation("junit:junit:4.13.2")
}
