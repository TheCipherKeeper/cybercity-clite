//! Generic-заглушка: `rdp`/`printer`/`iot`/`nas`/`camera`/`random` и unmapped
//! `SvcKind`. TODO — per-kind first-bytes (RDP — X224 connection request;
//! printer — PJL/PostScript banner; IoT — vendor ident; и т.д.).

use ccl_core::{HoneypotFingerprint, Software};

pub(crate) fn generic_banner(sw: Option<&Software>, fp: HoneypotFingerprint) -> Vec<u8> {
    let product = sw.map(|s| s.product.as_str()).unwrap_or("unknown");
    let tell = match fp {
        HoneypotFingerprint::HoneypotBanner => " [clite-honeypot]",
        _ => "",
    };
    format!("clite-stub/{}{}\r\n", product, tell).into_bytes()
}
