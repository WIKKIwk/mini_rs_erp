use axum::Router;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use mini_rs_erp::app::AppState;
use mini_rs_erp::config::AppConfig;
use mini_rs_erp::core::admin::ports::AdminStatePort;
use mini_rs_erp::db::postgres::connect_and_migrate_required;
use mini_rs_erp::db::postgres_qolip_item_code_doctor::PostgresQolipItemCodeDoctor;
use mini_rs_erp::{error, http};
use socket2::{Domain, Protocol, Socket, Type};
use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::time::sleep;
use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() -> Result<(), error::AppError> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with(tracing_subscriber::fmt::layer().with_filter(http::safe_request_log_levels()))
        .init();

    let mut config = AppConfig::from_env()?;
    mini_rs_erp::http::json_research::initialize_from_env()?;
    let bind_addr = config.bind_addr;
    let postgres_pool = connect_and_migrate_required()
        .await
        .map_err(|error| error::AppError::Storage(error.to_string()))?;
    let credentials = mini_rs_erp::db::postgres_auth::PostgresAuthStore::new(postgres_pool.clone());
    credentials.require_ready().await.map_err(error::AppError::Storage)?;
    for ref_ in ["admin", "werka", "material_taminotchi"] {
        if let Some(identity) = credentials.builtin_identity(ref_).await
            .map_err(|_| error::AppError::Storage("account identity lookup failed".into()))? {
            let (phone, name) = match ref_ {
                "admin" => (&mut config.admin_phone, &mut config.admin_name),
                "werka" => (&mut config.werka_phone, &mut config.werka_name),
                _ => (&mut config.material_taminotchi_phone, &mut config.material_taminotchi_name),
            };
            *phone = identity.phone;
            *name = identity.name;
        }
    }
    let reconciled = mini_rs_erp::db::postgres_production_map::PostgresProductionMapStore::new(
        postgres_pool.clone(),
    ).reconcile_alternative_order_lifecycles().await
        .map_err(|error| error::AppError::Storage(error.to_string()))?;
    if reconciled > 0 {
        tracing::info!(reconciled, "reconciled active alternative order lifecycle projections");
    }
    let released = mini_rs_erp::db::postgres_production_map::PostgresProductionMapStore::new(
        postgres_pool.clone(),
    ).reconcile_frozen_qolip_returns().await
        .map_err(|error| error::AppError::Storage(error.to_string()))?;
    if released > 0 {
        tracing::info!(released, "returned molds held by frozen production sessions");
    }
    let state = AppState::from_postgres(config, postgres_pool.clone());
    http::handlers::admin::start_system_doctor(&state);
    PostgresQolipItemCodeDoctor::from_env(postgres_pool).start_scheduler();
    let bootstrapped_apparatus = state
        .apparatus
        .bootstrap_factory_defaults()
        .await
        .map_err(|error| error::AppError::Storage(error.to_string()))?;
    if bootstrapped_apparatus > 0 {
        tracing::info!(
            bootstrapped_apparatus,
            "bootstrapped canonical factory apparatus"
        );
    }
    state.admin.role_assignments().await.map_err(|error| {
        error::AppError::Storage(format!("role store migration failed: {error}"))
    })?;
    state.telegram.start_bot_worker_if_configured().await;
    if let Some(store) = &state.material_link_requests {
        store.start_worker(state.chat.clone());
    }
    let app = http::router::build_router(state);

    tracing::info!(%bind_addr, "starting mini rs erp");
    let listener_count = listener_count();
    if listener_count == 1 {
        let listener = bind_tcp_listener(bind_addr)?;
        serve_listener(listener, app, 0).await?;
    } else {
        tracing::info!(listener_count, "starting reuseport listener workers");
        let mut handles = Vec::with_capacity(listener_count);
        for worker in 0..listener_count {
            let listener = bind_tcp_listener(bind_addr)?;
            let app = app.clone();
            handles.push(tokio::spawn(async move {
                tracing::info!(worker, "listener worker started");
                serve_listener(listener, app, worker).await
            }));
        }
        for handle in handles {
            handle.await.map_err(|error| {
                error::AppError::Storage(format!("server task failed: {error}"))
            })??;
        }
    }

    Ok(())
}

async fn serve_listener(
    listener: TcpListener,
    app: Router,
    worker: usize,
) -> Result<(), error::AppError> {
    loop {
        let (stream, peer_addr) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(error) => {
                tracing::warn!(%error, worker, "failed to accept connection");
                sleep(Duration::from_millis(50)).await;
                continue;
            }
        };
        if let Err(error) = stream.set_nodelay(true) {
            tracing::trace!(%error, %peer_addr, worker, "failed to enable TCP_NODELAY");
        }

        let app = app.clone();
        tokio::spawn(async move {
            let opened_at = std::time::Instant::now();
            let io = TokioIo::new(stream);
            let router = TowerToHyperService::new(app);
            let service = hyper::service::service_fn(move |mut req: hyper::Request<hyper::body::Incoming>| {
                req.extensions_mut().insert(peer_addr);
                hyper::service::Service::call(&router, req)
            });
            let builder = http1_builder(Duration::from_secs(15));

            if let Err(error) = builder.serve_connection(io, service).with_upgrades().await {
                tracing::warn!(
                    error = %error,
                    %peer_addr,
                    worker,
                    connection_ms = opened_at.elapsed().as_millis(),
                    "HTTP connection failed"
                );
            }
        });
    }
}

fn http1_builder(header_timeout: Duration) -> http1::Builder {
    let mut builder = http1::Builder::new();
    builder
        .timer(TokioTimer::new())
        .header_read_timeout(header_timeout)
        .keep_alive(true);
    builder
}

fn listener_count() -> usize {
    std::env::var("MOBILE_API_LISTENER_COUNT")
        .ok()
        .and_then(|raw| raw.trim().parse::<usize>().ok())
        .and_then(NonZeroUsize::new)
        .map(NonZeroUsize::get)
        .unwrap_or_else(default_listener_count)
}

fn default_listener_count() -> usize {
    #[cfg(unix)]
    {
        std::thread::available_parallelism()
            .map(NonZeroUsize::get)
            .unwrap_or(1)
            .clamp(1, 8)
    }

    #[cfg(not(unix))]
    {
        1
    }
}

fn bind_tcp_listener(bind_addr: SocketAddr) -> Result<tokio::net::TcpListener, error::AppError> {
    let domain = if bind_addr.is_ipv4() {
        Domain::IPV4
    } else {
        Domain::IPV6
    };
    let socket = Socket::new(domain, Type::STREAM, Some(Protocol::TCP))?;
    socket.set_reuse_address(true)?;
    #[cfg(unix)]
    socket.set_reuse_port(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&bind_addr.into())?;
    socket.listen(4096)?;

    let listener: std::net::TcpListener = socket.into();
    Ok(tokio::net::TcpListener::from_std(listener)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn header_deadline_closes_an_idle_connection() {
        let (_client, server) = tokio::io::duplex(1024);
        let builder = http1_builder(Duration::from_millis(20));
        let service = TowerToHyperService::new(Router::new());
        let connection = builder.serve_connection(TokioIo::new(server), service);
        let error = tokio::time::timeout(Duration::from_secs(2), connection)
            .await
            .expect("header timer must expire")
            .expect_err("idle connection must close");
        assert!(error.is_timeout());
    }
}
