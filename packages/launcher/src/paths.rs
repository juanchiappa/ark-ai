//! Resolución portable de rutas relativas al ejecutable para operar desde cualquier USB/disco.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use tier_selector::{ComputeBackend, ExecutionPlan};

/// Rutas esperadas en el medio portable para inferencia local y biblioteca RAG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimePaths {
    pub base_dir: PathBuf,
    pub engine_binary: PathBuf,
    pub model_file: PathBuf,
    pub knowledge_db_path: PathBuf,
    pub biblioteca_dir: PathBuf,
}

/// Nombre canónico del subdirectorio de motor dentro de `<base_dir>/engines/`.
pub fn backend_dir_name(backend: ComputeBackend) -> &'static str {
    match backend {
        ComputeBackend::Cuda => "cuda",
        ComputeBackend::Vulkan => "vulkan",
        ComputeBackend::CpuAvx2 => "cpu-avx2",
        ComputeBackend::CpuGeneric => "cpu-generic",
        ComputeBackend::BitNet => "bitnet",
    }
}

/// Obtiene el directorio base a partir de la ruta del ejecutable actual.
pub fn resolve_base_dir_from_exe(exe_path: &Path) -> Result<PathBuf> {
    exe_path.parent().map(Path::to_path_buf).with_context(|| {
        format!(
            "No se pudo determinar el directorio padre del ejecutable `{}`",
            exe_path.display()
        )
    })
}

/// Construye las rutas portables del binario `llama-server`, el archivo `.gguf`,
/// la base `rag/knowledge.sqlite` y la carpeta `biblioteca/` para un SO dado.
pub fn resolve_runtime_paths_for_os(
    base_dir: &Path,
    plan: &ExecutionPlan,
    is_windows: bool,
) -> RuntimePaths {
    let binary_name = if is_windows {
        "llama-server.exe"
    } else {
        "llama-server"
    };

    let engine_binary = base_dir
        .join("engines")
        .join(backend_dir_name(plan.backend))
        .join(binary_name);

    let model_file = base_dir.join("models").join(&plan.recommended_model);
    let knowledge_db_path = base_dir.join("rag").join("knowledge.sqlite");
    let biblioteca_dir = base_dir.join("biblioteca");

    RuntimePaths {
        base_dir: base_dir.to_path_buf(),
        engine_binary,
        model_file,
        knowledge_db_path,
        biblioteca_dir,
    }
}

/// Resuelve las rutas portables en tiempo de ejecución a partir de `std::env::current_exe()`.
pub fn resolve_runtime_paths(plan: &ExecutionPlan) -> Result<RuntimePaths> {
    let exe = std::env::current_exe()
        .context("No se pudo obtener la ruta del ejecutable actual (`current_exe`)")?;
    let base_dir = resolve_base_dir_from_exe(&exe)?;
    Ok(resolve_runtime_paths_for_os(
        &base_dir,
        plan,
        cfg!(target_os = "windows"),
    ))
}

#[cfg(test)]
mod tests {
    use tier_selector::ModelTier;

    use super::*;

    fn sample_plan(backend: ComputeBackend, model: &str) -> ExecutionPlan {
        ExecutionPlan {
            backend,
            tier: ModelTier::Tier2Standard,
            recommended_model: model.to_string(),
            threads: 4,
            gpu_layers: 22,
            context_size: 4096,
            reason: "Test portable paths".to_string(),
        }
    }

    #[test]
    #[cfg(windows)]
    fn resolves_windows_usb_portable_paths_correctly() {
        let exe = Path::new(r"E:\ark-ai\launcher.exe");
        let base_dir = resolve_base_dir_from_exe(exe).unwrap();
        let plan = sample_plan(ComputeBackend::Cuda, "tier2-standard.gguf");

        let paths = resolve_runtime_paths_for_os(&base_dir, &plan, true);

        let expected_base = PathBuf::from(r"E:\ark-ai");
        assert_eq!(paths.base_dir, expected_base);
        assert_eq!(
            paths.engine_binary,
            expected_base
                .join("engines")
                .join("cuda")
                .join("llama-server.exe")
        );
        assert_eq!(
            paths.model_file,
            expected_base.join("models").join("tier2-standard.gguf")
        );
        assert_eq!(
            paths.knowledge_db_path,
            expected_base.join("rag").join("knowledge.sqlite")
        );
        assert_eq!(paths.biblioteca_dir, expected_base.join("biblioteca"));
    }

    #[test]
    fn resolves_linux_mount_portable_paths_correctly() {
        let mount_root = PathBuf::from("/mnt/usb_survival/ark-ai");
        let exe = mount_root.join("launcher");
        let base_dir = resolve_base_dir_from_exe(&exe).unwrap();
        let plan = sample_plan(ComputeBackend::BitNet, "tier1-emergency.gguf");

        let paths = resolve_runtime_paths_for_os(&base_dir, &plan, false);

        assert_eq!(paths.base_dir, mount_root);
        assert_eq!(
            paths.engine_binary,
            mount_root
                .join("engines")
                .join("bitnet")
                .join("llama-server")
        );
        assert_eq!(
            paths.model_file,
            mount_root.join("models").join("tier1-emergency.gguf")
        );
        assert_eq!(
            paths.knowledge_db_path,
            mount_root.join("rag").join("knowledge.sqlite")
        );
        assert_eq!(paths.biblioteca_dir, mount_root.join("biblioteca"));
    }

    #[test]
    fn selects_exe_suffix_when_targeting_windows_cross_platform() {
        let base_dir = PathBuf::from("portable_kit");
        let plan = sample_plan(ComputeBackend::Vulkan, "tier2-standard.gguf");

        let win_paths = resolve_runtime_paths_for_os(&base_dir, &plan, true);
        let unix_paths = resolve_runtime_paths_for_os(&base_dir, &plan, false);

        assert_eq!(
            win_paths.engine_binary,
            base_dir
                .join("engines")
                .join("vulkan")
                .join("llama-server.exe")
        );
        assert_eq!(
            unix_paths.engine_binary,
            base_dir.join("engines").join("vulkan").join("llama-server")
        );
        assert_eq!(
            unix_paths.knowledge_db_path,
            base_dir.join("rag").join("knowledge.sqlite")
        );
        assert_eq!(unix_paths.biblioteca_dir, base_dir.join("biblioteca"));
    }
}
