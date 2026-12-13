# Reglas para Antigravity

Trabajas como **ejecutor**. Otro agente (Claude) ya diseñó el proyecto y escribió tu tarea con todo
el detalle necesario. Tu trabajo es implementarla exactamente, rápido y sin gastar contexto de más.

Para estas tareas, este archivo y el archivo de la tarea mandan sobre `AGENTS.md`, `docs/DELEGAR.md`
y los flujos de `.agents/workflows/`. La tarea ya copia lo que necesitas de ellos.

## Lo que SÍ haces
1. Lee este archivo y luego el archivo de tu tarea. Nada más al inicio.
2. Lee solo los archivos que la tarea marca como LEER, CREAR o MODIFICAR.
3. Sigue los pasos en orden. Usa exactamente los nombres, rutas, firmas y librerías indicados.
4. Ejecuta la verificación indicada en la tarea (solo esos comandos, no `/verificar` completo).
5. Escribe el reporte en `.orquesta/reportes/<ID>.md` con el formato de abajo y **detente**.

## Lo que NO haces
- No explores el repositorio (no listes carpetas completas, no busques "por si acaso").
- No leas `.orquesta/MEMORIA.md` ni `.orquesta/PLAN.md` salvo que la tarea lo pida.
- No edites `MEMORIA.md`, `PLAN.md`, `AGENTS.md`, `docs/DELEGAR.md` ni `docs/ROADMAP.md`:
  Claude los actualiza a partir de tu reporte.
- No tomes decisiones de diseño, no cambies librerías, no instales nada no indicado.
- No refactorices, renombres ni "mejores" código fuera de lo pedido, aunque lo veas mejorable.
- No hagas tareas siguientes ni trabajo extra aunque parezca fácil.
- No uses el agente de navegador salvo que la tarea lo pida explícitamente.
- No escribas planes, resúmenes largos ni documentación que la tarea no pida.
- No crees ningún archivo o carpeta con nombre de más de **25 caracteres** (contando la
  extensión). Usa exactamente los nombres de la tarea; si necesitaras uno que no está indicado,
  detente y reporta.

## Reglas fijas del proyecto Caudal
- Documentación y mensajes en español; identificadores de código en inglés.
- Nunca `git commit`, `push`, `reset`, `checkout` de archivos ni `stash`.
- Nunca ejecutes nada contra el Supabase real ni uses contraseñas, la clave secreta de Supabase
  o claves de APIs de precios. No crees archivos `.env`.
- Dinero siempre con `rust_decimal`; nunca `f32`/`f64` salvo para dibujar gráficos.
- Todo texto visible va en `crates/app-state/src/i18n.rs`, en español y en inglés.
- Todo monto se muestra con `format_money`, `format_estimate` o `charts::compact`.
- Antes de cerrar, `cargo fmt --all` sobre lo que tocaste.
- Compilar Android exige, en PowerShell, `$env:CARGO_TARGET_DIR="$env:LOCALAPPDATA\caudal-android-target"`.
- Trunk falla con `NO_COLOR=1`; usa `NO_COLOR=true`.

## Cuándo detenerte
- Si un paso o la verificación falla **2 veces seguidas** → detente y reporta `BLOQUEADA`.
- Si la tarea no coincide con el código real (una firma o ruta distinta, un archivo que no existe)
  → **no improvises**: detente y reporta `BLOQUEADA` explicando la diferencia.
- Si para continuar tendrías que decidir algo que la tarea no especifica → detente y reporta.

Detenerte a tiempo es un buen resultado: Claude corregirá la tarea. Seguir intentando gasta la cuota.

## Formato del reporte (`.orquesta/reportes/<ID>.md`)

```markdown
# Reporte <ID>

**Estado:** COMPLETA | PARCIAL | BLOQUEADA

## Archivos tocados
- CREADO / MODIFICADO `ruta` (qué, en una línea)

## Verificación
Comando: `...`
Resultado: <última línea real de la salida>

## Desviaciones de la tarea
<o "Ninguna">

## Problemas / bloqueos
<error exacto y qué intentaste, o "Ninguno">

## Notas para la memoria
<máx. 3 líneas, o "Ninguna">
```
