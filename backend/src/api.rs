use crate::frieren::{Entry, Navidrome};
use axum::{
    extract::{Path, Query},
    response::Json,
};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::postgres::PgPool;
use std::collections::HashMap;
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
    count: usize,
}

pub async fn recent_plays(pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT *
        FROM playback_history
        ORDER BY "played_at" DESC
        LIMIT $1
        "#,
        pagination.count as i64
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
        SELECT COUNT("id") as count
        FROM "playback_history"
        "#
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let song_count = sqlx::query!(
        r#"
        SELECT COUNT(DISTINCT "song_id") as count
        FROM "playback_history"
        "#
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    //Json(json!(recs))
    Json(json!({
        "scrobbles": scrobble_count.count,
        "song_count": song_count.count,
        "songs": json!(history),
    }))
}

pub async fn recent_plays_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT *
        FROM playback_history
        WHERE username = $1
        ORDER BY "played_at" DESC
        LIMIT $2
        "#,
        id,
        pagination.count as i64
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
        SELECT COUNT("id") as count
        FROM "playback_history"
        WHERE "username" = $1
        "#,
        id
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let song_count = sqlx::query!(
        r#"
        SELECT COUNT(DISTINCT "song_id") as count
        FROM "playback_history"
        WHERE "username" = $1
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
        "song_count": song_count.count,
        "songs": json!(history),
    }))
}

pub async fn top_songs(pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT song_id, COUNT(*) 
        FROM playback_history
        GROUP BY song_id
        ORDER BY COUNT(*) DESC 
        LIMIT $1;
        "#,
        pagination.count as i64
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut songs: Vec<TopSong> = Vec::new();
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
        let album = sqlx::query!(
            r#"
            SELECT playback_history.song_id, albums.name as album_name
            FROM playback_history
            JOIN songs ON playback_history.song_id = songs.song_id
            RIGHT JOIN albums ON songs.album_id = albums.album_id
            WHERE playback_history.song_id = $1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        songs.push(TopSong {
            title: song.title.as_ref().unwrap().into(),
            song_id: song.song_id.as_ref().unwrap().into(),
            album_name: album.album_name.as_ref().unwrap().into(),
            album_id: song.album_id.as_ref().unwrap().into(),
            artist: song.artist.as_ref().unwrap().into(),
            count: rec.count.unwrap_or_default(),
        })
    }

    Json(json!(songs))
}

pub async fn top_artists(pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT * FROM "playback_history"
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut top_artists_str: Vec<(String, String)> = Vec::new();

    for rec in recs {
        let album = sqlx::query!(
            r#"
            SELECT playback_history.song_id, albums.artist as artist_name, albums.artist_id as artist_id
            FROM playback_history
            JOIN songs ON playback_history.song_id = songs.song_id
            RIGHT JOIN albums ON songs.album_id = albums.album_id
            WHERE playback_history.song_id = $1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        top_artists_str.push((
            album.artist_name.as_ref().unwrap().into(),
            album.artist_id.as_ref().unwrap().into(),
        ));
    }

    let mut hashmap: HashMap<(String, String), i32> = HashMap::new();
    for artist in top_artists_str {
        let count = hashmap.entry(artist).or_insert(0);
        *count += 1;
    }

    let mut vec: Vec<_> = hashmap.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| (-a.1).cmp(&(-b.1)));

    if vec.len() >= pagination.count {
        vec = vec[0..pagination.count].to_vec();
    }

    let mut top_artists: Vec<TopArtist> = Vec::new();
    for artist in vec {
        let name = artist.0 .0.to_string();
        let artist_id = artist.0 .1.to_string();
        top_artists.push(TopArtist {
            name: name,
            artist_id: artist_id.clone(),
            count: *artist.1,
            image_url: crate::aura::get_artist_from_id(&artist_id)
                .unwrap_or_default()
                .medium_image_url
                .unwrap_or_default(),
        })
    }

    Json(json!(top_artists))
}

pub async fn top_albums(pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT * FROM "playback_history"
        "#
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut albums: Vec<Album> = Vec::new();

    for rec in recs {
        let album = sqlx::query!(
            r#"
            SELECT playback_history.song_id, albums.name as name, albums.album_id as album_id,
            albums.artist as artist, albums.artist_id as artist_id
            FROM playback_history
            JOIN songs ON playback_history.song_id = songs.song_id
            RIGHT JOIN albums ON songs.album_id = albums.album_id
            WHERE playback_history.song_id = $1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        albums.push(Album {
            name: album.name.as_ref().unwrap().into(),
            album_id: album.album_id.as_ref().unwrap().into(),
            artist: album.artist.as_ref().unwrap().into(),
            artist_id: album.artist_id.as_ref().unwrap().into(),
        });
    }

    let mut hashmap: HashMap<Album, i32> = HashMap::new();
    for album in albums {
        let count = hashmap.entry(album).or_insert(0);
        *count += 1;
    }

    let mut vec: Vec<_> = hashmap.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| (-a.1).cmp(&(-b.1)));

    if vec.len() >= pagination.count {
        vec = vec[0..pagination.count].to_vec();
    }

    let mut top_albums: Vec<TopAlbum> = Vec::new();
    for album in vec {
        let name = album.0.name.to_string();
        let album_id = album.0.album_id.to_string();
        let artist = album.0.artist.to_string();
        let artist_id = album.0.artist_id.to_string();
        top_albums.push(TopAlbum {
            name: name,
            album_id: album_id,
            artist: artist,
            artist_id: artist_id,
            count: *album.1,
        })
    }

    Json(json!(top_albums))
}

pub async fn top_songs_user(Path(id): Path<String>, pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT song_id, COUNT(*) 
        FROM playback_history
        WHERE "username" = $1
        GROUP BY song_id
        ORDER BY COUNT(*) DESC 
        LIMIT $2;
        "#,
        id,
        pagination.count as i64
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut songs: Vec<TopSong> = Vec::new();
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
        let album = sqlx::query!(
            r#"
            SELECT playback_history.song_id, albums.name as album_name
            FROM playback_history
            JOIN songs ON playback_history.song_id = songs.song_id
            RIGHT JOIN albums ON songs.album_id = albums.album_id
            WHERE playback_history.song_id = $1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        songs.push(TopSong {
            title: song.title.as_ref().unwrap().into(),
            song_id: song.song_id.as_ref().unwrap().into(),
            album_name: album.album_name.as_ref().unwrap().into(),
            album_id: song.album_id.as_ref().unwrap().into(),
            artist: song.artist.as_ref().unwrap().into(),
            count: rec.count.unwrap_or_default(),
        })
    }

    Json(json!(songs))
}

pub async fn top_artists_user(
    Path(id): Path<String>,
    pagination: Query<Pagination>,
) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT * FROM "playback_history"
        WHERE "username" = $1
        "#,
        id
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut top_artists_str: Vec<(String, String)> = Vec::new();

    for rec in recs {
        let album = sqlx::query!(
            r#"
            SELECT playback_history.song_id, albums.artist as artist_name, albums.artist_id as artist_id
            FROM playback_history
            JOIN songs ON playback_history.song_id = songs.song_id
            RIGHT JOIN albums ON songs.album_id = albums.album_id
            WHERE playback_history.song_id = $1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        top_artists_str.push((
            album.artist_name.as_ref().unwrap().into(),
            album.artist_id.as_ref().unwrap().into(),
        ));
    }

    let mut hashmap: HashMap<(String, String), i32> = HashMap::new();
    for artist in top_artists_str {
        let count = hashmap.entry(artist).or_insert(0);
        *count += 1;
    }

    let mut vec: Vec<_> = hashmap.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| (-a.1).cmp(&(-b.1)));

    if vec.len() >= pagination.count {
        vec = vec[0..pagination.count].to_vec();
    }

    let mut top_artists: Vec<TopArtist> = Vec::new();
    for artist in vec {
        let name = artist.0 .0.to_string();
        let artist_id = artist.0 .1.to_string();
        top_artists.push(TopArtist {
            name: name,
            artist_id: artist_id.clone(),
            count: *artist.1,
            image_url: crate::aura::get_artist_from_id(&artist_id)
                .unwrap_or_default()
                .medium_image_url
                .unwrap_or_default(),
        })
    }

    Json(json!(top_artists))
}

#[derive(Eq, Hash, PartialEq)]
struct Album {
    pub name: String,
    pub album_id: String,
    pub artist: String,
    pub artist_id: String,
}

pub async fn top_albums_user(Path(id): Path<String>, pagination: Query<Pagination>) -> Json<Value> {
    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let recs = sqlx::query!(
        r#"
        SELECT * FROM "playback_history"
        WHERE "username" = $1
        "#,
        id
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let mut albums: Vec<Album> = Vec::new();

    for rec in recs {
        let album = sqlx::query!(
            r#"
            SELECT playback_history.song_id, albums.name as name, albums.album_id as album_id,
            albums.artist as artist, albums.artist_id as artist_id
            FROM playback_history
            JOIN songs ON playback_history.song_id = songs.song_id
            RIGHT JOIN albums ON songs.album_id = albums.album_id
            WHERE playback_history.song_id = $1
            "#,
            rec.song_id
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        albums.push(Album {
            name: album.name.as_ref().unwrap().into(),
            album_id: album.album_id.as_ref().unwrap().into(),
            artist: album.artist.as_ref().unwrap().into(),
            artist_id: album.artist_id.as_ref().unwrap().into(),
        });
    }

    let mut hashmap: HashMap<Album, i32> = HashMap::new();
    for album in albums {
        let count = hashmap.entry(album).or_insert(0);
        *count += 1;
    }

    let mut vec: Vec<_> = hashmap.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| (-a.1).cmp(&(-b.1)));

    if vec.len() >= pagination.count {
        vec = vec[0..pagination.count].to_vec();
    }

    let mut top_albums: Vec<TopAlbum> = Vec::new();
    for album in vec {
        let name = album.0.name.to_string();
        let album_id = album.0.album_id.to_string();
        let artist = album.0.artist.to_string();
        let artist_id = album.0.artist_id.to_string();
        top_albums.push(TopAlbum {
            name: name,
            album_id: album_id,
            artist: artist,
            artist_id: artist_id,
            count: *album.1,
        })
    }

    Json(json!(top_albums))
}
