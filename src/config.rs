// Copyright (c) 2025 Erwan Patrick Legrand

use std::net::IpAddr;

use config::{Config as ConfigBuilder, ConfigError, Environment, File};
use serde::{Deserialize, Serialize};

/// Application configuration structure
/// Contains all configurable parameters for the server
/// Values can be set via environment variables with the AXUM_ prefix
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub host: IpAddr,
    pub http_port: u16,
    pub https_port: Option<u16>,
    pub tls_enabled: bool,
    pub cert_path: Option<String>,
    pub key_path: Option<String>,
    pub log_level: String,
    pub metrics_enabled: bool,

    // Request body size limit in bytes (default: 1MB)
    pub max_request_body_size: usize,

    // Request timeout in seconds (default: 30 seconds)
    pub request_timeout_secs: u64,

    // Connection limits and backpressure
    pub max_concurrent_connections: usize,
    pub max_requests_per_connection: usize,
    pub load_shed_at: usize,

    // Graceful shutdown timeout in seconds
    pub shutdown_timeout_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".parse().unwrap(),
            http_port: 3000,
            https_port: Some(3443),
            tls_enabled: false,
            cert_path: None,
            key_path: None,
            log_level: "info".to_string(),
            metrics_enabled: true,

            // Request body size limit: 1MB (1,048,576 bytes)
            max_request_body_size: 1024 * 1024,

            // Request timeout: 30 seconds
            request_timeout_secs: 30,

            // Connection limits
            max_concurrent_connections: 1000,
            max_requests_per_connection: 100,
            load_shed_at: 800,

            // Graceful shutdown timeout: 30 seconds
            shutdown_timeout_secs: 30,
        }
    }
}

impl Config {
    /// Load configuration from environment variables and optional config file
    ///
    /// # Returns
    /// Result containing the configuration or `ConfigError` if loading fails
    #[allow(clippy::cast_possible_wrap)]
    pub fn from_env() -> Result<Self, ConfigError> {
        let default_config = Self::default();

        let builder = ConfigBuilder::builder()
            // Set defaults from the Default implementation
            .set_default("host", default_config.host.to_string())?
            .set_default("http_port", default_config.http_port)?
            .set_default("https_port", default_config.https_port)?
            .set_default("tls_enabled", default_config.tls_enabled)?
            .set_default("log_level", default_config.log_level)?
            .set_default("metrics_enabled", default_config.metrics_enabled)?
            .set_default(
                "max_request_body_size",
                default_config.max_request_body_size as i64,
            )?
            .set_default("request_timeout_secs", default_config.request_timeout_secs)?
            .set_default(
                "max_concurrent_connections",
                default_config.max_concurrent_connections as i64,
            )?
            .set_default(
                "max_requests_per_connection",
                default_config.max_requests_per_connection as i64,
            )?
            .set_default("load_shed_at", default_config.load_shed_at as i64)?
            .set_default(
                "shutdown_timeout_secs",
                default_config.shutdown_timeout_secs as i64,
            )?
            // Load from file if exists
            .add_source(File::with_name("config").required(false))
            // Load from environment
            .add_source(Environment::with_prefix("AXUM").separator("__"));

        let config: Self = builder.build()?.try_deserialize()?;

        Ok(config)
    }
}
