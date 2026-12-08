use std::sync::Arc;
use std::time::Duration;

use api::api::{router_with_timeouts, AppState};
use api::cache::Cache;
use api::config::Config;
use api::healthcheck;
use api::item::postgres::PostgresStore;
use api::item::{ItemStore, MemoryStore};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// Startup limit for the database: compose starts the API once Postgres is
/// healthy, so this only matters when it is slow or down.
const DB_CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// How long in-flight requests get to finish after a shutdown signal.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

#[tokio::main]
async fn main() {
    let cfg = Config::from_env();

    if std::env::args()
        .skip(1)
        .any(|a| a == "--healthcheck" || a == "-healthcheck")
    {
        let result = healthcheck::target(&cfg.server_addr).and_then(|t| healthcheck::probe(&t));
        if let Err(e) = result {
            eprintln!("healthcheck: {e}");
            std::process::exit(1);
        }
        return;
    }

    init_tracing(&cfg);
    tracing::info!(
        addr = %cfg.server_addr,
        database_url_set = cfg.database_url.is_some(),
        redis_url_set = cfg.redis_url.is_some(),
        "starting server"
    );

    // Cache: Redis when REDIS_URL is set and reachable, in-memory otherwise.
    let cache = Arc::new(Cache::init(cfg.redis_url.as_deref()).await);

    // Item store: Postgres when DATABASE_URL is set, memory otherwise. A set
    // but unreachable DATABASE_URL is an error, not a silent fallback to memory.
    let mut pg: Option<Arc<PostgresStore>> = None;
    let items: Arc<dyn ItemStore> = match cfg.database_url.as_deref() {
        None => {
            tracing::warn!("DATABASE_URL not set: items are kept in memory and lost on restart");
            Arc::new(MemoryStore::new())
        }
        Some(url) => {
            let connect =
                PostgresStore::connect(url, cfg.database_query_timeout, DB_CONNECT_TIMEOUT);
            match tokio::time::timeout(DB_CONNECT_TIMEOUT, connect).await {
                Ok(Ok(store)) => {
                    tracing::info!("using Postgres item store");
                    let store = Arc::new(store);
                    pg = Some(store.clone());
                    store
                }
                Ok(Err(e)) => fail(&format!("database setup failed: {e}")),
                Err(_) => fail("database setup failed: timed out"),
            }
        }
    };

    let state = AppState {
        items,
        cache,
        // Replaced with the platform name when the pack is scaffolded.
        service: "{{PLATFORM_SLUG}}".into(),
    };
    // The read timeout bounds the request body, the write timeout the whole
    // request; slow requests get 408.
    let app = router_with_timeouts(
        state,
        &cfg.cors_origins,
        cfg.read_timeout,
        cfg.write_timeout,
    );

    let addr = if cfg.server_addr.starts_with(':') {
        format!("0.0.0.0{}", cfg.server_addr)
    } else {
        cfg.server_addr.clone()
    };
    let listener = match TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => fail(&format!("bind {addr}: {e}")),
    };
    tracing::info!(addr = %addr, "server started");

    // Drain in-flight requests after the signal, but only for SHUTDOWN_TIMEOUT.
    let (signal_tx, signal_rx) = tokio::sync::oneshot::channel::<()>();
    let serve = std::future::IntoFuture::into_future(
        axum::serve(listener, app).with_graceful_shutdown(async {
            let _ = signal_rx.await;
        }),
    );
    tokio::pin!(serve);
    let served = tokio::select! {
        r = &mut serve => r,
        _ = async {
            shutdown_signal().await;
            let _ = signal_tx.send(());
            tokio::time::sleep(SHUTDOWN_TIMEOUT).await;
        } => {
            tracing::warn!("shutdown deadline reached, closing remaining connections");
            Ok(())
        }
    };
    if let Err(e) = served {
        tracing::error!(error = %e, "server error");
    }
    // After shutdown: the pool closes once serving has stopped.
    if let Some(store) = pg {
        store.close().await;
    }
    tracing::info!("server stopped");
}

fn fail(msg: &str) -> ! {
    tracing::error!("{msg}");
    std::process::exit(1);
}

fn init_tracing(cfg: &Config) {
    let filter = EnvFilter::new(&cfg.log_level);
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    if cfg.log_format == "json" {
        builder.json().init();
    } else {
        builder.init();
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = term => {},
    }
    tracing::info!("shutting down...");
}
