//! Punto de entrada portable de `ark-ai` (0 % red, cero instalación en el host).

use anyhow::Result;
use hw_probe::probe_hardware;
use tier_selector::select_tier;

#[tokio::main]
async fn main() -> Result<()> {
    let profile = probe_hardware();
    let tier = select_tier(&profile);
    println!(
        "ark-ai v{} inicializado en modo offline (núcleos={}/{}, RAM={} MB, tier={:?})",
        env!("CARGO_PKG_VERSION"),
        profile.physical_cores,
        profile.logical_cores,
        profile.total_ram_mb,
        tier
    );
    Ok(())
}
