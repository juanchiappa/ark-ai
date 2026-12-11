# Registro de Cambios (`CHANGELOG`)

Todos los cambios relevantes de `ark-ai` se documentan en este archivo.

El formato se basa en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/), y este proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

## [1.2.0] - 2026-12-10

### Added
- **Modo Servidor LAN 100 % Offline (`packages/launcher`):** Flags opt-in `--lan` (bindea `axum` a `0.0.0.0:<port>` manteniendo `llama-server` estrictamente aislado en `127.0.0.1:8081`), `--pin <codigo>` (o PIN aleatorio uniforme de 6 dígitos generado en arranque con `getrandom`) y `--no-auth`, detección de IPv4 LAN mediante consulta de ruteo UDP sin tráfico externo (`detect_lan_ipv4`) y generación de código QR en SVG 100 % offline (`qrcode`, `GET /api/lan-info`).
- **Autenticación por PIN y Cola de Inferencia (`packages/launcher`):** Middleware `lan_pin_auth_middleware` basado en `ConnectInfo<SocketAddr>` (acceso directo para el host en loopback `127.0.0.1`/`::1` y sesión `HttpOnly` en tiempo constante vía `POST /api/auth/pin` para dispositivos móviles en LAN) junto a serialización de inferencia con `tokio::sync::Semaphore` (1 permiso + evento SSE `queue` con posición en espera).
- **Visor Documental y Citas PDF Clickeables (`GET /api/docs/{*path}`):** Endpoint seguro de solo lectura confinado a `<base_dir>/biblioteca/` mediante validación sintáctica y `std::fs::canonicalize` anti-*path traversal*, sirviendo `.pdf`, `.md` y `.txt` con `Content-Disposition: inline` para abrir los manuales citados directamente en la página exacta (`#page=X`).
- **Productividad en Campo y UI Mobile-First (`packages/launcher/assets/index.html`):** Favicon SVG geométrico inline + `GET /favicon.ico` (0 % `404`), 5 chips de acceso rápido de emergencia a 1 clic sobre FTS5, persistencia automática de conversación en `localStorage` (apta para USBs en solo lectura), botón **Exportar `.md`** (`ark-ai-sesion-YYYYMMDD-HHMM.md`) y diseño responsive `@media (max-width: 768px)` para celulares y tablets.
- **Scripts Plug-and-Play LAN (`packages/usb-builder`):** Generación automática de `INICIAR_SERVIDOR_LAN_WINDOWS.bat` (`CRLF`) e `iniciar_servidor_lan_linux.sh` (`LF` + `+x`) incluidos en `CHECKSUMS.sha256`.

## [1.1.0] - 2026-12-08

### Added
- **Catálogo Multi-Modelo y Evaluación Dinámica (`core/tier-selector`):** Soporte para `<usb>/models/catalog.toml` combinado con autodescubrimiento de archivos `*.gguf` en disco (detectando automáticamente modelos `abliterated`), evaluando compatibilidad frente al host (`Optimal`, `Partial` con offload híbrido anti-OOM o `Incompatible`) y plantilla `docs/catalog.example.toml`.
- **Hot-Swap de Motor y Perfiles de Prompt (`packages/launcher`):** Nuevos endpoints `GET /api/models` y `POST /api/engine/switch` (con protección anti-*path traversal*) para cambiar el modelo `.gguf` y su backend en caliente sin reiniciar `launcher`, además del selector de `prompt_profile` (`strict_rag` anti-alucinación vs. `free_technical` para modelos abliterados).
- **Streaming SSE en Vivo y Botón Detener (`POST /api/chat/stream`):** Transmisión incremental de eventos `sources`, `token`, `done` (`tokens`, `ttft_ms`, `elapsed_ms`, `tok_per_sec`) y `error`, abortando de inmediato la conexión TCP contra `llama-server` cuando el operador presiona **Detener** (`AbortController`), manteniendo intacto `POST /api/chat`.
- **Telemetría Instantánea (`GET /api/telemetry` y `hw_probe::probe_memory_fast`):** Consulta sub-milisegundo de RAM libre/total (sin invocar `nvidia-smi`) integrada en la barra superior de telemetría en vivo de la UI web offline.
- **Empaquetado de `catalog.toml` en `packages/usb-builder`:** Nuevo campo opcional `catalog_path` en `manifest.toml` con validación de sintaxis TOML previa, copia automática a `<dest_dir>/models/catalog.toml` e inclusión en `CHECKSUMS.sha256`.

## [1.0.0] - 2026-12-07

### Added
- **Congelación de Esquema SQLite (`SCHEMA_VERSION = 1`):** `core/rag-engine` fija y valida `PRAGMA user_version = 1` en `knowledge.sqlite`, rechazando con mensajes claros bases con versiones incompatibles para proteger la integridad en despliegues de largo plazo.
- **Soporte para Medios USB Protegidos contra Escritura (`open_read_only`):** Nueva API `KnowledgeBase::open_read_only` basada en `SQLITE_OPEN_READ_ONLY` adoptada por `packages/launcher` y `packages/usb-builder verify`, permitiendo operar desde pendrives o tarjetas SD en modo físico de solo lectura sin intentar migraciones ni escrituras en el medio.
- **Documento de Entrega Arquitectónica (`docs/HANDOFF.md`):** Guía integral de arquitectura congelada en `v1.0.0`, contratos SQLite/HTTP/USB, protocolo de verificación *air-gapped*, disparo de releases y hoja de evolución para `v1.1.0+`.

### Changed
- **Estabilización General `v1.0.0`:** Auditoría de producción completada en los 5 crates del workspace confirmando 0 llamadas a `.unwrap()`, `.expect()` o `panic!` en código no-test y actualización de documentación oficial (`README.md`, `docs/ROADMAP.md`).

## [0.3.0] - 2026-12-07

### Added
- **`packages/usb-builder` (`2.98 MiB` en `--release`):** CLI autónomo con subcomandos `index`, `pack` y `verify` para ensamblar distribuciones USB 100 % offline, validando artefactos fuente por `SHA-256` en streaming (`64 KiB`), indexando `biblioteca/` hacia `rag/knowledge.sqlite`, generando scripts plug-and-play (`INICIAR_WINDOWS.bat` con `CRLF` e `iniciar_linux.sh` con `LF` + `+x`) y emitiendo/verificando `CHECKSUMS.sha256` junto a una sonda de integridad SQLite FTS5.
- **Plantilla de Manifiesto (`docs/manifest.example.toml`):** Configuración de referencia documentada para armar kits USB personalizados con motores `llama-server` y modelos `.gguf`.
- **Pipeline Automático de Releases (`.github/workflows/release.yml`):** Construcción multiplataforma al publicar tags `v*` generando `ark-ai-<tag>-windows-x86_64.zip`, `ark-ai-<tag>-linux-x86_64.tar.gz` y `SHA256SUMS.txt` publicados automáticamente en GitHub Releases (más actualización a `actions/checkout@v5` en CI).
- **Mediciones empíricas `v0.3.0`:** Registro en `README.md` del tamaño exacto del binario `usb-builder` (`2.98 MiB` / `3.12 MB`).

## [0.2.0] - 2026-12-06

### Added
- **`core/rag-engine`:** Motor documental 100 % offline sobre `rusqlite` (`bundled`, cero dependencia de `sqlite3.dll`/`libsqlite3.so` del host) con índice virtual `FTS5` (`unicode61 remove_diacritics 2` para búsquedas en español con o sin tildes), deduplicación incremental por `SHA-256`, ingesta recursiva de `.pdf` (página por página vía `lopdf`), `.md` y `.txt`, sanitización de consultas FTS5 y formateador `format_rag_context` con citas estrictas `[Archivo.pdf - pág. X]`.
- **Búsqueda sin IA (`GET /api/search`):** Nuevo endpoint en `packages/launcher` que ejecuta búsquedas `BM25` sobre `<base_dir>/rag/knowledge.sqlite` en `~1.14 ms` de forma completamente independiente de `llama-server` (operativo incluso en estado `MissingAssets`).
- **Chat con Biblioteca RAG (`POST /api/chat` y `GET /api/status`):** Exposición de `rag_status` (`Ready` | `MissingDb`), soporte de `use_rag` (activo por defecto) inyectando los fragmentos recuperados en el *system prompt* anti-alucinación y devolución del arreglo `sources` con las citas exactas empleadas.
- **Consola Web Dual 100 % Offline (`assets/index.html`):** Interfaz actualizada (0 % CDNs / Google Fonts) con tarjeta diagnóstica de biblioteca SQLite y pestañas **Búsqueda Instantánea (Sin IA)** y **Chat con Biblioteca (RAG)** con chips verificables de fuentes.
- **Mediciones empíricas `v0.2.0`:** Registro en `README.md` de tamaño binario (`4.58 MiB`), RAM en reposo con `knowledge.sqlite` activa (`7.81 MiB` Private / `21.27 MiB` Working Set) y latencia `GET /api/search` (`1.14 ms` promedio).

## [0.1.0] - 2026-12-04

### Added
- **Workspace y Gobernanza (`ark-ai`):** Inicialización del workspace Rust (`edition = "2024"`, `resolver = "2"`), reglas innegociables en `AGENTS.md` / `CLAUDE.md`, política `.agents/rules/00-offline-strict.md` y CI multiplataforma (`ubuntu-latest` + `windows-latest`).
- **`core/hw-probe`:** Autodetección 100 % offline de RAM total y disponible, núcleos físicos/lógicos (`sysinfo`), extensiones CPU SIMD (`AVX2`, `AVX-512`), runtime Vulkan local y GPUs NVIDIA mediante `nvidia-smi` con parser puro testeable sin GPU.
- **`core/tier-selector`:** Motor determinista `select_execution_plan` que clasifica el host en `Tier1Emergency`, `Tier2Standard` o `Tier3High` sobre backends `Cuda`, `Vulkan`, `CpuAvx2`, `CpuGeneric` o `BitNet`, aplicando offload parcial seguro en GPUs de 4 GB VRAM y generando argumentos `llama-server` restringidos a `127.0.0.1`.
- **`packages/launcher`:** Orquestador portable *zero-install* (`2.86 MiB` en `--release`) con resolución de rutas relativas al ejecutable, supervisión y cierre limpio (`Ctrl+C`) del subproceso `llama-server`, servidor local `axum` (`GET /`, `GET /api/status`, `POST /api/chat` con *system prompt* anti-alucinación), consola web oscura 100 % embebida (0 % CDNs / Google Fonts) y degradación elegante (`MissingAssets`).
- **Mediciones empíricas `v0.1.0`:** Documentación en `README.md` de peso binario, tiempo de arranque en frío hasta HTTP 200 y consumo de memoria RAM en reposo sobre hardware real.
