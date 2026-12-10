//! Orquestación de los subcomandos `index`, `pack` y `verify` para distribuciones USB portables.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use rag_engine::{IngestReport, KnowledgeBase};

use crate::checksum::{
    ChecksumEntry, compute_file_sha256, portable_rel_path, read_checksums_file,
    verify_expected_sha256, write_checksums_file,
};
use crate::manifest::PackManifest;

pub const CHECKSUMS_FILENAME: &str = "CHECKSUMS.sha256";
pub const WINDOWS_BAT_FILENAME: &str = "INICIAR_WINDOWS.bat";
pub const LINUX_SH_FILENAME: &str = "iniciar_linux.sh";
pub const WINDOWS_LAN_BAT_FILENAME: &str = "INICIAR_SERVIDOR_LAN_WINDOWS.bat";
pub const LINUX_LAN_SH_FILENAME: &str = "iniciar_servidor_lan_linux.sh";

/// Contenido de `INICIAR_WINDOWS.bat` forzando saltos de línea CRLF (`\r\n`).
const WINDOWS_BAT_CONTENT: &str = "\
@echo off\r\n\
setlocal\r\n\
echo Iniciando ark-ai en modo 100%% offline...\r\n\
\"%~dp0launcher.exe\" %*\r\n\
endlocal\r\n";

/// Contenido de `iniciar_linux.sh` forzando saltos de línea LF (`\n`).
const LINUX_SH_CONTENT: &str = "\
#!/usr/bin/env sh\n\
set -eu\n\
exec \"$(dirname \"$0\")/launcher\" \"$@\"\n";

/// Contenido de `INICIAR_SERVIDOR_LAN_WINDOWS.bat` forzando saltos de línea CRLF (`\r\n`).
const WINDOWS_LAN_BAT_CONTENT: &str = "\
@echo off\r\n\
setlocal\r\n\
echo Iniciando ark-ai en Modo Servidor LAN 100%% offline (llama-server aislado en 127.0.0.1)...\r\n\
\"%~dp0launcher.exe\" --lan %*\r\n\
endlocal\r\n";

/// Contenido de `iniciar_servidor_lan_linux.sh` forzando saltos de línea LF (`\n`).
const LINUX_LAN_SH_CONTENT: &str = "\
#!/usr/bin/env sh\n\
set -eu\n\
exec \"$(dirname \"$0\")/launcher\" --lan \"$@\"\n";

/// Resumen devuelto por `usb-builder pack`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackReport {
    pub ingest_report: IngestReport,
    pub checksummed_files: usize,
    pub checksums_path: PathBuf,
}

/// Resumen devuelto por `usb-builder verify`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    pub verified_files: usize,
    pub sqlite_checked: PathBuf,
}

/// Ejecuta `usb-builder index --biblioteca <dir> --db <knowledge.sqlite>`.
pub fn run_index(biblioteca_dir: &Path, db_path: &Path) -> Result<IngestReport> {
    let mut kb = KnowledgeBase::open(db_path)?;
    kb.ingest_directory(biblioteca_dir)
}

/// Ejecuta `usb-builder pack --manifest <manifest.toml> --out <dest_dir>`.
pub fn run_pack(manifest_path: &Path, out_dir: &Path) -> Result<PackReport> {
    let manifest = PackManifest::load_from_file(manifest_path)?;

    // 1. Validación previa de todos los artefactos fuente y sus hashes SHA-256 antes de copiar
    if !manifest.launcher_bin.is_file() {
        bail!(
            "El binario launcher `{}` no existe o no es un archivo regular",
            manifest.launcher_bin.display()
        );
    }
    if let Some(ref expected) = manifest.launcher_sha256 {
        verify_expected_sha256(&manifest.launcher_bin, expected, "launcher_bin")?;
    }

    if !manifest.biblioteca_dir.is_dir() {
        bail!(
            "El directorio biblioteca_dir `{}` no existe o no es un directorio",
            manifest.biblioteca_dir.display()
        );
    }

    if let Some(ref catalog_src) = manifest.catalog_path {
        if !catalog_src.is_file() {
            bail!(
                "El archivo catalog_path `{}` no existe o no es un archivo regular",
                catalog_src.display()
            );
        }
        let catalog_raw = fs::read_to_string(catalog_src)
            .with_context(|| format!("No se pudo leer catalog_path `{}`", catalog_src.display()))?;
        let parsed_catalog: toml::Value = toml::from_str(&catalog_raw).with_context(|| {
            format!(
                "El archivo catalog_path `{}` no contiene TOML válido",
                catalog_src.display()
            )
        })?;
        if let Some(models_val) = parsed_catalog.get("models")
            && !models_val.is_array()
        {
            bail!(
                "El campo `models` dentro de `{}` debe ser una lista `[[models]]`",
                catalog_src.display()
            );
        }
    }

    for engine in &manifest.engines {
        if !engine.source.is_file() {
            bail!(
                "El binario de motor `{}` (backend `{}`) no existe o no es un archivo",
                engine.source.display(),
                engine.backend
            );
        }
        if let Some(ref expected) = engine.sha256 {
            verify_expected_sha256(
                &engine.source,
                expected,
                &format!("engine `{}`", engine.backend),
            )?;
        }
    }

    for model in &manifest.models {
        if !model.source.is_file() {
            bail!(
                "El modelo `{}` (`{}`) no existe o no es un archivo",
                model.filename,
                model.source.display()
            );
        }
        if let Some(ref expected) = model.sha256 {
            verify_expected_sha256(
                &model.source,
                expected,
                &format!("model `{}`", model.filename),
            )?;
        }
    }

    // 2. Creación de la estructura portable en <dest_dir>
    let engines_root = out_dir.join("engines");
    let models_root = out_dir.join("models");
    let biblioteca_dest = out_dir.join("biblioteca");
    let rag_root = out_dir.join("rag");

    for dir in [&engines_root, &models_root, &biblioteca_dest, &rag_root] {
        fs::create_dir_all(dir)
            .with_context(|| format!("No se pudo crear el directorio `{}`", dir.display()))?;
    }

    let mut tracked_files: Vec<PathBuf> = Vec::new();

    // 3. Copiar launcher[.exe]
    let launcher_name = manifest
        .launcher_bin
        .file_name()
        .context("Nombre de archivo inválido para `launcher_bin`")?;
    let launcher_dest = out_dir.join(launcher_name);
    fs::copy(&manifest.launcher_bin, &launcher_dest).with_context(|| {
        format!(
            "Error al copiar launcher hacia `{}`",
            launcher_dest.display()
        )
    })?;
    set_executable_if_unix(&launcher_dest)?;
    tracked_files.push(launcher_dest);

    // 4. Copiar motores opcionales
    for engine in &manifest.engines {
        let backend_dir = engines_root.join(&engine.backend);
        fs::create_dir_all(&backend_dir)?;
        let file_name = match engine.target_filename {
            Some(ref custom) => custom.as_str(),
            None => engine
                .source
                .file_name()
                .and_then(|n| n.to_str())
                .context("Nombre inválido en `engines[].source`")?,
        };
        let engine_dest = backend_dir.join(file_name);
        fs::copy(&engine.source, &engine_dest).with_context(|| {
            format!(
                "Error al copiar motor `{}` hacia `{}`",
                engine.backend,
                engine_dest.display()
            )
        })?;
        set_executable_if_unix(&engine_dest)?;
        tracked_files.push(engine_dest);
    }

    // 5. Copiar modelos opcionales y catalog.toml (si fue declarado)
    for model in &manifest.models {
        let model_dest = models_root.join(&model.filename);
        fs::copy(&model.source, &model_dest).with_context(|| {
            format!(
                "Error al copiar modelo `{}` hacia `{}`",
                model.filename,
                model_dest.display()
            )
        })?;
        tracked_files.push(model_dest);
    }

    if let Some(ref catalog_src) = manifest.catalog_path {
        let catalog_dest = models_root.join("catalog.toml");
        fs::copy(catalog_src, &catalog_dest).with_context(|| {
            format!(
                "Error al copiar catalog_path hacia `{}`",
                catalog_dest.display()
            )
        })?;
        tracked_files.push(catalog_dest);
    }

    // 6. Copiar recursivamente biblioteca/
    copy_directory_recursive(
        &manifest.biblioteca_dir,
        &biblioteca_dest,
        &mut tracked_files,
    )?;

    // 7. Construir <dest_dir>/rag/knowledge.sqlite desde <dest_dir>/biblioteca
    let db_dest = rag_root.join("knowledge.sqlite");
    if db_dest.exists() {
        fs::remove_file(&db_dest)
            .with_context(|| format!("No se pudo limpiar base previa `{}`", db_dest.display()))?;
    }
    let ingest_report = {
        let mut kb = KnowledgeBase::open(&db_dest)?;
        kb.ingest_directory(&biblioteca_dest)?
    };
    tracked_files.push(db_dest);

    // 8. Generar scripts plug-and-play locales y LAN (CRLF para Windows, LF + chmod +x para Linux)
    let win_bat_path = out_dir.join(WINDOWS_BAT_FILENAME);
    fs::write(&win_bat_path, WINDOWS_BAT_CONTENT.as_bytes())
        .with_context(|| format!("Error al escribir `{}`", win_bat_path.display()))?;
    tracked_files.push(win_bat_path);

    let linux_sh_path = out_dir.join(LINUX_SH_FILENAME);
    fs::write(&linux_sh_path, LINUX_SH_CONTENT.as_bytes())
        .with_context(|| format!("Error al escribir `{}`", linux_sh_path.display()))?;
    set_executable_if_unix(&linux_sh_path)?;
    tracked_files.push(linux_sh_path);

    let win_lan_bat_path = out_dir.join(WINDOWS_LAN_BAT_FILENAME);
    fs::write(&win_lan_bat_path, WINDOWS_LAN_BAT_CONTENT.as_bytes())
        .with_context(|| format!("Error al escribir `{}`", win_lan_bat_path.display()))?;
    tracked_files.push(win_lan_bat_path);

    let linux_lan_sh_path = out_dir.join(LINUX_LAN_SH_FILENAME);
    fs::write(&linux_lan_sh_path, LINUX_LAN_SH_CONTENT.as_bytes())
        .with_context(|| format!("Error al escribir `{}`", linux_lan_sh_path.display()))?;
    set_executable_if_unix(&linux_lan_sh_path)?;
    tracked_files.push(linux_lan_sh_path);

    // 9. Generar <dest_dir>/CHECKSUMS.sha256
    let mut checksum_entries = Vec::with_capacity(tracked_files.len());
    for file_path in &tracked_files {
        let rel_path = portable_rel_path(out_dir, file_path)?;
        let sha256 = compute_file_sha256(file_path)?;
        checksum_entries.push(ChecksumEntry { sha256, rel_path });
    }

    let checksums_path = out_dir.join(CHECKSUMS_FILENAME);
    write_checksums_file(&checksums_path, &checksum_entries)?;

    Ok(PackReport {
        ingest_report,
        checksummed_files: checksum_entries.len(),
        checksums_path,
    })
}

/// Ejecuta `usb-builder verify --dir <usb_dir>`.
pub fn run_verify(usb_dir: &Path) -> Result<VerifyReport> {
    if !usb_dir.is_dir() {
        bail!(
            "El directorio de distribución `{}` no existe",
            usb_dir.display()
        );
    }

    let checksums_path = usb_dir.join(CHECKSUMS_FILENAME);
    if !checksums_path.is_file() {
        bail!(
            "No se encontró `{}` en `{}`",
            CHECKSUMS_FILENAME,
            usb_dir.display()
        );
    }

    let entries = read_checksums_file(&checksums_path)?;
    for item in &entries {
        let target_path = resolve_rel_slashes(usb_dir, &item.rel_path);
        if !target_path.is_file() {
            bail!(
                "Archivo faltante en la distribución USB: `{}` (esperado en `{}`)",
                item.rel_path,
                target_path.display()
            );
        }
        verify_expected_sha256(&target_path, &item.sha256, &item.rel_path)?;
    }

    let db_path = usb_dir.join("rag").join("knowledge.sqlite");
    if !db_path.is_file() {
        bail!(
            "Base de conocimiento obligatoria no encontrada en `{}`",
            db_path.display()
        );
    }

    // Abrir en modo solo lectura (compatible con USBs protegidos contra escritura) y validar esquema v1 + sonda FTS5
    let kb = KnowledgeBase::open_read_only(&db_path).with_context(|| {
        format!(
            "La base SQLite `{}` está corrupta o posee un esquema incompatible",
            db_path.display()
        )
    })?;
    kb.search_fts("ark_integrity_check", 1).with_context(|| {
        format!(
            "Fallo al verificar índice FTS5 dentro de `{}`",
            db_path.display()
        )
    })?;

    Ok(VerifyReport {
        verified_files: entries.len(),
        sqlite_checked: db_path,
    })
}

fn copy_directory_recursive(
    src_dir: &Path,
    dst_dir: &Path,
    copied_files: &mut Vec<PathBuf>,
) -> Result<()> {
    fs::create_dir_all(dst_dir)?;
    let mut entries: Vec<_> = fs::read_dir(src_dir)?.collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let src_path = entry.path();
        let dst_path = dst_dir.join(entry.file_name());
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            copy_directory_recursive(&src_path, &dst_path, copied_files)?;
        } else if file_type.is_file() {
            fs::copy(&src_path, &dst_path).with_context(|| {
                format!(
                    "Error al copiar `{}` hacia `{}`",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            copied_files.push(dst_path);
        }
    }

    Ok(())
}

fn resolve_rel_slashes(root: &Path, rel: &str) -> PathBuf {
    let mut out = root.to_path_buf();
    for part in rel.split('/') {
        out.push(part);
    }
    out
}

fn set_executable_if_unix(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(path)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms)
            .with_context(|| format!("No se pudo asignar permiso +x a `{}`", path.display()))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}
