//! BanglaHost Universal Donation SDK — Core Rust Library.
//!
//! Provides configuration management, provider capability abstraction, strict HTTPS/domain
//! security validation, integer minor-unit amount validation, privacy-safe diagnostics,
//! and Windows browser checkout launching without collecting any card or personal data.

pub mod config;
pub mod diagnostics;
pub mod json;
pub mod launcher;
pub mod models;
pub mod provider;
pub mod security;

use std::sync::{Arc, RwLock};

use config::DonationConfiguration;
use diagnostics::{DiagnosticsLogger, LogLevel};
use launcher::{CheckoutLauncher, WindowsBrowserLauncher};
use models::{
    CheckoutRequest, CheckoutResult, DonorRegion, HostApplicationInfo, SdkError, TransactionState,
};
use provider::{create_provider_for_region, ProviderCapabilities};
use security::validate_policy_url;

pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Main reusable SDK coordinator. Thread-safe and designed for multi-product integration.
pub struct DonationSdk {
    state: RwLock<Option<SdkRuntimeState>>,
    logger: Arc<DiagnosticsLogger>,
    launcher: Arc<dyn CheckoutLauncher>,
}

struct SdkRuntimeState {
    config: DonationConfiguration,
    host_app: Option<HostApplicationInfo>,
}

impl Default for DonationSdk {
    fn default() -> Self {
        Self::new()
    }
}

impl DonationSdk {
    /// Creates a new SDK instance with the production Windows browser launcher.
    pub fn new() -> Self {
        Self::with_launcher(Arc::new(WindowsBrowserLauncher))
    }

    /// Creates an SDK instance with a custom `CheckoutLauncher` (useful for automated tests).
    pub fn with_launcher(launcher: Arc<dyn CheckoutLauncher>) -> Self {
        Self {
            state: RwLock::new(None),
            logger: Arc::new(DiagnosticsLogger::new(256)),
            launcher,
        }
    }

    /// Initializes the SDK from a parsed `DonationConfiguration`.
    pub fn initialize(&self, config: DonationConfiguration) -> Result<(), SdkError> {
        config.validate()?;
        if let Some(orig) = config.migrated_from_version {
            self.logger.log(
                LogLevel::Info,
                "config.migration",
                &format!(
                    "Migrated configuration schema from version {orig} to {}.",
                    config.schema_version
                ),
            );
        }
        self.logger.log(
            LogLevel::Info,
            "sdk.lifecycle",
            &format!(
                "Initialized BanglaHost Donation SDK v{SDK_VERSION} (env={}).",
                config.environment
            ),
        );
        let mut guard = self
            .state
            .write()
            .map_err(|_| SdkError::Configuration("Internal state lock poisoned.".to_string()))?;
        *guard = Some(SdkRuntimeState {
            config,
            host_app: None,
        });
        Ok(())
    }

    /// Initializes the SDK directly from a JSON configuration string.
    pub fn initialize_from_json(&self, json: &str) -> Result<(), SdkError> {
        let cfg = DonationConfiguration::from_json_str(json).inspect_err(|e| {
            self.logger
                .log(LogLevel::Error, "config.validation", &e.to_string());
        })?;
        self.initialize(cfg)
    }

    /// Registers or updates host application customization metadata.
    pub fn register_host_application(&self, host: HostApplicationInfo) -> Result<(), SdkError> {
        if host.application_name.trim().is_empty() {
            return Err(SdkError::Validation(
                "Host application name cannot be empty.".to_string(),
            ));
        }
        if let Some(ref url) = host.custom_privacy_policy_url {
            if !url.trim().is_empty() {
                validate_policy_url(url)?;
            }
        }
        let mut guard = self
            .state
            .write()
            .map_err(|_| SdkError::Configuration("Internal state lock poisoned.".to_string()))?;
        let runtime = guard.as_mut().ok_or(SdkError::NotInitialized)?;
        self.logger.log(
            LogLevel::Info,
            "sdk.host",
            &format!(
                "Registered host application '{}' v{}.",
                host.application_name, host.application_version
            ),
        );
        runtime.host_app = Some(host);
        Ok(())
    }

    /// Returns a cloned snapshot of the active configuration.
    pub fn configuration(&self) -> Result<DonationConfiguration, SdkError> {
        let guard = self
            .state
            .read()
            .map_err(|_| SdkError::Configuration("Internal state lock poisoned.".to_string()))?;
        Ok(guard
            .as_ref()
            .ok_or(SdkError::NotInitialized)?
            .config
            .clone())
    }

    /// Queries capabilities for the specified region without modifying state.
    pub fn provider_capabilities(&self, region: DonorRegion) -> Result<ProviderCapabilities, SdkError> {
        let cfg = self.configuration()?;
        let provider = create_provider_for_region(&cfg, region);
        Ok(provider.capabilities())
    }

    /// Validates the donation request and resolves the safe HTTPS checkout URL without launching.
    pub fn prepare_checkout(&self, request: &CheckoutRequest) -> Result<CheckoutResult, SdkError> {
        let cfg = self.configuration()?;
        if !cfg.donation.enabled {
            self.logger.log(
                LogLevel::Warn,
                "checkout.disabled",
                "Checkout attempted while donations are globally disabled.",
            );
            return Err(SdkError::Disabled(
                "Voluntary contributions are disabled in configuration.".to_string(),
            ));
        }

        let provider = create_provider_for_region(&cfg, request.region);
        let caps = provider.capabilities();
        let url = provider
            .build_checkout_url(
                request,
                cfg.donation.minimum_amount_major,
                cfg.donation.maximum_amount_major,
            )
            .inspect_err(|e| {
                self.logger
                    .log(LogLevel::Warn, "checkout.rejected", &e.to_string());
            })?;

        Ok(CheckoutResult {
            provider_id: caps.provider_id,
            provider_display_name: caps.display_name,
            checkout_url: url,
            state: TransactionState::NOT_STARTED,
            is_serverless_session: caps.uses_serverless_session,
            user_notice: "Checkout will open in your default browser. Payment processing, confirmation, and receipts are handled externally by the provider.".to_string(),
        })
    }

    /// Validates, logs, and launches the external HTTPS checkout URL in the default Windows browser.
    /// Transitions transaction state only to `CHECKOUT_OPENED`, never `COMPLETED`.
    pub fn start_checkout(&self, request: &CheckoutRequest) -> Result<CheckoutResult, SdkError> {
        let mut prepared = self.prepare_checkout(request)?;
        self.logger.log(
            LogLevel::Info,
            "checkout.launch",
            &format!(
                "Opening external browser checkout for provider={} region={} currency={} frequency={}.",
                prepared.provider_id,
                request.region.as_str(),
                request.amount.currency.code(),
                request.frequency.as_str()
            ),
        );

        self.launcher
            .open_https_url(&prepared.checkout_url)
            .inspect_err(|e| {
                self.logger
                    .log(LogLevel::Error, "checkout.launch_failed", &e.to_string());
            })?;

        prepared.state = TransactionState::CHECKOUT_OPENED;
        Ok(prepared)
    }

    /// Opens a validated HTTPS policy/refund/terms link in the default browser.
    pub fn open_policy_url(&self, url: &str) -> Result<(), SdkError> {
        let validated = validate_policy_url(url).inspect_err(|e| {
            self.logger
                .log(LogLevel::Warn, "policy.url_rejected", &e.to_string());
        })?;
        self.launcher.open_https_url(&validated)
    }

    /// Exports sanitized JSON diagnostics without secrets or personal donor data.
    pub fn export_diagnostics_json(&self) -> String {
        let env = self
            .configuration()
            .map(|c| c.environment)
            .unwrap_or_else(|_| "uninitialized".to_string());
        self.logger.export_sanitized_json(SDK_VERSION, &env)
    }

    /// Gracefully shuts down the SDK and clears in-memory runtime configuration.
    pub fn shutdown(&self) {
        self.logger.log(
            LogLevel::Info,
            "sdk.lifecycle",
            "Shutting down BanglaHost Donation SDK gracefully.",
        );
        if let Ok(mut guard) = self.state.write() {
            *guard = None;
        }
    }
}
