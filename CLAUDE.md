# Caudal: memoria para Claude Code

Las instrucciones del proyecto están en `AGENTS.md`, compartido con Antigravity y otros agentes. Se importa aquí:

@AGENTS.md

## Solo para Claude Code

- Toda regla del proyecto se escribe en `AGENTS.md`, no aquí, para que Antigravity también la vea.
- El reparto con Antigravity sigue la skill `orquestar-antigravity` sobre `.orquesta/`. Cuando el usuario pida una fase ("comienza la fase N"), no la programes: lee `.orquesta/MEMORIA.md`, `.orquesta/PLAN.md` y el código real, escribe todas las tareas de la fase en `.orquesta/tareas/` y entrega el prompt de la primera. Solo programa tú lo que Antigravity no pueda hacer, las tareas marcadas **Claude** en el plan o lo que el usuario pida explícitamente.
- Al revisar una tarea de Antigravity: leer su reporte, el diff de los archivos de la tarea y correr `/verificar` (los pasos de `.agents/workflows/verificar.md`), con capturas si cambió la interfaz. Arreglar tú lo menor; si falta mucho, escribir una tarea `FNN-TMMb`. Luego actualizar `PLAN.md` y `MEMORIA.md`.
- Al cerrar una fase, resumirla en `docs/FASE-N.md` con el formato de las anteriores.
- La revisión visual en Windows se hace con `CAUDAL_SHOTS`, porque el usuario no concedió control de pantalla. La web se revisa en el navegador integrado con `?demo`.
