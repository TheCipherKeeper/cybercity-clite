//! Модель lite-цели: enum'ы (зеркало `cybercity-data/domain/models.py`),
//! подмодели `Software`/`HoneypotProfile` и `Descriptor` runtime-entry.

use std::sync::OnceLock;

use crate::ConfigError;

// ─────────────────────────────────────────────────────────────────────
// Enums — зеркалируют Literal'ы из cybercity-data/domain/models.py.
// ─────────────────────────────────────────────────────────────────────

/// `SvcKind` (models.py:55). kebab-case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SvcKind {
    Web,
    Api,
    Pos,
    Identity,
    Db,
    FileShare,
    Rmm,
    Vpn,
    Ot,
    Cctv,
    Mail,
    Dns,
    Ntp,
    Backup,
    Log,
    Erp,
    Hrms,
    Billing,
    Tickets,
    Wiki,
    Crm,
    PharmacyFront,
    Iot,
}

/// `Exposure` (models.py:81).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Exposure {
    #[default]
    Public,
    Intranet,
    Ot,
    Mgmt,
}

/// `AuthMethod` (models.py:85). Дефолт в data — `local`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuthMethod {
    None,
    #[default]
    Local,
    Sso,
    Mfa,
    Certificate,
}

/// `HoneypotKind` (models.py:119). Дефолт в data — `http`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HoneypotKind {
    #[default]
    Http,
    Ssh,
    Rdp,
    Printer,
    Iot,
    Nas,
    Camera,
    Random,
}

/// `HoneypotFingerprint` (models.py:130). Дефолт в data — `realistic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HoneypotFingerprint {
    #[default]
    Realistic,
    DefaultCreds,
    KnownCve,
    HoneypotBanner,
}

// ─────────────────────────────────────────────────────────────────────
// Подмодели
// ─────────────────────────────────────────────────────────────────────

/// `Software` (models.py:176) — fingerprint продукта для баннера.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Software {
    pub vendor: String,
    pub product: String,
    pub version: Option<String>,
    pub cve_id: Option<String>,
}

/// `HoneypotProfile` — срез `honeypot_profile` из runtime-entry (renderer.py:203).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct HoneypotProfile {
    #[serde(default)]
    pub kind: HoneypotKind,
    #[serde(default)]
    pub fingerprint: HoneypotFingerprint,
    pub os_hint: Option<String>,
    pub note: Option<String>,
}

// ─────────────────────────────────────────────────────────────────────
// Descriptor
// ─────────────────────────────────────────────────────────────────────

/// Дескриптор lite-цели — срез runtime-entry `engine.json`.
/// Поля, которые clite не использует напрямую (ip/network_id/...), опциональны;
/// `bind_ip` для сокетов берётся из `Config`, не из дескриптора.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Descriptor {
    pub id: String,
    pub org_id: String,
    pub name: String,
    pub host: String,
    pub kind: SvcKind,

    #[serde(default)]
    pub exposure: Exposure,
    #[serde(default)]
    pub auth: AuthMethod,

    /// `"tcp/NNNN"` | `"udp/NNNN"` (regex `_PORT`, models.py:142).
    /// MVP биндит только `tcp/`; `udp/` — TODO.
    pub ports: Vec<String>,

    #[serde(default)]
    pub software: Option<Software>,
    #[serde(default)]
    pub honeypot: Option<HoneypotProfile>,

    // Контрактная полнота (опционально для clite):
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub network_id: Option<String>,
}

impl Descriptor {
    pub fn validate(&self) -> Result<(), ConfigError> {
        let kebab = kebab_re();
        let port = port_re();

        if !kebab.is_match(&self.id) {
            return Err(ConfigError(format!(
                "descriptor.id не kebab: {:?}",
                self.id
            )));
        }
        if !kebab.is_match(&self.org_id) {
            return Err(ConfigError(format!(
                "descriptor.org_id не kebab: {:?}",
                self.org_id
            )));
        }
        if let Some(nid) = &self.network_id {
            if !kebab.is_match(nid) {
                return Err(ConfigError(format!(
                    "descriptor.network_id не kebab: {:?}",
                    nid
                )));
            }
        }
        if self.name.trim().is_empty() {
            return Err(ConfigError("descriptor.name пуст".into()));
        }
        if self.ports.is_empty() {
            return Err(ConfigError("descriptor.ports пуст — нечего биндить".into()));
        }
        for p in &self.ports {
            if !port.is_match(p) {
                return Err(ConfigError(format!(
                    "descriptor.ports неверный формат {:?} (ждал tcp/NNNN|udp/NNNN)",
                    p
                )));
            }
        }
        Ok(())
    }

    /// TCP-порты дескриптора (`"tcp/NNNN"` → `NNNN`).
    pub fn tcp_ports(&self) -> Vec<u16> {
        self.ports
            .iter()
            .filter_map(|p| p.strip_prefix("tcp/"))
            .filter_map(|n| n.parse::<u16>().ok())
            .collect()
    }
}

// ─────────────────────────────────────────────────────────────────────
// Regex-хелперы (валидация дескриптора)
// ─────────────────────────────────────────────────────────────────────

fn kebab_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"^[a-z][a-z0-9-]*$").unwrap())
}

fn port_re() -> &'static regex::Regex {
    // Соответствует _PORT из models.py:142 (упрощённо — без полного диапазона 65535).
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"^(tcp|udp)/([0-9]{1,4}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]|6553[0-5])$").unwrap())
}
