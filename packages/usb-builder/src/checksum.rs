//! Cálculo por streaming y validación de manifiestos `CHECKSUMS.sha256` compatibles con `sha256sum`.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};

const STREAM_BUF_SIZE: usize = 64 * 1024;

/// Entrada individual de un archivo `CHECKSUMS.sha256`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksumEntry {
    pub sha256: String,
    pub rel_path: String,
}

/// Calcula el hash SHA-256 hexadecimal en minúsculas leyendo en bloques de 64 KiB
/// (seguro para modelos `.gguf` de múltiples gigabytes sin saturar la memoria RAM).
pub fn compute_file_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| {
        format!(
            "No se pudo abrir `{}` para calcular SHA-256",
            path.display()
        )
    })?;

    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; STREAM_BUF_SIZE];

    loop {
        let read_bytes = file.read(&mut buffer).with_context(|| {
            format!(
                "Error de lectura al calcular SHA-256 de `{}`",
                path.display()
            )
        })?;
        if read_bytes == 0 {
            break;
        }
        hasher.update(&buffer[..read_bytes]);
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

/// Normaliza y valida que una cadena represente un digest SHA-256 hexadecimal válido (64 caracteres).
pub fn normalize_sha256(raw: &str) -> Result<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!(
            "Formato SHA-256 inválido `{raw}`: se esperaban exactamente 64 dígitos hexadecimales"
        );
    }
    Ok(trimmed)
}

/// Verifica que un archivo coincida con el `expected_sha256` declarado.
pub fn verify_expected_sha256(path: &Path, expected_raw: &str, label: &str) -> Result<String> {
    let expected = normalize_sha256(expected_raw)?;
    let actual = compute_file_sha256(path)?;
    if actual != expected {
        bail!(
            "Discrepancia de SHA-256 para {label} (`{}`): esperado `{expected}`, calculado `{actual}`",
            path.display()
        );
    }
    Ok(actual)
}

/// Convierte una ruta dentro de `root_dir` a ruta relativa portable separada por `/`.
pub fn portable_rel_path(root_dir: &Path, target: &Path) -> Result<String> {
    let rel = target.strip_prefix(root_dir).with_context(|| {
        format!(
            "La ruta `{}` no se encuentra dentro de `{}`",
            target.display(),
            root_dir.display()
        )
    })?;

    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(seg) => parts.push(seg.to_string_lossy().into_owned()),
            _ => bail!("Componente de ruta no permitido en `{}`", rel.display()),
        }
    }

    if parts.is_empty() {
        bail!("La ruta relativa no puede ser vacía");
    }

    Ok(parts.join("/"))
}

/// Escribe `CHECKSUMS.sha256` con saltos de línea `\n` y formato estándar `<sha256>  <rel/path>`.
pub fn write_checksums_file(path: &Path, entries: &[ChecksumEntry]) -> Result<()> {
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    let mut out = String::new();
    for item in &sorted {
        let _ = writeln!(out, "{}  {}", item.sha256, item.rel_path);
    }

    fs::write(path, out.as_bytes())
        .with_context(|| format!("No se pudo escribir `{}`", path.display()))
}

/// Lee y valida la sintaxis de `CHECKSUMS.sha256`, bloqueando intentos de *path traversal* (`..`).
pub fn read_checksums_file(path: &Path) -> Result<Vec<ChecksumEntry>> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("No se pudo leer el archivo de sumas `{}`", path.display()))?;

    let mut entries = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let Some((hash_part, path_part)) =
            trimmed.split_once("  ").or_else(|| trimmed.split_once(' '))
        else {
            bail!(
                "Línea malformada #{} en `{}`: `{trimmed}`",
                idx + 1,
                path.display()
            );
        };

        let sha256 = normalize_sha256(hash_part)?;
        let rel_path = path_part.trim().trim_start_matches('*');
        validate_safe_rel_path(rel_path)?;

        entries.push(ChecksumEntry {
            sha256,
            rel_path: rel_path.to_string(),
        });
    }

    if entries.is_empty() {
        bail!(
            "El archivo `{}` no contiene ninguna entrada verificable",
            path.display()
        );
    }

    Ok(entries)
}

pub fn validate_safe_rel_path(rel_path: &str) -> Result<()> {
    if rel_path.is_empty()
        || rel_path.starts_with('/')
        || rel_path.starts_with('\\')
        || rel_path.contains('\\')
        || rel_path.contains(':')
    {
        bail!("Ruta relativa inválida o insegura en manifiesto/checksums: `{rel_path}`");
    }

    for seg in rel_path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            bail!("Segmento de ruta prohibido en `{rel_path}`");
        }
    }

    Ok(())
}
