use crate::{
    aura,
    frieren::{self, Navidrome},
};
use axum::{
    extract,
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

#[derive(Serialize, Deserialize)]
pub struct AuraUser {
    pub id: Option<i32>,
    pub email: String,
    pub frieren_username: Option<String>,
    pub frieren_password: Option<String>,
    pub is_public: Option<bool>,
}

pub async fn update_user(
    Path(id): Path<String>,
    State(data): State<Arc<AppState>>,
    extract::Json(payload): extract::Json<AuraUser>,
) -> Json<Value> {
    let rec = sqlx::query_as!(
        AuraUser,
        r#"
        INSERT INTO users (email, frieren_username, frieren_password, is_public)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (email) DO UPDATE
        SET frieren_username = $2, frieren_password = $3, is_public = $4
        RETURNING *
        "#,
        payload.email,
        payload.frieren_username,
        payload.frieren_password,
        payload.is_public
    )
    .fetch_one(&data.db)
    .await
    .unwrap();

    Json(json!(rec))
}

pub async fn get_user(Path(id): Path<String>) -> Json<Value> {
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

pub async fn get_song(Path(id): Path<String>) -> Json<Value> {
    Json(json!(frieren::get_song_from_id(&id).unwrap()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Album {
    name: Option<String>,
    artist: Option<String>,
    artist_id: Option<String>,
    cover_art: Option<String>,
    song_count: Option<i16>,
    disc_count: usize,
    song: Vec<Vec<frieren::Song>>,
    year: Option<i16>,
}

pub async fn get_album(Path(id): Path<String>) -> Json<Value> {
    let album = frieren::get_album_from_id(&id).unwrap();
    let disc_count = if album.disc_titles.as_ref().unwrap().is_empty() {
        1
    } else {
        album.disc_titles.as_ref().unwrap().len()
    };
    let mut songs: Vec<Vec<frieren::Song>> = Vec::new();
    for i in 0..disc_count {
        let disc: Vec<frieren::Song> = album
            .song
            .clone()
            .unwrap()
            .into_iter()
            .map(|mut x| {
                if x.disc_number.unwrap_or_default() == 0 {
                    x.disc_number = Some(1);
                }
                x
            })
            .filter(|x| x.disc_number.unwrap_or_default() == i as i64 + 1)
            .collect();

        songs.push(disc);
    }

    Json(json!(Album {
        name: album.name,
        artist: album.artist,
        artist_id: album.artist_id,
        cover_art: album.cover_art,
        song_count: album.song_count,
        disc_count,
        song: songs,
        year: album.year,
    }))
}

pub async fn get_artist(Path(id): Path<String>) -> Json<Value> {
    Json(json!(frieren::get_artist_from_id(&id).unwrap()))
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
