//! Herramienta CLI `usb-builder` para indexar, empaquetar y verificar distribuciones USB de `ark-ai`.

mod checksum;
mod cli;
mod manifest;
mod packager;

use anyhow::Result;

use crate::cli::{CliCommand, parse_cli_args};
use crate::packager::{run_index, run_pack, run_verify};

fn main() -> Result<()> {
    let command = parse_cli_args(std::env::args().skip(1))?;

    match command {
        CliCommand::Index { biblioteca, db } => {
            let report = run_index(&biblioteca, &db)?;
            println!(
                "ark-ai index completado -> db={} | indexed={} | updated={} | skipped={} | chunks={}",
                db.display(),
                report.ingested,
                report.updated,
                report.skipped,
                report.chunks_created
            );
        }
        CliCommand::Pack { manifest, out } => {
            let report = run_pack(&manifest, &out)?;
            println!(
                "ark-ai pack completado -> out={} | indexed={} | chunks={} | checksummed_files={} | checksums={}",
                out.display(),
                report.ingest_report.ingested,
                report.ingest_report.chunks_created,
                report.checksummed_files,
                report.checksums_path.display()
            );
        }
        CliCommand::Verify { dir } => {
            let report = run_verify(&dir)?;
            println!(
                "ark-ai verify OK -> dir={} | archivos SHA-256 verificados={} | sqlite={}",
                dir.display(),
                report.verified_files,
                report.sqlite_checked.display()
            );
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use rag_engine::KnowledgeBase;

    use crate::checksum::compute_file_sha256;
    use crate::packager::{
        CHECKSUMS_FILENAME, LINUX_LAN_SH_FILENAME, LINUX_SH_FILENAME, WINDOWS_BAT_FILENAME,
        WINDOWS_LAN_BAT_FILENAME, run_index, run_pack, run_verify,
    };

    struct TempUsbTestDir {
        path: PathBuf,
    }

    impl TempUsbTestDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let pid = std::process::id();
            let path = std::env::temp_dir().join(format!("ark_usb_builder_{label}_{pid}_{nanos}"));
            fs::create_dir_all(&path).expect("debe crear directorio temporal");
            Self { path }
        }
    }

    impl Drop for TempUsbTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn pack_and_verify_end_to_end_creates_valid_portable_usb_bundle() {
        let tmp = TempUsbTestDir::new("e2e_pack_verify");
        let staging = tmp.path.join("staging");
        let biblioteca_src = staging.join("biblioteca").join("agua");
        fs::create_dir_all(&biblioteca_src).unwrap();

        let launcher_src = staging.join("launcher.exe");
        fs::write(&launcher_src, b"FAKE_LAUNCHER_BINARY_V030").unwrap();

        let engine_src = staging.join("llama-server.exe");
        fs::write(&engine_src, b"FAKE_CUDA_LLAMA_SERVER_BIN").unwrap();
        let engine_sha = compute_file_sha256(&engine_src).unwrap();

        let model_src = staging.join("tier2-standard.gguf");
        fs::write(&model_src, b"GGUF_DUMMY_WEIGHTS_PAYLOAD_1234567890").unwrap();
        let model_sha = compute_file_sha256(&model_src).unwrap();

        fs::write(
            biblioteca_src.join("potabilizacion.md"),
            "# Potabilización\nHervir el agua durante 3 minutos en zonas de gran altitud.",
        )
        .unwrap();

        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"

[[engines]]
backend = "cuda"
source = "llama-server.exe"
sha256 = "{engine_sha}"

[[models]]
filename = "tier2-standard.gguf"
source = "tier2-standard.gguf"
sha256 = "{model_sha}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("dist_usb");
        let pack_report = run_pack(&manifest_path, &usb_out).unwrap();
        assert_eq!(pack_report.ingest_report.ingested, 1);
        assert!(pack_report.checksummed_files >= 6);

        // Verificar archivos críticos y saltos de línea de scripts plug-and-play
        let win_bat = fs::read_to_string(usb_out.join(WINDOWS_BAT_FILENAME)).unwrap();
        assert!(win_bat.contains("%~dp0launcher.exe"));
        assert!(win_bat.contains("\r\n"));

        let linux_sh = fs::read_to_string(usb_out.join(LINUX_SH_FILENAME)).unwrap();
        assert!(linux_sh.contains("\"$(dirname \"$0\")/launcher\""));
        assert!(!linux_sh.contains('\r'));

        let win_lan_bat = fs::read_to_string(usb_out.join(WINDOWS_LAN_BAT_FILENAME)).unwrap();
        assert!(win_lan_bat.contains("\"%~dp0launcher.exe\" --lan"));
        assert!(win_lan_bat.contains("\r\n"));

        let linux_lan_sh = fs::read_to_string(usb_out.join(LINUX_LAN_SH_FILENAME)).unwrap();
        assert!(linux_lan_sh.contains("\"$(dirname \"$0\")/launcher\" --lan"));
        assert!(!linux_lan_sh.contains('\r'));

        let checksums_raw = fs::read_to_string(usb_out.join(CHECKSUMS_FILENAME)).unwrap();
        assert!(checksums_raw.contains("  rag/knowledge.sqlite\n"));
        assert!(checksums_raw.contains("  models/tier2-standard.gguf\n"));
        assert!(checksums_raw.contains("  engines/cuda/llama-server.exe\n"));
        assert!(checksums_raw.contains(&format!("  {WINDOWS_LAN_BAT_FILENAME}\n")));
        assert!(checksums_raw.contains(&format!("  {LINUX_LAN_SH_FILENAME}\n")));

        // Confirmar que knowledge.sqlite contiene el manual indexado
        {
            let kb = KnowledgeBase::open(&usb_out.join("rag").join("knowledge.sqlite")).unwrap();
            let hits = kb.search_fts("potabilizacion altitud", 3).unwrap();
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].citation, "[potabilizacion.md - pág. 1]");
        }

        // Ejecutar verify sobre el directorio USB intacto -> debe pasar en verde
        let verify_report = run_verify(&usb_out).unwrap();
        assert_eq!(verify_report.verified_files, pack_report.checksummed_files);
    }

    #[test]
    fn verify_detects_single_byte_corruption_in_packaged_asset() {
        let tmp = TempUsbTestDir::new("corrupt_byte");
        let staging = tmp.path.join("staging");
        let biblioteca_src = staging.join("biblioteca");
        fs::create_dir_all(&biblioteca_src).unwrap();

        fs::write(staging.join("launcher"), b"ELF_DUMMY_LAUNCHER").unwrap();
        let model_src = staging.join("tier1-emergency.gguf");
        fs::write(&model_src, b"ORIGINAL_MODEL_BYTES_ABCDEF").unwrap();
        let model_sha = compute_file_sha256(&model_src).unwrap();

        fs::write(
            biblioteca_src.join("primeros_auxilios.md"),
            "Presión directa sobre hemorragias externas.",
        )
        .unwrap();

        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher"
biblioteca_dir = "biblioteca"

[[models]]
filename = "tier1-emergency.gguf"
source = "tier1-emergency.gguf"
sha256 = "{model_sha}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("usb_bundle");
        run_pack(&manifest_path, &usb_out).unwrap();
        assert!(run_verify(&usb_out).is_ok());

        // Alterar exactamente 1 byte en el modelo empaquetado
        let packaged_model = usb_out.join("models").join("tier1-emergency.gguf");
        let mut bytes = fs::read(&packaged_model).unwrap();
        bytes[0] ^= 0xFF;
        fs::write(&packaged_model, &bytes).unwrap();

        let err = run_verify(&usb_out).expect_err("verify debe fallar tras corrupción de 1 byte");
        let err_msg = format!("{err:#}");
        assert!(
            err_msg.contains("Discrepancia de SHA-256"),
            "mensaje inesperado: {err_msg}"
        );
        assert!(err_msg.contains("models/tier1-emergency.gguf"));
    }

    #[test]
    fn pack_rejects_source_artifact_when_declared_sha256_mismatches() {
        let tmp = TempUsbTestDir::new("bad_manifest_hash");
        let staging = tmp.path.join("staging");
        let biblioteca_src = staging.join("biblioteca");
        fs::create_dir_all(&biblioteca_src).unwrap();

        fs::write(staging.join("launcher.exe"), b"DUMMY_LAUNCHER").unwrap();
        fs::write(staging.join("corrupted.gguf"), b"ACTUAL_FILE_CONTENT").unwrap();
        fs::write(biblioteca_src.join("nota.txt"), "Contenido de prueba.").unwrap();

        let wrong_hash = "0000000000000000000000000000000000000000000000000000000000000000";
        let manifest_path = staging.join("manifest.toml");
        let manifest_toml = format!(
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"

[[models]]
filename = "tier2-standard.gguf"
source = "corrupted.gguf"
sha256 = "{wrong_hash}"
"#
        );
        fs::write(&manifest_path, manifest_toml).unwrap();

        let usb_out = tmp.path.join("should_not_complete");
        let err = run_pack(&manifest_path, &usb_out)
            .expect_err("pack debe abortar si el SHA-256 del manifiesto no coincide");
        let err_msg = format!("{err:#}");
        assert!(err_msg.contains("Discrepancia de SHA-256"));
        assert!(!usb_out.join(CHECKSUMS_FILENAME).exists());
    }

    #[test]
    fn index_subcommand_creates_and_updates_sqlite_db_directly() {
        let tmp = TempUsbTestDir::new("standalone_index");
        let bib = tmp.path.join("biblioteca");
        fs::create_dir_all(&bib).unwrap();
        fs::write(bib.join("radio.md"), "Frecuencia de emergencia 156.8 MHz.").unwrap();

        let db = tmp.path.join("rag").join("knowledge.sqlite");
        let r1 = run_index(&bib, &db).unwrap();
        assert_eq!(r1.ingested, 1);
        assert_eq!(r1.skipped, 0);

        let r2 = run_index(&bib, &db).unwrap();
        assert_eq!(r2.ingested, 0);
        assert_eq!(r2.skipped, 1);
    }

    #[test]
    fn pack_and_verify_includes_catalog_toml_and_rejects_invalid_toml() {
        let tmp = TempUsbTestDir::new("catalog_pack");
        let staging = tmp.path.join("staging");
        let bib = staging.join("biblioteca");
        fs::create_dir_all(&bib).unwrap();

        fs::write(staging.join("launcher.exe"), b"DUMMY_LAUNCHER_V110").unwrap();
        fs::write(bib.join("manual.md"), "Potabilización por hervor.").unwrap();

        // 1) Probar rechazo cuando catalog_path contiene TOML malformado
        let bad_catalog = staging.join("bad_catalog.toml");
        fs::write(&bad_catalog, "[[models]\nfilename = [unclosed").unwrap();
        let bad_manifest = staging.join("bad_manifest.toml");
        fs::write(
            &bad_manifest,
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
catalog_path = "bad_catalog.toml"
"#,
        )
        .unwrap();
        assert!(run_pack(&bad_manifest, &tmp.path.join("bad_out")).is_err());

        // 2) Probar empaquetado + verificación SHA-256 con catalog.toml válido
        let good_catalog = staging.join("catalog.toml");
        fs::write(
            &good_catalog,
            r#"
[[models]]
filename = "qwen2.5-3b-abliterated.gguf"
display_name = "Qwen 2.5 3B Abliterated"
family = "Qwen"
abliterated = true
specialty = "Técnico offline"
size_mb = 2100
min_ram_mb = 4096
recommended_vram_mb = 3072
"#,
        )
        .unwrap();

        let good_manifest = staging.join("manifest.toml");
        fs::write(
            &good_manifest,
            r#"
launcher_bin = "launcher.exe"
biblioteca_dir = "biblioteca"
catalog_path = "catalog.toml"
"#,
        )
        .unwrap();

        let usb_out = tmp.path.join("good_usb");
        run_pack(&good_manifest, &usb_out).unwrap();

        assert!(usb_out.join("models").join("catalog.toml").is_file());
        let checksums = fs::read_to_string(usb_out.join(CHECKSUMS_FILENAME)).unwrap();
        assert!(checksums.contains("  models/catalog.toml\n"));

        let verify = run_verify(&usb_out).unwrap();
        assert!(verify.verified_files >= 5);
    }
}
