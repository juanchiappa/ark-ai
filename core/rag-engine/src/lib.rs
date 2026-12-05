//! Motor de recuperación documental offline con política estricta anti-alucinación.

use serde::{Deserialize, Serialize};

/// Cita trazable a un documento local verificado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCitation {
    pub file_name: String,
    pub page: u32,
}

impl SourceCitation {
    /// Formatea la cita según la regla estricta `[Archivo.pdf - pág. X]`.
    pub fn format_strict(&self) -> String {
        format!("[{} - pág. {}]", self.file_name, self.page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_strict_citation_properly() {
        let citation = SourceCitation {
            file_name: "Manual_Primeros_Auxilios.pdf".to_string(),
            page: 42,
        };
        assert_eq!(
            citation.format_strict(),
            "[Manual_Primeros_Auxilios.pdf - pág. 42]"
        );
    }
}
