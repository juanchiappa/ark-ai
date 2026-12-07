//! Extracción local de texto página por página para manuales `.md`, `.txt` y `.pdf`.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

/// Contenido extraído de un documento preservando números reales de página (`1`-based).
#[derive(Debug, Clone)]
pub struct ExtractedDocument {
    pub total_pages: u32,
    pub pages: Vec<(u32, String)>,
}

/// Determina si la extensión del archivo es soportada por el indexador (`md`, `txt`, `pdf`).
pub fn is_supported_document(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(ext.to_ascii_lowercase().as_str(), "md" | "txt" | "pdf")
}

/// Extrae el texto página por página según el formato del archivo.
pub fn extract_document(path: &Path, raw_bytes: &[u8]) -> Result<ExtractedDocument> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match ext.as_str() {
        "md" | "txt" => {
            let text = String::from_utf8_lossy(raw_bytes).into_owned();
            Ok(ExtractedDocument {
                total_pages: 1,
                pages: vec![(1, text)],
            })
        }
        "pdf" => extract_pdf_bytes(path, raw_bytes),
        other => bail!("Extensión de documento no soportada: .{other}"),
    }
}

/// Lee los bytes crudos de un archivo local con contexto de error claro.
pub fn read_file_bytes(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("No se pudo leer el archivo `{}`", path.display()))
}

fn extract_pdf_bytes(path: &Path, raw_bytes: &[u8]) -> Result<ExtractedDocument> {
    let doc = lopdf::Document::load_mem(raw_bytes)
        .with_context(|| format!("No se pudo parsear el PDF `{}`", path.display()))?;

    let page_map = doc.get_pages();
    let total_pages = u32::try_from(page_map.len()).unwrap_or(u32::MAX).max(1);

    let mut pages = Vec::with_capacity(page_map.len());
    for &page_number in page_map.keys() {
        let text = doc.extract_text(&[page_number]).unwrap_or_default();
        if !text.trim().is_empty() {
            pages.push((page_number, text));
        }
    }

    Ok(ExtractedDocument { total_pages, pages })
}
