//! Selector determinista de backend de cómputo, tier de modelo y parámetros de inferencia.
//!
//! Traduce un [`HardwareProfile`] detectado localmente en un [`ExecutionPlan`] seguro y
//! predecible para ejecutar `llama-server` o `bitnet.cpp` 100 % offline sin agotar memoria.

mod catalog;

pub use catalog::{
    ModelCatalogEntry, ModelCompatibility, ModelEvaluation, discover_models,
    evaluate_model_for_hardware,
};

use hw_probe::{GpuInfo, GpuVendor, HardwareProfile};
use serde::{Deserialize, Serialize};

const TIER1_MODEL_FILENAME: &str = "tier1-emergency.gguf";
const TIER2_MODEL_FILENAME: &str = "tier2-standard.gguf";
const TIER3_MODEL_FILENAME: &str = "tier3-high.gguf";

/// Backend de cómputo seleccionado según aceleradores e instrucciones disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComputeBackend {
    Cuda,
    Vulkan,
    CpuAvx2,
    CpuGeneric,
    BitNet,
}

/// Nivel de capacidad del modelo local recomendado para el hardware anfitrión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelTier {
    Tier1Emergency,
    Tier2Standard,
    Tier3High,
}

/// Plan de ejecución determinista listo para orquestar el servidor de inferencia local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub backend: ComputeBackend,
    pub tier: ModelTier,
    pub recommended_model: String,
    pub threads: usize,
    pub gpu_layers: u32,
    pub context_size: u32,
    pub reason: String,
}

impl ExecutionPlan {
    /// Construye la lista de argumentos CLI para `llama-server`, forzando escucha
    /// exclusiva en loopback (`127.0.0.1`) conforme a la política `00-offline-strict`.
    pub fn to_llama_server_args(&self, model_path: &str, port: u16) -> Vec<String> {
        vec![
            "-m".to_string(),
            model_path.to_string(),
            "--host".to_string(),
            "127.0.0.1".to_string(),
            "--port".to_string(),
            port.to_string(),
            "-t".to_string(),
            self.threads.to_string(),
            "-c".to_string(),
            self.context_size.to_string(),
            "-ngl".to_string(),
            self.gpu_layers.to_string(),
        ]
    }
}

/// Selecciona de forma determinista el [`ExecutionPlan`] óptimo a partir del [`HardwareProfile`].
pub fn select_execution_plan(hw: &HardwareProfile) -> ExecutionPlan {
    // Reservamos un núcleo físico para que el sistema operativo anfitrión responda sin bloqueos.
    let threads = hw.physical_cores.saturating_sub(1).max(1);
    let best_nvidia = best_nvidia_gpu(hw);

    // --- Tier 3 (High): NVIDIA >= 12 GB VRAM, o >= 28 GB RAM con AVX2 ---
    if let Some(gpu) = best_nvidia.filter(|g| g.vram_mb >= 12_000) {
        return ExecutionPlan {
            backend: ComputeBackend::Cuda,
            tier: ModelTier::Tier3High,
            recommended_model: TIER3_MODEL_FILENAME.to_string(),
            threads,
            gpu_layers: 99,
            context_size: 8192,
            reason: format!(
                "GPU NVIDIA {} con {} MB VRAM (>= 12 GB): descarga total CUDA y contexto extendido.",
                gpu.name, gpu.vram_mb
            ),
        };
    }

    if hw.total_ram_mb >= 28_000 && hw.has_avx2 {
        if let Some(gpu) = best_nvidia.filter(|g| g.vram_mb >= 6_000) {
            return ExecutionPlan {
                backend: ComputeBackend::Cuda,
                tier: ModelTier::Tier3High,
                recommended_model: TIER3_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 35,
                context_size: 4096,
                reason: format!(
                    "RAM amplia ({} MB) + AVX2 junto a {} ({} MB VRAM): Tier 3 con offload parcial CUDA.",
                    hw.total_ram_mb, gpu.name, gpu.vram_mb
                ),
            };
        }

        if let Some(gpu) = best_nvidia.filter(|g| g.vram_mb >= 3_800) {
            return ExecutionPlan {
                backend: ComputeBackend::Cuda,
                tier: ModelTier::Tier3High,
                recommended_model: TIER3_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 22,
                context_size: 4096,
                reason: format!(
                    "RAM amplia ({} MB) + AVX2 junto a {} ({} MB VRAM): Tier 3 con offload parcial conservador CUDA.",
                    hw.total_ram_mb, gpu.name, gpu.vram_mb
                ),
            };
        }

        if hw.has_vulkan {
            return ExecutionPlan {
                backend: ComputeBackend::Vulkan,
                tier: ModelTier::Tier3High,
                recommended_model: TIER3_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 20,
                context_size: 4096,
                reason: format!(
                    "RAM amplia ({} MB >= 28 GB) con AVX2 y runtime Vulkan disponible.",
                    hw.total_ram_mb
                ),
            };
        }

        return ExecutionPlan {
            backend: ComputeBackend::CpuAvx2,
            tier: ModelTier::Tier3High,
            recommended_model: TIER3_MODEL_FILENAME.to_string(),
            threads,
            gpu_layers: 0,
            context_size: 4096,
            reason: format!(
                "RAM amplia ({} MB >= 28 GB) con instrucciones AVX2 para inferencia en CPU.",
                hw.total_ram_mb
            ),
        };
    }

    // --- Tier 2 (Standard): NVIDIA >= 3.8 GB VRAM, o >= 7.5 GB RAM ---
    let qualifies_tier2 =
        best_nvidia.is_some_and(|g| g.vram_mb >= 3_800) || hw.total_ram_mb >= 7_500;

    if qualifies_tier2 {
        if let Some(gpu) = best_nvidia.filter(|g| g.vram_mb >= 6_000) {
            return ExecutionPlan {
                backend: ComputeBackend::Cuda,
                tier: ModelTier::Tier2Standard,
                recommended_model: TIER2_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 99,
                context_size: 4096,
                reason: format!(
                    "GPU NVIDIA {} con {} MB VRAM (>= 6 GB): descarga completa de capas en CUDA.",
                    gpu.name, gpu.vram_mb
                ),
            };
        }

        if let Some(gpu) = best_nvidia.filter(|g| g.vram_mb >= 3_800) {
            return ExecutionPlan {
                backend: ComputeBackend::Cuda,
                tier: ModelTier::Tier2Standard,
                recommended_model: TIER2_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 22,
                context_size: 4096,
                reason: format!(
                    "GPU NVIDIA {} con {} MB VRAM (rango 4 GB): offload parcial CUDA (22 capas) para evitar OOM.",
                    gpu.name, gpu.vram_mb
                ),
            };
        }

        if hw.has_vulkan {
            return ExecutionPlan {
                backend: ComputeBackend::Vulkan,
                tier: ModelTier::Tier2Standard,
                recommended_model: TIER2_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 20,
                context_size: 4096,
                reason: format!(
                    "Equipo con {} MB RAM y soporte Vulkan activo sin GPU NVIDIA dedicada.",
                    hw.total_ram_mb
                ),
            };
        }

        if hw.has_avx2 {
            return ExecutionPlan {
                backend: ComputeBackend::CpuAvx2,
                tier: ModelTier::Tier2Standard,
                recommended_model: TIER2_MODEL_FILENAME.to_string(),
                threads,
                gpu_layers: 0,
                context_size: 4096,
                reason: format!(
                    "Equipo con {} MB RAM e instrucciones AVX2 en CPU sin aceleración GPU.",
                    hw.total_ram_mb
                ),
            };
        }

        return ExecutionPlan {
            backend: ComputeBackend::CpuGeneric,
            tier: ModelTier::Tier2Standard,
            recommended_model: TIER2_MODEL_FILENAME.to_string(),
            threads,
            gpu_layers: 0,
            context_size: 4096,
            reason: format!(
                "Equipo con {} MB RAM sin AVX2 ni GPU compatible: modo CPU genérico.",
                hw.total_ram_mb
            ),
        };
    }

    // --- Tier 1 (Emergency): Equipos modestos (< 7.5 GB RAM y sin GPU dedicada suficiente) ---
    if hw.has_avx2 {
        ExecutionPlan {
            backend: ComputeBackend::BitNet,
            tier: ModelTier::Tier1Emergency,
            recommended_model: TIER1_MODEL_FILENAME.to_string(),
            threads,
            gpu_layers: 0,
            context_size: 2048,
            reason: format!(
                "Hardware modesto ({} MB RAM) con AVX2: modelo ultraligero de emergencia sobre BitNet.",
                hw.total_ram_mb
            ),
        }
    } else {
        ExecutionPlan {
            backend: ComputeBackend::CpuGeneric,
            tier: ModelTier::Tier1Emergency,
            recommended_model: TIER1_MODEL_FILENAME.to_string(),
            threads,
            gpu_layers: 0,
            context_size: 2048,
            reason: format!(
                "Hardware limitado ({} MB RAM, sin AVX2 ni GPU): degradación segura a Tier 1 en CPU genérica.",
                hw.total_ram_mb
            ),
        }
    }
}

pub(crate) fn best_nvidia_gpu(hw: &HardwareProfile) -> Option<&GpuInfo> {
    hw.gpus
        .iter()
        .filter(|g| g.vendor == GpuVendor::Nvidia)
        .max_by_key(|g| g.vram_mb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_laptop_without_gpu_or_avx2_selects_tier1_cpu_generic() {
        let hw = HardwareProfile {
            total_ram_mb: 4_096,
            available_ram_mb: 2_200,
            physical_cores: 2,
            logical_cores: 4,
            has_avx2: false,
            has_avx512: false,
            has_vulkan: false,
            gpus: Vec::new(),
        };

        let plan = select_execution_plan(&hw);

        assert_eq!(plan.tier, ModelTier::Tier1Emergency);
        assert_eq!(plan.backend, ComputeBackend::CpuGeneric);
        assert_eq!(plan.recommended_model, "tier1-emergency.gguf");
        assert_eq!(plan.threads, 1);
        assert_eq!(plan.gpu_layers, 0);
        assert_eq!(plan.context_size, 2048);
        assert!(!plan.reason.is_empty());
    }

    #[test]
    fn modest_pc_with_avx2_selects_tier1_bitnet() {
        let hw = HardwareProfile {
            total_ram_mb: 4_096,
            available_ram_mb: 2_500,
            physical_cores: 4,
            logical_cores: 4,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: false,
            gpus: Vec::new(),
        };

        let plan = select_execution_plan(&hw);

        assert_eq!(plan.tier, ModelTier::Tier1Emergency);
        assert_eq!(plan.backend, ComputeBackend::BitNet);
        assert_eq!(plan.threads, 3);
        assert_eq!(plan.gpu_layers, 0);
        assert_eq!(plan.context_size, 2048);
    }

    #[test]
    fn standard_pc_with_gtx_1650_4gb_selects_tier2_cuda_partial_offload() {
        let hw = HardwareProfile {
            total_ram_mb: 16_174,
            available_ram_mb: 8_000,
            physical_cores: 6,
            logical_cores: 12,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: true,
            gpus: vec![GpuInfo {
                name: "NVIDIA GeForce GTX 1650".to_string(),
                vram_mb: 4_096,
                vendor: GpuVendor::Nvidia,
            }],
        };

        let plan = select_execution_plan(&hw);

        assert_eq!(plan.tier, ModelTier::Tier2Standard);
        assert_eq!(plan.backend, ComputeBackend::Cuda);
        assert_eq!(plan.recommended_model, "tier2-standard.gguf");
        assert_eq!(plan.threads, 5);
        assert_eq!(plan.gpu_layers, 22);
        assert_eq!(plan.context_size, 4096);
    }

    #[test]
    fn workstation_with_12gb_nvidia_selects_tier3_full_cuda() {
        let hw = HardwareProfile {
            total_ram_mb: 32_768,
            available_ram_mb: 24_000,
            physical_cores: 8,
            logical_cores: 16,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: true,
            gpus: vec![
                GpuInfo {
                    name: "NVIDIA T600".to_string(),
                    vram_mb: 4_096,
                    vendor: GpuVendor::Nvidia,
                },
                GpuInfo {
                    name: "NVIDIA GeForce RTX 4070".to_string(),
                    vram_mb: 12_288,
                    vendor: GpuVendor::Nvidia,
                },
            ],
        };

        let plan = select_execution_plan(&hw);

        assert_eq!(plan.tier, ModelTier::Tier3High);
        assert_eq!(plan.backend, ComputeBackend::Cuda);
        assert_eq!(plan.recommended_model, "tier3-high.gguf");
        assert_eq!(plan.threads, 7);
        assert_eq!(plan.gpu_layers, 99);
        assert_eq!(plan.context_size, 8192);
    }

    #[test]
    fn integrated_or_amd_pc_with_16gb_ram_and_vulkan_selects_tier2_vulkan() {
        let hw = HardwareProfile {
            total_ram_mb: 16_384,
            available_ram_mb: 11_000,
            physical_cores: 6,
            logical_cores: 12,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: true,
            gpus: vec![GpuInfo {
                name: "AMD Radeon Graphics".to_string(),
                vram_mb: 2_048,
                vendor: GpuVendor::Amd,
            }],
        };

        let plan = select_execution_plan(&hw);

        assert_eq!(plan.tier, ModelTier::Tier2Standard);
        assert_eq!(plan.backend, ComputeBackend::Vulkan);
        assert_eq!(plan.recommended_model, "tier2-standard.gguf");
        assert_eq!(plan.gpu_layers, 20);
        assert_eq!(plan.context_size, 4096);
    }

    #[test]
    fn llama_server_args_always_bind_strictly_to_loopback() {
        let plan = ExecutionPlan {
            backend: ComputeBackend::Cuda,
            tier: ModelTier::Tier2Standard,
            recommended_model: "tier2-standard.gguf".to_string(),
            threads: 5,
            gpu_layers: 22,
            context_size: 4096,
            reason: "Test GTX 1650".to_string(),
        };

        let args = plan.to_llama_server_args("models/tier2-standard.gguf", 8080);

        assert_eq!(
            args,
            vec![
                "-m",
                "models/tier2-standard.gguf",
                "--host",
                "127.0.0.1",
                "--port",
                "8080",
                "-t",
                "5",
                "-c",
                "4096",
                "-ngl",
                "22",
            ]
        );
        assert!(!args.iter().any(|arg| arg == "0.0.0.0"));
    }

    #[test]
    fn evaluate_model_optimal_partial_and_incompatible_on_gtx_1650_host() {
        let gtx_1650_host = HardwareProfile {
            total_ram_mb: 16_174,
            available_ram_mb: 8_000,
            physical_cores: 6,
            logical_cores: 12,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: true,
            gpus: vec![GpuInfo {
                name: "NVIDIA GeForce GTX 1650".to_string(),
                vram_mb: 4_096,
                vendor: GpuVendor::Nvidia,
            }],
        };

        // 1) Modelo compacto 1.5B (~1.1 GB) -> Optimal (entra íntegro en 4 GB VRAM)
        let small_entry = ModelCatalogEntry {
            filename: "qwen2.5-1.5b-abliterated-q4_k_m.gguf".to_string(),
            display_name: "Qwen 2.5 1.5B Abliterated".to_string(),
            family: "Qwen".to_string(),
            abliterated: true,
            specialty: "Emergencia rápida".to_string(),
            size_mb: 1_150,
            min_ram_mb: 3_072,
            recommended_vram_mb: 2_048,
            context_size: Some(4096),
        };
        let eval_opt = evaluate_model_for_hardware(&gtx_1650_host, &small_entry);
        assert_eq!(eval_opt.compatibility, ModelCompatibility::Optimal);
        assert_eq!(eval_opt.plan.backend, ComputeBackend::Cuda);
        assert_eq!(eval_opt.plan.gpu_layers, 99);
        assert_eq!(eval_opt.plan.context_size, 4096);

        // 2) Modelo 7B (~4.7 GB) en GTX 1650 4 GB -> Partial (offload parcial de capas CUDA)
        let medium_entry = ModelCatalogEntry {
            filename: "qwen2.5-7b-instruct-abliterated-q4_k_m.gguf".to_string(),
            display_name: "Qwen 2.5 7B Abliterated".to_string(),
            family: "Qwen".to_string(),
            abliterated: true,
            specialty: "Análisis técnico profundo".to_string(),
            size_mb: 4_700,
            min_ram_mb: 8_192,
            recommended_vram_mb: 6_144,
            context_size: Some(8192),
        };
        let eval_partial = evaluate_model_for_hardware(&gtx_1650_host, &medium_entry);
        assert_eq!(eval_partial.compatibility, ModelCompatibility::Partial);
        assert_eq!(eval_partial.plan.backend, ComputeBackend::Cuda);
        assert!(eval_partial.plan.gpu_layers >= 8 && eval_partial.plan.gpu_layers <= 32);
        assert_eq!(eval_partial.plan.context_size, 4096);

        // 3) Modelo gigante 70B (min_ram_mb = 48 GB > 16 GB del host) -> Incompatible
        let huge_entry = ModelCatalogEntry {
            filename: "llama-3.3-70b-abliterated-q4_k_m.gguf".to_string(),
            display_name: "Llama 3.3 70B Abliterated".to_string(),
            family: "Llama".to_string(),
            abliterated: true,
            specialty: "Servidor pesado".to_string(),
            size_mb: 42_000,
            min_ram_mb: 49_152,
            recommended_vram_mb: 48_000,
            context_size: None,
        };
        let eval_incomp = evaluate_model_for_hardware(&gtx_1650_host, &huge_entry);
        assert_eq!(eval_incomp.compatibility, ModelCompatibility::Incompatible);
        assert_eq!(eval_incomp.plan.gpu_layers, 0);
    }

    #[test]
    fn discover_models_combines_catalog_toml_and_unlisted_gguf_files() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temp_dir = std::env::temp_dir().join(format!(
            "ark_tier_selector_discover_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&temp_dir).unwrap();

        let catalog_raw = r#"
[[models]]
filename = "alpha-cataloged.gguf"
display_name = "Alpha Cataloged 3B"
family = "Gemma"
abliterated = true
specialty = "Medicina y rescate"
size_mb = 2200
min_ram_mb = 4096
recommended_vram_mb = 3500
context_size = 4096
"#;
        fs::write(temp_dir.join("catalog.toml"), catalog_raw).unwrap();
        fs::write(temp_dir.join("alpha-cataloged.gguf"), vec![0u8; 1024]).unwrap();
        fs::write(
            temp_dir.join("Qwen2.5-1.5B-ABLITERATED-Q4.gguf"),
            vec![0u8; 2048],
        )
        .unwrap();
        fs::write(temp_dir.join("ignore-notes.txt"), b"no es gguf").unwrap();

        let hw = HardwareProfile {
            total_ram_mb: 16_384,
            available_ram_mb: 10_000,
            physical_cores: 6,
            logical_cores: 12,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: false,
            gpus: vec![GpuInfo {
                name: "NVIDIA RTX 3060".to_string(),
                vram_mb: 12_288,
                vendor: GpuVendor::Nvidia,
            }],
        };

        let discovered = discover_models(&temp_dir, &hw);
        let _ = fs::remove_dir_all(&temp_dir);

        assert_eq!(discovered.len(), 2);

        let cataloged = discovered
            .iter()
            .find(|m| m.entry.filename == "alpha-cataloged.gguf")
            .unwrap();
        assert_eq!(cataloged.entry.display_name, "Alpha Cataloged 3B");
        assert_eq!(cataloged.entry.family, "Gemma");
        assert!(cataloged.entry.abliterated);
        assert_eq!(cataloged.compatibility, ModelCompatibility::Optimal);

        let auto_detected = discovered
            .iter()
            .find(|m| m.entry.filename == "Qwen2.5-1.5B-ABLITERATED-Q4.gguf")
            .unwrap();
        assert_eq!(auto_detected.entry.family, "Qwen");
        assert!(auto_detected.entry.abliterated);
        assert!(auto_detected.entry.size_mb >= 1);
        assert_eq!(auto_detected.compatibility, ModelCompatibility::Optimal);
    }

    #[test]
    fn discover_models_works_without_catalog_toml_and_example_template_is_valid() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temp_dir = std::env::temp_dir().join(format!(
            "ark_tier_selector_nocatalog_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&temp_dir).unwrap();

        fs::write(
            temp_dir.join("mistral-7b-instruct-v0.3.gguf"),
            vec![0u8; 4096],
        )
        .unwrap();

        let hw = HardwareProfile {
            total_ram_mb: 8_192,
            available_ram_mb: 4_096,
            physical_cores: 4,
            logical_cores: 8,
            has_avx2: true,
            has_avx512: false,
            has_vulkan: false,
            gpus: Vec::new(),
        };

        let discovered = discover_models(&temp_dir, &hw);
        let _ = fs::remove_dir_all(&temp_dir);

        assert_eq!(discovered.len(), 1);
        assert_eq!(discovered[0].entry.family, "Mistral");
        assert!(!discovered[0].entry.abliterated);

        // Validar que docs/catalog.example.toml parsea limpiamente con el esquema real
        let example_raw = include_str!("../../../docs/catalog.example.toml");
        let parsed: toml::Value = toml::from_str(example_raw).unwrap();
        let models_arr = parsed["models"].as_array().unwrap();
        assert_eq!(models_arr.len(), 3);
    }
}
