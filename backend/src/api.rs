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
    pub title: String,
    pub song_id: String,
    pub album_name: String,
    pub album_id: String,
    pub artist: String,
    pub count: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TopAlbum {
    pub name: String,
    pub album_id: String,
    pub artist: String,
    pub artist_id: String,
    pub count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, Hash, PartialEq)]
pub struct TopArtist {
    pub name: String,
    pub artist_id: String,
    pub count: i32,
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
    let recs = sqlx::query!(
        r#"
        SELECT s.title, ph.song_id, s.artist, a.album_id, a.name as album_name, COUNT(ph.song_id) as count
        FROM playback_history ph
        JOIN songs s ON ph.song_id = s.song_id
        JOIN albums a ON s.album_id = a.album_id
        GROUP BY s.title, ph.song_id, s.artist, a.album_id, a.name
        ORDER BY count DESC
        LIMIT $1
        "#,
        pagination.count as i64
    )
    .fetch_all(&data.db)
    .await
    .unwrap();

    let mut songs: Vec<TopSong> = Vec::new();
    for rec in recs {
        songs.push(TopSong {
            title: rec.title.unwrap(),
            song_id: rec.song_id,
            album_name: rec.album_name.unwrap(),
            album_id: rec.album_id.unwrap(),
            artist: rec.artist.unwrap(),
            count: rec.count.unwrap_or_default(),
        })
    }

    Json(json!(songs))
}

pub async fn top_artists(
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    let recs = sqlx::query!(
        r#"
        SELECT COUNT("album_artist") as count, album_artist, album_artist_id
        FROM
        (
            SELECT a.artist as album_artist, a.artist_id as album_artist_id
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            GROUP BY album_artist, album_artist_id, ph.id
        )
        GROUP BY album_artist, album_artist_id
        ORDER BY count DESC
        LIMIT $1;
        "#,
        pagination.count as i64
    )
    .fetch_all(&data.db)
    .await
    .unwrap();

    let mut top_artists: Vec<TopArtist> = Vec::new();
    for rec in recs {
        let artist_name = rec.album_artist.unwrap();
        let artist_id = rec.album_artist_id.unwrap();
        top_artists.push(TopArtist {
            name: artist_name.clone(),
            artist_id: artist_id.clone(),
            count: rec.count.unwrap() as i32,
            image_url: aura::get_artist_image(&artist_id, &artist_name, &data.db)
                .await
                .unwrap_or_default(),
        })
    }

    Json(json!(top_artists))
}

pub async fn top_albums(
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    let recs = sqlx::query!(
        r#"
        SELECT album_name, COUNT("album_name") as count, album_id, album_artist, album_artist_id
        FROM
        (
            SELECT a.artist as album_artist, a.artist_id as album_artist_id, a.album_id, a.name as album_name
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            GROUP BY album_artist, album_artist_id, a.album_id, album_name, ph.id
        )
        GROUP BY album_name, album_id, album_artist, album_artist_id
        ORDER BY count DESC
        LIMIT $1;
        "#,
        pagination.count as i64
    )
    .fetch_all(&data.db)
    .await
    .unwrap();

    let mut top_albums: Vec<TopAlbum> = Vec::new();
    for rec in recs {
        top_albums.push(TopAlbum {
            name: rec.album_name.unwrap(),
            album_id: rec.album_id.unwrap(),
            artist: rec.album_artist.unwrap(),
            artist_id: rec.album_artist_id.unwrap(),
            count: rec.count.unwrap() as i32,
        })
    }

    Json(json!(top_albums))
}

pub async fn top_songs_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    let recs = sqlx::query!(
        r#"
        SELECT s.title, ph.song_id, s.artist, a.album_id, a.name as album_name, COUNT(ph.song_id) as count
        FROM playback_history ph
        JOIN songs s ON ph.song_id = s.song_id
        JOIN albums a ON s.album_id = a.album_id
        WHERE ph.username = $1
        GROUP BY s.title, ph.song_id, s.artist, a.album_id, a.name
        ORDER BY count DESC
        LIMIT $2
        "#,
        id,
        pagination.count as i64
    )
    .fetch_all(&data.db)
    .await
    .unwrap();

    let mut songs: Vec<TopSong> = Vec::new();
    for rec in recs {
        songs.push(TopSong {
            title: rec.title.unwrap(),
            song_id: rec.song_id,
            album_name: rec.album_name.unwrap(),
            album_id: rec.album_id.unwrap(),
            artist: rec.artist.unwrap(),
            count: rec.count.unwrap_or_default(),
        })
    }

    Json(json!(songs))
}

pub async fn top_artists_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    let recs = sqlx::query!(
        r#"
        SELECT COUNT("album_artist") as count, album_artist, album_artist_id
        FROM
        (
            SELECT a.artist as album_artist, a.artist_id as album_artist_id
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            WHERE ph.username = $1
            GROUP BY album_artist, album_artist_id, ph.id
        )
        GROUP BY album_artist, album_artist_id
        ORDER BY count DESC
        LIMIT $2;
        "#,
        id,
        pagination.count as i64
    )
    .fetch_all(&data.db)
    .await
    .unwrap();

    let mut top_artists: Vec<TopArtist> = Vec::new();
    for rec in recs {
        let artist_name = rec.album_artist.unwrap();
        let artist_id = rec.album_artist_id.unwrap();
        top_artists.push(TopArtist {
            name: artist_name.clone(),
            artist_id: artist_id.clone(),
            count: rec.count.unwrap() as i32,
            image_url: aura::get_artist_image(&artist_id, &artist_name, &data.db)
                .await
                .unwrap_or_default(),
        })
    }

    Json(json!(top_artists))
}

pub async fn top_albums_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
    State(data): State<Arc<AppState>>,
) -> Json<Value> {
    let recs = sqlx::query!(
        r#"
        SELECT album_name, COUNT("album_name") as count, album_id, album_artist, album_artist_id
        FROM
        (
            SELECT a.artist as album_artist, a.artist_id as album_artist_id, a.album_id, a.name as album_name
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            WHERE ph.username = $1
            GROUP BY album_artist, album_artist_id, a.album_id, album_name, ph.id
        )
        GROUP BY album_name, album_id, album_artist, album_artist_id
        ORDER BY count DESC
        LIMIT $2;
        "#,
        id,
        pagination.count as i64
    )
    .fetch_all(&data.db)
    .await
    .unwrap();

    let mut top_albums: Vec<TopAlbum> = Vec::new();
    for rec in recs {
        top_albums.push(TopAlbum {
            name: rec.album_name.unwrap(),
            album_id: rec.album_id.unwrap(),
            artist: rec.album_artist.unwrap(),
            artist_id: rec.album_artist_id.unwrap(),
            count: rec.count.unwrap() as i32,
        })
    }

    Json(json!(top_albums))
}
