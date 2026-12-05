//! Herramienta de ensamblado y verificación de integridad para medios USB portables de `ark-ai`.

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!(
        "ark-ai usb-builder v{} listo para ensamblar distribución offline.",
        env!("CARGO_PKG_VERSION")
    );
    Ok(())
}
