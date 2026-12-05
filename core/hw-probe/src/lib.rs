//! Autodetección de capacidades de hardware (CPU, RAM, GPU/VRAM) sin acceso a red.

use serde::{Deserialize, Serialize};

/// Perfil básico de hardware detectado en el sistema anfitrión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub logical_cores: usize,
    pub total_ram_mb: u64,
    pub available_vram_mb: Option<u64>,
}

/// Detecta de forma preliminar las capacidades del host actual.
pub fn probe_host() -> anyhow::Result<HardwareProfile> {
    let logical_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);

    tracing::debug!(logical_cores, "Hardware base inspeccionado");

    Ok(HardwareProfile {
        logical_cores,
        total_ram_mb: 0,
        available_vram_mb: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_returns_at_least_one_core() {
        let profile = probe_host().expect("probe_host debe completarse sin errores");
        assert!(profile.logical_cores >= 1);
    }
}
