//! Punto de entrada portable de `ark-ai` (0 % red en runtime, cero instalación en el host).

mod cli;
mod engine;
mod paths;
mod server;
mod sse;

use std::net::SocketAddr;
use std::process::{Command, Stdio};
use std::sync::Arc;

use anyhow::{Context, Result};
use hw_probe::probe_hardware;
use tier_selector::select_execution_plan;
use tokio::net::TcpListener;
use tokio::sync::Mutex as AsyncMutex;

use crate::cli::parse_cli_args;
use crate::engine::EngineSupervisor;
use crate::paths::resolve_runtime_paths;
use crate::server::{AppState, build_router, open_rag_or_degrade};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    let cli = parse_cli_args(std::env::args().skip(1))?;

    let hardware = probe_hardware();
    let plan = select_execution_plan(&hardware);
    let runtime_paths = resolve_runtime_paths(&plan)?;

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        base_dir = %runtime_paths.base_dir.display(),
        tier = ?plan.tier,
        backend = ?plan.backend,
        model = %plan.recommended_model,
        threads = plan.threads,
        gpu_layers = plan.gpu_layers,
        "Diagnóstico de hardware completado"
    );

    let supervisor = Arc::new(AsyncMutex::new(EngineSupervisor::spawn_or_degrade(
        &runtime_paths,
        &plan,
    )));
    let (knowledge_base, rag_status) = open_rag_or_degrade(&runtime_paths.knowledge_db_path);
    let state = Arc::new(AppState::new(
        hardware,
        runtime_paths,
        Arc::clone(&supervisor),
        knowledge_base,
        rag_status,
    )?);
    let app = build_router(Arc::clone(&state));

    let bind_addr = SocketAddr::from(([127, 0, 0, 1], cli.port));
    let listener = TcpListener::bind(bind_addr)
        .await
        .with_context(|| format!("No se pudo enlazar el servidor local en http://{bind_addr}"))?;

    let local_url = format!("http://{bind_addr}");
    tracing::info!(url = %local_url, "Consola web offline disponible (Ctrl+C para detener)");

    if !cli.no_browser {
        open_local_browser(&local_url);
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("Fallo en el bucle principal del servidor HTTP local")?;

    supervisor.lock().await.shutdown().await;
    tracing::info!("ark-ai detenido limpiamente.");
    Ok(())
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!(error = %err, "No se pudo suscribir a la señal Ctrl+C");
    } else {
        tracing::info!("Señal Ctrl+C recibida; iniciando cierre ordenado...");
    }
}

fn open_local_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let result = Command::new("cmd")
        .args(["/C", "start", "", url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "macos")]
    let result = Command::new("open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    let result: std::io::Result<std::process::Child> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "apertura automática no soportada en este SO",
    ));

    if let Err(err) = result {
        tracing::warn!(
            url = %url,
            error = %err,
            "No se pudo abrir el navegador automáticamente; accedé manualmente desde tu navegador local"
        );
    }
}
