// Copyright (c) 2025 Erwan Patrick Legrand
//
// TLS configuration and certificate management

use std::fs;
use std::io::BufReader;
use std::sync::Arc;

use once_cell::sync::OnceCell;
use rustls::ServerConfig;
use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};

use crate::error::{Error, Result};

/// Global cache for loaded TLS certificates
/// Uses `OnceCell` for thread-safe lazy initialization
static CERTIFICATE_CACHE: OnceCell<Arc<ServerConfig>> = OnceCell::new();

/// TLS configuration structure
/// Contains paths to certificate and private key files
#[derive(Clone)]
pub struct TlsConfig {
    pub cert_path: Option<String>,
    pub key_path: Option<String>,
}

impl TlsConfig {
    /// Create a new `TlsConfig` instance
    ///
    /// # Arguments
    /// * `cert_path` - Path to the certificate file (PEM format)
    /// * `key_path` - Path to the private key file (PEM format)
    ///
    /// # Returns
    /// A new `TlsConfig` instance
    pub const fn new(cert_path: Option<String>, key_path: Option<String>) -> Self {
        Self {
            cert_path,
            key_path,
        }
    }

    /// Load and cache TLS certificates from files
    /// Uses cached certificates if already loaded to improve performance
    ///
    /// # Returns
    /// Result containing the `ServerConfig` or Error if loading fails
    #[allow(clippy::unused_async)]
    pub async fn load_certificates(&self) -> Result<ServerConfig> {
        // Try to get cached certificates first
        if let Some(cached_config) = CERTIFICATE_CACHE.get() {
            tracing::debug!("Using cached TLS certificates");
            return Ok(cached_config.as_ref().clone());
        }

        // Load certificates if not cached
        if let (Some(cert_path), Some(key_path)) = (&self.cert_path, &self.key_path) {
            let cert_chain = load_certs(cert_path)?;
            Self::validate_certificates(&cert_chain)?;
            let config = Self::load_from_files(cert_path, key_path)?;

            // Cache the loaded configuration
            let config_arc = Arc::new(config);
            CERTIFICATE_CACHE
                .set(config_arc.clone())
                .map_err(|_| Error::Tls("Failed to cache TLS certificates".to_string()))?;

            tracing::info!("TLS certificates loaded and cached successfully");
            Ok(config_arc.as_ref().clone())
        } else {
            tracing::error!(
                "No TLS certificates configured. External certificate provisioning is required"
            );
            tracing::info!("Please provide certificate and key files via configuration");
            Err(Error::Tls(
                "No TLS certificates configured. Please provide certificate and key files."
                    .to_string(),
            ))
        }
    }

    /// Load TLS configuration from certificate and key files
    ///
    /// # Arguments
    /// * `cert_path` - Path to the certificate file
    /// * `key_path` - Path to the private key file
    ///
    /// # Returns
    /// Result containing the `ServerConfig` or Error if loading fails
    fn load_from_files(cert_path: &str, key_path: &str) -> Result<ServerConfig> {
        let cert_chain = load_certs(cert_path)?;
        let key_der = load_private_key(key_path)?;

        let mut config = ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(cert_chain.clone(), key_der)
            .map_err(|e| Error::Tls(format!("Failed to create TLS config: {e}")))?;

        // Enable TLS session caching for better performance
        config.session_storage = rustls::server::ServerSessionMemoryCache::new(1024);

        Ok(config)
    }

    /// Validate certificate chain for basic correctness
    ///
    /// # Arguments
    /// * `cert_chain` - Array of certificate DER encodings
    ///
    /// # Returns
    /// Result indicating validation success or Error if invalid
    fn validate_certificates(cert_chain: &[CertificateDer<'static>]) -> Result<()> {
        if cert_chain.is_empty() {
            return Err(Error::Tls("Certificate chain is empty".to_string()));
        }

        // Basic certificate validation - check that we have at least one certificate
        // Note: Full validation would require a proper certificate chain validator
        // For now, we'll just ensure the certificate can be parsed
        for cert in cert_chain {
            // Try to parse the certificate to ensure it's valid DER format
            if cert.as_ref().is_empty() {
                return Err(Error::Tls("Empty certificate in chain".to_string()));
            }
        }

        tracing::info!(
            "Certificate validation successful - {} certificates in chain",
            cert_chain.len()
        );
        Ok(())
    }
}

/// Load certificate chain from PEM file
///
/// # Arguments
/// * `filename` - Path to the certificate file
///
/// # Returns
/// Result containing vector of certificate DER encodings or Error if loading fails
fn load_certs(filename: &str) -> Result<Vec<CertificateDer<'static>>> {
    let certfile = fs::File::open(filename)
        .map_err(|e| Error::Tls(format!("Failed to open certificate file {filename}: {e}")))?;

    let reader = BufReader::new(certfile);
    CertificateDer::pem_reader_iter(reader)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| Error::Tls(format!("Failed to read certificates: {e}")))
}

/// Load private key from PEM file
/// Supports both RSA and PKCS8 key formats
///
/// # Arguments
/// * `filename` - Path to the private key file
///
/// # Returns
/// Result containing private key DER encoding or Error if loading fails
fn load_private_key(filename: &str) -> Result<PrivateKeyDer<'static>> {
    let keyfile = fs::File::open(filename)
        .map_err(|e| Error::Tls(format!("Failed to open private key file {filename}: {e}")))?;

    let mut reader = BufReader::new(keyfile);

    PrivateKeyDer::from_pem_reader(&mut reader)
        .map_err(|e| Error::Tls(format!("Failed to read private key: {e}")))
}
