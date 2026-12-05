# Guía de Arquitectura y Gobernanza para Agentes (`ark-ai`)

## Objetivo del Proyecto

`ark-ai` es un kit portable de inteligencia artificial y conocimiento de supervivencia **100 % offline**, desarrollado en Rust. Su propósito es proveer acceso resiliente, verificable y sin fricción a manuales críticos, enciclopedias offline y asistencia mediante RAG local sobre hardware heterogéneo, con **autodetección de hardware** y **0 % dependencias de red en runtime**.

## Estructura del Workspace

```text
ark-ai/
├── .agents/
│   └── rules/
│       └── 00-offline-strict.md   # Política offline estricta y anti-alucinación RAG
├── .github/
│   └── workflows/
│       └── ci.yml                 # Verificación continua en Linux y Windows
├── core/
│   ├── hw-probe/                  # Lib: autodetección de CPU, SIMD, RAM y GPU/VRAM
│   ├── tier-selector/             # Lib: selección determinista de perfil y degradación elegante
│   └── rag-engine/                # Lib: indexación/consulta SQLite FTS5 + vectores y citas estrictas
├── packages/
│   ├── launcher/                  # Bin: orquestador portable zero-install
│   └── usb-builder/               # Bin: empaquetador de distribución USB con verificación SHA-256
├── plugins/
│   ├── llama-cpp/                 # Integración de binarios portables de llama-server
│   └── kiwix/                     # Integración de servidor/lector ZIM portable
└── docs/
    ├── IDEAS.md                   # Registro de decisiones arquitectónicas (ADRs resumidos)
    └── ROADMAP.md                 # Hitos desde v0.1.0 hasta v1.0.0
```

## Reglas Innegociables

Todo cambio de código, dependencia, interfaz o documentación debe cumplir sin excepciones estas cinco directrices:

1. **0 % dependencias de red en runtime:** Prohibido realizar peticiones salientes a Internet, cargar recursos desde CDNs, invocar Google Fonts, consultar APIs externas o incluir cualquier tipo de telemetría/analytics. Toda interfaz web local debe servirse con assets 100 % embebidos o locales (`127.0.0.1`).
2. **Degradación elegante:** La consulta de archivos crudos (PDF/Markdown/ZIM) y la búsqueda léxica mediante SQLite FTS5 **deben funcionar siempre**, incluso en equipos antiguos sin GPU, sin instrucciones AVX2 o cuando el LLM no pueda ejecutarse por falta de RAM.
3. **Cero instalación en el host:** Ejecución 100 % portable desde memoria USB o disco externo. Prohibido requerir permisos de Administrador/`sudo`, instalar servicios del sistema, escribir fuera del directorio del kit (salvo temporales explícitos en memoria si fuera imprescindible) o modificar el Registro de Windows.
4. **Conventional Commits:** Todos los commits deben seguir estrictamente la convención semántica utilizando prefijos estándar (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, `test:`, `perf:`).
5. **Mediciones reales documentadas en `README.md` en cada release:** Ningún release se considera completo sin publicar métricas empíricas reales (tiempo de arranque en frío, consumo de RAM/VRAM, latencia de búsqueda FTS5 y tokens/s por tier de hardware) medidas sobre hardware real y registradas en `README.md`.

## Estándares Técnicos de Desarrollo

- **Toolchain y Edición:** Rust `edition = "2024"`, workspace `resolver = "2"`.
- **Calidad de Código:** Todo PR o cambio debe pasar `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace` tanto en Linux como en Windows.
- **Seguridad Epistemológica (RAG):** Consultar obligatoriamente `.agents/rules/00-offline-strict.md` antes de modificar prompts de sistema, lógica de recuperación o formateo de respuestas.
