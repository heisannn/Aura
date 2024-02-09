use crate::{api, frieren};
use chrono::Utc;
use sqlx::postgres::PgPool;
use std::env;
use tokio::time::{sleep, Duration};

pub async fn process(pool: &PgPool) -> anyhow::Result<()> {
    let body = api::body_string().await?;
    let navidrome: Result<frieren::Navidrome, serde_json::Error> = serde_json::from_str(&body);
    let navidrome = match navidrome {
        Ok(res) => res,
        Err(error) => {
            println!("{:?}", error);
            sleep(Duration::from_millis(5000)).await;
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

    for i in &entry {
        let song: frieren::Entry = i.clone();

        let albums = sqlx::query!(
            r#"
            SELECT * FROM "albums" WHERE "album_id" = $1
            "#,
            song.album_id
        )
        .fetch_all(pool)
        .await?;

        if albums.is_empty() {
            let album = get_album_from_id(&song.album_id).await;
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
            let _ = add_song(pool, &song).await;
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
                add_playback_history(pool, &song).await?;
            }
        } else {
            add_playback_history(pool, &song).await?;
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

    let cover_url = format!("https://music.frie.ren/rest/getCoverArt?u={}&p={}&f=json&v=1.0.3&c=FrierenRpc&id=al-{}&size=300",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap(),
        entry.album_id);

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

    Ok(rec.id)
}

async fn get_album_from_id(album_id: &String) -> Result<frieren::Album, ureq::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getAlbum.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json&id={}",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap(),
        album_id
    );
    let body: String = ureq::get(&url).call()?.into_string()?;
    let navidrome: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    Ok(navidrome.subsonic_response.album.unwrap())
}

pub fn get_artist_from_id(artist_id: &String) -> Result<frieren::ArtistInfo, ureq::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getArtistInfo.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json&id={}",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap(),
        artist_id
    );
    let body: String = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(3))
        .call()?
        .into_string()?;
    let navidrome: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    Ok(navidrome.subsonic_response.artist_info.unwrap_or_default())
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
