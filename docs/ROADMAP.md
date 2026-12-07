# Hoja de Ruta (`ROADMAP`) — `ark-ai`

Esta hoja de ruta define la evolución incremental de `ark-ai` desde su núcleo de autodetección de hardware hasta una distribución USB 100 % verificada y lista para escenarios críticos sin red.

---

## `v0.1.0` — MVP Core (`hw-probe` + `tier-selector` + `launcher`)

**Objetivo:** Establecer los cimientos portables del sistema, detectando con precisión el hardware anfitrión y levantando el entorno adecuado sin requerir instalación ni red.

- [x] Inicialización del workspace Rust (`edition = "2024"`, `resolver = "2"`) y gobernanza offline estricta.
- [x] **`core/hw-probe`**: Detección multiplataforma (Windows / Linux) de CPU, extensiones SIMD (`AVX2`, `AVX-512`), runtime Vulkan, memoria RAM total/disponible y GPU/VRAM disponible.
- [x] **`core/tier-selector`**: Motor determinista de clasificación en niveles operativos (`Tier1Emergency`, `Tier2Standard`, `Tier3High`) y backends (`Cuda`, `Vulkan`, `CpuAvx2`, `CpuGeneric`, `BitNet`) garantizando degradación elegante y protección contra OOM.
- [x] **`packages/launcher`**: Ejecutable portable *zero-install* que orquesta el arranque en `127.0.0.1`, sirve consola web 100 % offline embebida, gestiona procesos hijos limpios y degrada a `MissingAssets` cuando faltan modelos o motores.
- [x] Registro de mediciones empíricas reales de tamaño binario, arranque y consumo RAM en `README.md`.

---

## `v0.2.0` — Conocimiento Offline (`RAG` en SQLite FTS5 + Consola Dual)

**Objetivo:** Habilitar búsqueda instantánea de manuales crudos (`.pdf`, `.md`, `.txt`) sin requerir IA e inferencia RAG estrictamente anclada en fuentes verificadas.

- [x] **`core/rag-engine`**: Base de datos portable unificada (`knowledge.sqlite`) con SQLite `bundled`, búsqueda léxica `FTS5` tolerante a tildes (`unicode61 remove_diacritics 2`), deduplicación `SHA-256` y extracción PDF página por página (`lopdf`).
- [x] Modo anti-alucinación estricto con formato obligatorio `[Archivo.pdf - pág. X]`, inyección de contexto verificado en `/api/chat` (`sources`) y declaración explícita cuando no hay evidencia en manuales locales.
- [x] Endpoint `GET /api/search` 100 % independiente de `llama-server` (funcional sin GPU ni LLM).
- [x] Consola web dual 100 % libre de CDNs/Google Fonts con pestañas **Búsqueda Instantánea (Sin IA)** y **Chat con Biblioteca (RAG)**.
- [x] Registro de mediciones empíricas reales de `v0.2.0` (binario, RAM con DB y latencia FTS5) en `README.md`.

---

## `v0.3.0` — Distribución Confiable (`usb-builder` con SHA-256 + Kiwix Opcional + Pruebas Air-Gapped)

**Objetivo:** Automatizar el armado reproducible de memorias USB auto-contenidas (indexando `biblioteca/` en `knowledge.sqlite`) y validar su integridad criptográfica y operativa en aislamiento físico total.

- [x] **`packages/usb-builder`**: CLI de empaquetado (`index`, `pack`, `verify`) que ingesta `biblioteca/` hacia `rag/knowledge.sqlite`, genera scripts plug-and-play (`INICIAR_WINDOWS.bat` e `iniciar_linux.sh`) y estructura binarios, modelos `.gguf` y activos listos para copiar a USB/SSD externo (`docs/manifest.example.toml`).
- [x] Generación y verificación automática de manifiestos `CHECKSUMS.sha256` y sonda de integridad SQLite para detectar corrupción en memorias flash degradadas antes y durante el uso en campo.
- [ ] **`plugins/kiwix` *(opcional)***: Integración portable de `kiwix-serve` para consulta offline de enciclopedias `.zim` (Wikipedia médica, manuales técnicos).
- [ ] Visor local directo de archivos crudos en `biblioteca/` y batería de pruebas en entornos *air-gapped* reales.

---

## `v1.0.0` — Lanzamiento Oficial Estable

**Objetivo:** Primera versión de producción auditada para resiliencia civil, expediciones, zonas rurales y contingencias de infraestructura.

- [x] Pipeline automatizado de Releases multiplataforma en GitHub Actions (`.github/workflows/release.yml` con artefactos Linux/Windows y `SHA256SUMS.txt`).
- [ ] Estabilidad garantizada del formato de paquete USB y esquema SQLite de índices documentales (incluyendo evaluación opcional de búsqueda híbrida vectorial).
- [ ] Soporte multiplataforma pulido en Windows x86_64 y Linux x86_64/ARM64 desde una misma estructura de unidad extraíble.
- [ ] Manual de operador impreso/PDF incluido en la raíz del kit con guía rápida de verificación de integridad y resolución de fallos.
- [ ] Auditoría completa de licencias de terceros, pesos de modelos abiertos y benchmarks consolidados en hardware de gama baja, media y alta.
