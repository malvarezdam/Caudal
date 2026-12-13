# Publicar una versión de Caudal

Qué hace falta para que una etiqueta `vX.Y.Z` cree en GitHub un Release con el instalador de Windows, el APK y el AAB de Android, y publique la web en GitHub Pages.

Los pasos 1 a 4 se hacen **una sola vez**. Los pasos 5 y 6 se repiten en cada versión.

## Cómo funciona

| Pieza | Archivo | Qué hace |
|---|---|---|
| Versión | `Cargo.toml` raíz (`[workspace.package] version`) | Única fuente. Ajustes la muestra y Gradle la lee (`versionCode` = mayor·10000 + menor·100 + parche). |
| Windows | `packaging/caudal.iss` | Instalador de Inno Setup. El `.exe` lleva el icono y no necesita el runtime de Visual C++. |
| Android | `android/app/build.gradle.kts` | Firma de release con `android/keystore.properties` (en local) o con secretos (en GitHub). Solo `arm64-v8a`. |
| Release | `.github/workflows/release.yml` | Con una etiqueta `v*`, compila los tres archivos y crea el Release. A mano, solo compila (sirve de ensayo). |
| Web | `.github/workflows/web.yml` | Con una etiqueta `v*` o a mano, publica la web en `https://malvarezdam.github.io/Caudal/`. |

## 1. Crear la clave de firma de Android

La clave identifica tus APK. **Si la pierdes, los teléfonos no aceptarán actualizaciones**: habría que desinstalar la app, y eso borra los datos locales que no se hayan sincronizado. Guarda una copia del archivo y de sus contraseñas en un sitio seguro, fuera del repositorio y fuera de Google Drive si es posible.

En PowerShell, desde una carpeta fuera del repositorio (por ejemplo `Documentos\caudal-firma`):

```powershell
& "C:\Program Files\Android\Android Studio\jbr\bin\keytool.exe" -genkeypair -keystore caudal.jks -alias caudal -keyalg RSA -keysize 4096 -validity 10000
```

Te pedirá una contraseña y unos datos (nombre, país). Los datos pueden ser genéricos. Si al final pregunta por la contraseña de la clave, usa la misma.

Opcional, para firmar también en tu equipo: crea `android/keystore.properties` (git lo ignora) con:

```properties
storeFile=C:/Users/<tú>/Documents/caudal-firma/caudal.jks
storePassword=<contraseña>
keyAlias=caudal
keyPassword=<contraseña>
```

## 2. Cargar los secretos en GitHub

En GitHub: **Settings → Secrets and variables → Actions → New repository secret**. Crea estos cuatro:

| Secreto | Valor |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | el archivo `caudal.jks` en base64 (ver abajo) |
| `ANDROID_KEYSTORE_PASSWORD` | la contraseña del almacén |
| `ANDROID_KEY_ALIAS` | `caudal` |
| `ANDROID_KEY_PASSWORD` | la contraseña de la clave (la misma, si usaste una sola) |

Para copiar el base64 al portapapeles, desde la carpeta de la clave:

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD\caudal.jks")) | Set-Clipboard
```

Sin estos secretos el workflow igual funciona, pero el APK y el AAB salen **sin firmar** (Android no deja instalar un APK sin firma).

## 3. Activar GitHub Pages

1. **Settings → Pages → Build and deployment → Source: GitHub Actions.**
2. **Settings → Environments → github-pages → Deployment branches and tags.** Añade una regla de **etiqueta** con el patrón `v*`. Sin ella, GitHub rechaza publicar desde una etiqueta ("not allowed to deploy to github-pages due to environment protection rules").

## 4. Dirección de la web en Supabase

En el panel de Supabase: **Authentication → URL Configuration**.

- **Site URL:** `https://malvarezdam.github.io/Caudal/`
- **Redirect URLs:** añade también `https://malvarezdam.github.io/Caudal/**`

Así los enlaces de los correos de Supabase llevan a la web publicada y no a `localhost`. Confirmar la cuenta desde ese enlace sirve para las tres plataformas.

## 5. Ensayo (recomendado antes de la primera etiqueta)

Los workflows solo aparecen en la pestaña **Actions** cuando están en la rama principal (`main`). Después de unir los cambios a `main`:

1. **Actions → Release → Run workflow.** Compila sin crear el Release. Al terminar, el resumen de la ejecución tiene dos artefactos, `windows` y `android`, para descargarlos y probarlos.
2. **Actions → Web → Run workflow.** Publica la web. Ábrela en `https://malvarezdam.github.io/Caudal/`.

Si algo falla, el registro de la ejecución dice en qué paso. Es la primera vez que estos workflows corren en GitHub.

## 6. Publicar una versión

1. Cambia la versión en `Cargo.toml` raíz, por ejemplo `version = "0.9.0"`.
2. Compila una vez (`cargo build`) para que se actualice `Cargo.lock`.
3. Haz commit, súbelo a `main` y crea la etiqueta con el mismo número:

   ```powershell
   git tag v0.9.0
   ```

   ```powershell
   git push origin v0.9.0
   ```

Si la etiqueta no coincide con la versión de `Cargo.toml`, el workflow falla a propósito en su primer paso.

Al terminar, en **Releases** aparece "Caudal 0.9.0" con:

- `Caudal-0.9.0-windows-x64.exe`: el instalador.
- `Caudal-0.9.0-android.apk`: para instalar directamente en el teléfono.
- `Caudal-0.9.0-android.aab`: para Google Play. No se usa: Caudal es gratuito y publicar en Google Play exige pagar la cuota de desarrollador.

La web se actualiza sola: el service worker baja la versión nueva la próxima vez que se abra con conexión.

## Lo que verá quien instale

- **Windows:** el instalador no está firmado con un certificado de código, así que SmartScreen avisa ("Windows protegió su PC"). Se instala con **Más información → Ejecutar de todas formas**. Firmar el ejecutable requiere comprar un certificado, y no se hará porque Caudal debe costar cero. Para actualizar, se ejecuta el instalador nuevo encima: conserva los datos.
- **Android:** hay que permitir "instalar apps desconocidas" para el navegador o el gestor de archivos. Las actualizaciones se instalan encima siempre que estén firmadas con la misma clave. Un APK de desarrollo (firmado con la clave de depuración) no se puede actualizar con uno de release: hay que desinstalarlo primero.
