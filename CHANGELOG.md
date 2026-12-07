# Registro de Cambios (`CHANGELOG`)

Todos los cambios relevantes de `ark-ai` se documentan en este archivo.

El formato se basa en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/), y este proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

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
