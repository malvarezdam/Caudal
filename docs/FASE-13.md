# Fase 13: copias del servidor y lanzamiento

Tres tareas de Antigravity (F13-T01 a T03) y dos de Claude Code: las pruebas previas en PGlite (F13-C01) y la revisión con las guías (F13-C02). Los reportes están en `.orquesta/reportes/`.

## Estado

| Punto | Estado |
|---|---|
| Recorte de textos a 4000 caracteres al guardar | Hecho (`caudal_sync::MAX_TEXT_CHARS`) |
| Límite de 4000 caracteres en la base (hallazgo 1 de F10-C01) | Migración `0005_limits.sql` hecha; falta aplicarla en Supabase |
| Copia semanal cifrada | Workflow `backup.yml` hecho; no ejecutado aún |
| Guía de restauración | `docs/RESTAURAR.md`; procedimiento probado en PGlite |
| Lista de lanzamiento | `docs/LANZAMIENTO.md` |
| Configuración de producción en la app | Pendiente: espera el proyecto de producción (F13-T04) |

## Criterio de salida

- **Recorte:** `Repository::save` y `save_generated` recortan cada texto por caracteres, no por bytes. `crates/sync/tests/limits.rs` lo prueba con "é" (dos bytes) en el límite exacto y por encima. `convergence.rs` sigue en verde.
- **Límite en la base:** la migración recorre `information_schema` y añade `<tabla>_<columna>_len` a cada columna de texto de las tablas con `user_id`, así que no puede olvidar ninguna. `rls.sql` falla si una columna de texto queda sin límite. Se comprobó en PGlite con dos sabotajes: una restricción borrada y una columna nueva sin límite. También comprueba que 4000 "é" entran y 4001 no.
- **Copia:** el script del workflow se ejecutó en local con un `pg_dump` falso. Deja solo el `.tar.gz.gpg`, sin `.sql` sin cifrar, y al descifrarlo salen `auth.sql`, `data.sql`, `schema.sql` y `version.txt`. Una frase incorrecta no lo abre.
- **Restauración:** en PGlite, con `pg_dump` de `@electric-sql/pglite-tools`, se copió una base con datos y se cargó en otra recién migrada con `session_replication_role = replica`. Los datos, los `server_seq` y la secuencia `private.sync_seq` salieron idénticos, el siguiente cambio recibió un cursor mayor y `rls.sql` pasó en la base restaurada.
- **Verificación completa:** formato, clippy nativo y WASM sin avisos, y todas las pruebas del workspace.

## Decisiones

- **La conexión del workflow usa el *session pooler*:** la conexión directa de Supabase es solo IPv6 y los runners de GitHub no tienen IPv6.
- **`pg_dump` en la versión mayor del servidor:** el workflow pregunta la versión con `psql` e instala ese cliente.
- **Comprobantes fuera de la copia:** los archivos de Storage no están en la copia; sus datos, sí. Lo dice `RESTAURAR.md`.
- **Restaurar sin perder cursores:** con `session_replication_role = replica`, `sync_guard` no reasigna `server_seq` al cargar. Sin eso, los dispositivos dejarían de bajar cambios tras restaurar.
- **Producción en un proyecto aparte:** el proyecto de desarrollo lo siguen usando `e2e.rs`. Hace falta `SupabaseConfig::production()` para las compilaciones de publicación. Es la tarea F13-T04, que se escribirá cuando exista el proyecto, porque necesita su URL y su clave pública.

## Pendiente

**Código (F13-T04):** la configuración de producción, cuando el usuario cree el proyecto.

**Usuario (F13-U01):**

1. Aplicar `0005_limits.sql` en el proyecto de desarrollo y correr `rls.sql`.
2. Cargar `SUPABASE_DB_URL` y `BACKUP_PASSPHRASE`, y lanzar **Copia de la base** a mano.
3. Hacer el ensayo de restauración en un proyecto `caudal-ensayo` (`docs/RESTAURAR.md`).
4. Completar `docs/LANZAMIENTO.md`. Bloquean la apertura del registro: el plan comercial de EODHD, los datos legales, el SMTP propio y la prueba en un teléfono real.
