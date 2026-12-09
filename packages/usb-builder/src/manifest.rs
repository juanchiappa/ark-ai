//! Esquema declarativo y validación de `manifest.toml` para ensamblar distribuciones USB.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::checksum::validate_safe_rel_path;

/// Manifiesto raíz de empaquetado leído desde `manifest.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackManifest {
    pub launcher_bin: PathBuf,
    pub launcher_sha256: Option<String>,
    pub biblioteca_dir: PathBuf,
    pub catalog_path: Option<PathBuf>,
    #[serde(default)]
    pub engines: Vec<EngineAsset>,
    #[serde(default)]
    pub models: Vec<ModelAsset>,
}

/// Motor de inferencia (`llama-server` / `bitnet`) a copiar en `<dest_dir>/engines/<backend>/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineAsset {
    pub backend: String,
    pub source: PathBuf,
    pub sha256: Option<String>,
    pub target_filename: Option<String>,
}

/// Modelo cuantizado `.gguf` a copiar en `<dest_dir>/models/<filename>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelAsset {
    pub filename: String,
    pub source: PathBuf,
    pub sha256: Option<String>,
}

impl PackManifest {
    /// Carga `manifest.toml` desde disco, valida nombres de destino y resuelve rutas relativas
    /// respecto al directorio donde reside el propio `manifest.toml`.
    pub fn load_from_file(manifest_path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(manifest_path).with_context(|| {
            format!(
                "No se pudo leer el manifiesto `{}`",
                manifest_path.display()
            )
        })?;

        let mut parsed: Self = toml::from_str(&raw)
            .with_context(|| format!("Error de sintaxis TOML en `{}`", manifest_path.display()))?;

        let base_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
        parsed.launcher_bin = resolve_against(base_dir, &parsed.launcher_bin);
        parsed.biblioteca_dir = resolve_against(base_dir, &parsed.biblioteca_dir);
        if let Some(ref cat) = parsed.catalog_path {
            parsed.catalog_path = Some(resolve_against(base_dir, cat));
        }

        for engine in &mut parsed.engines {
            validate_single_segment(&engine.backend, "engines[].backend")?;
            if let Some(ref target_name) = engine.target_filename {
                validate_single_segment(target_name, "engines[].target_filename")?;
            }
            engine.source = resolve_against(base_dir, &engine.source);
        }

        for model in &mut parsed.models {
            validate_single_segment(&model.filename, "models[].filename")?;
            model.source = resolve_against(base_dir, &model.source);
        }

        Ok(parsed)
    }
}

fn resolve_against(base_dir: &Path, candidate: &Path) -> PathBuf {
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base_dir.join(candidate)
    }
}

fn validate_single_segment(value: &str, field_name: &str) -> Result<()> {
    validate_safe_rel_path(value).with_context(|| format!("Valor inválido en `{field_name}`"))?;
    if value.contains('/') {
        bail!("El campo `{field_name}` (`{value}`) debe ser un nombre simple sin `/`");
    }
    Ok(())
}
