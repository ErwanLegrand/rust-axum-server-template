// Copyright (c) 2025 Erwan Patrick Legrand
//
// Rust Axum Server Template - Main entry point
#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::similar_names)]

use std::{net::SocketAddr, time::Duration};

use axum::routing::{Router, get};

use tower::ServiceBuilder;
use tower::limit::ConcurrencyLimitLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::{cors::CorsLayer, timeout::TimeoutLayer, trace::TraceLayer};

// Use jemalloc as the global allocator for better memory management
// This is particularly useful for high-performance HTTP servers
#[global_allocator]
static GLOBAL: jemallocator::Jemalloc = jemallocator::Jemalloc;

// Main application module containing the server entry point
// This module sets up the Axum router, configures middleware,
// and manages server lifecycle including graceful shutdown

mod config;
mod error;
mod handlers;
mod tls;

use config::Config;
use error::Result as AppResult;
use handlers::{health_check, root};
use tls::TlsConfig;

/// Main entry point for the application
/// Initializes logging, loads configuration, sets up the router,
/// and starts the HTTP/HTTPS servers with graceful shutdown handling
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Load configuration
    let config = Config::from_env()?;

    // Build the application with routes
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
                .layer(tower_http::compression::CompressionLayer::new())
                .layer(TimeoutLayer::with_status_code(
                    axum::http::StatusCode::REQUEST_TIMEOUT,
                    Duration::from_secs(config.request_timeout_secs),
                ))
                .layer(ConcurrencyLimitLayer::new(
                    config.max_concurrent_connections,
                )),
        )
        .layer(RequestBodyLimitLayer::new(config.max_request_body_size));

    let (shutdown_sender, shutdown_receiver) = tokio::sync::watch::channel(());
    let mut tasks = tokio::task::JoinSet::new();

    // Start servers
    if config.tls_enabled {
        if let Some(https_port) = config.https_port {
            let tls_config = TlsConfig::new(config.cert_path.clone(), config.key_path.clone());
            let http_addr = SocketAddr::from((config.host, config.http_port));
            let https_addr = SocketAddr::from((config.host, https_port));

            let http_app = app.clone();
            let http_shutdown = shutdown_receiver.clone();
            tasks.spawn(async move {
                tracing::info!("Starting HTTP server on {}", http_addr);
                serve_http(http_addr, http_app, http_shutdown).await
            });

            let https_app = app;
            let https_shutdown = shutdown_receiver.clone();
            tasks.spawn(async move {
                tracing::info!("Starting HTTPS server on {}", https_addr);
                serve_https(https_addr, https_app, tls_config, https_shutdown).await
            });
        }
    } else {
        let addr = SocketAddr::from((config.host, config.http_port));
        let http_shutdown = shutdown_receiver.clone();
        tasks.spawn(async move {
            tracing::info!("Starting HTTP server on {}", addr);
            serve_http(addr, app, http_shutdown).await
        });
    }

    // Wait for shutdown signal or task failure
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Received shutdown signal");
        }
        res = tasks.join_next() => {
            if let Some(res) = res {
                match res {
                    Ok(Err(e)) => tracing::error!("Server task failed: {}", e),
                    Ok(Ok(())) => tracing::info!("Server task completed"),
                    Err(e) => tracing::error!("Task join error: {}", e),
                }
            }
        }
    }

    // Send shutdown signal to all servers
    shutdown_sender.send(()).ok();

    // Wait for tasks to complete with timeout
    let timeout = Duration::from_secs(config.shutdown_timeout_secs);
    if tokio::time::timeout(timeout, async {
        while tasks.join_next().await.is_some() {}
    })
    .await
    .is_ok()
    {
        tracing::info!("All servers shut down gracefully");
    } else {
        tracing::warn!("Shutdown timed out, forcing exit");
    }

    Ok(())
}

/// Serve HTTP traffic on the specified address
/// Handles incoming connections and provides graceful shutdown
///
/// # Arguments
/// * `addr` - The socket address to bind to
/// * `app` - The Axum router instance
/// * `shutdown_signal` - Watch channel receiver for shutdown signals
///
/// # Returns
/// Result indicating success or error during server operation
async fn serve_http(
    addr: SocketAddr,
    app: Router,
    mut shutdown_signal: tokio::sync::watch::Receiver<()>,
) -> AppResult<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("HTTP server started on {}, waiting for connections", addr);

    // Create a graceful shutdown handler
    let graceful = axum::serve(listener, app).with_graceful_shutdown(async move {
        shutdown_signal.changed().await.ok();
        tracing::info!("HTTP server received shutdown signal");
    });

    graceful.await?;

    tracing::info!("HTTP server shutdown complete");
    Ok(())
}

/// Serve HTTPS traffic on the specified address with TLS encryption
/// Handles incoming TLS connections and provides graceful shutdown
///
/// # Arguments
/// * `addr` - The socket address to bind to
/// * `app` - The Axum router instance
/// * `tls_config` - TLS configuration containing certificate paths
/// * `shutdown_signal` - Watch channel receiver for shutdown signals
///
/// # Returns
/// Result indicating success or error during server operation
async fn serve_https(
    addr: SocketAddr,
    app: Router,
    tls_config: TlsConfig,
    mut shutdown_signal: tokio::sync::watch::Receiver<()>,
) -> AppResult<()> {
    let tls_config = tls_config.load_certificates().await?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let tls_acceptor = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(tls_config));

    tracing::info!("HTTPS server started on {}, waiting for connections", addr);

    // Create a graceful shutdown handler
    let graceful = axum::serve(TlsListener::new(listener, tls_acceptor), app)
        .with_graceful_shutdown(async move {
            shutdown_signal.changed().await.ok();
            tracing::info!("HTTPS server received shutdown signal");
        });

    graceful.await?;

    tracing::info!("HTTPS server shutdown complete");
    Ok(())
}

/// Custom listener that wraps a TCP listener and TLS acceptor
/// This allows `axum::serve` to handle TLS connections efficiently
struct TlsListener {
    listener: tokio::net::TcpListener,
    acceptor: tokio_rustls::TlsAcceptor,
}

impl TlsListener {
    /// Create a new `TlsListener` instance
    ///
    /// # Arguments
    /// * `listener` - The TCP listener to accept connections
    /// * `acceptor` - The TLS acceptor to perform handshakes
    ///
    /// # Returns
    /// A new `TlsListener` instance
    const fn new(listener: tokio::net::TcpListener, acceptor: tokio_rustls::TlsAcceptor) -> Self {
        Self { listener, acceptor }
    }
}

// Implement the axum::serve::Listener trait for our TlsListener
impl axum::serve::Listener for TlsListener {
    type Io = tokio_rustls::server::TlsStream<tokio::net::TcpStream>;
    type Addr = std::net::SocketAddr;

    fn accept(&mut self) -> impl std::future::Future<Output = (Self::Io, Self::Addr)> + Send {
        let listener = self.listener.accept();
        let acceptor = self.acceptor.clone();

        async move {
            let (tcp_stream, addr) = listener.await.expect("TCP accept should not fail");

            let tls_stream = acceptor
                .accept(tcp_stream)
                .await
                .expect("TLS handshake should not fail");

            (tls_stream, addr)
        }
    }

    fn local_addr(&self) -> Result<Self::Addr, std::io::Error> {
        self.listener.local_addr()
    }
}
