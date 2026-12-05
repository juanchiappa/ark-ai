# Registro de Cambios (`CHANGELOG`)

Todos los cambios relevantes de `ark-ai` se documentan en este archivo.

El formato se basa en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/), y este proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

## [0.1.0] - 2026-12-04

### Added
- **Workspace y Gobernanza (`ark-ai`):** Inicialización del workspace Rust (`edition = "2024"`, `resolver = "2"`), reglas innegociables en `AGENTS.md` / `CLAUDE.md`, política `.agents/rules/00-offline-strict.md` y CI multiplataforma (`ubuntu-latest` + `windows-latest`).
- **`core/hw-probe`:** Autodetección 100 % offline de RAM total y disponible, núcleos físicos/lógicos (`sysinfo`), extensiones CPU SIMD (`AVX2`, `AVX-512`), runtime Vulkan local y GPUs NVIDIA mediante `nvidia-smi` con parser puro testeable sin GPU.
- **`core/tier-selector`:** Motor determinista `select_execution_plan` que clasifica el host en `Tier1Emergency`, `Tier2Standard` o `Tier3High` sobre backends `Cuda`, `Vulkan`, `CpuAvx2`, `CpuGeneric` o `BitNet`, aplicando offload parcial seguro en GPUs de 4 GB VRAM y generando argumentos `llama-server` restringidos a `127.0.0.1`.
- **`packages/launcher`:** Orquestador portable *zero-install* (`2.86 MiB` en `--release`) con resolución de rutas relativas al ejecutable, supervisión y cierre limpio (`Ctrl+C`) del subproceso `llama-server`, servidor local `axum` (`GET /`, `GET /api/status`, `POST /api/chat` con *system prompt* anti-alucinación), consola web oscura 100 % embebida (0 % CDNs / Google Fonts) y degradación elegante (`MissingAssets`).
- **Mediciones empíricas `v0.1.0`:** Documentación en `README.md` de peso binario, tiempo de arranque en frío hasta HTTP 200 y consumo de memoria RAM en reposo sobre hardware real.
