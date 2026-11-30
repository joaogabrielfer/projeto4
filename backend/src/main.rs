use std::str::FromStr;
use std::time::Duration;

use anyhow::Context;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tracing_subscriber::EnvFilter;

use backend::{MIGRATOR, build_router, config::Config, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("backend=debug,tower_http=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = Config::from_env().context("failed to load configuration")?;
    let port = config.port;

    let db = connect_with_retry(&config.database_url, 10)
        .await
        .context("failed to connect to PostgreSQL")?;

    tracing::info!("running database migrations");
    if let Some(unpooled_url) = config.database_url_unpooled.as_deref() {
        let migration_db = connect_with_retry(unpooled_url, 2)
            .await
            .context("failed to connect to direct PostgreSQL for migrations")?;
        MIGRATOR
            .run(&migration_db)
            .await
            .context("failed to run database migrations")?;
        migration_db.close().await;
    } else {
        MIGRATOR
            .run(&db)
            .await
            .context("failed to run database migrations")?;
    }

    let state = AppState::new(db, config);
    let app = build_router(state)?;

    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to bind to {addr}"))?;

    tracing::info!("listening on {addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server exited with error")?;

    tracing::info!("server shut down cleanly");
    Ok(())
}

async fn connect_with_retry(
    database_url: &str,
    max_connections: u32,
) -> Result<sqlx::PgPool, sqlx::Error> {
    const MAX_ATTEMPTS: u32 = 15;
    let mut attempt = 1;

    let mut connect_opts = PgConnectOptions::from_str(database_url)?;
    if connect_opts.get_host().contains("-pooler.") {
        // Neon's pooled endpoint uses PgBouncer transaction pooling; disable the
        // client-side prepared statement cache to avoid cross-session collisions.
        connect_opts = connect_opts.statement_cache_capacity(0);
    }

    loop {
        match PgPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(15))
            .idle_timeout(Duration::from_secs(60))
            .connect_with(connect_opts.clone())
            .await
        {
            Ok(pool) => return Ok(pool),
            Err(err) if attempt < MAX_ATTEMPTS => {
                tracing::warn!(
                    attempt,
                    max_attempts = MAX_ATTEMPTS,
                    error = %err,
                    "PostgreSQL not ready yet, retrying in 1s..."
                );
                attempt += 1;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(err) => return Err(err),
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("received SIGINT, starting graceful shutdown"),
        _ = terminate => tracing::info!("received SIGTERM, starting graceful shutdown"),
    }
}
