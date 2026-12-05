//! Selector determinista de nivel operativo (degradación elegante según hardware disponible).

use hw_probe::HardwareProfile;
use serde::{Deserialize, Serialize};

/// Nivel de operación seleccionado para garantizar degradación elegante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeTier {
    /// Solo lectura de manuales crudos, Kiwix y búsqueda léxica SQLite FTS5 (sin LLM).
    Tier0SearchOnly,
    /// Modelo cuantizado ligero en CPU + FTS5.
    Tier1CpuCompact,
    /// Inferencia acelerada o modelo completo con RAG híbrido.
    Tier2Accelerated,
}

/// Selecciona el tier recomendado a partir del perfil de hardware detectado.
pub fn select_tier(profile: &HardwareProfile) -> RuntimeTier {
    let max_vram_mb = profile.gpus.iter().map(|g| g.vram_mb).max().unwrap_or(0);

    if max_vram_mb >= 6_144 || profile.total_ram_mb >= 16_384 {
        RuntimeTier::Tier2Accelerated
    } else if profile.total_ram_mb >= 6_144 && profile.logical_cores >= 4 {
        RuntimeTier::Tier1CpuCompact
    } else {
        RuntimeTier::Tier0SearchOnly
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degrades_gracefully_to_search_only_on_minimal_hardware() {
        let low_hw = HardwareProfile {
            total_ram_mb: 2_048,
            available_ram_mb: 1_024,
            physical_cores: 2,
            logical_cores: 2,
            has_avx2: false,
            has_avx512: false,
            has_vulkan: false,
            gpus: Vec::new(),
        };
        assert_eq!(select_tier(&low_hw), RuntimeTier::Tier0SearchOnly);
    }
}
