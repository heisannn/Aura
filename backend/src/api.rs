use crate::frieren::{Entry, Navidrome};
use axum::{
    extract::{Path, Query},
    response::Json,
};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::postgres::PgPool;
use std::env;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackHistory {
    pub id: i32,
    pub title: String,
    pub song_id: String,
    pub album_id: String,
    pub artist: String,
    pub username: String,
    pub played_at: NaiveDateTime,
    pub player_name: String,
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

    let navidrome: Navidrome = serde_json::from_str(&body.unwrap()).unwrap();

    let entry = navidrome
        .subsonic_response
        .now_playing
        .unwrap()
        .entry
        .unwrap_or_default();

    Json(json!(entry))
}

pub async fn users() -> Json<Value> {
    let body = body_string().await;

    let navidrome: Navidrome = serde_json::from_str(&body.unwrap()).unwrap();

    let entry = navidrome
        .subsonic_response
        .now_playing
        .unwrap()
        .entry
        .unwrap_or_default();

    let mut users: Vec<String> = vec![];
    for i in entry {
        users.push(i.username);
    }

    Json(json!(users))
}

pub async fn show_user(Path(id): Path<String>) -> Json<Value> {
    let body = body_string().await;

    let navidrome: Navidrome = serde_json::from_str(&body.unwrap()).unwrap();
    let entry = navidrome
        .subsonic_response
        .now_playing
        .unwrap()
        .entry
        .unwrap_or_default();

    let song = entry.into_iter().find(|i| i.username.eq(&id));
    if let Some(i) = song {
        return Json(json!(i));
    } else {
        return Json(json!([]));
    }
}

#[derive(Deserialize)]
pub struct Pagination {
    count: i64,
}

pub async fn recent_plays(Path(id): Path<String>, pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT * FROM playback_history WHERE username = $1 ORDER BY "played_at" DESC LIMIT $2
        "#,
        id,
        pagination.count
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut history: Vec<PlaybackHistory> = Vec::new();
    for rec in recs {
        let song = sqlx::query!(
            r#"
            SELECT * FROM "songs" WHERE "song_id" = $1 LIMIT 1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        history.push(PlaybackHistory {
            id: rec.id,
            title: song.title.as_ref().unwrap().into(),
            song_id: song.song_id.as_ref().unwrap().into(),
            album_id: song.album_id.as_ref().unwrap().into(),
            artist: song.artist.as_ref().unwrap().into(),
            username: rec.username,
            played_at: rec.played_at,
            player_name: rec.player_name.unwrap(),
        })
    }

    let scrobble_count = sqlx::query!(
        r#"
        SELECT COUNT("id") as count FROM "playback_history" WHERE "username" = $1
        "#,
        id
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let song_count = sqlx::query!(
        r#"
        SELECT COUNT(DISTINCT "song_id") as count FROM "playback_history" WHERE "username" = $1
        "#,
        id
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    //Json(json!(recs))
    Json(json!({
        "username": id,
        "scrobbles": scrobble_count.count,
        "songs": song_count.count,
        "recent": json!(history),
    }))
}
