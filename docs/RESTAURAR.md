# Restaurar la base desde una copia

Cada domingo, el workflow **Copia de la base** (`.github/workflows/backup.yml`) guarda en GitHub
una copia cifrada de los datos de Supabase. Cada copia dura 90 días. Esta guía explica cómo
activarla, cómo recuperar los datos y cómo ensayar la recuperación sin tocar el proyecto real.

## Qué incluye la copia

| Archivo | Contenido |
|---|---|
| `auth.sql` | las cuentas: `auth.users` y `auth.identities` |
| `data.sql` | todos los datos de `public` y la secuencia `private.sync_seq` |
| `schema.sql` | el esquema de `public`, solo como referencia; al restaurar se usan las migraciones |
| `version.txt` | la versión de `pg_dump` con la que se hizo |

**No incluye** los archivos de los comprobantes (Storage), solo sus datos en la tabla
`attachments`. Tras restaurar en un proyecto nuevo, los comprobantes existentes aparecen sin
archivo. El usuario los conserva si exportó su copia desde la app.

## 1. Activar la copia (una vez)

1. Elige una **frase de cifrado** larga (por ejemplo, cinco palabras al azar) y guárdala en tu
   gestor de contraseñas. **Sin ella, las copias no se pueden abrir.**
2. En Supabase, abre el proyecto y pulsa **Connect**. En **Session pooler** copia la cadena
   `postgresql://postgres.…@…pooler.supabase.com:5432/postgres` y reemplaza `[YOUR-PASSWORD]` por la
   contraseña de la base. No uses la *Direct connection*: solo funciona por IPv6 y GitHub no la tiene.
3. En GitHub: **Settings → Secrets and variables → Actions → New repository secret**:
   - `SUPABASE_DB_URL`: la cadena del paso 2;
   - `BACKUP_PASSPHRASE`: la frase del paso 1.
4. En **Actions → Copia de la base → Run workflow**, lánzalo a mano. Debe terminar en verde y dejar
   un artefacto `caudal-AAAA-MM-DD` en la página de esa ejecución.

Los workflows solo aparecen en Actions cuando están en la rama `main`.

## 2. Bajar y descifrar una copia

Necesitas `gpg` y `tar`, que vienen con Git para Windows: usa **Git Bash**.

1. En **Actions → Copia de la base**, abre la ejecución de la fecha que quieres y descarga el
   artefacto. GitHub lo entrega como `.zip`; descomprímelo. Con la CLI de GitHub, en su lugar:
   ```bash
   gh run download --repo malvarezdam/Caudal --name caudal-AAAA-MM-DD
   ```
2. Descifra y descomprime (pedirá la frase):
   ```bash
   gpg --output caudal-AAAA-MM-DD.tar.gz --decrypt caudal-AAAA-MM-DD.tar.gz.gpg
   tar -xzf caudal-AAAA-MM-DD.tar.gz
   ```
   Queda la carpeta `caudal-AAAA-MM-DD` con los archivos de la tabla de arriba. Contiene datos
   reales de usuarios sin cifrar: bórrala al terminar.

## 3. Restaurar en un proyecto vacío

Para cargar los datos necesitas `psql` en la misma versión mayor que indica `version.txt`. En
Windows se instala con el instalador de PostgreSQL de EDB, marcando solo **Command Line Tools**.

1. Crea un proyecto nuevo en Supabase, en la misma región que el anterior.
2. En el **SQL Editor** del proyecto nuevo, ejecuta en orden todas las migraciones de
   `supabase/migrations/` (`0001_schema.sql`, `0002_prices.sql`… hasta la última).
3. Copia la cadena del *Session pooler* del proyecto nuevo (como en el paso 2 de la sección 1) y,
   desde la carpeta descomprimida, carga las cuentas y los datos en una sola transacción:
   ```bash
   psql "CADENA_DEL_PROYECTO_NUEVO" --single-transaction -v ON_ERROR_STOP=1 \
     -c "set session_replication_role = replica" -f auth.sql -f data.sql
   ```
   `session_replication_role = replica` evita que se disparen los triggers mientras se carga. Así
   cada fila conserva su `server_seq` (el cursor de sincronización) y la secuencia sigue desde el
   último valor. Sin esto, los dispositivos dejarían de bajar cambios después de restaurar.
   Si algo falla, la transacción entera se deshace y el proyecto queda vacío para reintentar.
4. Comprueba la seguridad: ejecuta `supabase/tests/rls.sql` en el SQL Editor. Debe responder
   "Success. No rows returned".
5. Compara con el proyecto original, si todavía responde, ejecutando en los dos:
   ```sql
   select (select count(*) from auth.users) as cuentas,
          (select count(*) from public.transactions) as movimientos,
          (select count(*) from public.accounts) as cuentas_de_dinero,
          (select last_value from private.sync_seq) as cursor;
   ```
   Los números deben coincidir con los del día de la copia.

## 4. Pasar la app al proyecto nuevo

La dirección y la clave pública de Supabase van dentro de la app, así que cambiar de proyecto
exige publicar una versión nueva:

1. Cambia `SUPABASE_URL` y `SUPABASE_PUBLISHABLE_KEY` en `crates/supabase/src/lib.rs`, y
   `DEFAULT_URL` en `apps/price-worker/src/main.rs`.
2. En GitHub, actualiza los secretos `SUPABASE_SECRET_KEY` (worker de precios) y
   `SUPABASE_DB_URL` (copias) con los del proyecto nuevo.
3. En el proyecto nuevo, repite la configuración de Auth de `docs/LANZAMIENTO.md` (dirección de la
   web, confirmación de correo, límites).
4. Publica una versión nueva (`docs/PUBLICAR.md`). Cada usuario tendrá que volver a iniciar
   sesión con su misma contraseña. La copia conserva el id de cada cuenta, así que la app reabre la
   base local de ese usuario y sube lo que tenía sin enviar. No se pierde nada de lo que quedó
   guardado en los teléfonos y ordenadores.

## Ensayo (una vez, y después de cada cambio grande del esquema)

Sirve para comprobar que las copias se pueden restaurar de verdad, sin tocar el proyecto real:

1. Haz las secciones 2 y 3 con la copia más reciente, en un proyecto nuevo llamado
   `caudal-ensayo`. El plan gratuito permite dos proyectos activos.
2. Comprueba el paso 4 de la sección 3 (`rls.sql`) y compara los números del paso 5.
3. Borra el proyecto `caudal-ensayo` (**Project Settings → General → Delete project**) y la
   carpeta descifrada: contienen datos reales.
4. Apunta la fecha del ensayo en `docs/LANZAMIENTO.md`.

El procedimiento se probó el 2026-12-12 en PGlite, una base Postgres local que imita a Supabase.
Los datos y los `server_seq` salieron idénticos, la secuencia siguió desde el último valor y
`rls.sql` pasó en la base restaurada. Falta el ensayo con Supabase real.
