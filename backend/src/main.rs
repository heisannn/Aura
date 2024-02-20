mod api;
mod aura;
mod frieren;
mod route;
mod spotify;

use chrono::Utc;
use route::create_router;
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres};
use std::env;
use std::sync::Arc;
use tokio::time::{sleep, Duration};

pub struct AppState {
    db: Pool<Postgres>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let db_connection_str =
        env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://root:root@localhost".to_string());

    // set up connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");

    let url = &env::var("DISCORD_WEBHOOK_URL").unwrap();

    let _ = ureq::post(url)
        .set("Content-Type", "application/json")
        .send_json(ureq::json!({
            "content": "hello there",
            "embeds": ureq::json!([{
                "title": "hello",
                "timestamp": Utc::now()
            }])
        }));

    // initialize tracing
    // tracing_subscriber::fmt()
    //     .with_max_level(tracing::Level::DEBUG)
    //     .init();

    // build our application with a single route
    let app = create_router(Arc::new(AppState { db: pool.clone() }));

    tokio::spawn(async move {
        loop {
            let _ = aura::process(&pool).await;
            sleep(Duration::from_millis(2000)).await;
        }
    });

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
