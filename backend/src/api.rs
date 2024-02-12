use crate::{aura, frieren::Navidrome};
use axum::{
    extract::{Path, Query, State},
    response::Json,
};
use chrono::NaiveDateTime;
use core::time;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::sync::Arc;

use crate::AppState;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackHistory {
    pub title: Option<String>,
    pub song_id: String,
    pub album_id: Option<String>,
    pub artist: Option<String>,
    pub username: String,
    pub played_at: NaiveDateTime,
    pub player_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TopSong {
    pub title: Option<String>,
    pub song_id: Option<String>,
    pub album_name: Option<String>,
    pub album_id: Option<String>,
    pub artist: Option<String>,
    pub count: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TopAlbum {
    pub name: Option<String>,
    pub album_id: Option<String>,
    pub artist: Option<String>,
    pub artist_id: Option<String>,
    pub count: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, Hash, PartialEq)]
pub struct TopArtist {
    pub name: String,
    pub artist_id: String,
    pub count: i64,
    pub image_url: String,
}

pub async fn body_string() -> Result<String, anyhow::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getNowPlaying.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap()
    );
    let body: String = ureq::get(&url)
        .timeout(time::Duration::from_secs(3))
        .call()?
        .into_string()?;

    Ok(body)
}

pub async fn body_json() -> Json<Value> {
    let body = body_string().await;
    match body {
        Ok(i) => {
            let navidrome: Navidrome = serde_json::from_str(&i).unwrap_or_default();
            Json(json!(navidrome))
        }
        Err(e) => Json(json!({
            "error": e.to_string(),
        })),
    }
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
        Json(json!(i))
    } else {
        Json(json!([]))
    }
}

#[derive(Deserialize, Default)]
pub struct Pagination {
    count: i64,
}

pub async fn recent_plays(
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_recent_plays("music.frie.ren", pagination.count, &data.db).await
}

pub async fn recent_plays_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_recent_plays(&id, pagination.count, &data.db).await
}

pub async fn top_songs(
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_top_songs("music.frie.ren", pagination.count, &data.db).await
}

pub async fn top_songs_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_top_songs(&id, pagination.count, &data.db).await
}

pub async fn top_albums(
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_top_albums("music.frie.ren", pagination.count, &data.db).await
}

pub async fn top_albums_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_top_albums(&id, pagination.count, &data.db).await
}

pub async fn top_artists(
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_top_artists("music.frie.ren", pagination.count, &data.db).await
}

pub async fn top_artists_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    aura::get_top_artists(&id, pagination.count, &data.db).await
}
