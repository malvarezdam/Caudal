# Lista de lanzamiento

Todo lo que debe estar hecho antes de abrir el registro. Caudal es **gratuito para el dueño y para
los usuarios**: cada paso usa solo planes gratuitos y ninguno exige pagar.

Los pasos marcados **(tú)** solo los puede hacer el dueño del proyecto, porque necesitan cuentas,
claves o decisiones legales. Los marcados **(código)** se convierten en una tarea para Antigravity
o Claude cuando llegue su momento.

Marca cada casilla al terminarla y anota la fecha.

## 1. Bloqueantes

Sin estos pasos no se puede abrir el registro.

- [ ] **(tú)** Completar `[RESPONSABLE]` y `[CORREO DE CONTACTO]` en los cuatro archivos de
  `docs/legal/`.
- [ ] **(tú)** Configurar un SMTP gratuito en Supabase (**Authentication → Emails → SMTP
  Settings**). El remitente incluido en Supabase solo entrega correos a los miembros del equipo del
  proyecto, así que sin SMTP propio nadie más recibiría la confirmación de registro ni la
  recuperación de contraseña. Brevo, en su plan gratuito (300 correos al día), permite verificar
  una dirección de remitente sin comprar un dominio.
- [ ] **(tú)** Probar en un teléfono Android real: teclado, selector de documentos, cámara y avisos.

## 2. Precios de mercado con planes gratuitos

- El plan gratuito de EODHD da unas 20 consultas al día. `prices.yml` corre dos veces al día, así
  que caben unos 10 símbolos de acciones y ETF entre todos los usuarios.
- Ese plan es de uso personal: no permite mostrar sus precios a otras personas, y no se contratará
  un plan comercial. Por eso los precios de acciones y ETF de EODHD deben ser solo para ti; los
  demás usuarios ponen un precio manual a sus acciones (la app ya lo permite). Si más adelante
  aparece una fuente gratuita que permita mostrar precios a terceros, se cambia detrás de
  `PriceProvider`.
- [x] **(código)** Limitar las acciones y ETF de EODHD a los activos del dueño, para respetar la
  licencia y no gastar la cuota en otros (F13-T05, `0006_eodhd_owner.sql`). Las criptos y las
  divisas siguen para todos.
- [ ] **(tú)** Registrarte como dueño en cada proyecto, después de crear tu cuenta en la app. Sin
  esa fila nadie recibe precios de EODHD, ni siquiera tú:
  ```sql
  insert into private.eodhd_owner (user_id)
    select id from auth.users where email = 'tu-correo';
  ```
- CoinGecko (criptos, plan Demo gratuito) y Frankfurter (divisas) no tienen esa limitación con su
  uso actual. Conviene releer sus condiciones el día del lanzamiento.

## 3. Proyecto de producción

El proyecto actual (`vmrlfftmkgyfgmqqjexm`) es de desarrollo y lo usan las pruebas `e2e.rs`.
Producción debe ser otro proyecto, para que ninguna prueba toque datos reales. El plan gratuito de
Supabase permite dos proyectos activos.

- [ ] **(tú)** Crear el proyecto de producción en Supabase, plan **Free**, en una región cercana
  a los usuarios, con una contraseña de base larga guardada en tu gestor de contraseñas.
- [ ] **(tú)** Ejecutar en su SQL Editor todas las migraciones de `supabase/migrations/`, en orden,
  y luego `supabase/tests/rls.sql`. Debe responder "Success. No rows returned".
- [ ] **(código)** Añadir `SupabaseConfig::production()` con la URL y la clave pública del proyecto
  nuevo. Las compilaciones de publicación la usarán, y las de desarrollo y `e2e.rs` seguirán con
  `development()`. Esto también cambia el valor por defecto del worker de precios
  (`apps/price-worker/src/main.rs`). Se escribe como tarea cuando tengas la URL y la clave pública,
  que se ven en **Project Settings → API**.

Supabase pausa los proyectos gratuitos tras 7 días sin actividad. El worker de precios escribe en la
base dos veces al día, lo que debería mantenerlo activo; si aun así se pausa, se reactiva desde el
panel sin perder datos.

## 4. Autenticación (en el proyecto de producción)

- [ ] **Site URL** `https://malvarezdam.github.io/Caudal/` y **Redirect URLs**
  `https://malvarezdam.github.io/Caudal/**` (**Authentication → URL Configuration**).
- [ ] **Confirm email** activado (**Authentication → Sign In / Providers → Email**).
- [ ] Largo mínimo de contraseña: 8 o más, en la misma pantalla.
- [ ] Límites (**Authentication → Rate Limits**): bajar los envíos de correo por hora a lo que
  permita el plan gratuito de tu SMTP, y dejar los de inicio de sesión y verificación en sus
  valores por defecto.
- [ ] Revisar las plantillas de correo (**Authentication → Emails → Templates**): asunto y texto
  en español, con el nombre Caudal.

## 5. Secretos de GitHub

El repositorio es público, así que GitHub Actions y GitHub Pages son gratuitos y sin límite de
minutos. Los secretos no se ven aunque el repositorio sea público. Las copias semanales quedan como
artefactos que cualquiera con cuenta de GitHub puede descargar, por eso van cifradas con gpg.

Se configuran en **Settings → Secrets and variables → Actions**. Los del proyecto de producción
reemplazan a los de desarrollo.

| Secreto | Para qué | Guía |
|---|---|---|
| `SUPABASE_SECRET_KEY` | worker de precios | `docs/FASE-7.md` |
| `EODHD_API_KEY`, `COINGECKO_API_KEY` | worker de precios (planes gratuitos) | `docs/FASE-7.md` |
| `SUPABASE_DB_URL`, `BACKUP_PASSPHRASE` | copia semanal | `docs/RESTAURAR.md` |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD` | firma de Android | `docs/PUBLICAR.md` |

- [ ] Todos los secretos cargados, apuntando a producción.
- [ ] La frase de las copias y la clave de firma de Android, guardadas también fuera de GitHub.
  Si se pierden, no se pueden abrir las copias ni actualizar la app de Android.

## 6. Ensayos finales

- [ ] **Precios:** `prices.yml` corre dos veces al día sin fallos durante 7 días seguidos.
- [ ] **Copia:** `backup.yml` lanzado a mano termina en verde.
- [ ] **Restauración:** ensayo completo en un proyecto `caudal-ensayo` (`docs/RESTAURAR.md`).
  Como el plan gratuito admite dos proyectos activos, pausa el de desarrollo durante el ensayo o
  borra `caudal-ensayo` al terminar. Fecha del último ensayo: ______
- [ ] **Publicación:** los workflows Release y Web corren a mano en verde y la etiqueta `v1.0.0`
  crea el Release (`docs/PUBLICAR.md`).
- [ ] **Recorrido completo** con una cuenta tuya nueva en producción: registrarse, confirmar el
  correo, recuperar la contraseña, crear movimientos en dos dispositivos, sincronizar, exportar la
  copia y eliminar la cuenta.

## 7. Lo que no se hará, porque cuesta dinero

- **Plan comercial de datos de mercado:** ver la sección 2.
- **Certificado de firma de código para Windows:** el instalador sigue sin firmar y SmartScreen
  avisa al instalarlo (**Más información → Ejecutar de todas formas**).
- **Google Play** (cuota de registro de desarrollador): la app de Android se instala con el APK
  del Release. El AAB se sigue generando por si algún día cambia esta decisión.
- **Dominio propio:** la web vive en GitHub Pages y el correo sale por el SMTP gratuito.
- **Planes de pago de Supabase:** si algún día se acercan los límites del plan gratuito, se avisa a
  los usuarios antes de que se llene; no se pasa a un plan de pago.

## 8. Después de abrir el registro (rutina)

- **Cada semana:** revisar en Actions que **Precios** y **Copia de la base** sigan en verde. GitHub
  avisa por correo si fallan.
- **Cada mes:** revisar el uso en **Supabase → Project Settings → Usage**. El plan gratuito incluye
  500 MB de base, 1 GB de Storage y 50.000 usuarios activos al mes. Revisar también cuántos
  símbolos de acciones y ETF tienen los usuarios, para no pasar de las ~20 consultas diarias de
  EODHD. Para ver si alguien acumula filas fuera de lo normal (hallazgo 2 de la auditoría F10-C01),
  ejecutar en el SQL Editor:
  ```sql
  select user_id, count(*) as movimientos
  from public.transactions
  group by user_id
  order by movimientos desc
  limit 10;
  ```
- **Cada trimestre, y tras cambiar el esquema:** repetir el ensayo de restauración.
- **Al cambiar el esquema:** migración nueva, aplicarla primero en desarrollo y luego en
  producción, siempre con `rls.sql` después.
