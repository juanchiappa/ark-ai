//! Modo Servidor LAN offline: detección de IP local sin tráfico externo, PIN criptográfico y QR SVG.

use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use qrcode::QrCode;
use qrcode::render::svg;

use crate::cli::CliOptions;

/// Configuración activa del Modo Servidor LAN calculada al arrancar `launcher`.
#[derive(Debug, Clone)]
pub struct LanRuntimeConfig {
    pub lan_enabled: bool,
    pub lan_url: Option<String>,
    pub qr_svg: Option<String>,
    pub pin: Option<String>,
    pub session_token: Option<String>,
}

impl LanRuntimeConfig {
    /// Inicializa la configuración LAN según los flags CLI recibidos.
    pub fn from_cli(cli: &CliOptions) -> Self {
        if !cli.lan {
            return Self {
                lan_enabled: false,
                lan_url: None,
                qr_svg: None,
                pin: None,
                session_token: None,
            };
        }

        let detected_ip = detect_lan_ipv4();
        let lan_url = detected_ip.map(|ip| format!("http://{ip}:{}", cli.port));
        let qr_svg = lan_url.as_deref().and_then(|url| match generate_qr_svg(url) {
            Ok(svg_markup) => Some(svg_markup),
            Err(err) => {
                tracing::warn!(error = %err, "No se pudo renderizar el código QR SVG para la URL LAN");
                None
            }
        });

        if cli.no_auth {
            return Self {
                lan_enabled: true,
                lan_url,
                qr_svg,
                pin: None,
                session_token: None,
            };
        }

        let pin = cli.pin.clone().unwrap_or_else(generate_six_digit_pin);
        let session_token = generate_session_token_hex();

        Self {
            lan_enabled: true,
            lan_url,
            qr_svg,
            pin: Some(pin),
            session_token: Some(session_token),
        }
    }

    /// Indica si los clientes remotos (no loopback) deben autenticarse mediante cookie de sesión.
    pub fn auth_required(&self) -> bool {
        self.lan_enabled && self.pin.is_some()
    }
}

/// Detecta la dirección IPv4 de la interfaz de red local consultando únicamente la tabla de
/// ruteo del kernel mediante `UdpSocket::connect` (no transmite ningún paquete a la red).
///
/// Prueba primero `192.0.2.1:80` (RFC 5737 TEST-NET-1) y, si no existe gateway por defecto
/// (ej. router Wi-Fi aislado *air-gapped* o hotspot móvil sin salida WAN), consulta subredes
/// privadas RFC 1918 habituales.
pub fn detect_lan_ipv4() -> Option<Ipv4Addr> {
    const PROBE_TARGETS: &[&str] = &[
        "192.0.2.1:80",
        "192.168.1.1:80",
        "192.168.0.1:80",
        "192.168.43.1:80",
        "192.168.4.1:80",
        "10.0.0.1:80",
        "172.16.0.1:80",
    ];

    for target in PROBE_TARGETS {
        let Ok(socket) = UdpSocket::bind("0.0.0.0:0") else {
            return None;
        };
        if socket.connect(target).is_ok()
            && let Ok(local_addr) = socket.local_addr()
            && let IpAddr::V4(ipv4) = local_addr.ip()
            && !ipv4.is_loopback()
            && !ipv4.is_unspecified()
        {
            return Some(ipv4);
        }
    }

    None
}

/// Genera un código QR en SVG 100 % offline listo para incrustarse en la consola web.
pub fn generate_qr_svg(content: &str) -> Result<String> {
    let code = QrCode::new(content.as_bytes())
        .with_context(|| format!("No se pudo codificar el texto `{content}` en matriz QR"))?;

    let raw_svg = code
        .render::<svg::Color<'_>>()
        .min_dimensions(200, 200)
        .quiet_zone(true)
        .dark_color(svg::Color("#0b0e11"))
        .light_color(svg::Color("#ffffff"))
        .build();

    let svg_markup = match raw_svg.find("<svg") {
        Some(idx) => raw_svg[idx..].to_string(),
        None => raw_svg,
    };

    Ok(svg_markup)
}

/// Genera un PIN aleatorio uniforme de 6 dígitos (`000000`–`999999`) usando entropía del SO.
pub fn generate_six_digit_pin() -> String {
    // Muestreo por rechazo para eliminar sesgo modular (4_294_000_000 es múltiplo exacto de 1_000_000).
    const LIMIT: u32 = 4_294_000_000;
    let mut buf = [0u8; 4];

    for _ in 0..16 {
        if getrandom::getrandom(&mut buf).is_ok() {
            let sample = u32::from_le_bytes(buf);
            if sample < LIMIT {
                return format!("{:06}", sample % 1_000_000);
            }
        }
    }

    // Fallback determinista sin pánico si el generador del SO fallara en un entorno embebido exótico.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let mixed = nanos ^ std::process::id().wrapping_mul(2_654_435_761);
    format!("{:06}", mixed % 1_000_000)
}

/// Genera un token de sesión hexadecimal de 256 bits (64 caracteres) usando entropía del SO.
pub fn generate_session_token_hex() -> String {
    let mut bytes = [0u8; 32];
    if getrandom::getrandom(&mut bytes).is_err() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        for (idx, b) in bytes.iter_mut().enumerate() {
            let shift = (idx % 16) * 8;
            let byte_val = u8::try_from((nanos >> shift) & 0xFF).unwrap_or(0xA5);
            *b = byte_val ^ u8::try_from(idx).unwrap_or(0);
        }
    }

    let mut hex = String::with_capacity(64);
    for b in bytes {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// Comparación en tiempo constante para evitar ataques de temporización sobre PIN o cookie en LAN.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_offline_qr_svg_markup() {
        let svg_str = generate_qr_svg("http://192.168.1.42:8080").unwrap();
        assert!(svg_str.contains("<svg"));
        assert!(svg_str.contains("</svg>"));
        assert!(svg_str.contains("<path") || svg_str.contains("<rect"));
        assert!(!svg_str.starts_with("<?xml"));
    }

    #[test]
    fn generates_six_digit_pins_and_64_char_session_tokens() {
        let pin = generate_six_digit_pin();
        assert_eq!(pin.len(), 6);
        assert!(pin.chars().all(|c| c.is_ascii_digit()));

        let tok = generate_session_token_hex();
        assert_eq!(tok.len(), 64);
        assert!(tok.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn constant_time_comparison_matches_accurately() {
        assert!(constant_time_eq(b"492018", b"492018"));
        assert!(!constant_time_eq(b"492018", b"492019"));
        assert!(!constant_time_eq(b"492018", b"49201"));
    }
}
