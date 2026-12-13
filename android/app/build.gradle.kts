import java.util.Properties

plugins {
    id("com.android.application")
}

// La versión la manda `[workspace.package]` del `Cargo.toml` raíz: "1.2.3" -> versionCode 10203.
val cargoVersion: String = Regex("""(?m)^version\s*=\s*"([^"]+)"""")
    .find(rootProject.file("../Cargo.toml").readText())
    ?.groupValues?.get(1)
    ?: error("No se encontró la versión en Cargo.toml")
val cargoVersionCode: Int = cargoVersion.substringBefore('-').split('.')
    .map { it.toInt() }
    .let { (major, minor, patch) -> major * 10000 + minor * 100 + patch }

// Firma de release: `android/keystore.properties` (fuera del repo) o variables de entorno en CI.
// Sin firma, `assembleRelease` deja un APK sin firmar.
val keystoreProperties = Properties().apply {
    val file = rootProject.file("keystore.properties")
    if (file.exists()) file.inputStream().use { load(it) }
}
fun signingValue(property: String, variable: String): String? =
    keystoreProperties.getProperty(property) ?: System.getenv(variable)
val releaseStoreFile = signingValue("storeFile", "CAUDAL_KEYSTORE_FILE")

android {
    namespace = "app.caudal"
    compileSdk = 36

    defaultConfig {
        applicationId = "app.caudal"
        minSdk = 26
        targetSdk = 36
        versionCode = cargoVersionCode
        versionName = cargoVersion
    }

    signingConfigs {
        if (releaseStoreFile != null) {
            create("release") {
                storeFile = rootProject.file(releaseStoreFile)
                storePassword = signingValue("storePassword", "CAUDAL_KEYSTORE_PASSWORD")
                keyAlias = signingValue("keyAlias", "CAUDAL_KEY_ALIAS")
                keyPassword = signingValue("keyPassword", "CAUDAL_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.games:games-activity:4.4.0")
    implementation("androidx.work:work-runtime:2.10.0")
}
