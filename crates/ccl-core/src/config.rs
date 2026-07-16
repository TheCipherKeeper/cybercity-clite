//! Конфигурация `clite`: TOML + env (`CLITE_*`), `ConfigError`, `TargetIdentity`.

use std::path::Path;

use crate::model::Descriptor;

#[derive(Debug, Clone, thiserror::Error)]
#[error("configuration error: {0}")]
pub struct ConfigError(pub String);

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub target_id: String,
    pub bind_ip: String,
    pub descriptor: Descriptor,
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path.as_ref())
            .map_err(|e| ConfigError(format!("failed to read {:?}: {e}", path.as_ref())))?;
        let mut cfg: Config =
            toml::from_str(&text).map_err(|e| ConfigError(format!("failed to parse TOML: {e}")))?;
        cfg.merge_env();
        cfg.validate()?;
        Ok(cfg)
    }

    fn merge_env(&mut self) {
        if let Ok(v) = std::env::var("CLITE_TARGET_ID") {
            self.target_id = v;
        }
        if let Ok(v) = std::env::var("CLITE_BIND_IP") {
            self.bind_ip = v;
        }
        // TODO: env-mapping для полей дескриптора (CLITE_DESCRIPTOR_KIND и т.п.).
    }

    fn validate(&self) -> Result<(), ConfigError> {
        if self.target_id.trim().is_empty() {
            return Err(ConfigError("target_id is required".into()));
        }
        if self.bind_ip.trim().is_empty() {
            return Err(ConfigError("bind_ip is required".into()));
        }
        self.descriptor.validate()?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct TargetIdentity {
    pub target_id: String,
    pub service_id: String,
    pub bind_ip: String,
}

impl TargetIdentity {
    pub fn from_config(cfg: &Config) -> Self {
        Self {
            target_id: cfg.target_id.clone(),
            service_id: cfg.descriptor.id.clone(),
            bind_ip: cfg.bind_ip.clone(),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AuthMethod, HoneypotFingerprint, HoneypotKind, SvcKind};

    fn good_descriptor_toml() -> &'static str {
        r#"
target_id = "bank-web"
bind_ip   = "127.0.0.1"

[descriptor]
id      = "bank-web"
org_id  = "bank"
name    = "Bank Web"
host    = "bank-web.corp.example"
kind    = "web"
ports   = ["tcp/80", "tcp/443"]

[descriptor.software]
vendor  = "nginx"
product = "nginx"
version = "1.25.3"

[descriptor.honeypot]
kind        = "http"
fingerprint = "realistic"
"#
    }

    #[test]
    fn parses_good_config() {
        let cfg: Config = toml::from_str(good_descriptor_toml()).unwrap();
        cfg.validate().unwrap();
        assert_eq!(cfg.descriptor.id, "bank-web");
        assert_eq!(cfg.descriptor.kind, SvcKind::Web);
        assert_eq!(cfg.descriptor.tcp_ports(), vec![80, 443]);
        assert_eq!(
            cfg.descriptor.honeypot.as_ref().unwrap().fingerprint,
            HoneypotFingerprint::Realistic
        );
    }

    #[test]
    fn denies_unknown_field() {
        let bad = r#"
target_id = "x"
bind_ip = "127.0.0.1"
bogus = true
[descriptor]
id = "x"
org_id = "o"
name = "n"
host = "h.example"
kind = "web"
ports = ["tcp/80"]
"#;
        let res: Result<Config, _> = toml::from_str(bad);
        assert!(res.is_err());
    }

    #[test]
    fn rejects_bad_port_format() {
        let bad = r#"
target_id = "x"
bind_ip = "127.0.0.1"
[descriptor]
id = "x"
org_id = "o"
name = "n"
host = "h.example"
kind = "web"
ports = ["tcp/99999"]
"#;
        let cfg: Config = toml::from_str(bad).unwrap();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_non_kebab_id() {
        let bad = r#"
target_id = "x"
bind_ip = "127.0.0.1"
[descriptor]
id = "Bank_Web"
org_id = "o"
name = "n"
host = "h.example"
kind = "web"
ports = ["tcp/80"]
"#;
        let cfg: Config = toml::from_str(bad).unwrap();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_empty_ports() {
        let bad = r#"
target_id = "x"
bind_ip = "127.0.0.1"
[descriptor]
id = "x"
org_id = "o"
name = "n"
host = "h.example"
kind = "web"
ports = []
"#;
        let cfg: Config = toml::from_str(bad).unwrap();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn defaults_auth_local_and_honeypot_kind() {
        let toml = r#"
target_id = "x"
bind_ip = "127.0.0.1"
[descriptor]
id = "x"
org_id = "o"
name = "n"
host = "h.example"
kind = "web"
ports = ["tcp/22"]
[descriptor.honeypot]
fingerprint = "honeypot-banner"
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        cfg.validate().unwrap();
        assert_eq!(cfg.descriptor.auth, AuthMethod::Local); // default
        let hp = cfg.descriptor.honeypot.unwrap();
        assert_eq!(hp.kind, HoneypotKind::Http); // default
        assert_eq!(hp.fingerprint, HoneypotFingerprint::HoneypotBanner);
    }

    #[test]
    fn tcp_ports_filters_udp() {
        let toml = r#"
target_id = "x"
bind_ip = "127.0.0.1"
[descriptor]
id = "x"
org_id = "o"
name = "n"
host = "h.example"
kind = "dns"
ports = ["tcp/53", "udp/53", "tcp/8080"]
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        assert_eq!(cfg.descriptor.tcp_ports(), vec![53, 8080]);
    }
}
