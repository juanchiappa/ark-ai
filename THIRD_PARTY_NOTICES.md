# Avisos de Software de Terceros (`THIRD_PARTY_NOTICES.md`)

`ark-ai` se distribuye bajo la licencia **Apache License 2.0**. A continuación se registran las dependencias principales del workspace Rust y los componentes portables previstos en la arquitectura.

---

## Crates de Rust (Workspace Dependencies)

| Crate | Licencia | Uso en `ark-ai` |
| :--- | :--- | :--- |
| `anyhow` | MIT OR Apache-2.0 | Manejo ergonómico de errores con contexto en binarios y librerías internas. |
| `serde` | MIT OR Apache-2.0 | Serialización y deserialización tipada de perfiles de hardware, configuración y citas. |
| `serde_json` | MIT OR Apache-2.0 | Intercambio estructurado JSON local entre componentes e informes diagnósticos. |
| `tokio` | MIT | Runtime asíncrono para orquestación de procesos locales e I/O sin bloqueo. |
| `tracing` | MIT | Instrumentación estructurada y diagnóstico local offline. |
| `tracing-subscriber` | MIT | Formateo y salida en consola de trazas locales (`launcher`). |
| `sysinfo` | MIT | Inspección local multiplataforma de memoria RAM y núcleos de CPU (`hw-probe`). |
| `axum` | MIT | Servidor HTTP local (`127.0.0.1`) y streaming SSE para interfaz embebida (`launcher`). |
| `futures-util` | MIT OR Apache-2.0 | Adaptadores de streams asíncronos para retransmitir tokens SSE en vivo (`launcher`). |
| `reqwest` | MIT OR Apache-2.0 | Cliente HTTP minimalista (`default-features = false`, `json` + `stream`) exclusivamente hacia loopback `127.0.0.1` (`launcher`). |
| `rusqlite` | MIT | Motor SQLite + FTS5 compilado de forma estática (`bundled`) sin depender de librerías del host (`rag-engine`). |
| `sha2` | MIT OR Apache-2.0 | Cálculo criptográfico SHA-256 para deduplicación e integridad de distribuciones USB (`rag-engine`, `usb-builder`). |
| `lopdf` | MIT | Extracción local en Rust puro de texto página por página en manuales PDF (`rag-engine`). |
| `toml` | MIT OR Apache-2.0 | Parseo de manifiestos declarativos `manifest.toml` y catálogos `catalog.toml` (`tier-selector`, `usb-builder`). |
| `qrcode` | MIT OR Apache-2.0 | Generación local 100 % offline de códigos QR en formato SVG vectorial para conexión en Modo LAN (`launcher`). |
| `getrandom` | MIT OR Apache-2.0 | Obtención de entropía criptográfica del sistema operativo para PINs de 6 dígitos y tokens de sesión LAN (`launcher`). |

---

## Componentes Externos Portables (Plugins Planificados)

Los binarios o contenidos empaquetados en distribuciones futuras mediante `usb-builder` conservarán íntegros sus avisos de copyright y licencias originales dentro del directorio `/dist/`:

- **`llama.cpp` (`llama-server`)** — Licencia MIT (Georgi Gerganov y colaboradores).
- **Kiwix (`kiwix-tools` / `kiwix-serve`)** — Licencia GPLv3+ (distribuido como binario externo desacoplado invocado por proceso independiente; revisar compatibilidad de empaquetado al generar distribuciones completas).
- **SQLite** — Dominio Público.

> Nota: Este archivo se actualizará en cada release (`v0.1.0+`) conforme se incorporen nuevas dependencias al árbol `Cargo.lock` o binarios auxiliares en `plugins/`.
