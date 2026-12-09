//! Autodetección 100 % offline de capacidades de hardware (CPU, SIMD, RAM, Vulkan y GPUs).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

const BYTES_PER_MB: u64 = 1024 * 1024;

/// Fabricante identificado para una GPU detectada en el host.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

/// Información resumida de un acelerador gráfico disponible.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GpuInfo {
    pub name: String,
    pub vram_mb: u64,
    pub vendor: GpuVendor,
}

/// Perfil integral de hardware del equipo anfitrión.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct HardwareProfile {
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub has_avx2: bool,
    pub has_avx512: bool,
    pub has_vulkan: bool,
    pub gpus: Vec<GpuInfo>,
}

/// Instantánea ultraligera de memoria RAM actual (sin ejecutar subprocesos como `nvidia-smi`).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryTelemetry {
    pub available_ram_mb: u64,
    pub total_ram_mb: u64,
}

/// Consulta únicamente la RAM libre y total del host de forma instantánea (< 1 ms).
pub fn probe_memory_fast() -> MemoryTelemetry {
    let refresh = RefreshKind::nothing().with_memory(MemoryRefreshKind::everything());
    let sys = System::new_with_specifics(refresh);
    MemoryTelemetry {
        available_ram_mb: sys.available_memory() / BYTES_PER_MB,
        total_ram_mb: sys.total_memory() / BYTES_PER_MB,
    }
}

/// Inspecciona el hardware del sistema anfitrión de forma local, rápida y sin acceso a red.
pub fn probe_hardware() -> HardwareProfile {
    let refresh = RefreshKind::nothing()
        .with_memory(MemoryRefreshKind::everything())
        .with_cpu(CpuRefreshKind::nothing());
    let sys = System::new_with_specifics(refresh);

    let total_ram_mb = sys.total_memory() / BYTES_PER_MB;
    let available_ram_mb = sys.available_memory() / BYTES_PER_MB;

    let fallback_logical = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let logical_cores = match sys.cpus().len() {
        0 => fallback_logical,
        count => count,
    };
    let physical_cores = sys
        .physical_core_count()
        .filter(|&count| count >= 1)
        .unwrap_or(logical_cores.max(1));

    let (has_avx2, has_avx512) = detect_x86_simd();
    let has_vulkan = detect_vulkan_runtime();
    let gpus = probe_nvidia_gpus();

    HardwareProfile {
        total_ram_mb,
        available_ram_mb,
        physical_cores,
        logical_cores,
        has_avx2,
        has_avx512,
        has_vulkan,
        gpus,
    }
}

/// Parsea la salida CSV de `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`.
///
/// Ignora líneas vacías o malformadas sin entrar en pánico.
pub fn parse_nvidia_smi_output(stdout: &str) -> Vec<GpuInfo> {
    stdout
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }

            let mut parts = trimmed.split(',');
            let name = parts.next()?.trim();
            let vram_raw = parts.next()?.trim();

            // Rechazar líneas con columnas adicionales inesperadas o nombre vacío.
            if name.is_empty() || parts.next().is_some() {
                return None;
            }

            let vram_mb = vram_raw.parse::<u64>().ok()?;

            Some(GpuInfo {
                name: name.to_string(),
                vram_mb,
                vendor: GpuVendor::Nvidia,
            })
        })
        .collect()
}

fn detect_x86_simd() -> (bool, bool) {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        (
            std::arch::is_x86_feature_detected!("avx2"),
            std::arch::is_x86_feature_detected!("avx512f"),
        )
    }

    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        (false, false)
    }
}

fn probe_nvidia_gpus() -> Vec<GpuInfo> {
    let candidates = nvidia_smi_candidates();
    for bin in candidates {
        if let Ok(output) = Command::new(&bin)
            .args([
                "--query-gpu=name,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            && output.status.success()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            return parse_nvidia_smi_output(&stdout);
        }
    }
    Vec::new()
}

fn nvidia_smi_candidates() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut paths = vec![PathBuf::from("nvidia-smi")];

    #[cfg(target_os = "windows")]
    {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        paths.push(system_root.join("System32").join("nvidia-smi.exe"));
        paths.push(PathBuf::from(
            r"C:\Program Files\NVIDIA Corporation\NVSMI\nvidia-smi.exe",
        ));
    }

    paths
}

fn detect_vulkan_runtime() -> bool {
    #[cfg(target_os = "windows")]
    {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));

        if system_root.join("System32").join("vulkan-1.dll").is_file() {
            return true;
        }

        has_library_in_env_paths("PATH", "vulkan-1.dll")
    }

    #[cfg(target_os = "linux")]
    {
        const LINUX_VULKAN_PATHS: &[&str] = &[
            "/usr/lib/x86_64-linux-gnu/libvulkan.so.1",
            "/lib/x86_64-linux-gnu/libvulkan.so.1",
            "/usr/lib64/libvulkan.so.1",
            "/lib64/libvulkan.so.1",
            "/usr/lib/libvulkan.so.1",
            "/lib/libvulkan.so.1",
            "/usr/lib/aarch64-linux-gnu/libvulkan.so.1",
            "/lib/aarch64-linux-gnu/libvulkan.so.1",
        ];

        if LINUX_VULKAN_PATHS.iter().any(|p| Path::new(p).is_file()) {
            return true;
        }

        has_library_in_env_paths("LD_LIBRARY_PATH", "libvulkan.so.1")
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn has_library_in_env_paths(env_var: &str, lib_filename: &str) -> bool {
    let Some(raw_paths) = std::env::var_os(env_var) else {
        return false;
    };

    std::env::split_paths(&raw_paths)
        .map(|dir| dir.join(Path::new(lib_filename)))
        .any(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_hardware_detects_valid_ram_and_cores() {
        let profile = probe_hardware();
        println!("Hardware detectado: {profile:?}");

        assert!(
            profile.total_ram_mb > 0,
            "total_ram_mb debe ser mayor a 0, obtenido: {}",
            profile.total_ram_mb
        );
        assert!(
            profile.physical_cores >= 1,
            "physical_cores debe ser al menos 1, obtenido: {}",
            profile.physical_cores
        );
        assert!(
            profile.logical_cores >= 1,
            "logical_cores debe ser al menos 1, obtenido: {}",
            profile.logical_cores
        );

        let mem = probe_memory_fast();
        assert!(mem.total_ram_mb > 0);
        assert!(mem.available_ram_mb <= mem.total_ram_mb);
    }

    #[test]
    fn parse_nvidia_smi_single_gpu() {
        let stdout = "NVIDIA GeForce RTX 4070, 12282\n";
        let gpus = parse_nvidia_smi_output(stdout);

        assert_eq!(
            gpus,
            vec![GpuInfo {
                name: "NVIDIA GeForce RTX 4070".to_string(),
                vram_mb: 12_282,
                vendor: GpuVendor::Nvidia,
            }]
        );
    }

    #[test]
    fn parse_nvidia_smi_multiple_gpus() {
        let stdout = "\
            NVIDIA GeForce RTX 3090, 24576\r\n\
            Tesla T4, 15360\n";
        let gpus = parse_nvidia_smi_output(stdout);

        assert_eq!(
            gpus,
            vec![
                GpuInfo {
                    name: "NVIDIA GeForce RTX 3090".to_string(),
                    vram_mb: 24_576,
                    vendor: GpuVendor::Nvidia,
                },
                GpuInfo {
                    name: "Tesla T4".to_string(),
                    vram_mb: 15_360,
                    vendor: GpuVendor::Nvidia,
                },
            ]
        );
    }

    #[test]
    fn parse_nvidia_smi_empty_output() {
        assert!(parse_nvidia_smi_output("").is_empty());
        assert!(parse_nvidia_smi_output("   \n\r\n  ").is_empty());
    }

    #[test]
    fn parse_nvidia_smi_malformed_lines_are_ignored() {
        let stdout = "\
            NVIDIA-SMI has failed because it couldn't communicate with the NVIDIA driver.\n\
            RTX 3060, not_a_number\n\
            , 8192\n\
            RTX 4060, \n\
            GPU Extra, 8192, unexpected_column\n\
            NVIDIA RTX A2000, 6144\n";

        let gpus = parse_nvidia_smi_output(stdout);

        assert_eq!(
            gpus,
            vec![GpuInfo {
                name: "NVIDIA RTX A2000".to_string(),
                vram_mb: 6_144,
                vendor: GpuVendor::Nvidia,
            }]
        );
    }
}
