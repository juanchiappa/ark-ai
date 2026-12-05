# `ark-ai`

> **Kit portable de IA y conocimiento de supervivencia 100 % offline en Rust, con autodetección de hardware y 0 % dependencias de red en runtime.**

[![CI](https://github.com/JuanIgnacioChiappa/ark-ai/actions/workflows/ci.yml/badge.svg)](.github/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

---

## Propuesta de Valor

Cuando cae la infraestructura eléctrica o de telecomunicaciones, las soluciones de IA basadas en la nube o en contenedores pesados dejan de ser útiles. **`ark-ai`** transforma una memoria USB o SSD externo en una estación autónoma de consulta documental crítica:

- **100 % Offline en Runtime:** Cero conexiones salientes, cero CDNs, cero Google Fonts, cero telemetría. Diseñado para entornos *air-gapped*.
- **Cero Instalación en el Host:** Ejecución portable sin permisos de Administrador, sin modificar el Registro de Windows ni instalar demonios como Docker u Ollama.
- **Autodetección y Degradación Elegante:** Inspecciona CPU, extensiones SIMD, RAM y VRAM al arrancar. Si el equipo cuenta con recursos suficientes, levanta inferencia local (`llama-server`); si es un equipo antiguo o limitado, degrada limpiamente a búsqueda léxica instantánea con **SQLite FTS5** y lectura directa de manuales crudos y archivos **Kiwix (`.zim`)**.
- **RAG con Modo Anti-Alucinación Estricto:** Cada respuesta generada exige trazabilidad explícita con el formato `[Archivo.pdf - pág. X]` y declara abiertamente cuando un dato crítico no consta en los manuales verificados.

---

## Arquitectura del Workspace

```text
ark-ai/
├── core/
│   ├── hw-probe/        # Autodetección de CPU, SIMD, RAM y GPU/VRAM
│   ├── tier-selector/   # Selección determinista de tier operativo (Tier 0 / Tier 1 / Tier 2)
│   └── rag-engine/      # Recuperación híbrida SQLite (FTS5 + vectores) y validación de citas
├── packages/
│   ├── launcher/        # Binario portable zero-install y orquestador de procesos locales
│   └── usb-builder/     # Empaquetador de distribución USB y verificador de integridad SHA-256
├── plugins/
│   ├── llama-cpp/       # Integración de binarios portables de llama-server
│   └── kiwix/           # Integración de servidor/lector ZIM offline
└── docs/
    ├── ROADMAP.md       # Planificación de hitos v0.1.0 -> v1.0.0
    └── IDEAS.md         # Decisiones arquitectónicas y tecnologías descartadas/aprobadas
```

### Flujo de Arranque y Degradación

1. **`launcher`** se ejecuta directamente desde la unidad extraíble.
2. **`hw-probe`** audita las capacidades físicas del host en milisegundos sin tocar la red.
3. **`tier-selector`** determina el modo óptimo:
   - **`Tier0SearchOnly`**: Equipos mínimos sin RAM suficiente para LLM -> Búsqueda SQLite FTS5 + documentos originales + Kiwix.
   - **`Tier1CpuCompact`**: Equipos CPU multinúcleo -> Modelo cuantizado ligero + RAG estricto.
   - **`Tier2Accelerated`**: Equipos con GPU/VRAM dedicada o amplia RAM -> Modelo completo acelerado + RAG híbrido.

---

## Requisitos de Compilación (Desarrollo)

- **Rust Toolchain:** `1.85+` compatible con `edition = "2024"` (`rustup update stable`).
- **Sistemas soportados en CI:** Windows (`windows-latest`) y Linux (`ubuntu-latest`).

```bash
# Verificar compilación del workspace completo
cargo check --workspace

# Verificar formato, lints estrictos y tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Mediciones Reales — `v0.1.0` *(Sección Reservada)*

> **Nota de gobernanza:** Siguiendo la Regla Innegociable #5 de [`AGENTS.md`](AGENTS.md), cada release debe documentar mediciones empíricas obtenidas en hardware real antes de etiquetar la versión.

| Perfil de Hardware Probado | Tier Seleccionado | Tiempo de Arranque en Frío (ms) | RAM en Reposo (MB) | Latencia Búsqueda FTS5 (ms) | Inferencia LLM (tokens/s) | Estado |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| *Pendiente benchmark host Gama Baja (Sin GPU / <= 4 GB RAM)* | `Tier0SearchOnly` | *TBD (`v0.1.0`)* | *TBD (`v0.1.0`)* | *TBD (`v0.2.0`)* | N/A (Degradación FTS5) | En progreso |
| *Pendiente benchmark host Gama Media (CPU AVX2 / 8-16 GB RAM)* | `Tier1CpuCompact` | *TBD (`v0.1.0`)* | *TBD (`v0.1.0`)* | *TBD (`v0.2.0`)* | *TBD (`v0.2.0`)* | En progreso |
| *Pendiente benchmark host Gama Alta (GPU dedicada >= 6 GB VRAM)* | `Tier2Accelerated` | *TBD (`v0.1.0`)* | *TBD (`v0.1.0`)* | *TBD (`v0.2.0`)* | *TBD (`v0.2.0`)* | En progreso |

---

## Documentación Adicional

- [Hoja de Ruta (`docs/ROADMAP.md`)](docs/ROADMAP.md)
- [Decisiones de Diseño (`docs/IDEAS.md`)](docs/IDEAS.md)
- [Gobernanza y Reglas del Proyecto (`AGENTS.md`)](AGENTS.md)
- [Política Offline y Anti-Alucinación (`.agents/rules/00-offline-strict.md`)](.agents/rules/00-offline-strict.md)
- [Guía de Contribución (`CONTRIBUTING.md`)](CONTRIBUTING.md)
- [Política de Seguridad (`SECURITY.md`)](SECURITY.md)

## Licencia

Distribuido bajo la licencia **Apache License 2.0**. Consultá [`LICENSE`](LICENSE) y [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) para más detalles.
