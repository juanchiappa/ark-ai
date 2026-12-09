# Hoja de Ruta (`ROADMAP`) — `ark-ai`

Esta hoja de ruta registra los hitos completados hasta `v1.0.0` y define la evolución planificada de `ark-ai` desde `v1.1.0` hasta `v1.3.0`, manteniendo siempre las garantías innegociables de **0 % red en runtime**, **cero instalación** y **operación sobre medios de solo lectura**.

---

## `v1.0.0` — Núcleo Portable Estable *(Completado)*

- [x] Workspace Rust (`edition = "2024"`, `resolver = "2"`), gobernanza `00-offline-strict` y auditoría de producción (0 `.unwrap()`/`panic!` fuera de tests).
- [x] **`core/hw-probe`** y **`core/tier-selector`**: Autodetección offline de CPU/SIMD/RAM/Vulkan/NVIDIA y selección determinista con protección anti-OOM.
- [x] **`core/rag-engine`**: Índice unificado `knowledge.sqlite` (`SCHEMA_VERSION = 1`) con SQLite + FTS5 `bundled`, soporte `SQLITE_OPEN_READ_ONLY`, deduplicación `SHA-256` y extracción PDF multipágina (`lopdf`).
- [x] **`packages/launcher`** y **`packages/usb-builder`**: Consola web dual 100 % offline (búsqueda FTS5 sin IA en `~1.14 ms` + chat RAG con citas `[Archivo.pdf - pág. X]`), empaquetador USB con `CHECKSUMS.sha256` y pipeline automático de releases multiplataforma.

---

## `v1.1.0` — Arsenal Multi-Modelo, Streaming y Telemetría *(Completado)*

**Objetivo:** Soportar múltiples modelos cuantizados y abliterados en una misma unidad USB con evaluación automática de hardware, cambio en caliente y telemetría en tiempo real.

- [x] Catálogo multi-modelo abliterado (`catalog.toml` + autodescubrimiento de `*.gguf` en `/models/`).
- [x] Evaluación dinámica de compatibilidad por hardware (`Optimal`, `Partial`, `Incompatible`) recalculando capas GPU (`-ngl`), hilos (`-t`) y contexto (`-c`).
- [x] Hot-swap de motor `llama-server` en caliente (`GET /api/models` y `POST /api/engine/switch`) sin reiniciar `launcher`.
- [x] Perfiles de prompt seleccionables: *Supervivencia / RAG Estricto* (`strict_rag`) y *Asistente Libre / Técnico* (`free_technical`).
- [x] Streaming de tokens mediante Server-Sent Events (SSE) + botón **Detener** generación en vivo.
- [x] Widget de telemetría local en tiempo real (`tokens/s`, `TTFT ms` y RAM libre/total vía `GET /api/telemetry`).
- [x] Soporte de `catalog.toml` (`catalog_path`) y empaquetado multi-modelo validado por `SHA-256` en `packages/usb-builder`.

---

## `v1.2.0` — Estación de Campo Colaborativa (LAN) y Visor Documental *(Planificado)*

**Objetivo:** Permitir que un único equipo anfitrión comparta de forma segura la estación offline con teléfonos/tablets en una red local aislada (sin Internet) y agilizar la inspección visual de manuales.

- [ ] **Modo Servidor LAN:** Flags `--lan`, `--pin <codigo>` y `--no-auth`, generación 100 % offline de código QR en SVG para conexión rápida desde móviles, control de concurrencia de inferencia con `tokio::sync::Semaphore`, interfaz *mobile-first* y scripts plug-and-play LAN.
- [ ] **Citas PDF Clickeables:** Endpoint seguro de solo lectura `GET /api/docs/{*path}` para abrir directamente el PDF citado en la página exacta (`#page=X`).
- [ ] ** Productividad en Campo:** Historial de sesiones persistente en almacenamiento local del navegador, exportación de consultas/respuestas verificadas a Markdown (`.md`) y chips de consultas rápidas de emergencia.

---

## `v1.3.0` — Aceleración Heterogénea y Búsqueda Híbrida *(Futuro)*

**Objetivo:** Expandir la detección nativa de aceleradores gráficos no-NVIDIA, incorporar recuperación semántica vectorial y sumar enciclopedias ZIM.

- [ ] **Detección GPU AMD e Intel (`core/hw-probe`):** Consulta nativa de VRAM dedicada/compartida vía DXGI en Windows y `/sys/class/drm` (`sysfs`) en Linux.
- [ ] **Búsqueda Híbrida (`sqlite-vec`):** Fusión de ranking léxico (`FTS5` BM25) y similitud vectorial local con migración controlada a `SCHEMA_VERSION = 2`.
- [ ] **Integración Opcional de Kiwix (`plugins/kiwix`):** Supervisión portable de `kiwix-serve` para lectura offline de archivos `.zim` (Wikipedia médica, Wikibooks, cartografía básica).
