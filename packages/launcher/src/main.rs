//! Punto de entrada portable de `ark-ai` (0 % red, cero instalación en el host).

use anyhow::Result;
use hw_probe::probe_host;
use tier_selector::select_tier;

#[tokio::main]
async fn main() -> Result<()> {
    let profile = probe_host()?;
    let tier = select_tier(&profile);
    println!(
        "ark-ai v{} inicializado en modo offline (núcleos={}, tier={:?})",
        env!("CARGO_PKG_VERSION"),
        profile.logical_cores,
        tier
    );
    Ok(())
}
