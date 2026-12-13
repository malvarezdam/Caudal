# Memoria del proyecto — Caudal

> Mantenida por Claude. Máx. ~150 líneas: es contexto, no documentación.
> Las reglas completas están en `AGENTS.md`; aquí va lo que hace falta para escribir tareas.
> Última actualización: 2026-12-13, al cerrar la Fase 14.

## Qué es
App de finanzas personales multiusuario para Windows, Android y web, en Rust, con datos en
Supabase y funcionamiento local primero. Registra y muestra; no recomienda ni ejecuta pagos.

## Stack y versiones (fijo, Antigravity no lo cambia)
- Rust 1.97, workspace en versión `0.1.0` (`Cargo.toml` raíz, `[workspace.package]`).
- `eframe 0.37` (glow, android-game-activity) · `leptos 0.8` (csr) · `reqwest 0.13`
- `rusqlite 0.41` (bundled) · `rust_decimal 1.43` (serde-str) · `serde_json` (arbitrary_precision)
- Android: `games-activity 4.4.0`, minSdk 26, `versionName "0.1.0"` / `versionCode 1` en
  `android/app/build.gradle.kts`. Web: Trunk, PWA con `sw.js` y rutas relativas.
- CI: `.github/workflows/ci.yml` (fmt, clippy, test, `cargo deny`, wasm check, Android arm64).
  Precios: `.github/workflows/prices.yml` (2 veces al día, aún sin activar).

## Estructura
```
crates/core          dominio y cálculos puros (sin IO; nativo y WASM)
crates/sync          Repository, LocalStore, Table, HLC, convergence.rs
crates/supabase      auth.rs, remote.rs, storage.rs, market.rs
crates/store-sqlite  LocalStore nativo · crates/store-idb  LocalStore web
crates/app-state     AppCore (core.rs) y vistas: views, charts, notices, i18n, backup...
apps/native          egui: app.rs, cache.rs, worker.rs, android.rs, shots.rs, ui/*.rs
apps/web             Leptos: state.rs, ui.rs, ui_data.rs, ui_debts.rs, ui_invest.rs, ui_reports.rs
apps/price-worker    binario de precios
supabase/migrations  0001_schema · 0002_prices · 0003_data · 0004_delete_account
supabase/tests       rls.sql (se corre en PGlite fuera del repo)
android/             proyecto Gradle (MainActivity.java, NoticeWorker, res/ con el icono)
packaging/caudal.iss instalador de Windows (Inno Setup)
docs/                ROADMAP, FASE-0..9, legal/
```

## Convenciones
- Identificadores en inglés; textos en `i18n.rs` (es/en); documentación en español.
- Pruebas: en el mismo archivo (`mod tests`) o en `crates/<x>/tests/*.rs`.
- Las UI solo dibujan; la lógica va en `core` o `app-state`. Cada cambio de UI va en egui y Leptos
  (en tareas separadas para respetar el límite de archivos).
- egui: vistas que recorren movimientos se piden por `app.cache` (`apps/native/src/cache.rs`).
- Montos: `format_money` (registrados), `format_estimate` (calculados), `charts::compact`.
- Tabla sincronizable nueva: flujo `.agents/workflows/nueva-tabla.md` (migración nueva, rls.sql,
  `Table`, `normalize_row`, `AppCore::load`).
- Nombres de archivos y carpetas nuevos: máx. 25 caracteres. Hay nombres existentes más largos
  (`.agents/workflows/revisar-interfaz.md` y similares); no se renombran.

## APIs internas clave (firmas)
- `AppCore` (`crates/app-state/src/core.rs`): `open`, `load() -> Result<Data, AppError>`,
  `save<T>(table, &model)`, `delete(table, id)`, `restore(table, id)`, `save_debt`, `save_payment`,
  `save_shared`, `save_trade`, `confirm`, `generate_recurring(today)`, `sync`, `refresh_market`,
  `clear_local`, `delete_account(&SupabaseClient)`, `export_backup`, `restore_backup`, `add_attachment`.
- `notices::activity(data: &Data, limit: usize, utc_offset_minutes: i32, lang: Lang) -> Vec<ActivityView>`
- `SupabaseClient::sign_up -> Result<SignUpOutcome, SupabaseError>` con
  `SignUpOutcome::{SignedIn(Session), ConfirmationRequired{..}}`; `email_not_confirmed` ya se traduce
  en `crates/app-state/src/auth.rs`.
- `auth::SignInThrottle` (Copy): `check(now_ms) -> Result<(), u64>`, `record_failure(now_ms)`,
  `record_success()`; `auth::is_wrong_credentials(&SupabaseError)`, `auth::lockout_message(s, lang)`.
- Storage `receipts`: bucket privado, 10 MB, imágenes y PDF (`0003_data.sql`).

## Verificación
- Rápida por tarea: `cargo test -p <crate>` + `cargo clippy -p <crate> --all-targets -- -D warnings`.
- Completa (la corre Claude al revisar): `.agents/workflows/verificar.md`.
- Interfaz: `CAUDAL_SHOTS=<carpeta>` en Windows; `trunk serve --port 8088` y `?demo` en web.

## Decisiones tomadas
- Fases 0–8 y D1–D7 de la Fase 9 se hicieron con el flujo antiguo (`docs/DELEGAR.md`).
- 2026-11-13: el trabajo restante pasa a `.orquesta/` (tareas de ~30 min para Antigravity).
- 2026-11-13: la Fase 9 se cierra con lo hecho; lo que quedaba se reparte en las fases 10 a 13.
  Las mejoras funcionales pendientes de fases anteriores van a la Fase 14, después de la 1.0.
- Límite de abuso: Supabase ya limita Auth en el servidor (lo ajusta el usuario); el cliente
  añade espera local tras 5 inicios de sesión fallidos (30 s), en memoria, aplicada donde se
  conoce el resultado (`worker.rs` nativo, `state.rs` web). Sin captcha en la 1.0.
- Los textos de `app-state/src/auth.rs` se escriben en el propio archivo (`if es {..}`), como ya
  hacía `error_message`; el resto va en `i18n.rs`.
- Secretos en CI: trabajo `secrets` con `gitleaks/gitleaks-action@v2` y `.gitleaks.toml` (permite
  `sb_publishable_…`). Aún no se ha visto correr en GitHub.
- Versión única: la manda `Cargo.toml` raíz; Gradle la lee de ahí; Ajustes la muestra.
- Android "atrás" (F11-T03): Java manda botón y gesto al `OnBackPressedDispatcher`
  (targetSdk 36 usa atrás predictivo y no envía KEYCODE_BACK); JNI `nativeBackPressed` →
  `android::take_back_pressed()`; `CaudalApp::go_back` decide; salir = `moveTaskToBack(true)`.
- Google Drive bloquea carpetas de compilación. Gradle compila en `%LOCALAPPDATA%\caudal-android-build`
  (`android/build.gradle.kts`; APK en `app\outputs\apk\debug`). La web se revisa con `web-local`
  de `.claude/launch.json` (puerto 8089, dist en `%LOCALAPPDATA%`).
- Gradle a veces falla con `Failed to delete` o deja dex duplicados. Arreglo que funcionó: detener el
  daemon de Gradle (`gradlew --stop`), borrar `%LOCALAPPDATA%\caudal-android-build\app` y compilar de nuevo.
- Windows: instalador con Inno Setup 6 (viene en los runners `windows-latest`).
- Android: firma por `android/keystore.properties` (ignorado) o variables `CAUDAL_KEYSTORE_FILE`,
  `CAUDAL_KEYSTORE_PASSWORD`, `CAUDAL_KEY_ALIAS`, `CAUDAL_KEY_PASSWORD`; secretos de GitHub
  `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`.
  Release solo `arm64-v8a`; APK + AAB. `versionCode` = mayor·10000 + menor·100 + parche.
- Iconos: `apps/web/icon.svg` es el original; `apps/native/assets/icon.ico`/`icon.png` (Windows,
  incrustado con `winresource` en `build.rs`); Android usa un icono adaptable vectorial.
- Windows release con `RUSTFLAGS=-C target-feature=+crt-static` (sin runtime de VC++). Inno Setup
  `packaging/caudal.iss`, `AppId` fijo `B0156677-566F-45D0-AA22-452E7A5D75FF`.
- Web release: `trunk build --release --public-url ./`; `wasm-opt` necesita
  `--enable-bulk-memory --enable-nontrapping-float-to-int` (en `index.html`).
- Web: GitHub Pages con un workflow propio; las rutas ya son relativas.
- Publicación: GitHub Release al empujar una etiqueta `v*`, con los tres artefactos.
- Actualizaciones: la web se actualiza sola por el service worker; Windows y Android muestran la
  versión y se actualizan descargando la nueva. Sin autoactualización en la 1.0.
- Copias del servidor: workflow semanal con `pg_dump` y secreto `SUPABASE_DB_URL`, cifrado con
  `BACKUP_PASSPHRASE` (gpg simétrico), guardado como artefacto de GitHub 90 días.
  - `SUPABASE_DB_URL` es la cadena del *session pooler* (la conexión directa es solo IPv6).
  - Restaurar: aplicar las migraciones en el proyecto nuevo y cargar `auth.sql` y `data.sql` con
    `set session_replication_role = replica` en la misma sesión, para no disparar `sync_guard`:
    así se conservan `server_seq` y la secuencia, y los clientes no pierden su cursor. Probado en
    PGlite el 2026-12-12.
- Límite de textos: 4000 caracteres (`caudal_sync::MAX_TEXT_CHARS` recorta al guardar;
  `0005_limits.sql` lo exige en la base con `<tabla>_<columna>_len`).
- Arnés PGlite: fuera del repositorio (scratchpad `pg/run.mjs`, `restore.mjs`). Simula `auth`,
  `storage` y los roles; `pg_dump` sale de `@electric-sql/pglite-tools`. Un `pg_dump` deja
  `row_security = off` en la sesión: correr `rls.sql` en otra conexión.

## Estado actual
- Fase 10 hecha (resumen en `docs/FASE-10.md`).
- Fase 11 hecha (resumen en `docs/FASE-11.md`).
- Fase 12 hecha (resumen en `docs/FASE-12.md`, pasos del usuario en `docs/PUBLICAR.md`). Los
  workflows Release y Web aún no han corrido en GitHub.
- Fase 13 hecha (resumen en `docs/FASE-13.md`; guías `docs/RESTAURAR.md` y `docs/LANZAMIENTO.md`).
  Queda F13-T04 (`SupabaseConfig::production()`), en espera de que el usuario cree el proyecto de
  producción. `backup.yml` aún no ha corrido en GitHub.
- Fase 14 hecha (resumen en `docs/FASE-14.md`): repartos no iguales (`SplitMode`), rehacer
  cuotas (`caudal_core::debts::replan`, `DebtDraft::removed_installments`), calendario mensual
  (`month_calendar`, memo `app.cache.calendar`) y comparar deudas (`compare_payoffs`, sin
  recomendar). Las doce tareas salieron idénticas al código probado.
  - Lección: al copiar código a una tarea, revisar que no falten atributos como `#[test]`
    (pasó en F14-T10; Antigravity lo notó).
  - Para capturas de egui en revisión: un script de pasos propio en `shots.rs` de una copia aparte,
    nunca en el repositorio.
  - Detalle conocido: los diálogos web leen los datos al abrirse; abiertos justo tras guardar
    pueden mostrar datos de un instante antes.
- F13-T05 hecha (migración 0006: `private.eodhd_owner`, `public.sees_eodhd()`, política de
  `asset_prices` y `held_symbols` solo con las acciones del dueño). Idéntica al SQL probado en PGlite
  con tres sabotajes; `rls.sql` pasa. Sin fila en `eodhd_owner`, nadie recibe precios de EODHD.
- Proyecto Supabase de desarrollo (`vmrlfftmkgyfgmqqjexm`): el 2026-12-13 Claude aplicó 0002–0006
  con el conector de Supabase (acceso dado por el usuario) y `rls.sql` pasó allí sin dejar datos.
  0 usuarios. Avisos de seguridad revisados: `delete_account` y `sees_eodhd` son intencionales,
  `price_runs` sin políticas también (solo el worker), y `rls_auto_enable` es la función de evento
  que crea Supabase para activar RLS sola (no se puede llamar por RPC). La organización ya
  tiene 2 proyectos (Caudal y Notable): el plan gratuito no admite un tercero activo.
- Siguiente: F13-T04 espera el proyecto de producción; faltan la prueba en teléfono real y los
  pasos del usuario de `LANZAMIENTO.md`.
- Auditoría F10-C01: RLS correcta. Límite de textos hecho (0005); vigilar filas por usuario es
  rutina mensual en `LANZAMIENTO.md`.
- El remitente de correo incluido en Supabase solo entrega a miembros del equipo: producción
  necesita un SMTP gratuito (Brevo) antes de abrir el registro.
- Costo cero (decidido 2026-12-13): la app es gratuita para el dueño y los usuarios. Nada de planes
  pagados, certificados, Google Play ni dominio. El plan gratuito de EODHD es personal (~20
  consultas/día): F13-T05 limita EODHD a los activos del
  dueño (`private.eodhd_owner`); los demás usan precio manual. Repositorio público: Actions y Pages gratis.
- Pendientes del usuario: registrarse como dueño de EODHD tras crear su cuenta, correr `e2e.rs`, activar `prices.yml`,
  probar en teléfono real, completar `[RESPONSABLE]` y `[CORREO DE CONTACTO]` en `docs/legal/`,
  SMTP gratuito en producción.
- `activity` formatea solo los `limit` elegidos: 3,4 ms con 100.000 movimientos (antes 113 ms).
- Deuda técnica: IndexedDB lista sin índice por tabla.
