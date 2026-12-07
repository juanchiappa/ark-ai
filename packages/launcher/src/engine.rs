//! Gestión del ciclo de vida del subproceso local `llama-server` con degradación elegante.

use std::process::Stdio;

use serde::{Deserialize, Serialize};
use tier_selector::ExecutionPlan;
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

use crate::paths::RuntimePaths;

/// Puerto local fijo en loopback para `llama-server`.
pub const LLAMA_SERVER_PORT: u16 = 8081;

/// Estado observable del motor de inferencia local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineStatus {
    Running,
    MissingAssets {
        expected_engine: String,
        expected_model: String,
    },
    Error(String),
}

struct InnerState {
    status: EngineStatus,
    child: Option<Child>,
}

/// Supervisor asíncrono que mantiene y detiene limpiamente el proceso `llama-server`.
pub struct EngineSupervisor {
    inner: Mutex<InnerState>,
}

impl EngineSupervisor {
    /// Intenta iniciar `llama-server` si existen tanto el binario como el modelo `.gguf`.
    /// Si falta alguno, degrada sin error fatal al estado [`EngineStatus::MissingAssets`].
    pub fn spawn_or_degrade(paths: &RuntimePaths, plan: &ExecutionPlan) -> Self {
        let engine_exists = paths.engine_binary.is_file();
        let model_exists = paths.model_file.is_file();

        if !engine_exists || !model_exists {
            tracing::warn!(
                engine = %paths.engine_binary.display(),
                engine_exists,
                model = %paths.model_file.display(),
                model_exists,
                "Activos de inferencia ausentes; iniciando en modo diagnóstico (MissingAssets)"
            );
            return Self {
                inner: Mutex::new(InnerState {
                    status: EngineStatus::MissingAssets {
                        expected_engine: paths.engine_binary.display().to_string(),
                        expected_model: paths.model_file.display().to_string(),
                    },
                    child: None,
                }),
            };
        }

        let model_arg = paths.model_file.to_string_lossy().into_owned();
        let args = plan.to_llama_server_args(&model_arg, LLAMA_SERVER_PORT);

        let spawn_result = Command::new(&paths.engine_binary)
            .args(&args)
            .current_dir(&paths.base_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn();

        match spawn_result {
            Ok(child) => {
                tracing::info!(
                    engine = %paths.engine_binary.display(),
                    port = LLAMA_SERVER_PORT,
                    "Proceso llama-server iniciado en 127.0.0.1"
                );
                Self {
                    inner: Mutex::new(InnerState {
                        status: EngineStatus::Running,
                        child: Some(child),
                    }),
                }
            }
            Err(err) => {
                tracing::error!(error = %err, "Error al iniciar llama-server; degradando a modo diagnóstico");
                Self {
                    inner: Mutex::new(InnerState {
                        status: EngineStatus::Error(format!(
                            "Fallo al ejecutar `{}`: {err}",
                            paths.engine_binary.display()
                        )),
                        child: None,
                    }),
                }
            }
        }
    }

    /// Devuelve el estado actualizado del motor, detectando si el proceso hijo terminó inesperadamente.
    pub async fn status(&self) -> EngineStatus {
        let mut guard = self.inner.lock().await;
        if let Some(child) = guard.child.as_mut() {
            match child.try_wait() {
                Ok(Some(exit_status)) => {
                    guard.status = EngineStatus::Error(format!(
                        "llama-server finalizó inesperadamente ({exit_status})"
                    ));
                    guard.child = None;
                }
                Ok(None) => {}
                Err(err) => {
                    guard.status = EngineStatus::Error(format!(
                        "Error al inspeccionar el proceso llama-server: {err}"
                    ));
                    guard.child = None;
                }
            }
        }
        guard.status.clone()
    }

    /// Detiene limpiamente el proceso `llama-server` en segundo plano al cerrar el launcher.
    pub async fn shutdown(&self) {
        let child_opt = {
            let mut guard = self.inner.lock().await;
            guard.child.take()
        };

        if let Some(mut child) = child_opt {
            tracing::info!("Deteniendo subproceso llama-server...");
            if let Err(err) = child.kill().await {
                tracing::debug!(error = %err, "Aviso al enviar señal de cierre a llama-server");
            }
            let _ = child.wait().await;
            tracing::info!("Subproceso llama-server finalizado limpiamente.");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use tier_selector::{ComputeBackend, ModelTier};

    use super::*;

    #[tokio::test]
    async fn degrades_gracefully_when_engine_or_model_is_missing() {
        let fake_base = PathBuf::from("__non_existent_usb_root_ark_ai_test__");
        let paths = RuntimePaths {
            base_dir: fake_base.clone(),
            engine_binary: fake_base
                .join("engines")
                .join("cuda")
                .join("llama-server.exe"),
            model_file: fake_base.join("models").join("tier2-standard.gguf"),
            knowledge_db_path: fake_base.join("rag").join("knowledge.sqlite"),
            biblioteca_dir: fake_base.join("biblioteca"),
        };
        let plan = ExecutionPlan {
            backend: ComputeBackend::Cuda,
            tier: ModelTier::Tier2Standard,
            recommended_model: "tier2-standard.gguf".to_string(),
            threads: 4,
            gpu_layers: 22,
            context_size: 4096,
            reason: "Test missing assets".to_string(),
        };

        let supervisor = EngineSupervisor::spawn_or_degrade(&paths, &plan);
        let status = supervisor.status().await;

        assert_eq!(
            status,
            EngineStatus::MissingAssets {
                expected_engine: paths.engine_binary.display().to_string(),
                expected_model: paths.model_file.display().to_string(),
            }
        );

        supervisor.shutdown().await;
    }
}
