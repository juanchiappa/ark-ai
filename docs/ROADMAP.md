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

## `v0.2.0` — Conocimiento Offline (`RAG` en SQLite FTS5/vec + `Kiwix`)

**Objetivo:** Habilitar búsqueda instantánea de manuales crudos, enciclopedias ZIM e inferencia RAG estrictamente anclada en fuentes verificadas.

- [ ] **`core/rag-engine`**: Base de datos unificada en un único archivo SQLite combinando búsqueda léxica `FTS5` (siempre activa, incluso sin GPU/LLM) y búsqueda vectorial (`sqlite-vec`).
- [ ] Modo anti-alucinación estricto con formato obligatorio `[Archivo.pdf - pág. X]` y declaración explícita cuando un dato crítico no figura en los manuales.
- [ ] **`plugins/llama-cpp`**: Supervisión portable de `llama-server` sobre loopback local según el tier seleccionado.
- [ ] **`plugins/kiwix`**: Integración de `kiwix-serve` portable para consulta offline de archivos `.zim` (Wikipedia médica, manuales técnicos, mapas básicos).
- [ ] Visor local ligero (100 % libre de CDNs/Google Fonts) con apertura directa del PDF fuente en la página citada.

---

## `v0.3.0` — Distribución Confiable (`usb-builder` con SHA-256 + Pruebas Air-Gapped)

**Objetivo:** Automatizar el armado reproducible de memorias USB auto-contenidas y validar su integridad criptográfica y operativa en aislamiento físico total.

- [ ] **`packages/usb-builder`**: CLI de empaquetado que estructura binarios, modelos `.gguf`, índices `.sqlite`, biblioteca documental y `.zim` listos para copiar a USB/SSD externo.
- [ ] Generación y verificación automática de manifiestos `SHA-256` para detectar corrupción en memorias flash degradadas antes y durante el uso en campo.
- [ ] Batería de pruebas automatizadas y manuales en entornos *air-gapped* reales (interfaz de red físicamente desconectada, cuentas de usuario estándar sin permisos de administrador, sistemas limpios en frío).

---

## `v1.0.0` — Lanzamiento Oficial Estable

**Objetivo:** Primera versión de producción auditada para resiliencia civil, expediciones, zonas rurales y contingencias de infraestructura.

- [ ] Estabilidad garantizada del formato de paquete USB y esquema SQLite de índices documentales.
- [ ] Soporte multiplataforma pulido en Windows x86_64 y Linux x86_64/ARM64 desde una misma estructura de unidad extraíble.
- [ ] Manual de operador impreso/PDF incluido en la raíz del kit con guía rápida de verificación de integridad y resolución de fallos.
- [ ] Auditoría completa de licencias de terceros, pesos de modelos abiertos y benchmarks consolidados en hardware de gama baja, media y alta.
