# Fase 14: mejoras después de la 1.0

Doce tareas de Antigravity (F14-T01 a T12) y la revisión final de Claude Code (F14-C01). Antes de escribirlas, Claude Code implementó y probó todo en una copia aparte. Cada mejora tiene tres tareas: lógica en `app-state`, egui y Leptos. Los reportes están en `.orquesta/reportes/`.

## Estado

| Punto | Estado |
|---|---|
| Repartos no iguales en gastos compartidos | Hecho en Windows, Android y web |
| Rehacer el plan de cuotas de una deuda | Hecho en Windows, Android y web |
| Calendario mensual de periódicos y cuotas | Hecho en Windows, Android y web |
| Comparar deudas con pagos escritos por el usuario | Hecho en Windows, Android y web |
| Prueba en un teléfono real | Pendiente, igual que en fases anteriores |

## Criterio de salida

- **Repartos:** `SharedExpenseForm` tiene `mode` (`SplitMode::Equal`, `Amounts` o `Percent`) y `shares`. Mi parte es lo que sobra. Sin incluirme, los montos deben sumar el total y los porcentajes, 100; si no, `FormError::SplitMismatch`. Un contacto sin monto no queda debiendo nada. Probado con `reparto_por_montos`, `reparto_por_porcentajes` y `partes_iguales_sin_mi_no_pierden_el_redondeo`. En la web, 90.000 CLP repartidos 30.000 / 20.000 dejaron «Mi parte: 40.000» y crearon las dos deudas.
- **Rehacer cuotas:** `caudal_core::debts::replan` decide qué cambia. Las cuotas pagadas se conservan, la pagada a medias se reduce a lo pagado y las que no tienen pagos se borran. Lo pagado de una deuda sin cuotas se guarda como una cuota saldada. Las cuotas conservadas pasan al día anterior a la primera nueva, para que los pagos sigan cubriéndolas. Probado en core y en app-state. En la web, una deuda de 90.000 con 40.000 pagados quedó en 30.000 y 10.000 pagadas, más dos cuotas nuevas de 25.000, y el total siguió en 90.000.
- **Calendario:** `month_calendar` arma semanas de lunes a domingo con cada cosa en su fecha real. Un punto rojo marca lo vencido. `upcoming` (la lista) no cambió. En egui se pide con `app.cache.calendar`.
- **Comparar deudas:** `compare_payoffs` solo calcula los pagos que escribe el usuario. No ordena las deudas ni recomienda nada, y el diálogo lleva la nota del simulador. El pago se muestra con `format_money` y el interés con `format_estimate`.
- **Capturas:** egui con `CAUDAL_SHOTS`, en escritorio y móvil, para las cuatro pantallas. Web con `?demo` en el navegador integrado, para las cuatro, sin errores de la app en la consola.
- **Verificación completa:** formato y clippy nativo y WASM sin avisos. Pasan 196 pruebas del workspace, y quedan ignoradas `e2e` y la de rendimiento. Las bibliotecas de Android compilan para x86_64 y arm64-v8a.

## Decisiones

- **Mi parte es lo que sobra:** así el usuario solo escribe la parte de los demás. Si no me incluyo, el redondeo de partes iguales y porcentajes va al último contacto, para no perder ni un peso.
- **Rehacer en vez de editar cuota por cuota:** se repite el formulario de creación con «cuántas cuotas» y «desde cuándo», y un monto opcional por si la renegociación suma intereses. Lo pagado nunca cambia.
- **El calendario no mueve lo vencido a hoy:** en la lista sí, para no olvidarlo. En el mes, cada cosa queda en su día y se marca en rojo.
- **Corrección en la revisión:** si una deuda no termina con el pago escrito, el total de su moneda mostraba «Interés total: 0,00». Ahora muestra solo el pago mensual, porque ese interés no tiene fin.
- **En egui, mes y día elegidos viven en `CaudalApp`** (`calendar_month`, `calendar_day`), igual que el periodo de informes.

## Pendiente

- Probar las cuatro mejoras en un teléfono real (sigue en `LANZAMIENTO.md`).
- Detalle anterior a esta fase: los diálogos web leen los datos al abrirse. Si se abren justo después de guardar, pueden mostrar los datos de un instante antes.
- F13-T04 (configuración de producción) sigue esperando el proyecto de producción.
