//! `ccl-banner` — эмуляция баннера/протокола lite-цели.
//!
//! Чистые функции: по дескриптору и порту вернуть байты, которые `clite`
//! отдаёт подключившемуся (MVP — баннер-only, без полноценного handshake).
//! Эмуляция выбирается по `honeypot.kind` (или по `SvcKind`, если honeypot
//! нет) и модифицируется по `honeypot.fingerprint`.
//!
//! Реализовано полно: `ssh`, `http` + fingerprint `realistic`/`honeypot-banner`.
//! Заглушки (TODO): `rdp`/`printer`/`iot`/`nas`/`camera`/`random` и полноценные
//! `default-creds`/`known-cve`/`vuln_behavior`.
//!
//! Модули по протоколу: [`ssh`], [`http`], [`generic`]; диспетчер — `banner`.

mod generic;
mod http;
mod ssh;

use ccl_core::{Descriptor, HoneypotFingerprint, HoneypotKind, SvcKind};

/// Баннерные байты, которые clite пишет в сокет сразу после accept.
///
/// `port` — конкретный TCP-порт подключения (может влиять на эмуляцию; пока
/// используется только для логирования в вызывающем коде).
pub fn banner(desc: &Descriptor, _port: u16) -> Vec<u8> {
    let kind = emulation_kind(desc);
    let fp = desc
        .honeypot
        .as_ref()
        .map(|h| h.fingerprint)
        .unwrap_or(HoneypotFingerprint::Realistic);
    let sw = desc.software.as_ref();

    match kind {
        EmulationKind::Http => http::http_banner(sw, fp),
        EmulationKind::Ssh => ssh::ssh_banner(sw, fp),
        EmulationKind::Generic => generic::generic_banner(sw, fp),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmulationKind {
    Http,
    Ssh,
    Generic,
}

/// Какую эмуляцию использовать: honeypot.kind имеет приоритет; иначе маппинг
/// по SvcKind сервиса.
fn emulation_kind(desc: &Descriptor) -> EmulationKind {
    if let Some(h) = &desc.honeypot {
        return match h.kind {
            HoneypotKind::Http => EmulationKind::Http,
            HoneypotKind::Ssh => EmulationKind::Ssh,
            // TODO: полноценная эмуляция rdp/printer/iot/nas/camera/random.
            HoneypotKind::Rdp
            | HoneypotKind::Printer
            | HoneypotKind::Iot
            | HoneypotKind::Nas
            | HoneypotKind::Camera
            | HoneypotKind::Random => EmulationKind::Generic,
        };
    }
    match desc.kind {
        SvcKind::Web
        | SvcKind::Api
        | SvcKind::Identity
        | SvcKind::Erp
        | SvcKind::Hrms
        | SvcKind::Billing
        | SvcKind::Tickets
        | SvcKind::Wiki
        | SvcKind::Crm
        | SvcKind::PharmacyFront => EmulationKind::Http,
        // TODO: mapeировать остальные SvcKind на конкретные эмуляции.
        _ => EmulationKind::Generic,
    }
}

#[cfg(test)]
mod tests;
