//! Parser minimalista de argumentos CLI para `launcher` sin dependencias pesadas.

use anyhow::{Context, Result, bail};

pub const DEFAULT_PORT: u16 = 8080;

pub const USAGE: &str =
    "Uso: launcher [--port <u16>] [--no-browser] [--lan] [--pin <STRING>] [--no-auth]";

/// Opciones de línea de comandos soportadas por `launcher`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOptions {
    pub port: u16,
    pub no_browser: bool,
    pub lan: bool,
    pub pin: Option<String>,
    pub no_auth: bool,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            no_browser: false,
            lan: false,
            pin: None,
            no_auth: false,
        }
    }
}

/// Parsea los argumentos CLI (omitiendo `argv[0]`).
pub fn parse_cli_args<I, S>(args: I) -> Result<CliOptions>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut opts = CliOptions::default();
    let mut iter = args.into_iter();

    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if arg == "--no-browser" {
            opts.no_browser = true;
        } else if arg == "--lan" {
            opts.lan = true;
        } else if arg == "--no-auth" {
            opts.no_auth = true;
        } else if arg == "--port" {
            let next = iter
                .next()
                .context("Se esperaba un número de puerto después de `--port`")?;
            opts.port = parse_port(next.as_ref())?;
        } else if let Some(val) = arg.strip_prefix("--port=") {
            opts.port = parse_port(val)?;
        } else if arg == "--pin" {
            let next = iter
                .next()
                .context("Se esperaba un código PIN después de `--pin`")?;
            opts.pin = Some(validate_pin(next.as_ref())?);
        } else if let Some(val) = arg.strip_prefix("--pin=") {
            opts.pin = Some(validate_pin(val)?);
        } else {
            bail!("Argumento no reconocido: `{arg}`. {USAGE}");
        }
    }

    if opts.pin.is_some() && opts.no_auth {
        bail!("No se puede combinar `--pin` con `--no-auth`. {USAGE}");
    }

    Ok(opts)
}

fn parse_port(raw: &str) -> Result<u16> {
    let port: u16 = raw
        .parse()
        .with_context(|| format!("Puerto inválido `{raw}`: debe ser un entero entre 1 y 65535"))?;
    if port == 0 {
        bail!("El puerto no puede ser 0");
    }
    Ok(port)
}

fn validate_pin(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("El valor de `--pin` no puede estar vacío");
    }
    if trimmed.len() > 64 {
        bail!("El valor de `--pin` no puede superar los 64 caracteres");
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_loopback_port_8080_and_browser_enabled() {
        let opts = parse_cli_args(Vec::<&str>::new()).unwrap();
        assert_eq!(opts.port, 8080);
        assert!(!opts.no_browser);
        assert!(!opts.lan);
        assert_eq!(opts.pin, None);
        assert!(!opts.no_auth);
    }

    #[test]
    fn parses_lan_pin_and_no_auth_options() {
        let opts = parse_cli_args(["--lan", "--pin", "482910", "--port", "9090"]).unwrap();
        assert!(opts.lan);
        assert_eq!(opts.pin.as_deref(), Some("482910"));
        assert_eq!(opts.port, 9090);
        assert!(!opts.no_auth);

        let no_auth_opts = parse_cli_args(["--lan", "--no-auth", "--no-browser"]).unwrap();
        assert!(no_auth_opts.lan);
        assert!(no_auth_opts.no_auth);
        assert!(no_auth_opts.no_browser);
    }

    #[test]
    fn rejects_conflicting_or_invalid_flags() {
        assert!(parse_cli_args(["--port", "0"]).is_err());
        assert!(parse_cli_args(["--port", "abc"]).is_err());
        assert!(parse_cli_args(["--pin", "   "]).is_err());
        assert!(parse_cli_args(["--lan", "--pin", "1234", "--no-auth"]).is_err());
        assert!(parse_cli_args(["--unknown"]).is_err());
    }
}
