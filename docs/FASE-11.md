# Fase 11: acceso y navegación pulidos

Tres tareas de Antigravity (F11-T01 a T03), revisadas por Claude Code. Los reportes están en `.orquesta/reportes/`.

## Estado

| Punto | Estado |
|---|---|
| Versión de la app en Ajustes | Hecho en Windows, Android y web |
| Casilla "Mostrar contraseña" al iniciar sesión, crear cuenta y elegir contraseña nueva | Hecho en Windows, Android y web |
| "Atrás" de Android (botón y gesto) sin cerrar la app | Hecho; probado en emulador |

## Criterio de salida

- **Versión:** `caudal_app_state::APP_VERSION` sale de `Cargo.toml` (`env!("CARGO_PKG_VERSION")`). Se ve como "Versión 0.1.0" al final de la tarjeta "Privacidad y condiciones", en capturas de `CAUDAL_SHOTS` y en la web con `?demo`.
- **Mostrar contraseña:** `password_field` recibe `hidden`; en la web, los dos campos cambian entre `password` y `text`. Probado en la web (con la casilla marcada y desmarcada, al iniciar sesión y al crear cuenta) y en el emulador de Android.
- **Atrás en Android:** con `targetSdk 36`, Android usa el atrás predictivo y no envía la tecla a GameActivity. `MainActivity` registra un `OnBackPressedCallback` y lleva la tecla BACK al mismo despachador; Rust recibe `nativeBackPressed` y `CaudalApp::go_back` decide:
  1. si hay un diálogo abierto, lo cierra;
  2. desde Inversiones, Informes, Presupuestos y metas, Deudas, Periódicos, Categorías, Reglas, Actividad y Papelera, vuelve a Ajustes;
  3. desde las demás páginas, vuelve a Inicio;
  4. en Inicio, o en "Iniciar sesión", deja la app en segundo plano con `moveTaskToBack` (el proceso sigue vivo);
  5. sin sesión, en "Crear cuenta" o "Recuperar", vuelve a "Iniciar sesión".

  Probado en el AVD `Medium_Phone_API_37.0` con navegación por gestos: gesto desde los dos bordes y tecla BACK (`adb shell input keyevent 4`).

## Cambios de entorno

Google Drive bloquea carpetas de compilación mientras sincroniza:
- Gradle no podía borrar `android/app/build` (fue lo que detuvo F11-T03). `android/build.gradle.kts` ahora compila en `%LOCALAPPDATA%\caudal-android-build`; el APK queda en `app\outputs\apk\debug` de esa carpeta.
- Trunk no podía reemplazar `apps/web/dist` y servía una compilación vieja. La configuración `web-local` de `.claude/launch.json` (puerto 8089) deja `dist` en `%LOCALAPPDATA%\caudal-web-dist`.

## Pendiente

- Probar "atrás" y el teclado en un teléfono real.
- Al escribir con `adb shell input text` en el emulador se perdió la primera letra ("prueba123" quedó "rueba123"). No se sabe si pasa al teclear a mano; se revisará en el teléfono real.
