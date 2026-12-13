plugins {
    id("com.android.application") version "9.3.1" apply false
}
// Google Drive bloquea carpetas de `build` al sincronizar y Gradle no puede borrarlas.
// En Windows la compilación va a %LOCALAPPDATA%\caudal-android-build, fuera de Drive.
System.getenv("LOCALAPPDATA")?.let { local ->
    allprojects {
        layout.buildDirectory.set(file("$local/caudal-android-build/${project.name}"))
    }
}
