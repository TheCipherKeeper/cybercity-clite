//! `clite` — composition root lite-цели.
//!
//! Грузит дескриптор (TOML + env `CLITE_*`), биндит TCP-сокет на каждый
//! `tcp/`-порт дескриптора и отдаёт баннер (`ccl_banner::banner`) каждому
//! подключившемуся. MVP — баннер-only, без полноценного handshake (TODO).
//! Пассивен: в Kafka не пишет, наблюдается коллектором out-of-band
//! (banner/socket-reachability + heartbeat).

use anyhow::Result;
use ccl_banner::banner;
use ccl_core::{Config, Lifecycle, State, TargetIdentity};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let config_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "config/example.toml".into());

    info!("loading config from {}", config_path);
    let config = Config::load(&config_path)?;
    let identity = TargetIdentity::from_config(&config);
    info!(
        "clite starting: target={} service={} bind={}",
        identity.target_id, identity.service_id, identity.bind_ip
    );

    let lifecycle = Arc::new(Lifecycle::new(State::Initializing));
    let desc = Arc::new(config.descriptor.clone());

    let mut handles: Vec<tokio::task::JoinHandle<()>> = Vec::new();

    // Один listener-таска на каждый TCP-порт дескриптора.
    for port in desc.tcp_ports() {
        let bind_ip = identity.bind_ip.clone();
        let desc = desc.clone();

        let handle = tokio::spawn(async move {
            let addr: SocketAddr = match format!("{}:{}", bind_ip, port).parse() {
                Ok(a) => a,
                Err(e) => {
                    error!("invalid bind addr {}:{} — {e}", bind_ip, port);
                    return;
                }
            };
            let listener = match TcpListener::bind(addr).await {
                Ok(l) => {
                    info!("listening on {}", addr);
                    l
                }
                Err(e) => {
                    error!("failed to bind {addr} — {e}");
                    return;
                }
            };

            loop {
                match listener.accept().await {
                    Ok((mut stream, peer)) => {
                        let desc = desc.clone();
                        tokio::spawn(async move {
                            let b = banner(&desc, port);
                            if let Err(e) = stream.write_all(&b).await {
                                warn!("write banner to {peer} failed — {e}");
                            }
                            // MVP: баннер-only, сразу закрываем. Полноценный
                            // handshake (чтение запроса, ответ) — TODO.
                            let _ = stream.shutdown().await;
                        });
                    }
                    Err(e) => warn!("accept on {addr} failed — {e}"),
                }
            }
        });
        handles.push(handle);
    }

    // Heartbeat-задача: liveness-сигнал для наблюдения коллектором.
    let heartbeat_target = identity.target_id.clone();
    let heartbeat = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(tokio::time::Duration::from_secs(5));
        loop {
            ticker.tick().await;
            info!("heartbeat: target={heartbeat_target} alive");
        }
    });
    handles.push(heartbeat);

    lifecycle.set(State::Active);

    // Graceful shutdown по SIGINT/SIGTERM.
    match tokio::signal::ctrl_c().await {
        Ok(()) => info!("shutdown signal received"),
        Err(e) => error!("failed to listen for ctrl-c — {e}"),
    }

    lifecycle.set(State::Stopping);
    for h in handles {
        h.abort();
    }
    info!("clite stopped");
    Ok(())
}
