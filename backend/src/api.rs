use crate::frieren::{Entry, Navidrome};
use axum::{extract::Path, response::Json};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::postgres::PgPool;
use std::env;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackHistory {
    pub id: i32,
    pub song_id: Option<String>,
    pub username: Option<String>,
    pub played_at: NaiveDateTime,
    pub player_name: Option<String>,
}

pub async fn body_string() -> Result<String, ureq::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getNowPlaying.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap()
    );
    let body: String = ureq::get(&url).call()?.into_string()?;
    Ok(body)
}

pub async fn body_json() -> Json<Value> {
    let body = body_string().await;

    let navidrome: Navidrome = serde_json::from_str(&body.unwrap()).unwrap_or_default();

    Json(json!(navidrome))
}

pub async fn now_playing() -> Json<Value> {
    let body = body_string().await;

    let songs: Navidrome = serde_json::from_str(&body.unwrap()).unwrap();

    let entry = songs.subsonic_response.now_playing.unwrap().entry.unwrap();

    Json(json!(entry))
}

pub async fn users() -> Json<Value> {
    let body = body_string().await;

    let songs: Navidrome = serde_json::from_str(&body.unwrap()).unwrap();

    let entry = songs.subsonic_response.now_playing.unwrap().entry.unwrap();

    let mut users: Vec<String> = vec![];
    for i in entry {
        users.push(i.username);
    }

    Json(json!(users))
}

pub async fn show_user(Path(id): Path<String>) -> Json<Value> {
    let body = body_string().await;

    let songs: Navidrome = serde_json::from_str(&body.unwrap()).unwrap();
    let entry = songs.subsonic_response.now_playing.unwrap().entry.unwrap();

    let song = entry.into_iter().find(|i| i.username.eq(&id));
    if let Some(i) = song {
        return Json(json!(i));
    } else {
        return Json(json!([]));
    }
}

pub async fn recent_plays(Path(id): Path<String>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query_as!(
        PlaybackHistory,
        "SELECT * FROM playback_history WHERE username = $1 LIMIT 10",
        id
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    Json(json!(recs))
}
