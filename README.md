# `ark-ai`

> **Kit portable de IA y conocimiento de supervivencia 100 % offline en Rust, con autodetección de hardware y 0 % dependencias de red en runtime.**

[![CI](https://github.com/JuanIgnacioChiappa/ark-ai/actions/workflows/ci.yml/badge.svg)](.github/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

---

## Propuesta de Valor

Cuando cae la infraestructura eléctrica o de telecomunicaciones, las soluciones de IA basadas en la nube o en contenedores pesados dejan de ser útiles. **`ark-ai`** transforma una memoria USB o SSD externo en una estación autónoma de consulta documental crítica:

- **100 % Offline en Runtime:** Cero conexiones salientes, cero CDNs, cero Google Fonts, cero telemetría. Diseñado para entornos *air-gapped* sobre `127.0.0.1`.
- **Cero Instalación en el Host:** Ejecución portable sin permisos de Administrador, sin modificar el Registro de Windows ni instalar demonios como Docker u Ollama.
- **Autodetección y Degradación Elegante:** Inspecciona CPU, extensiones SIMD (`AVX2`/`AVX-512`), RAM, Vulkan y GPUs NVIDIA al arrancar. Si faltan los binarios del motor o el archivo `.gguf`, no falla: levanta la consola diagnóstica en modo `MissingAssets` indicando exactamente qué artefacto ubicar.
- **Modo Anti-Alucinación Estricto:** Toda consulta al motor inyecta un *system prompt* inmutable que prohíbe inventar dosis o parámetros críticos, exige citas verificables `[Archivo.pdf - pág. X]` y declara explícitamente la ausencia de evidencia.

---

## Inicio Rápido (`v0.1.0`)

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
├── launcher(.exe)                        # Orquestador portable (~2.86 MiB)
├── engines/
│   └── <cuda|vulkan|cpu-avx2|cpu-generic|bitnet>/
│       └── llama-server(.exe)            # Motor portable según el backend seleccionado
└── models/
    ├── tier1-emergency.gguf              # Equipos modestos (< 7.5 GB RAM)
    ├── tier2-standard.gguf               # Equipos estándar (>= 7.5 GB RAM o GPU >= 4 GB)
    └── tier3-high.gguf                   # Workstations (GPU >= 12 GB VRAM o >= 28 GB RAM + AVX2)
```

> Si ejecutás `launcher` sin haber copiado todavía `/engines` o `/models`, la consola web iniciará igualmente en `http://127.0.0.1:8080` mostrando el hardware detectado, el plan recomendado y las rutas exactas esperadas.

---

## Arquitectura del Workspace

```text
ark-ai/
├── core/
│   ├── hw-probe/        # Autodetección offline de CPU, SIMD, RAM, Vulkan y GPU/VRAM
│   ├── tier-selector/   # Selección determinista de backend, tier y flags de llama-server
│   └── rag-engine/      # Motor documental SQLite (FTS5 + vectores) y validación de citas
├── packages/
│   ├── launcher/        # Binario portable zero-install con servidor local axum y UI embebida
│   └── usb-builder/     # Empaquetador de distribución USB y verificador SHA-256 (v0.3.0)
├── plugins/
│   ├── llama-cpp/       # Integración de binarios portables de llama-server
│   └── kiwix/           # Integración de servidor/lector ZIM offline (v0.2.0)
└── docs/
    ├── ROADMAP.md       # Planificación de hitos v0.1.0 -> v1.0.0
    └── IDEAS.md         # Decisiones arquitectónicas y tecnologías descartadas/aprobadas
```

---

## Mediciones Reales — `v0.1.0`

Mediciones empíricas obtenidas el `2026-12-04` con el binario compilado en `--release` (`rustc 1.99.1`, Windows x86_64) ejecutando `launcher.exe --no-browser --port 8089` (promedio sobre 3 corridas consecutivas):

- **Equipo de prueba:** AMD Ryzen 5 5600G (`6` núcleos físicos / `12` lógicos, `AVX2: sí`, `AVX-512: no`, `Vulkan: sí`), **16,174 MB RAM** (`~15.8 GiB`), **NVIDIA GeForce GTX 1650 (`4,096 MB` VRAM)**.
- **Tamaño exacto del binario (`target/release/launcher.exe`):** **`2.86 MiB`** (`3.00 MB` / `3,003,904` bytes), incluyendo interfaz web completa embebida.

| Hardware Probado | Plan Seleccionado (`tier` / `backend`) | Tamaño Binario Release | Arranque hasta `/api/status` HTTP 200 | RAM Idle (Private / Working Set) | Búsqueda FTS5 | Inferencia LLM |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| Ryzen 5 5600G (6C/12T, AVX2) · 16 GB RAM · GTX 1650 (4 GB VRAM) | `Tier2Standard` / `Cuda` (`-t 5 -ngl 22 -c 4096`) | **2.86 MiB** (`3.00 MB`) | **1,023 ms** *(1,014–1,031 ms; incluye `nvidia-smi`)* | **7.58 MiB** / **17.40 MiB** | *Planificado `v0.2.0`* | *Planificado `v0.2.0`* |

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
