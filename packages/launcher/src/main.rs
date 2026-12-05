//! Punto de entrada portable de `ark-ai` (0 % red, cero instalación en el host).

use anyhow::Result;
use hw_probe::probe_hardware;
use tier_selector::select_execution_plan;

#[tokio::main]
async fn main() -> Result<()> {
    let profile = probe_hardware();
    let plan = select_execution_plan(&profile);
    println!(
        "ark-ai v{} inicializado en modo offline | tier={:?} | backend={:?} | modelo={} | ngl={} | hilos={} | motivo: {}",
        env!("CARGO_PKG_VERSION"),
        plan.tier,
        plan.backend,
        plan.recommended_model,
        plan.gpu_layers,
        plan.threads,
        plan.reason
    );
    Ok(())
}
