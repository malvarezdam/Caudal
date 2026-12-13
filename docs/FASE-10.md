# Fase 10: robustez y seguridad

Primera fase hecha con el flujo `.orquesta/`: cinco tareas de Antigravity (F10-T01 a T05) y una revisión de Claude Code (F10-C01). Los reportes están en `.orquesta/reportes/`.

## Estado

| Punto | Estado |
|---|---|
| Actividad reciente rápida con 100.000 movimientos | Hecho: 3,4 ms (antes 113 ms) |
| Escaneo de secretos con gitleaks en el CI | Hecho, falta verlo correr en GitHub |
| Espera de 30 s tras 5 inicios de sesión fallidos | Hecho en Windows, Android y web |
| Auditoría de RLS y búsqueda de secretos en el repositorio | Hecha: sin hallazgos críticos |

## Criterio de salida

- **Actividad:** `cargo test --release -p caudal-app-state --test many_years -- --ignored --nocapture` da `activity: 3.4151ms`. Ahora se ordenan y recortan los cambios antes de formatearlos; solo los `limit` que se muestran pasan por `transaction_view`. El resultado es el mismo que antes (prueba `limite_orden_y_etiqueta_de_movimientos`).
- **Secretos:** trabajo `secrets` en `.github/workflows/ci.yml` con `gitleaks/gitleaks-action@v2` sobre todo el historial. `.gitleaks.toml` permite la clave pública `sb_publishable_…`. Se verá en el primer push.
- **Espera de inicio de sesión:** `caudal_app_state::auth::SignInThrottle`, con 4 pruebas. Solo cuentan los errores `invalid_credentials`; los de red o de correo sin confirmar no. Se aplica donde llega la respuesta de Supabase (`apps/native/src/worker.rs` y `apps/web/src/state.rs`), así que el aviso sale donde ya se muestran los errores. No se probó contra el Supabase real.

## Auditoría de seguridad (F10-C01)

Revisadas las migraciones 0001 a 0004 y el repositorio completo, con su historial.

**Correcto**
- Las 20 tablas de usuario tienen RLS con `user_id = auth.uid()` en lectura, alta y edición; no hay permiso de borrado (solo borrado lógico) y se revocan los permisos por defecto de `anon`.
- `asset_prices` y `fx_rates` son de solo lectura para usuarios; `price_runs`, solo del worker.
- Las funciones `security definer` fijan `search_path = ''`. Las del worker (`held_symbols`, `currencies_in_use`, `price_coverage`, `fx_coverage`) solo las ejecuta `service_role`; `delete_account` no recibe parámetros y solo borra a quien la llama.
- El trigger `sync_guard` reescribe `server_seq`, así que un cliente no puede manipular el cursor de otros.
- Storage: bucket `receipts` privado, 10 MB, solo imágenes y PDF; cada usuario solo accede a su carpeta.
- No hay claves reales en el código ni en el historial: solo la clave pública y valores falsos de prueba (`sb_secret_prueba`, `eyJ.prueba`) en `apps/price-worker/src/store.rs`. No se versionan `.env`, keystores ni certificados (`.gitignore` los excluye).

**Hallazgos menores (sin corregir; ninguno deja ver datos ajenos)**
1. **Sin límite de tamaño en los textos** (nombres, notas, descripciones). Un usuario podría llenar la cuota de la base con filas enormes. Propuesta: una migración con `check (length(...) <= N)` en las columnas de texto libre antes de abrir el registro público.
2. **Sin límite de filas por usuario.** Mismo riesgo de cuota. Se vigila con el panel de uso de Supabase; si hace falta, un trigger que limite filas por tabla.
3. **Los `id` son únicos entre todos los usuarios.** Si alguien adivinara el UUID v7 de otro usuario, su alta fallaría por clave duplicada. Eso solo revela que ese id existe y adivinarlo no es viable, así que no hace falta cambiarlo.

## Pendiente

- Ver el trabajo `secrets` en verde en GitHub.
- Hallazgos 1 y 2: se decidirán en la Fase 13, antes del lanzamiento.
