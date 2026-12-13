# Fase 12: empaquetado y publicación

Cinco tareas de Antigravity (F12-T01 a T05) y dos de Claude Code: los iconos (F12-C01) y la revisión con la guía de publicación (F12-C02). Los reportes están en `.orquesta/reportes/`.

## Estado

| Punto | Estado |
|---|---|
| Versión única desde `Cargo.toml` (Ajustes, Android) | Hecho |
| Firma de release de Android (archivo local o secretos) | Hecho; probado con una clave de prueba |
| Iconos en Android, en el `.exe` y en la ventana | Hecho |
| Instalador de Windows (Inno Setup) | Script hecho; no compilado aún (Inno Setup no está en este equipo) |
| Web en GitHub Pages | Workflow hecho; compilación de release probada bajo `/Caudal/` |
| Release por etiqueta `v*` | Workflow hecho; no ejecutado aún |
| Guía de publicación | `docs/PUBLICAR.md` |

## Criterio de salida

- **Versión:** `android/app/build.gradle.kts` lee `[workspace.package] version`. Con 0.1.0, `aapt2 dump badging` da `versionCode='100' versionName='0.1.0'` en debug y release.
- **Firma:** con `android/keystore.properties` o las variables `CAUDAL_KEYSTORE_*` / `CAUDAL_KEY_*`. Con una clave de prueba, `apksigner verify` mostró la firma (`CN=Prueba`); sin clave, el release sale sin firmar.
- **Iconos:** `apps/native/assets/icon.ico` e `icon.png` generados desde `apps/web/icon.svg`. El `.exe` los lleva incrustados (`build.rs` con `winresource`) y la ventana usa `with_icon`. Android usa un icono adaptable vectorial (`res/drawable/ic_launcher_fg.xml`). Visto en el escritorio del emulador y extraído del `.exe`.
- **Windows sin runtime de VC++:** con `RUSTFLAGS=-C target-feature=+crt-static`, el `.exe` de release (18 MB) no importa `VCRUNTIME140.dll` y arranca.
- **APK de release:** 39 MB con arm64 y x86_64 (el workflow solo incluye arm64). Instalado y abierto en el emulador.
- **Web:** `trunk build --release --public-url ./` deja rutas relativas y un WASM de 4,8 MB. `wasm-opt` necesita `--enable-bulk-memory --enable-nontrapping-float-to-int` (en `index.html`) porque Rust 1.97 genera esas instrucciones. Servida bajo `/Caudal/`: carga sin errores y el service worker se registra con ese alcance.

## Problemas de entorno

Gradle falló varias veces al borrar archivos de `%LOCALAPPDATA%\caudal-android-build` y llegó a dejar clases duplicadas (bloqueó F12-T02). Se resolvió deteniendo el daemon de Gradle y borrando `caudal-android-build\app`. Está anotado en `.orquesta/MEMORIA.md`.

## Pendiente (usuario, F12-U01)

Pasos de `docs/PUBLICAR.md`:

1. Crear la clave de firma y cargar los 4 secretos en GitHub.
2. Activar Pages con la regla de etiqueta `v*`.
3. Poner la dirección de la web en Supabase.
4. Hacer el ensayo a mano de los workflows **Release** y **Web**.

Es la primera vez que estos workflows corren: el ensayo es la prueba real del instalador de Windows, del AAB firmado y de la publicación en Pages.
