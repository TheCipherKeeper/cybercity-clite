//! `ccl-core` — модель lite-цели и конфигурация `clite`.
//!
//! `Descriptor` — срез runtime-entry из `engine.json` (`cybercity-data`):
//! порты, software, honeypot-профиль. `Config` — TOML + env (`CLITE_*`),
//! параметризуется manage per-target. `Lifecycle` — упрощённый lifecycle
//! наблюдаемой цели.
//!
//! Модули:
//! - [`model`] — enum'ы (зеркало data), `Software`/`HoneypotProfile`, `Descriptor`.
//! - [`config`] — `Config` (TOML+env), `ConfigError`, `TargetIdentity`.
//! - [`lifecycle`] — `State` + `Lifecycle`.

mod config;
mod lifecycle;
mod model;

pub use config::{Config, ConfigError, TargetIdentity};
pub use lifecycle::{Lifecycle, State};
pub use model::{
    AuthMethod, Descriptor, Exposure, HoneypotFingerprint, HoneypotKind, HoneypotProfile, Software,
    SvcKind,
};
