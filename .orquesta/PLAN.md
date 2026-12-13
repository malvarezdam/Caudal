# Plan — Caudal

Estados: `pendiente` · `en curso` · `hecha` · `bloqueada`
Cada tarea = una conversación nueva de Antigravity (modo Fast), ~30 min.
Las tareas marcadas **Claude** las hace Claude (revisión o diseño delicado); las marcadas
**Usuario** requieren cuentas, claves o dispositivos del usuario.

## Fases 0 a 9 — Hechas con el flujo anterior · `hecha`
Detalle en `docs/FASE-0.md` … `docs/FASE-9.md` y el historial en `docs/DELEGAR.md`.
La Fase 9 cerró: auditoría de dependencias (`cargo deny`), rendimiento con 100.000 movimientos,
versiones de la base local, textos legales, notificaciones de Android, pruebas E2E (escritas, sin
ejecutar) y eliminación total de cuenta.

## Fase 10 — Robustez y seguridad · `hecha`
Resumen en `docs/FASE-10.md`.
**Hito probable por el usuario:** Ajustes abre la actividad al instante con la demo grande; tras
5 contraseñas erróneas, la pantalla de acceso pide esperar 30 s; el CI falla si se sube una clave.

Las tareas son independientes salvo T04 y T05, que necesitan T03. Orden: T01 → T02 → T03 → T04 → T05.

| ID | Tarea | Archivos principales | Estado |
|---|---|---|---|
| F10-T01 | `activity` elige los últimos `limit` cambios antes de formatearlos (<20 ms con 100.000) | `crates/app-state/src/notices.rs` | hecha |
| F10-T02 | Escaneo de secretos con gitleaks en el CI | `.github/workflows/ci.yml`, `.gitleaks.toml` | hecha |
| F10-T03 | `SignInThrottle`: espera de 30 s tras 5 inicios fallidos, con pruebas | `crates/app-state/src/auth.rs` | hecha |
| F10-T04 | Aplicar la espera en el hilo de fondo nativo (Windows y Android) | `apps/native/src/worker.rs` | hecha |
| F10-T05 | Aplicar la espera en el estado de la web | `apps/web/src/state.rs` | hecha |
| F10-C01 | **Claude:** auditoría de RLS (0001–0004 y `rls.sql`) y búsqueda de secretos en el repo | — | hecha |

## Fase 11 — Acceso y navegación pulidos · `hecha`
**Hito probable por el usuario:** ver u ocultar la contraseña, ver la versión en Ajustes y, en
Android, que el botón atrás vuelva a la pantalla anterior en vez de cerrar la app.

Se juntaron tareas pequeñas: la versión va en una sola tarea para las dos UI, y el botón atrás
(JNI + navegación) en otra. Orden: T01 → T02 → T03. Claude prueba T03 en el emulador al revisar.

| ID | Tarea | Archivos principales | Estado |
|---|---|---|---|
| F11-T01 | `APP_VERSION` y línea "Versión" en Ajustes de egui y web | `lib.rs`, `i18n.rs`, `ui/pages.rs`, `apps/web/src/ui.rs` | hecha |
| F11-T02 | Casilla "Mostrar contraseña" en el acceso de egui y web | `i18n.rs`, `ui/widgets.rs`, `ui/auth.rs`, `apps/web/src/ui.rs` | hecha |
| F11-T03 | "Atrás" de Android (botón y gesto): cierra diálogo, vuelve o deja la app al fondo | `MainActivity.java`, `android.rs`, `app.rs` | hecha |

## Fase 12 — Empaquetado y publicación · `hecha`
**Hito probable por el usuario:** al empujar una etiqueta `v0.9.0`, GitHub crea un Release con el
instalador de Windows, el APK y el AAB, y la web queda publicada en GitHub Pages.

Cambios respecto al plan inicial: se añadieron los iconos (la app no tenía), el CRT estático en
Windows y el arreglo de `wasm-opt`/rutas relativas de la web. La guía `docs/PUBLICAR.md` la escribe
Claude al revisar, con lo comprobado. Las cinco tareas no dependen entre sí salvo T05 (usa T01 y T03).

| ID | Tarea | Archivos principales | Estado |
|---|---|---|---|
| F12-C01 | **Claude:** iconos `apps/native/assets/icon.ico` e `icon.png` desde `icon.svg` | `apps/native/assets/` | hecha |
| F12-T01 | Gradle: versión desde `Cargo.toml` y firma de release | `android/app/build.gradle.kts`, `.gitignore` | hecha |
| F12-T02 | Icono adaptable de Android | `res/drawable`, `res/mipmap-anydpi-v26`, `res/values`, `AndroidManifest.xml` | hecha |
| F12-T03 | Icono del `.exe` y de la ventana; script de Inno Setup | `apps/native/build.rs`, `Cargo.toml`, `main.rs`, `packaging/caudal.iss` | hecha |
| F12-T04 | Web en GitHub Pages | `apps/web/index.html`, `.github/workflows/web.yml` | hecha |
| F12-T05 | Release por etiqueta `v*` con instalador, APK y AAB | `.github/workflows/release.yml` | hecha |
| F12-C02 | **Claude:** revisión y guía `docs/PUBLICAR.md` | `docs/PUBLICAR.md` | hecha |
| F12-U01 | **Usuario:** clave de firma, secretos, activar Pages, Site URL de Supabase, primer ensayo | — | pendiente |

## Fase 13 — Copias del servidor y lanzamiento · `hecha` (falta T04, espera al usuario)
**Hito probable por el usuario:** una copia semanal cifrada de la base aparece en GitHub, se
restaura en un proyecto vacío y la lista de lanzamiento queda completa.

| ID | Tarea | Archivos principales | Estado |
|---|---|---|---|
| F13-C01 | **Claude:** probar en PGlite el recorte, la migración y la restauración | — | hecha |
| F13-T01 | Recortar textos a 4000 caracteres en `Repository::save` y `save_generated` | `crates/sync/src/repository.rs`, `lib.rs`, `tests/limits.rs` | hecha |
| F13-T02 | Migración 0005: límite de 4000 caracteres en los textos de usuario (hallazgo 1 de F10-C01) | `supabase/migrations/0005_limits.sql`, `rls.sql`, `nueva-tabla.md` | hecha |
| F13-T03 | Workflow semanal `pg_dump` cifrado con gpg como artefacto | `.github/workflows/backup.yml` | hecha |
| F13-C02 | **Claude:** revisar, guía de restauración y lista de lanzamiento | `docs/RESTAURAR.md`, `docs/LANZAMIENTO.md` | hecha |
| F13-T04 | `SupabaseConfig::production()` para las compilaciones de publicación (se escribe cuando exista el proyecto) | `crates/supabase/src/lib.rs`, `apps/price-worker/src/main.rs` | en espera |
| F13-T05 | Precios de EODHD solo para el dueño (licencia del plan gratuito; costo cero) | `supabase/migrations/0006_eodhd_owner.sql`, `supabase/tests/rls.sql` | hecha |
| F13-U01 | **Usuario:** pasos de la lista de lanzamiento (`docs/LANZAMIENTO.md` y `docs/FASE-13.md`) | — | pendiente |

## Fase 14 — Mejoras después de la 1.0 · `hecha`
**Hito probable por el usuario:** repartir un gasto compartido por montos o porcentajes, rehacer
las cuotas de una deuda conservando lo pagado, ver los periódicos como mes en cuadrícula y
comparar varias deudas con pagos escritos por el usuario.

Claude Code implementó y probó todo en una copia aparte (pruebas, clippy nativo y WASM, capturas
de egui y revisión en el navegador con `?demo`); las tareas llevan ese código exacto. Orden: por
cada mejora, lógica → egui → Leptos.

| ID | Tarea | Archivos principales | Estado |
|---|---|---|---|
| F14-T01 | Repartos no iguales: lógica con pruebas | `app-state`: `debts.rs`, `forms.rs`, `i18n.rs` | hecha |
| F14-T02 | Repartos no iguales en egui | `apps/native/src/ui/debts.rs` | hecha |
| F14-T03 | Repartos no iguales en Leptos | `apps/web/src/ui_debts.rs`, `style.css` | hecha |
| F14-T04 | Rehacer el plan de cuotas: lógica con pruebas | `core/src/debts.rs`, `app-state`: `debts.rs`, `core.rs`, `i18n.rs` | hecha |
| F14-T05 | Rehacer el plan de cuotas en egui | `apps/native/src/ui/debts.rs` | hecha |
| F14-T06 | Rehacer el plan de cuotas en Leptos | `apps/web/src/ui_debts.rs` | hecha |
| F14-T07 | Calendario mensual: lógica con pruebas | `app-state`: `recurring.rs`, `i18n.rs` | hecha |
| F14-T08 | Calendario mensual en egui | `apps/native/src/`: `app.rs`, `cache.rs`, `ui/debts.rs` | hecha |
| F14-T09 | Calendario mensual en Leptos | `apps/web/src/ui_debts.rs`, `style.css` | hecha |
| F14-T10 | Comparar deudas: lógica con pruebas | `app-state`: `planning.rs`, `i18n.rs` | hecha |
| F14-T11 | Comparar deudas en egui | `apps/native/src/ui/`: `dialogs.rs`, `reports.rs`, `debts.rs` | hecha |
| F14-T12 | Comparar deudas en Leptos | `apps/web/src/`: `state.rs`, `ui.rs`, `ui_reports.rs`, `ui_debts.rs`, `style.css` | hecha |
| F14-C01 | **Claude**: revisión final (verificar, capturas egui y web, Android) y `docs/FASE-14.md` | — | hecha |

Las rutas de las fases 11 a 14 son aproximadas: se confirman contra el código al preparar cada
fase, junto con el archivo detallado `tareas/FNN-TMM.md`.

## Lo que solo puede hacer el usuario

| Paso | Cuándo |
|---|---|
| ~~Aplicar migraciones 0002–0006 en el proyecto de desarrollo y correr `rls.sql`~~ | Hecho por Claude el 2026-12-13 |
| Desactivar "Confirm email", correr `e2e.rs` y volver a activarlo | Ya; guía en `docs/FASE-9.md` |
| Probar a mano la recuperación de contraseña | Con `e2e.rs` |
| Activar `prices.yml` con sus secretos y vigilar 7 días seguidos | Antes de la Fase 13 |
| Probar en un teléfono real (teclado, selector de documentos, cámara, avisos) | Tras la Fase 11 |
| Crear el keystore de Android y los secretos de firma | Fase 12 |
| Completar `[RESPONSABLE]` y `[CORREO DE CONTACTO]` en `docs/legal/` | Antes de publicar |
| Crear el proyecto Supabase de producción y aplicar las migraciones (desbloquea F13-T04) | Antes de publicar la 1.0 |
| Auth de producción: SMTP gratuito (Brevo), confirmación de correo, límites (`docs/LANZAMIENTO.md`) | Antes de abrir el registro |
| Secretos de la copia y ensayo de restauración (`docs/RESTAURAR.md`) | Ya |
| Tras F13-T05: aplicar `0006_eodhd_owner.sql` y registrarse como dueño de EODHD (`docs/LANZAMIENTO.md`) | Antes de abrir el registro |

Descartado por costo cero: plan comercial de datos de mercado, certificado de firma de Windows, Google Play y dominio propio.
