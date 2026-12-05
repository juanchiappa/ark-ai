# Guía de Contribución (`CONTRIBUTING.md`)

Gracias por tu interés en contribuir a **`ark-ai`**. Dado que el proyecto está orientado a consulta offline en situaciones críticas, priorizamos la simplicidad operativa, la confiabilidad y la verificabilidad por encima de funcionalidades accesorias.

---

## Principios Obligatorios

Antes de abrir un Issue o enviar un Pull Request, revisá [`AGENTS.md`](AGENTS.md) y [`.agents/rules/00-offline-strict.md`](.agents/rules/00-offline-strict.md):

1. **0 % red en runtime:** Ningún código ejecutado por el usuario final puede depender de acceso a Internet, CDNs, fuentes externas ni telemetría.
2. **Degradación elegante:** Ningún cambio puede romper el funcionamiento en modo `Tier0SearchOnly` (equipos sin GPU o sin RAM suficiente para un LLM).
3. **Cero instalación en el host:** Prohibido requerir privilegios elevados, servicios de sistema o modificaciones en el Registro de Windows.
4. **Modo anti-alucinación:** Cualquier mejora en `core/rag-engine` debe preservar la citación estricta `[Archivo.pdf - pág. X]` y la negativa explícita ante ausencia de evidencia en los manuales locales.

---

## Flujo de Trabajo y Commits

Utilizamos **Conventional Commits** en todo el historial del repositorio:

- `feat:` nueva funcionalidad (ej. `feat(hw-probe): detect available Vulkan VRAM on Windows`)
- `fix:` corrección de errores (ej. `fix(launcher): resolve relative paths on removable drives`)
- `docs:` cambios exclusivamente en documentación
- `chore:` mantenimiento de dependencias o estructura
- `ci:` ajustes en flujos de GitHub Actions

---

## Verificación Local Antes de Enviar un PR

Asegurate de que estos tres comandos finalicen sin errores ni advertencias:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Si tu aporte afecta tiempos de arranque, consumo de memoria o rendimiento por tier, adjuntá las mediciones reales obtenidas y el hardware utilizado en la descripción del Pull Request.
