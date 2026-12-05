//! Parser minimalista de argumentos CLI para `launcher` sin dependencias pesadas.

use anyhow::{Context, Result, bail};

pub const DEFAULT_PORT: u16 = 8080;

/// Opciones de línea de comandos soportadas por `launcher`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliOptions {
    pub port: u16,
    pub no_browser: bool,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            no_browser: false,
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
        } else if arg == "--port" {
            let next = iter
                .next()
                .context("Se esperaba un número de puerto después de `--port`")?;
            opts.port = parse_port(next.as_ref())?;
        } else if let Some(val) = arg.strip_prefix("--port=") {
            opts.port = parse_port(val)?;
        } else {
            bail!("Argumento no reconocido: `{arg}`. Uso: launcher [--port <u16>] [--no-browser]");
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_port_8080_and_browser_enabled() {
        let opts = parse_cli_args(Vec::<&str>::new()).unwrap();
        assert_eq!(opts.port, 8080);
        assert!(!opts.no_browser);
    }

    #[test]
    fn parses_no_browser_and_custom_port() {
        let opts = parse_cli_args(["--no-browser", "--port", "9090"]).unwrap();
        assert_eq!(opts.port, 9090);
        assert!(opts.no_browser);

        let opts_eq = parse_cli_args(["--port=7070"]).unwrap();
        assert_eq!(opts_eq.port, 7070);
        assert!(!opts_eq.no_browser);
    }

    #[test]
    fn rejects_invalid_or_zero_port() {
        assert!(parse_cli_args(["--port", "0"]).is_err());
        assert!(parse_cli_args(["--port", "abc"]).is_err());
        assert!(parse_cli_args(["--unknown"]).is_err());
    }
}
