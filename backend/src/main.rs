mod api;
mod aura;
mod frieren;
mod spotify;

use axum::{routing::get, Router};
use chrono::Utc;
use sqlx::postgres::PgPool;
use std::env;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    tokio::spawn(async move {
        loop {
            let _ = aura::process(&pool).await;
            sleep(Duration::from_millis(2000)).await;
        }
    });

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
    let app = Router::new()
        .route("/recent", get(api::recent_plays))
        .route("/top_songs", get(api::top_songs))
        .route("/top_artists", get(api::top_artists))
        .route("/top_albums", get(api::top_albums))
        .route("/np", get(api::now_playing))
        .route("/users", get(api::users))
        .route("/users/:id", get(api::show_user))
        .route("/users/:id/recent", get(api::recent_plays_user))
        .route("/users/:id/top_songs", get(api::top_songs_user))
        .route("/users/:id/top_artists", get(api::top_artists_user))
        .route("/users/:id/top_albums", get(api::top_albums_user))
        .route("/raw", get(api::body_json));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
