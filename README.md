# `ark-ai`

> **Kit portable de IA y conocimiento de supervivencia 100 % offline en Rust, con autodetección de hardware y 0 % dependencias de red en runtime.**

[![CI](https://github.com/JuanIgnacioChiappa/ark-ai/actions/workflows/ci.yml/badge.svg)](.github/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

---

## Propuesta de Valor

Cuando cae la infraestructura eléctrica o de telecomunicaciones, las soluciones de IA basadas en la nube o en contenedores pesados dejan de ser útiles. **`ark-ai`** transforma una memoria USB o SSD externo en una estación autónoma de consulta documental crítica:

- **100 % Offline en Runtime:** Cero conexiones salientes, cero CDNs, cero Google Fonts, cero telemetría. Diseñado para entornos *air-gapped* sobre `127.0.0.1`.
- **Cero Instalación en el Host:** Ejecución portable sin permisos de Administrador, sin modificar el Registro de Windows ni depender de `sqlite3.dll` / `libsqlite3.so` externas (`rusqlite` compilado en modo `bundled`).
- **Degradación Elegante Real (Con o Sin IA):**
  - **Búsqueda Instantánea (Sin IA):** Búsqueda léxica **SQLite FTS5** tolerante a tildes en español (`~1.14 ms` de latencia) que funciona siempre que exista `knowledge.sqlite`, incluso sin GPU ni modelo `.gguf`.
  - **Chat con Biblioteca (RAG):** Si están presentes `llama-server` y el modelo `.gguf` recomendado para el hardware detectado, inyecta evidencia verificada y exige citas exactas `[Archivo.pdf - pág. X]`.

---

## Inicio Rápido (`v0.2.0`)

### Ejecutar desde código fuente

```bash
# Compilar y lanzar en modo release (abre automáticamente http://127.0.0.1:8080)
cargo run --release -p launcher

# Opciones para pruebas locales o entornos sin navegador gráfico
cargo run --release -p launcher -- --no-browser --port 8089
```

### Estructura portable esperada junto al ejecutable

`launcher` resuelve todas sus rutas de forma relativa al directorio donde reside el binario (`launcher.exe` en Windows o `launcher` en Linux), permitiendo ejecutarlo desde cualquier unidad USB extraíble:

```text
<directorio-usb>/
├── launcher(.exe)                        # Orquestador portable + SQLite FTS5 embebido (~4.58 MiB)
├── rag/
│   └── knowledge.sqlite                  # Índice documental unificado SQLite + FTS5
├── biblioteca/                           # Manuales fuente crudos (.pdf, .md, .txt)
│   ├── salud/
│   └── energia/
├── engines/
│   └── <cuda|vulkan|cpu-avx2|cpu-generic|bitnet>/
│       └── llama-server(.exe)            # Motor portable según el backend seleccionado
└── models/
    ├── tier1-emergency.gguf              # Equipos modestos (< 7.5 GB RAM)
    ├── tier2-standard.gguf               # Equipos estándar (>= 7.5 GB RAM o GPU >= 4 GB)
    └── tier3-high.gguf                   # Workstations (GPU >= 12 GB VRAM o >= 28 GB RAM + AVX2)
```

> Si ejecutás `launcher` sin haber copiado `/engines` o `/models`, la pestaña **Búsqueda Instantánea (Sin IA)** continuará operativa sobre `/rag/knowledge.sqlite` y el panel superior indicará las rutas exactas faltantes (`MissingAssets` / `MissingDb`).

---

## Arquitectura del Workspace

```text
ark-ai/
├── core/
│   ├── hw-probe/        # Autodetección offline de CPU, SIMD, RAM, Vulkan y GPU/VRAM
│   ├── tier-selector/   # Selección determinista de backend, tier y flags de llama-server
│   └── rag-engine/      # Indexador/buscador SQLite FTS5 bundled (PDF/MD/TXT, SHA-256 y citas)
├── packages/
│   ├── launcher/        # Servidor local axum (/api/status, /api/search, /api/chat) + UI dual
│   └── usb-builder/     # Empaquetador de distribución USB y verificador SHA-256 (v0.3.0)
├── plugins/
│   ├── llama-cpp/       # Integración de binarios portables de llama-server
│   └── kiwix/           # Integración opcional de servidor/lector ZIM offline (v0.3.0)
└── docs/
    ├── ROADMAP.md       # Planificación de hitos v0.1.0 -> v1.0.0
    └── IDEAS.md         # Decisiones arquitectónicas y tecnologías descartadas/aprobadas
```

---

## Mediciones Reales — `v0.2.0`

Mediciones empíricas obtenidas el `2026-12-06` con `target/release/launcher.exe` (`rustc 1.99.1`, Windows x86_64) ejecutando `launcher.exe --no-browser --port 8089` con una base `rag/knowledge.sqlite` activa (`25` documentos / `109` chunks indexados):

- **Equipo de prueba:** AMD Ryzen 5 5600G (`6` núcleos físicos / `12` lógicos, `AVX2: sí`, `AVX-512: no`, `Vulkan: sí`), **16,174 MB RAM**, **NVIDIA GeForce GTX 1650 (`4,096 MB` VRAM)**.
- **Tamaño exacto del binario (`target/release/launcher.exe`):** **`4.58 MiB`** (`4.80 MB` / `4,804,096` bytes), con SQLite + FTS5 (`bundled`), extractor PDF (`lopdf`), SHA-256 y UI web dual compilados estáticamente.
- **Latencia HTTP + SQLite FTS5 (`GET /api/search?q=potabilizacion%20agua&limit=6`):** **`1.14 ms`** promedio sobre 3 corridas (`2.18 ms` primera consulta en frío, `0.71 ms` segunda, `0.52 ms` tercera; incluye deserialización JSON y ranking `BM25` sin tildes devolviendo `[OMS_Agua_Emergencias.pdf - pág. 14]`).

| Versión | Hardware Probado | Tamaño Binario Release | Arranque a `/api/status` HTTP 200 | RAM Idle (Private / Working Set) | Latencia `GET /api/search` (FTS5) | Estado RAG |
| :---: | :--- | :---: | :---: | :---: | :---: | :---: |
| **`v0.2.0`** | Ryzen 5 5600G · 16 GB RAM · GTX 1650 (4 GB) | **4.58 MiB** (`4.80 MB`) | **1,196 ms** *(con apertura SQLite + `nvidia-smi`)* | **7.81 MiB** / **21.27 MiB** *(con DB cargada)* | **1.14 ms** *(2.18 / 0.71 / 0.52 ms)* | `Ready` (`FTS5` + citas activas) |
| `v0.1.0` | Ryzen 5 5600G · 16 GB RAM · GTX 1650 (4 GB) | 2.86 MiB (`3.00 MB`) | 1,023 ms *(incluye `nvidia-smi`)* | 7.58 MiB / 17.40 MiB | N/A | N/A |

---

## Verificación de Calidad (Desarrollo)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Documentación Adicional

- [Hoja de Ruta (`docs/ROADMAP.md`)](docs/ROADMAP.md)
- [Decisiones de Diseño (`docs/IDEAS.md`)](docs/IDEAS.md)
- [Registro de Cambios (`CHANGELOG.md`)](CHANGELOG.md)
- [Gobernanza y Reglas del Proyecto (`AGENTS.md`)](AGENTS.md)
- [Política Offline y Anti-Alucinación (`.agents/rules/00-offline-strict.md`)](.agents/rules/00-offline-strict.md)
- [Guía de Contribución (`CONTRIBUTING.md`)](CONTRIBUTING.md)
- [Política de Seguridad (`SECURITY.md`)](SECURITY.md)

## Licencia

Distribuido bajo la licencia **Apache License 2.0**. Consultá [`LICENSE`](LICENSE) y [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) para más detalles.
