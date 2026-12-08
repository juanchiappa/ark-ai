# Documento de Entrega y Arquitectura Congelada (`HANDOFF.md`) — `ark-ai v1.0.0`

Este documento resume el estado técnico consolidado de **`ark-ai`** al alcanzar su versión **`v1.0.0`**, los contratos congelados de producción, el flujo de compilación/lanzamiento y las líneas de evolución sugeridas para `v1.1.0+`.

---

## 1. Resumen Ejecutivo (`v1.0.0`)

`ark-ai` es un kit portable de consulta documental crítica e inteligencia artificial **100 % offline**, desarrollado íntegramente en Rust (`edition = "2024"`).

### Garantías operativas verificadas en `v1.0.0`
1. **Aislamiento total de red (`0 % runtime network`):** Todos los sockets escuchan y consultan exclusivamente en `127.0.0.1`. La interfaz web viaja embebida con `include_str!` sin CDNs, Google Fonts ni telemetría.
2. **Cero instalación y cero librerías externas del host:** SQLite + FTS5 viajan compilados estáticamente (`rusqlite` `bundled`). No requiere permisos de Administrador/`root`, servicios residentes ni claves del Registro de Windows.
3. **Soporte nativo para medios de Solo Lectura (Write-Protected USB/SD):** Tanto `launcher` como `usb-builder verify` abren `knowledge.sqlite` con `SQLITE_OPEN_READ_ONLY`, permitiendo activar el interruptor físico de protección contra escritura del medio extraíble al conectarlo en equipos potencialmente inseguros.
4. **Degradación elegante real:** Si el equipo anfitrión carece de GPU, RAM suficiente o archivos `.gguf`/`llama-server`, el buscador léxico **SQLite FTS5** (`GET /api/search`) sigue respondiendo en `~1.14 ms` con citas exactas `[Archivo.pdf - pág. X]`.
5. **Robustez de producción:** Auditoría completa sobre `core/*` y `packages/*` con **0 llamadas a `.unwrap()`, `.expect()` o `panic!`** en rutas de código de producción.

---

## 2. Arquitectura y Contratos Congelados en `v1.0.0`

### 2.1 Crates del Workspace

| Crate | Tipo | Responsabilidad Principal |
| :--- | :---: | :--- |
| `core/hw-probe` | `lib` | Detección local de RAM total/disponible, núcleos físicos/lógicos, SIMD (`AVX2`, `AVX-512`), runtime Vulkan y GPUs NVIDIA (`nvidia-smi`). |
| `core/tier-selector` | `lib` | Selección determinista de `ExecutionPlan` (`Tier1Emergency`, `Tier2Standard`, `Tier3High`; backends `Cuda`, `Vulkan`, `CpuAvx2`, `CpuGeneric`, `BitNet`) y flags seguros de `llama-server` sobre `127.0.0.1`. |
| `core/rag-engine` | `lib` | Motor documental SQLite + FTS5 (`SCHEMA_VERSION = 1`), ingesta recursiva `.pdf`/`.md`/`.txt` deduplicada por `SHA-256`, apertura `open_read_only` y formateo de citas `[Archivo.pdf - pág. X]`. |
| `packages/launcher` | `bin` | Orquestador portable (`~4.58 MiB`) con servidor HTTP `axum`, supervisión limpia de `llama-server` (`Ctrl+C`) y consola web dual embebida. |
| `packages/usb-builder` | `bin` | Herramienta CLI (`~2.98 MiB`) para indexar manuales (`index`), empaquetar unidades USB (`pack`) y auditar integridad criptográfica/SQLite en campo (`verify`). |

### 2.2 Esquema SQLite Congelado (`SCHEMA_VERSION = 1`)

- **Identificador de versión:** `PRAGMA user_version = 1;` validado estrictamente tanto en `KnowledgeBase::open` como en `KnowledgeBase::open_read_only` (bases con `user_version` distinto son rechazadas explícitamente para prevenir corrupción silenciosa).
- **Tablas:**
  - `documents(id, filename, rel_path UNIQUE, sha256, total_pages)`
  - `chunks(id, doc_id REFERENCES documents(id) ON DELETE CASCADE, page_number, chunk_index, content)`
  - `chunks_fts` (`VIRTUAL TABLE USING fts5` con `content='chunks'`, `content_rowid='id'`, `tokenize = 'unicode61 remove_diacritics 2'` y triggers `chunks_ai`, `chunks_ad`, `chunks_au`).

### 2.3 Estructura Congelada de Unidad USB Portable

```text
<raiz-usb>/
├── launcher(.exe)                        # Orquestador portable zero-install
├── INICIAR_WINDOWS.bat                   # Script plug-and-play Windows (CRLF)
├── iniciar_linux.sh                      # Script plug-and-play Linux (LF, +x)
├── CHECKSUMS.sha256                      # Sumas SHA-256 (<hash>  <ruta/relativa>)
├── rag/
│   └── knowledge.sqlite                  # Base SQLite FTS5 (SCHEMA_VERSION = 1)
├── biblioteca/                           # Manuales originales (.pdf, .md, .txt)
├── engines/
│   └── <cuda|vulkan|cpu-avx2|cpu-generic|bitnet>/
│       └── llama-server(.exe)
└── models/
    └── <tier1-emergency|tier2-standard|tier3-high>.gguf
```

### 2.4 API HTTP Local (`127.0.0.1:<port>`)

- `GET /`: Consola HTML/CSS/JS 100 % offline embebida.
- `GET /api/status`: Devuelve `{ hardware, plan, engine_status, rag_status }`.
- `GET /api/search?q=<texto>&limit=<n>`: Búsqueda FTS5 + BM25 independiente del motor LLM.
- `POST /api/chat`: Recibe `{ messages, use_rag }`, antepone `STRICT_ANTI_HALLUCINATION_PROMPT` + evidencia RAG (`format_rag_context`), consulta `127.0.0.1:8081/v1/chat/completions` y retorna `{ reply, sources, raw }`.

---

## 3. Guía de Compilación, Verificación y Lanzamiento de Releases

### 3.1 Verificación local obligatoria

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p launcher -p usb-builder
```

### 3.2 Checklist manual *Air-Gapped* previo al tag `v1.0.0`

1. Armar un directorio USB con `usb-builder pack --manifest <tu_manifest.toml> --out <destino_usb>`.
2. Verificar integridad con `usb-builder verify --dir <destino_usb>`.
3. En un equipo con **Wi-Fi desconectado y cable Ethernet retirado** (y cuenta de usuario estándar sin permisos de Administrador):
   - Ejecutar `INICIAR_WINDOWS.bat` o `./iniciar_linux.sh`.
   - Confirmar que `/api/status` detecta correctamente el hardware y abre `knowledge.sqlite` en modo solo lectura (`Ready`).
   - Realizar búsquedas en la pestaña **1 · Búsqueda Instantánea (Sin IA)** y verificar las citas `[Archivo.pdf - pág. X]`.
   - Si se incluyeron motor y modelo `.gguf`, validar una consulta en **2 · Chat con Biblioteca (RAG)** y comprobar el cierre limpio del proceso hijo al presionar `Ctrl+C`.

### 3.3 Publicación automatizada en GitHub Releases

El flujo [`.github/workflows/release.yml`](../.github/workflows/release.yml) se dispara automáticamente al subir cualquier etiqueta con prefijo `v*`:

```bash
git add -A
git commit -m "chore(release): prepare ark-ai v1.0.0"
git tag -a v1.0.0 -m "ark-ai v1.0.0"
git push origin main --tags
```

GitHub Actions compilará en paralelo los artefactos de `ubuntu-latest` (`.tar.gz`) y `windows-latest` (`.zip`), generará `SHA256SUMS.txt` y publicará el Release oficial.

---

## 4. Decisiones Técnicas Clave

- **Parser CLI propio en `launcher` y `usb-builder`:** Evita ~15 dependencias transitivas de `clap`, manteniendo los binarios en `~4.58 MiB` y `~2.98 MiB` respectivamente.
- **`reqwest` con `default-features = false`:** Elimina stacks TLS innecesarios (`rustls` / `native-tls`) ya que el launcher **jamás** habla con Internet, comunicándose únicamente por HTTP plano sobre loopback `127.0.0.1:8081`.
- **SHA-256 por streaming (`64 KiB`):** Permite empaquetar y auditar modelos `.gguf` de 4–16 GB con consumo constante de memoria (~64 KiB) en `usb-builder`.
- **Offload parcial CUDA en GPUs de 4 GB VRAM (`-ngl 22`):** Evita cierres abruptos por *Out-Of-Memory* en tarjetas frecuentes como GTX 1650 / RTX 3050 Mobile mientras conserva aceleración híbrida GPU+CPU.

---

## 5. Evolución Sugerida para `v1.1.0+`

1. **Búsqueda Híbrida Vectorial (`sqlite-vec`):** Incorporar embeddings cuantizados locales en `core/rag-engine` (incrementando a `SCHEMA_VERSION = 2` con migración explícita desde `v1`) combinando *Reciprocal Rank Fusion (RRF)* entre `FTS5` y similitud coseno.
2. **Integración Portable de Kiwix (`plugins/kiwix`):** Supervisar `kiwix-serve` como subproceso local opcional en `launcher` para consultar archivos `.zim` (Wikipedia médica, manuales técnicos ilustrados) desde una tercera pestaña en la UI offline.
3. **Detección Extendida de VRAM para AMD e Intel (`core/hw-probe`):** Complementar `nvidia-smi` consultando adaptadores DXGI en Windows y `/sys/class/drm/card*/device/mem_info_vram_total` en Linux sin arrastrar dependencias gráficas pesadas.
4. **Apertura Directa del Manual Crudo en la Página Citada:** Exponer una ruta segura de solo lectura (`GET /api/biblioteca/{*rel_path}`) restringida a `<base_dir>/biblioteca/` para que al hacer clic en un chip `[Archivo.pdf - pág. 14]` el navegador local abra directamente `Archivo.pdf#page=14`.
5. **Modo Consola TUI (`ratatui`):** Fallback interactivo en terminal pura para servidores Linux o equipos rescatados sin servidor gráfico ni navegador instalado.
