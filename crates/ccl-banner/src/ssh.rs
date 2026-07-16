//! SSH-баннер: `SSH-2.0-<product>_<version>` (realistic) либо tell-версия
//! (honeypot-banner). `default-creds`/`known-cve` — TODO в `vuln_behavior`.

use ccl_core::{HoneypotFingerprint, Software};

pub(crate) fn ssh_banner(sw: Option<&Software>, fp: HoneypotFingerprint) -> Vec<u8> {
    let product = sw
        .map(|s| s.product.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("OpenSSH");
    let version = sw
        .and_then(|s| s.version.as_deref())
        .filter(|s| !s.is_empty())
        .unwrap_or("8.9p1");

    // realistic: правдоподобная строка идентификации SSH-2.0.
    // honeypot-banner: намеренный tell — подозрительная/демаскирующая версия.
    let ident = match fp {
        HoneypotFingerprint::HoneypotBanner => format!("SSH-2.0-{}_CLITE_HONEYPOT\r\n", product),
        // TODO: default-creds/known-cve — полноценное поведение в vuln_behavior.
        _ => format!("SSH-2.0-{}_{}\r\n", product, version),
    };
    ident.into_bytes()
}
