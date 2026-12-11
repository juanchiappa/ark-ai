# `ark-ai` (`v1.2.0`)

> **Kit portable de IA y conocimiento de supervivencia 100 % offline en Rust, con autodetección de hardware, arsenal multi-modelo con hot-swap, Modo Servidor LAN con QR offline, operación sobre medios de solo lectura y 0 % dependencias de red en runtime.**

[![CI](https://github.com/JuanIgnacioChiappa/ark-ai/actions/workflows/ci.yml/badge.svg)](.github/workflows/ci.yml)
[![Release](https://github.com/JuanIgnacioChiappa/ark-ai/actions/workflows/release.yml/badge.svg)](.github/workflows/release.yml)
[![Version: 1.2.0](https://img.shields.io/badge/version-1.2.0-success.svg)](CHANGELOG.md)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

---

## Propuesta de Valor

Cuando cae la infraestructura eléctrica o de telecomunicaciones, las soluciones de IA basadas en la nube o en contenedores pesados dejan de ser útiles. **`ark-ai`** transforma una memoria USB, tarjeta SD o SSD externo en una estación autónoma de consulta documental crítica:

- **100 % Offline en Runtime:** Cero conexiones salientes, cero CDNs, cero Google Fonts, cero telemetría. Diseñado para entornos *air-gapped* sobre `127.0.0.1`.
- **Cero Instalación en el Host:** Ejecución portable sin permisos de Administrador, sin modificar el Registro de Windows ni depender de `sqlite3.dll` / `libsqlite3.so` externas (`rusqlite` compilado estáticamente en modo `bundled`).
- **Arsenal Multi-Modelo Abliterado con Hot-Swap (`v1.1.0`):** Escanea `models/catalog.toml` y cualquier `*.gguf` presente en el USB, evalúa automáticamente su compatibilidad frente al hardware actual (`Optimal`, `Partial` con offload híbrido anti-OOM o `Incompatible`) y permite cambiar de modelo y perfil de prompt (*Supervivencia / RAG Estricto* vs. *Asistente Libre / Técnico*) en caliente sin reiniciar `launcher`.
- **Streaming SSE en Vivo y Telemetría Instantánea (`v1.1.0`):** Transmisión de tokens en tiempo real con botón **Detener** (`AbortController`) que corta al instante el cómputo en `llama-server`, más telemetría en vivo de `tokens/s`, `TTFT (ms)` y RAM libre.
- **Modo Servidor LAN Colaborativo y Visor PDF (`v1.2.0`):** Con `--lan`, comparte la estación con teléfonos y tablets en la misma red local sin Internet mediante código **QR en SVG 100 % offline**, protección por PIN de 6 dígitos (manteniendo `llama-server` aislado en `127.0.0.1:8081`), cola de inferencia ordenada (`tokio::sync::Semaphore`), citas PDF clickeables que abren la página exacta (`GET /api/docs/{*path}#page=X`), chips de emergencia a 1 clic y exportación de sesiones a `.md`.
- **Compatible con Medios en Solo Lectura (Write-Protected USB/SD):** `launcher` y `usb-builder verify` abren el índice congelado `knowledge.sqlite` (`SCHEMA_VERSION = 1`) mediante `SQLITE_OPEN_READ_ONLY`, permitiendo operar desde unidades con bloqueo físico contra escritura.
- **Degradación Elegante Real (Con o Sin IA):**
  - **Búsqueda Instantánea (Sin IA):** Búsqueda léxica **SQLite FTS5** tolerante a tildes en español (`~1.14 ms` de latencia) que funciona siempre que exista `knowledge.sqlite`, incluso sin GPU ni modelo `.gguf`.
  - **Chat con Biblioteca (RAG):** Inyecta evidencia local verificada y exige citas exactas `[Archivo.pdf - pág. X]`.

---

## Inicio Rápido (`v1.2.0`)

### Ejecutar el `launcher` desde código fuente

```bash
# Compilar y lanzar en modo aislado local (abre automáticamente http://127.0.0.1:8080)
cargo run --release -p launcher

# Modo Servidor LAN colaborativo (genera PIN de 6 dígitos + QR SVG offline para celulares/tablets)
cargo run --release -p launcher -- --lan

# Opciones para pruebas locales o entornos sin navegador gráfico
cargo run --release -p launcher -- --no-browser --port 8089
```

---

## Armado del USB / SSD Portable (`usb-builder`)

`usb-builder` automatiza la indexación documental, el copiado estructurado de motores, modelos y `catalog.toml`, la creación de scripts plug-and-play y la verificación criptográfica `SHA-256`. Podés partir de las plantillas comentadas en [`docs/manifest.example.toml`](docs/manifest.example.toml) y [`docs/catalog.example.toml`](docs/catalog.example.toml):

```bash
# 1. Indexar únicamente una carpeta de manuales (.pdf, .md, .txt) hacia SQLite FTS5 (esquema v1)
cargo run --release -p usb-builder -- index \
  --biblioteca ./biblioteca \
  --db ./rag/knowledge.sqlite

# 2. Ensamblar una distribución USB completa (incluyendo models/catalog.toml y validando SHA-256)
cargo run --release -p usb-builder -- pack \
  --manifest docs/manifest.example.toml \
  --out ./dist/ark-ai-usb

# 3. Auditar en campo (incluso en USB de solo lectura) que ningún archivo se haya corrompido
cargo run --release -p usb-builder -- verify \
  --dir ./dist/ark-ai-usb
```

### Estructura generada en la unidad USB

```text
<directorio-usb>/
├── launcher(.exe)                        # Orquestador portable + SQLite FTS5 + SSE + LAN (~5.4 MiB)
├── INICIAR_WINDOWS.bat                   # Arranque aislado 127.0.0.1 en Windows (%~dp0launcher.exe)
├── iniciar_linux.sh                      # Arranque aislado 127.0.0.1 en Linux (+x)
├── INICIAR_SERVIDOR_LAN_WINDOWS.bat      # Arranque Modo Servidor LAN + PIN + QR en Windows (--lan)
├── iniciar_servidor_lan_linux.sh         # Arranque Modo Servidor LAN + PIN + QR en Linux (--lan, +x)
├── CHECKSUMS.sha256                      # Manifiesto SHA-256 compatible con usb-builder verify y sha256sum -c
├── rag/
│   └── knowledge.sqlite                  # Índice documental SQLite + FTS5 (SCHEMA_VERSION = 1, read-only ready)
├── biblioteca/                           # Manuales fuente crudos (.pdf, .md, .txt)
│   ├── salud/
│   └── energia/
├── engines/
│   └── <cuda|vulkan|cpu-avx2|cpu-generic|bitnet>/
│       └── llama-server(.exe)            # Motor portable según el backend seleccionado
└── models/
    ├── catalog.toml                      # Metadatos multi-modelo opcionales (familia, abliterated, VRAM/RAM)
    ├── qwen2.5-1.5b-abliterated.gguf     # Tier 1: Equipos modestos
    ├── gemma-2-4b-it-abliterated.gguf    # Tier 2: Equipos estándar / GPUs 4-6 GB VRAM
    └── qwen2.5-14b-abliterated.gguf      # Tier 3: Workstations >= 12 GB VRAM o >= 28 GB RAM + AVX2
```

---

## Arquitectura del Workspace

```text
ark-ai/
├── core/
│   ├── hw-probe/        # Autodetección offline de CPU, SIMD, RAM, Vulkan, GPU y telemetría rápida
│   ├── tier-selector/   # Selección determinista, catálogo multi-modelo y evaluador de compatibilidad
│   └── rag-engine/      # Indexador/buscador SQLite FTS5 bundled (esquema v1, read-only, SHA-256)
├── packages/
│   ├── launcher/        # Servidor axum (/api/status, /api/models, /api/telemetry, /api/chat/stream) + UI
│   └── usb-builder/     # CLI de indexación, empaquetado USB (con catalog.toml) y auditoría SHA-256
├── plugins/
│   ├── llama-cpp/       # Integración de binarios portables de llama-server
│   └── kiwix/           # Espacio reservado para integración opcional ZIM en v1.3.0
└── docs/
    ├── HANDOFF.md            # Arquitectura congelada, release flow y evolución futura
    ├── catalog.example.toml  # Plantilla de catálogo multi-modelo abliterado
    ├── manifest.example.toml # Plantilla declarativa para armar distribuciones USB
    ├── ROADMAP.md            # Hitos v1.0.0 -> v1.3.0
    └── IDEAS.md              # Decisiones arquitectónicas y tecnologías descartadas/aprobadas
```

---

## Mediciones Reales (`v0.1.0` — `v1.2.0`)

Mediciones empíricas obtenidas sobre Windows x86_64 (`rustc 1.99.1`, **AMD Ryzen 5 5600G** `6C/12T` `AVX2`, **16,174 MB RAM**, **NVIDIA GeForce GTX 1650 `4,096 MB` VRAM**):

| Versión | Binarios Release (`launcher` / `usb-builder`) | Arranque `launcher` a HTTP 200 | RAM Idle `launcher` (Private / Working Set) | Latencia `GET /api/search` (FTS5) | Capacidades Clave |
| :---: | :---: | :---: | :---: | :---: | :--- |
| **`v1.2.0`** | **`5.42 MiB`** (`5.69 MB`) / **`3.04 MiB`** (`3.19 MB`) | **1,196 ms** *(con SQLite RO + `nvidia-smi`)* | **7.81 MiB** / **21.27 MiB** *(con DB activa)* | **1.14 ms** *(promedio 3 corridas)* | Modo Servidor LAN (PIN + QR SVG + cola `Semaphore`), visor PDF `#page=X` y exportar `.md` |
| `v1.1.0` | `4.63 MiB` (`4.85 MB`) / `2.98 MiB` (`3.13 MB`) | `1,196 ms` *(con SQLite RO + `nvidia-smi`)* | `7.81 MiB` / `21.27 MiB` *(con DB activa)* | `1.14 ms` *(promedio 3 corridas)* | Catálogo multi-modelo, hot-swap, streaming SSE y telemetría |
| `v1.0.0` | `4.58 MiB` (`4.81 MB`) / `2.98 MiB` (`3.13 MB`) | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` | Esquema SQLite `v1` congelado + soporte USB Read-Only |
| `v0.3.0` | `4.58 MiB` (`4.80 MB`) / `2.98 MiB` (`3.12 MB`) | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` | `usb-builder` (`CHECKSUMS.sha256`) + Release CI |
| `v0.2.0` | `4.58 MiB` (`4.80 MB`) / *(stub)* | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` *(2.18 / 0.71 / 0.52 ms)* | Motor RAG `FTS5` + UI dual sin IA |
| `v0.1.0` | `2.86 MiB` (`3.00 MB`) / *(stub)* | `1,023 ms` | `7.58 MiB` / `17.40 MiB` | N/A | MVP `hw-probe` + `tier-selector` + `launcher` |

---

## Verificación de Calidad (Desarrollo)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Documentación Adicional

- [Documento de Entrega (`docs/HANDOFF.md`)](docs/HANDOFF.md)
- [Plantilla de Catálogo Multi-Modelo (`docs/catalog.example.toml`)](docs/catalog.example.toml)
- [Plantilla de Manifiesto USB (`docs/manifest.example.toml`)](docs/manifest.example.toml)
- [Hoja de Ruta (`docs/ROADMAP.md`)](docs/ROADMAP.md)
- [Decisiones de Diseño (`docs/IDEAS.md`)](docs/IDEAS.md)
- [Registro de Cambios (`CHANGELOG.md`)](CHANGELOG.md)
- [Gobernanza y Reglas del Proyecto (`AGENTS.md`)](AGENTS.md)
- [Política Offline y Anti-Alucinación (`.agents/rules/00-offline-strict.md`)](.agents/rules/00-offline-strict.md)
- [Guía de Contribución (`CONTRIBUTING.md`)](CONTRIBUTING.md)
- [Política de Seguridad (`SECURITY.md`)](SECURITY.md)

## Licencia

Distribuido bajo la licencia **Apache License 2.0**. Consultá [`LICENSE`](LICENSE) y [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) para más detalles.
