//! Punto de entrada portable de `ark-ai` (0 % red externa en runtime, cero instalación en el host).

mod cli;
mod engine;
mod lan;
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
use crate::lan::LanRuntimeConfig;
use crate::paths::resolve_runtime_paths;
use crate::server::{AppState, build_router, open_rag_or_degrade};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    let cli = parse_cli_args(std::env::args().skip(1))?;
    let lan_config = LanRuntimeConfig::from_cli(&cli);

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

    if lan_config.lan_enabled {
        let lan_display_url = lan_config
            .lan_url
            .as_deref()
            .unwrap_or("http://<IP_LOCAL> (verificá adaptador Wi-Fi/Ethernet)");
        if cli.no_auth {
            tracing::warn!(
                lan_url = %lan_display_url,
                "ADVERTENCIA DE SEGURIDAD: Modo Servidor LAN activo con `--no-auth`. Cualquier dispositivo en la red local puede acceder sin PIN."
            );
        } else if let Some(ref pin) = lan_config.pin {
            tracing::info!(
                lan_url = %lan_display_url,
                pin = %pin,
                "Modo Servidor LAN activo (llama-server permanece aislado en 127.0.0.1:8081)"
            );
        }
    }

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
        lan_config,
    )?);
    let app = build_router(Arc::clone(&state));

    let bind_ip = if cli.lan {
        [0, 0, 0, 0]
    } else {
        [127, 0, 0, 1]
    };
    let bind_addr = SocketAddr::from((bind_ip, cli.port));
    let listener = TcpListener::bind(bind_addr)
        .await
        .with_context(|| format!("No se pudo enlazar el servidor HTTP en http://{bind_addr}"))?;

    // El navegador en el equipo anfitrión siempre abre loopback 127.0.0.1 para operar como administrador local.
    let host_loopback_url = format!("http://127.0.0.1:{}", cli.port);
    tracing::info!(
        bind = %bind_addr,
        host_url = %host_loopback_url,
        "Consola web offline disponible (Ctrl+C para detener)"
    );

    if !cli.no_browser {
        open_local_browser(&host_loopback_url);
    }

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .context("Fallo en el bucle principal del servidor HTTP")?;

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
