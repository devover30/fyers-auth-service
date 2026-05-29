#![allow(dead_code)]
mod api_client;
mod error;
mod helpers;
mod models;
use redis::AsyncCommands;
use std::{env, error::Error, process};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::api_client::fetch_access_token;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // setup logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "fyers_auth_service=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    dotenvy::dotenv()?;
    // Load from env
    let app_id = env::var("APP_ID")?;
    let secret_key = env::var("SECRET_KEY")?;
    let redirect_uri = env::var("REDIRECT_URL")?;

    let access_token = match fetch_access_token(app_id.clone(), redirect_uri, secret_key).await {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("Access Token Fetch Failed: {}", e);
            process::exit(1)
        }
    };

    let redis_client = redis::Client::open("redis://127.0.0.1")?;
    let mut con = redis_client.get_multiplexed_async_connection().await?;

    let _: () = con.set("access_token", access_token.clone()).await?;
    let _: () = con.set("app_id", app_id.clone()).await?;

    Ok(())
}
