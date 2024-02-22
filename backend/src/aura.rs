use crate::{api, frieren};
use axum::Json;
use chrono::Utc;
use serde_json::{json, Value};
use sqlx::postgres::PgPool;
use sqlx::{Pool, Postgres};
use std::env;
use tokio::time::{sleep, Duration};

use crate::api::{PlaybackHistory, TopAlbum, TopArtist, TopSong};
use crate::spotify;

pub async fn process(pool: &PgPool) -> anyhow::Result<()> {
    let body = api::body_string().await?;
    let navidrome: frieren::Navidrome = match serde_json::from_str(&body) {
        Ok(res) => res,
        Err(error) => {
            println!("{:?}", error);
            sleep(Duration::from_secs(60)).await;
            return Ok(());
        }
    };

    let np = match navidrome.subsonic_response.now_playing {
        Some(i) => i,
        None => return Ok(()),
    };

    let entry = match np.entry {
        Some(i) => i,
        None => return Ok(()),
    };

    for song in &entry {
        let albums = sqlx::query!(
            r#"
            SELECT * FROM "albums" WHERE "album_id" = $1
            "#,
            song.album_id
        )
        .fetch_all(pool)
        .await?;

        if albums.is_empty() {
            let album = frieren::get_album_from_id(&song.album_id);
            let _ = add_album(pool, &album?).await;
        }

        let songs = sqlx::query!(
            r#"
            SELECT * FROM "songs" WHERE "song_id" = $1
            "#,
            song.id
        )
        .fetch_all(pool)
        .await?;

        if songs.is_empty() {
            let _ = add_song(pool, song).await;
        }

        let history = sqlx::query!(
            r#"
            SELECT *
            FROM "playback_history"
            WHERE "username" = $1 AND "player_name" = $2
            ORDER BY "played_at" DESC
            LIMIT 1
            "#,
            song.username,
            song.player_name.as_ref().unwrap()
        )
        .fetch_optional(pool)
        .await?;

        if let Some(i) = history {
            if i.song_id != song.id {
                add_playback_history(pool, song).await?;
            }
        } else {
            add_playback_history(pool, song).await?;
        }
    }

    Ok(())
}

async fn add_song(pool: &PgPool, entry: &frieren::Entry) -> anyhow::Result<i32> {
    let rec = sqlx::query!(
        r#"
        INSERT INTO "songs" ("title", "song_id", "artist", "artist_id", "album_id", "disk_number", "cover_art", "year")
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id
        "#,
        entry.title,
        entry.id,
        entry.artist,
        entry.artist_id,
        entry.album_id,
        1,
        entry.cover_art,
        entry.year
    )
    .fetch_one(pool)
    .await?;

    println!("insert {} into songs", entry.title);

    Ok(rec.id)
}

async fn add_playback_history(pool: &PgPool, entry: &frieren::Entry) -> anyhow::Result<i32> {
    let rec = sqlx::query!(
        r#"
        INSERT INTO "playback_history" ("song_id", "username", "played_at", "player_name")
        VALUES ($1, $2, now(), $3)
        RETURNING id
        "#,
        entry.id,
        entry.username,
        entry.player_name.as_ref().unwrap()
    )
    .fetch_one(pool)
    .await?;

    println!(
        "insert {} into playback_history by {}",
        entry.title, entry.username
    );

    let album_id = format!("al-{}", entry.album_id);
    let cover_url = format!("{}&size=300", frieren::url("getCoverArt", Some(&album_id))?);

    let url = &env::var("DISCORD_WEBHOOK_URL").unwrap();

    let _ = ureq::post(url)
        .set("Content-Type", "application/json")
        .send_json(ureq::json!({
            "embeds": ureq::json!([{
                "title": &entry.title,
                "description": &entry.album,
                "fields": ureq::json!([{
                    "name": "Player",
                    "value": entry.player_name.as_ref().unwrap()
                }]),
                "footer": ureq::json!({
                    "text": &entry.artist,
                    "icon_url": &cover_url
                }),
                "timestamp": Utc::now(),
                "thumbnail": ureq::json!({
                    "url": &cover_url
                })
            }]),
            "username": &entry.username
        }));

    if entry.username.as_str() == "heisannn" {
        let token = env::var("MASTODON_ACCESS_TOKEN").unwrap();
        let _ = ureq::patch("https://csaba.crcr.works/api/v1/accounts/update_credentials")
            .set("Content-Type", "application/json")
            .set("Authorization", format!("Bearer {token}").as_str())
            .send_json(ureq::json!({
                "fields_attributes": ureq::json!({
                    "0": ureq::json!({
                        "name": "NowPlaying",
                        "value": &entry.title,
                    }),
                    "1": ureq::json!({
                        "name": "Artist",
                        "value": &entry.artist,
                    }),
                    "2": ureq::json!({
                        "name": "Album",
                        "value": &entry.album,
                    }),
                })
            }));
    }

    Ok(rec.id)
}

async fn add_album(pool: &PgPool, album: &frieren::Album) -> anyhow::Result<i32> {
    let rec = sqlx::query!(
        r#"
        INSERT INTO "albums" ("album_id", "name", "artist", "artist_id", "year", "song_count", "cover_art")
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id
        "#,
        album.id,
        album.name,
        album.artist,
        album.artist_id,
        album.year,
        album.song_count,
        album.cover_art
    )
    .fetch_one(pool)
    .await?;

    println!("insert {} into album", album.name.as_ref().unwrap());

    Ok(rec.id)
}

struct Artist {
    name: String,
    artist_id: String,
    image_url: Option<String>,
}

pub async fn get_artist_image(
    id: &str,
    artist_name: &str,
    db: &Pool<Postgres>,
) -> anyhow::Result<String, anyhow::Error> {
    let artist = sqlx::query_as!(
        Artist,
        r#"
        SELECT "name", "artist_id", "image_url"
        FROM "artists"
        WHERE "artist_id" = $1
        "#,
        id
    )
    .fetch_optional(db)
    .await?;

    if let Some(i) = artist {
        if let Some(image_url) = i.image_url {
            Ok(image_url)
        } else {
            let album = sqlx::query!(
                r#"
                SELECT "cover_art", "id"
                FROM "albums"
                WHERE "artist_id" = $1
                "#,
                id,
            )
            .fetch_one(db)
            .await?;

            let album_id = format!("al-{}", album.cover_art.unwrap_or_default());
            let cover_url = format!("{}&size=300", frieren::url("getCoverArt", Some(&album_id))?);

            Ok(cover_url)
        }
    } else {
        let token = spotify::get_access_token()?;
        let image_url = spotify::get_artist_image(artist_name, &token)?;

        let artist = Artist {
            name: artist_name.to_string(),
            artist_id: id.to_string(),
            image_url,
        };

        let rec = sqlx::query!(
            r#"
            INSERT INTO "artists" ("name", "artist_id", "image_url")
            VALUES ($1, $2, $3)
            RETURNING image_url
            "#,
            artist.name,
            artist.artist_id,
            artist.image_url,
        )
        .fetch_one(db)
        .await?;

        Ok(rec.image_url.unwrap_or_default())
    }
}

pub async fn get_recent_plays(username: &str, count: i64, db: &Pool<Postgres>) -> Json<Value> {
    let history: Vec<PlaybackHistory>;
    let song_count: i64;
    let scrobbles: i64;

    if username == "music.frie.ren" {
        history = sqlx::query_as!(
            PlaybackHistory,
            r#"
            SELECT s.title, ph.song_id, s.artist, a.album_id, ph.username, ph.played_at, ph.player_name
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            GROUP BY s.title, ph.song_id, s.artist, a.album_id, ph.username, ph.played_at, ph.player_name
            ORDER BY ph.played_at DESC
            LIMIT $1
            "#,
            count
        )
        .fetch_all(db)
        .await
        .unwrap();

        let count = sqlx::query!(
            r#"
            SELECT COUNT("id") as scrobble_count, COUNT(DISTINCT "song_id") as song_count
            FROM "playback_history"
            "#
        )
        .fetch_one(db)
        .await
        .unwrap();
        scrobbles = count.scrobble_count.unwrap_or_default();
        song_count = count.song_count.unwrap_or_default();
    } else {
        history = sqlx::query_as!(
            PlaybackHistory,
            r#"
            SELECT s.title, ph.song_id, s.artist, a.album_id, ph.username, ph.played_at, ph.player_name
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            WHERE ph.username = $1
            GROUP BY s.title, ph.song_id, s.artist, a.album_id, ph.username, ph.played_at, ph.player_name
            ORDER BY ph.played_at DESC
            LIMIT $2
            "#,
            username,
            count
        )
        .fetch_all(db)
        .await
        .unwrap();

        let count = sqlx::query!(
            r#"
            SELECT COUNT("id") as scrobble_count, COUNT(DISTINCT "song_id") as song_count
            FROM "playback_history"
            WHERE "username" = $1
            "#,
            username
        )
        .fetch_one(db)
        .await
        .unwrap();
        scrobbles = count.scrobble_count.unwrap_or_default();
        song_count = count.song_count.unwrap_or_default();
    }

    Json(json!({
        "username": username.to_string(),
        "scrobbles": scrobbles,
        "song_count": song_count,
        "songs": json!(history),
    }))
}

pub async fn get_top_songs(username: &str, count: i64, db: &Pool<Postgres>) -> Json<Value> {
    let songs: Vec<TopSong>;

    if username == "music.frie.ren" {
        songs = sqlx::query_as!(
            TopSong,
            r#"
            SELECT s.title, ph.song_id, s.artist, a.album_id, a.name as album_name, COUNT(ph.song_id) as count
            FROM playback_history ph
            JOIN songs s ON ph.song_id = s.song_id
            JOIN albums a ON s.album_id = a.album_id
            GROUP BY s.title, ph.song_id, s.artist, a.album_id, a.name
            ORDER BY count DESC
            LIMIT $1
            "#,
            count
        ).fetch_all(db).await.unwrap();
    } else {
        songs = sqlx::query_as!(
            TopSong,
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
            username,
            count
        ).fetch_all(db).await.unwrap();
    }

    Json(json!(songs))
}

pub async fn get_top_albums(username: &str, count: i64, db: &Pool<Postgres>) -> Json<Value> {
    let albums: Vec<TopAlbum>;

    if username == "music.frie.ren" {
        albums = sqlx::query_as!(
            TopAlbum,
            r#"
            SELECT album_name as name, COUNT("album_name") as count, album_id, album_artist as artist, album_artist_id as artist_id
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
            count
        ).fetch_all(db).await.unwrap();
    } else {
        albums = sqlx::query_as!(
            TopAlbum,
            r#"
            SELECT album_name as name, COUNT("album_name") as count, album_id, album_artist as artist, album_artist_id as artist_id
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
            username,
            count
        ).fetch_all(db).await.unwrap();
    }

    Json(json!(albums))
}

pub async fn get_top_artists(username: &str, count: i64, db: &Pool<Postgres>) -> Json<Value> {
    let mut artists: Vec<TopArtist> = Vec::new();

    if username == "music.frie.ren" {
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
            count
        )
        .fetch_all(db)
        .await
        .unwrap();

        for rec in recs {
            let artist_name = rec.album_artist.unwrap();
            let artist_id = rec.album_artist_id.unwrap();
            artists.push(TopArtist {
                name: artist_name.clone(),
                artist_id: artist_id.clone(),
                count: rec.count.unwrap(),
                image_url: get_artist_image(&artist_id, &artist_name, db)
                    .await
                    .unwrap_or_default(),
            })
        }
    } else {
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
            username,
            count
        )
        .fetch_all(db)
        .await
        .unwrap();

        for rec in recs {
            let artist_name = rec.album_artist.unwrap();
            let artist_id = rec.album_artist_id.unwrap();
            artists.push(TopArtist {
                name: artist_name.clone(),
                artist_id: artist_id.clone(),
                count: rec.count.unwrap(),
                image_url: get_artist_image(&artist_id, &artist_name, db)
                    .await
                    .unwrap_or_default(),
            })
        }
    }

    Json(json!(artists))
}

#[cfg(test)]
mod tests {
    use sqlx::postgres::PgPoolOptions;
    use tokio::time::Duration;

    #[tokio::test]
    async fn esuo() {
        let db_connection_str = "postgres://root:root@localhost".to_string();

        // set up connection pool
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(3))
            .connect(&db_connection_str)
            .await
            .expect("can't connect to database");

        let _songs = sqlx::query!(
                r#"
                SELECT s.title, ph.song_id, s.artist, a.album_id, a.name as album_name, COUNT(ph.song_id) as count
                FROM playback_history ph
                JOIN songs s ON ph.song_id = s.song_id
                JOIN albums a ON s.album_id = a.album_id
                WHERE ph.username = 'esuo1198'
                GROUP BY s.title, ph.song_id, s.artist, a.album_id, a.name
                ORDER BY count DESC
                "#
            ).fetch_all(&pool).await.unwrap();
    }
}
