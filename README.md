# Caudal

Finanzas personales para **Windows, Android y web**, escritas en Rust. Registra cuentas, movimientos, deudas, presupuestos, metas e inversiones. Funciona sin internet y sincroniza cuando vuelve la conexión.

**Gratis, sin anuncios y sin planes de pago.** Caudal usa solo servicios con plan gratuito, y así seguirá.

[![CI](https://github.com/malvarezdam/Caudal/actions/workflows/ci.yml/badge.svg)](https://github.com/malvarezdam/Caudal/actions/workflows/ci.yml)
[![Precios](https://github.com/malvarezdam/Caudal/actions/workflows/prices.yml/badge.svg)](https://github.com/malvarezdam/Caudal/actions/workflows/prices.yml)

## Qué hace

- **Movimientos y cuentas:** un movimiento solo exige monto y fecha; todo lo demás es opcional y editable. Lo borrado va a la papelera.
- **Varias monedas:** cada cuenta y activo tiene la suya, y el patrimonio se ve en tu moneda principal.
- **Deudas y gastos compartidos:**
  - A quién le debes y quién te debe, con cuotas, interés opcional y pagos parciales.
  - Gastos compartidos en partes iguales, por montos o por porcentajes.
  - Rehacer las cuotas pendientes conservando lo ya pagado.
  - Comparar varias deudas con los pagos que tú escribes (solo calcula; no recomienda).
- **Periódicos:** arriendo, sueldo o suscripciones, que aparecen solos sin duplicarse entre dispositivos, y un calendario del mes con lo que vence cada día.
- **Informes, presupuestos y metas:** gráficos por mes o año, arrastre de sobrante y proyección de ahorro.
- **Inversiones:**
  - Acciones, ETF y criptos, o cualquier activo con precio manual.
  - Costo promedio, ganancia realizada y no realizada.
  - Precios de criptos y tipos de cambio actualizados solos dos veces al día, y alertas de precio.
- **Copia completa, CSV y comprobantes:** exporta y restaura todo, importa la cartola del banco y adjunta fotos o PDF a cada movimiento.
- **Reglas y plantillas:** categoría sugerida según la descripción y movimientos frecuentes con un toque.
- **Privacidad:** PIN por dispositivo y modo privado que oculta los montos.
- **Tus datos son tuyos:** tú decides cómo registrar tu dinero, puedes exportarlo todo y eliminar tu cuenta. La app registra y muestra; **no da recomendaciones de inversión** ni ejecuta pagos u operaciones.

## Instalar

| Plataforma | Cómo |
|---|---|
| Web | [malvarezdam.github.io/Caudal](https://malvarezdam.github.io/Caudal/), instalable como app desde el navegador |
| Windows | Instalador `.exe` en [Releases](https://github.com/malvarezdam/Caudal/releases). No está firmado: en el aviso de SmartScreen, **Más información → Ejecutar de todas formas** |
| Android | APK en [Releases](https://github.com/malvarezdam/Caudal/releases). Hay que permitir «instalar apps desconocidas» |

No hay versión en Google Play ni instalador firmado, porque ambos cuestan dinero.

## Cómo está hecho

| Parte | Tecnología |
|---|---|
| Windows y Android | [egui](https://github.com/emilk/egui) / eframe |
| Web | [Leptos](https://leptos.dev) en WASM, instalable como PWA |
| Datos | Supabase (plan gratuito): Postgres con RLS en todas las tablas, Auth y Storage |
| Offline | SQLite en nativo e IndexedDB en web, con cola de salida; gana el último cambio por registro |
| Precios | Worker en GitHub Actions: CoinGecko (criptos), Frankfurter (divisas) y EODHD (acciones, solo para el dueño por la licencia de su plan gratuito) |
| Publicación | GitHub Actions: Release con instalador y APK, web en GitHub Pages y copia semanal cifrada de la base |

```
crates/core          Dominio y cálculos puros (dinero con rust_decimal, nunca f64)
crates/sync          Motor de sincronización con relojes lógicos híbridos
crates/supabase      Cliente propio de Auth, PostgREST y Storage
crates/store-*       Almacén local: SQLite e IndexedDB
crates/app-state     Casos de uso y vistas compartidas por ambas interfaces
apps/native          Interfaz egui (Windows y Android)
apps/web             Interfaz Leptos
apps/price-worker    Actualización de precios y tipos de cambio
supabase/            Migraciones SQL y prueba de seguridad entre usuarios (rls.sql)
```

## Desarrollo

```bash
cargo test --workspace
cargo run -p caudal-native               # Windows; con CAUDAL_DEMO=1, datos de ejemplo
cd apps/web && trunk serve --port 8088   # web; abrir con ?demo para datos de ejemplo
```

Android, publicación, copias y restauración tienen sus pasos en [AGENTS.md](AGENTS.md), [docs/PUBLICAR.md](docs/PUBLICAR.md) y [docs/RESTAURAR.md](docs/RESTAURAR.md).

El plan del proyecto está en [docs/ROADMAP.md](docs/ROADMAP.md), y el detalle de cada fase en `docs/FASE-*.md`. Las reglas para agentes de código (Claude Code, Antigravity) están en [AGENTS.md](AGENTS.md); el reparto de tareas entre ellos, en `.orquesta/`.

## Estado

**Versión 1.0.** Las fases 0 a 14 están implementadas. Falta lo que solo puede hacer el dueño del proyecto antes de abrir el registro: probar en un teléfono real, configurar el correo de Supabase y completar los ensayos. La lista está en [docs/LANZAMIENTO.md](docs/LANZAMIENTO.md).
