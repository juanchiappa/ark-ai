# Hoja de Ruta (`ROADMAP`) — `ark-ai`

Esta hoja de ruta registra la evolución completada de `ark-ai` desde su núcleo de autodetección hasta la versión estable `v1.0.0`, así como las expansiones futuras previstas para `v1.1.0+`.

---

## `v0.1.0` — MVP Core (`hw-probe` + `tier-selector` + `launcher`)

- [x] Inicialización del workspace Rust (`edition = "2024"`, `resolver = "2"`) y gobernanza offline estricta.
- [x] **`core/hw-probe`**: Detección multiplataforma (Windows / Linux) de CPU, extensiones SIMD (`AVX2`, `AVX-512`), runtime Vulkan, memoria RAM total/disponible y GPU/VRAM disponible.
- [x] **`core/tier-selector`**: Motor determinista de clasificación en niveles operativos (`Tier1Emergency`, `Tier2Standard`, `Tier3High`) y backends (`Cuda`, `Vulkan`, `CpuAvx2`, `CpuGeneric`, `BitNet`) garantizando degradación elegante y protección contra OOM.
- [x] **`packages/launcher`**: Ejecutable portable *zero-install* que orquesta el arranque en `127.0.0.1`, sirve consola web 100 % offline embebida, gestiona procesos hijos limpios y degrada a `MissingAssets` cuando faltan modelos o motores.
- [x] Registro de mediciones empíricas reales de tamaño binario, arranque y consumo RAM en `README.md`.

---

## `v0.2.0` — Conocimiento Offline (`RAG` en SQLite FTS5 + Consola Dual)

- [x] **`core/rag-engine`**: Base de datos portable unificada (`knowledge.sqlite`) con SQLite `bundled`, búsqueda léxica `FTS5` tolerante a tildes (`unicode61 remove_diacritics 2`), deduplicación `SHA-256` y extracción PDF página por página (`lopdf`).
- [x] Modo anti-alucinación estricto con formato obligatorio `[Archivo.pdf - pág. X]`, inyección de contexto verificado en `/api/chat` (`sources`) y declaración explícita cuando no hay evidencia en manuales locales.
- [x] Endpoint `GET /api/search` 100 % independiente de `llama-server` (funcional sin GPU ni LLM).
- [x] Consola web dual 100 % libre de CDNs/Google Fonts con pestañas **Búsqueda Instantánea (Sin IA)** y **Chat con Biblioteca (RAG)**.
- [x] Registro de mediciones empíricas reales de `v0.2.0` (binario, RAM con DB y latencia FTS5) en `README.md`.

---

## `v0.3.0` — Distribución Confiable (`usb-builder` con SHA-256)

- [x] **`packages/usb-builder`**: CLI de empaquetado (`index`, `pack`, `verify`) que ingesta `biblioteca/` hacia `rag/knowledge.sqlite`, genera scripts plug-and-play (`INICIAR_WINDOWS.bat` e `iniciar_linux.sh`) y estructura binarios, modelos `.gguf` y activos listos para copiar a USB/SSD externo (`docs/manifest.example.toml`).
- [x] Generación y verificación automática de manifiestos `CHECKSUMS.sha256` y sonda de integridad SQLite para detectar corrupción en memorias flash degradadas antes y durante el uso en campo.

---

## `v1.0.0` — Lanzamiento Oficial Estable *(Listo para Tag)*

**Objetivo:** Primera versión de producción auditada para resiliencia civil, expediciones, zonas rurales y contingencias de infraestructura.

- [x] Pipeline automatizado de Releases multiplataforma en GitHub Actions (`.github/workflows/release.yml` con artefactos Linux/Windows y `SHA256SUMS.txt`).
- [x] Estabilidad congelada del formato de paquete USB y esquema SQLite (`SCHEMA_VERSION = 1` con `PRAGMA user_version = 1`).
- [x] Soporte para medios físicos en modo **Solo Lectura** (`SQLITE_OPEN_READ_ONLY` en `launcher` y `usb-builder verify`).
- [x] Auditoría de producción (0 `.unwrap()` / `.expect()` / `panic!` en código no-test), avisos de licencias (`THIRD_PARTY_NOTICES.md`) y documento de entrega arquitectónica (`docs/HANDOFF.md`).
- [ ] **Último check manual previo al tag `v1.0.0`:** Prueba operativa en entorno físico *air-gapped* (red desconectada y cuenta sin permisos de administrador) siguiendo el protocolo de [`docs/HANDOFF.md`](HANDOFF.md).

---

## `v1.1.0+` — Expansiones Futuras Planificadas

- [ ] Búsqueda híbrida semántica + léxica integrando `sqlite-vec` (`SCHEMA_VERSION = 2`).
- [ ] **`plugins/kiwix`**: Integración portable de `kiwix-serve` para consulta offline de enciclopedias `.zim` (Wikipedia médica, manuales técnicos).
- [ ] Detección extendida de VRAM para GPUs AMD e Intel mediante DXGI (Windows) y `sysfs` (Linux).
- [ ] Visor local directo de archivos PDF crudos en la página citada (`#page=X`) e interfaz TUI opcional en terminal.
