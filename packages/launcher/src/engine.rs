//! Gestión del ciclo de vida y hot-swap del subproceso local `llama-server`.

use std::path::Path;
use std::process::Stdio;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tier_selector::{ExecutionPlan, ModelEvaluation};
use tokio::process::{Child, Command};

use crate::paths::{RuntimePaths, engine_binary_for_backend};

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

/// Supervisor del proceso `llama-server`, diseñado para ser protegido por `Arc<tokio::sync::Mutex<Self>>`.
pub struct EngineSupervisor {
    status: EngineStatus,
    child: Option<Child>,
    active_model: Option<String>,
    active_plan: ExecutionPlan,
}

impl EngineSupervisor {
    /// Intenta iniciar `llama-server` con los artefactos iniciales; si faltan, degrada a `MissingAssets`.
    pub fn spawn_or_degrade(paths: &RuntimePaths, plan: &ExecutionPlan) -> Self {
        let (status, child, active_model) = Self::spawn_process(
            &paths.base_dir,
            &paths.engine_binary,
            &paths.model_file,
            &plan.recommended_model,
            plan,
        );

        Self {
            status,
            child,
            active_model,
            active_plan: plan.clone(),
        }
    }

    /// Devuelve el nombre de archivo del modelo actualmente en ejecución (`Some`), o `None` si no corre.
    pub fn active_model(&mut self) -> Option<String> {
        let _ = self.status();
        self.active_model.clone()
    }

    /// Devuelve el plan de ejecución actualmente configurado (inicial o tras hot-swap).
    pub fn active_plan(&self) -> &ExecutionPlan {
        &self.active_plan
    }

    #[cfg(test)]
    pub fn new_running_for_test(plan: ExecutionPlan) -> Self {
        Self {
            status: EngineStatus::Running,
            child: None,
            active_model: Some(plan.recommended_model.clone()),
            active_plan: plan,
        }
    }

    /// Devuelve el estado actualizado del motor, detectando si el subproceso terminó inesperadamente.
    pub fn status(&mut self) -> EngineStatus {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(exit_status)) => {
                    self.status = EngineStatus::Error(format!(
                        "llama-server finalizó inesperadamente ({exit_status})"
                    ));
                    self.child = None;
                    self.active_model = None;
                }
                Ok(None) => {}
                Err(err) => {
                    self.status = EngineStatus::Error(format!(
                        "Error al inspeccionar el proceso llama-server: {err}"
                    ));
                    self.child = None;
                    self.active_model = None;
                }
            }
        }
        self.status.clone()
    }

    /// Realiza hot-swap en caliente: detiene limpiamente el `llama-server` activo (si existe)
    /// e inicia una nueva instancia con el `.gguf` y los flags calculados en `eval.plan`.
    pub async fn switch_model(
        &mut self,
        runtime_paths: &RuntimePaths,
        eval: &ModelEvaluation,
    ) -> Result<EngineStatus> {
        self.shutdown().await;

        let target_engine = engine_binary_for_backend(&runtime_paths.base_dir, eval.plan.backend);
        let target_model = runtime_paths.models_dir.join(&eval.entry.filename);

        tracing::info!(
            model = %eval.entry.filename,
            backend = ?eval.plan.backend,
            gpu_layers = eval.plan.gpu_layers,
            context_size = eval.plan.context_size,
            "Ejecutando hot-swap de modelo local"
        );

        let (status, child, active_model) = Self::spawn_process(
            &runtime_paths.base_dir,
            &target_engine,
            &target_model,
            &eval.entry.filename,
            &eval.plan,
        );

        self.status = status.clone();
        self.child = child;
        self.active_model = active_model;
        self.active_plan = eval.plan.clone();

        Ok(status)
    }

    /// Detiene limpiamente el subproceso `llama-server` activo.
    pub async fn shutdown(&mut self) {
        self.active_model = None;
        if let Some(mut child) = self.child.take() {
            tracing::info!("Deteniendo subproceso llama-server...");
            if let Err(err) = child.kill().await {
                tracing::debug!(error = %err, "Aviso al enviar señal de cierre a llama-server");
            }
            let _ = child.wait().await;
            tracing::info!("Subproceso llama-server finalizado limpiamente.");
        }
    }

    fn spawn_process(
        base_dir: &Path,
        engine_binary: &Path,
        model_file: &Path,
        model_filename: &str,
        plan: &ExecutionPlan,
    ) -> (EngineStatus, Option<Child>, Option<String>) {
        let engine_exists = engine_binary.is_file();
        let model_exists = model_file.is_file();

        if !engine_exists || !model_exists {
            tracing::warn!(
                engine = %engine_binary.display(),
                engine_exists,
                model = %model_file.display(),
                model_exists,
                "Activos de inferencia ausentes; estado = MissingAssets"
            );
            return (
                EngineStatus::MissingAssets {
                    expected_engine: engine_binary.display().to_string(),
                    expected_model: model_file.display().to_string(),
                },
                None,
                None,
            );
        }

        let model_arg = model_file.to_string_lossy().into_owned();
        let args = plan.to_llama_server_args(&model_arg, LLAMA_SERVER_PORT);

        let spawn_result = Command::new(engine_binary)
            .args(&args)
            .current_dir(base_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn();

        match spawn_result {
            Ok(child) => {
                tracing::info!(
                    engine = %engine_binary.display(),
                    model = %model_filename,
                    port = LLAMA_SERVER_PORT,
                    "Proceso llama-server iniciado en 127.0.0.1"
                );
                (
                    EngineStatus::Running,
                    Some(child),
                    Some(model_filename.to_string()),
                )
            }
            Err(err) => {
                tracing::error!(error = %err, "Error al iniciar llama-server; degradando a modo diagnóstico");
                (
                    EngineStatus::Error(format!(
                        "Fallo al ejecutar `{}`: {err}",
                        engine_binary.display()
                    )),
                    None,
                    None,
                )
            }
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
            models_dir: fake_base.join("models"),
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

        let mut supervisor = EngineSupervisor::spawn_or_degrade(&paths, &plan);
        let status = supervisor.status();

        assert_eq!(
            status,
            EngineStatus::MissingAssets {
                expected_engine: paths.engine_binary.display().to_string(),
                expected_model: paths.model_file.display().to_string(),
            }
        );
        assert_eq!(supervisor.active_model(), None);

        supervisor.shutdown().await;
    }
}
