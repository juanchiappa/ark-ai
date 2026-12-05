# Registro de Cambios (`CHANGELOG`)

Todos los cambios relevantes de `ark-ai` se documentan en este archivo.

El formato se basa en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/), y este proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

### Added
- Estructura inicial del workspace Rust (`edition = "2024"`, `resolver = "2"`).
- Crates base de librería: `core/hw-probe`, `core/tier-selector` y `core/rag-engine`.
- Crates binarios portables: `packages/launcher` y `packages/usb-builder`.
- Gobernanza para agentes y colaboradores (`AGENTS.md`, `CLAUDE.md`, `.agents/rules/00-offline-strict.md`).
- Documentación fundacional (`README.md`, `docs/ROADMAP.md`, `docs/IDEAS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `THIRD_PARTY_NOTICES.md`).
- Pipeline de Integración Continua en GitHub Actions (`.github/workflows/ci.yml`) para `ubuntu-latest` y `windows-latest`.
