//! Quebec Law 25 (Act respecting the protection of personal information in the private sector)
//! core for Laravel for Rust, on the [`laravel_rust_privacy`] engine: personal and sensitive
//! information, information communicated outside Quebec and information collected with
//! profiling technology, typed on each column; plus a provider that keys hashing with
//! `QUEBEC_HASH_KEY`.
//!
//! Inventory, export, anonymization, retention, the audit log, the consent ledger and
//! k-anonymity are the engine's: use them through [`privacy`].

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use laravel_rust_privacy as privacy;
pub use laravel_rust_privacy::{Field, ModelSpec, Strategy};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataCategory {
    /// Personal information: any information concerning a natural person that allows them to be
    /// identified (s. 2).
    Personal,
    /// Sensitive personal information (s. 12): due to its medical, biometric or otherwise
    /// intimate nature, or the context of its use or communication, it entails a high level of
    /// reasonable expectation of privacy. Its use for another purpose needs express consent.
    Sensitive,
}

impl DataCategory {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Sensitive => "sensitive",
        }
    }
}

/// Law 25 details on a privacy [`Field`]: they show in the inventory (`privacy:inventory`).
pub trait QuebecField {
    /// `category`: personal (default when unset) or sensitive.
    #[must_use]
    fn category(self, category: DataCategory) -> Self;
    /// `purpose`: why the information is collected (s. 4).
    #[must_use]
    fn purpose(self, purpose: &str) -> Self;
    /// `outside_quebec`: true, the column is communicated outside Quebec (a privacy impact
    /// assessment first, s. 17).
    #[must_use]
    fn outside_quebec(self) -> Self;
    /// `profiling`: true, the column is collected with technology that identifies, locates or
    /// profiles the person (s. 8.1).
    #[must_use]
    fn profiling(self) -> Self;
}

impl QuebecField for Field {
    fn category(self, category: DataCategory) -> Self {
        self.detail("category", category.as_str())
    }

    fn purpose(self, purpose: &str) -> Self {
        self.detail("purpose", purpose)
    }

    fn outside_quebec(self) -> Self {
        self.detail("outside_quebec", "true")
    }

    fn profiling(self) -> Self {
        self.detail("profiling", "true")
    }
}

/// The privacy engine's provider, with the hash key from `QUEBEC_HASH_KEY` (then
/// `PRIVACY_HASH_KEY`, then `APP_KEY`). Register it instead of `PrivacyServiceProvider`.
#[derive(Debug, Clone, Default)]
pub struct QuebecServiceProvider {
    privacy: privacy::PrivacyServiceProvider,
}

impl QuebecServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn model(mut self, model: ModelSpec) -> Self {
        self.privacy = self.privacy.model(model);
        self
    }

    /// A consent purpose, as on `PrivacyServiceProvider`.
    #[must_use]
    pub fn purpose(mut self, name: impl Into<String>, purpose: privacy::Purpose) -> Self {
        self.privacy = self.privacy.purpose(name, purpose);
        self
    }
}

impl ServiceProvider for QuebecServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        self.privacy.config(config, env);
        if let Some(key) = env
            .get::<String>("QUEBEC_HASH_KEY")
            .filter(|key| !key.is_empty())
        {
            let mut privacy = config.section::<privacy::PrivacyConfig>().clone();
            privacy.hash_key = key;
            config.set(privacy);
        }
    }

    fn register(&self, app: &mut Registrar) {
        self.privacy.register(app);
    }
}
