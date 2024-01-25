mod frieren;

use axum::{extract::Path, response::Json, routing::get, Router};
use chrono::NaiveDateTime;
use discord_webhook::client::WebhookClient;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::postgres::PgPool;
use std::env;
use tokio::time::{sleep, Duration};

async fn body_string() -> String {
    let client = reqwest::Client::builder().build();
    let request = client.unwrap().request(
        reqwest::Method::GET,
        format!(
            "https://music.frie.ren/rest/getNowPlaying.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json",
            env::var("FRIEREN_USERNAME").unwrap(),
            env::var("FRIEREN_PASSWORD").unwrap()
        ),
    );

    let response = request.send().await;

    match response {
        Ok(s) => s.text().await.unwrap(),
        Err(error) => {
            println!("{:?}", error);
            String::from("")
        }
    }
}

async fn body_json() -> Json<Value> {
    let body = body_string().await;

    let navidrome: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    Json(json!(navidrome))
}

async fn now_playing() -> Json<Value> {
    let body = body_string().await;

    let songs: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    let entry = songs.subsonic_response.now_playing.unwrap().entry.unwrap();

    Json(json!(entry))
}

async fn users() -> Json<Value> {
    let body = body_string().await;

    let songs: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    let entry = songs.subsonic_response.now_playing.unwrap().entry.unwrap();

    let mut users: Vec<String> = vec![];
    for i in entry {
        users.push(i.username);
    }

    Json(json!(users))
}

async fn show_user(Path(id): Path<String>) -> Json<Value> {
    let body = body_string().await;

    let songs: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    let entry = songs.subsonic_response.now_playing.unwrap().entry.unwrap();

    let song: frieren::Entry = entry.into_iter().find(|i| i.username.eq(&id)).unwrap();

    let url: &str = "https://discord.com/api/webhooks/1199383104465420317/wqbd4GXvx8IHn5P9X07NY1UwI9XV-j9Ml5br2VUdwZBvnYSP2ZaAi78pB-CTXwXn2Jbe";
    let client: WebhookClient = WebhookClient::new(url);
    let _ = client
        .send(|message| {
            message
                .username(&song.username)
                .embed(|embed| embed.title(&song.title).description(&song.artist))
        })
        .await;

    Json(json!(song))
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct PlaybackHistory {
    id: i32,
    song_id: Option<String>,
    username: Option<String>,
    played_at: NaiveDateTime,
    player_name: Option<String>,
}

async fn recent_plays(Path(id): Path<String>) -> Json<Value> {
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

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    tokio::spawn(async move {
        loop {
            let _ = process(&pool).await;
        }
    });

    let url: &str = "https://discord.com/api/webhooks/1199383104465420317/wqbd4GXvx8IHn5P9X07NY1UwI9XV-j9Ml5br2VUdwZBvnYSP2ZaAi78pB-CTXwXn2Jbe";
    let client: WebhookClient = WebhookClient::new(url);
    let _ = client
        .send(|message| {
            message.username("Aura").embed(|embed| {
                embed
                    .title("Webhook")
                    .description("Hello, World!")
                    .field("name", "value", false)
            })
        })
        .await;

    // build our application with a single route
    let app = Router::new()
        .route("/np", get(now_playing))
        .route("/users", get(users))
        .route("/users/:id", get(show_user))
        .route("/users/:id/recent", get(recent_plays))
        .route("/raw", get(body_json));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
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

    let url: &str = &env::var("DISCORD_WEBHOOK_URL").unwrap();
    let client: WebhookClient = WebhookClient::new(url);
    let _ = client
        .send(|message| {
            message.username(&entry.username).embed(|embed| {
                embed
                    .title(&entry.title)
                    .description(&entry.album)
                    .field("Player", &entry.player_name.as_ref().unwrap(), false)
                    .thumbnail(&cover_url.clone())
                    .footer(&entry.artist, Some(cover_url.clone()))
            })
        })
        .await;

    Ok(rec.id)
}

async fn get_album_from_id(album_id: &String) -> frieren::Album {
    let client = reqwest::Client::builder().build();
    let request = client.unwrap().request(
        reqwest::Method::GET,
        format!(
            "https://music.frie.ren/rest/getAlbum.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json&id={}",
            env::var("FRIEREN_USERNAME").unwrap(),
            env::var("FRIEREN_PASSWORD").unwrap(),
            album_id
        ),
    );
    let response = request.send().await.unwrap();
    let body = response.text().await.unwrap();
    let navidrome: frieren::Navidrome = serde_json::from_str(&body).unwrap();

    navidrome.subsonic_response.album.unwrap()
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

async fn process(pool: &PgPool) -> anyhow::Result<()> {
    let body = body_string().await;
    let navidrome: Result<frieren::Navidrome, serde_json::Error> = serde_json::from_str(&body);
    let navidrome = match navidrome {
        Ok(res) => res,
        Err(error) => {
            println!("{:?}", error);
            sleep(Duration::from_millis(5000)).await;
            return Ok(());
        }
    };

    let np = navidrome.subsonic_response.now_playing;
    let np = match np {
        Some(i) => i,
        None => return Ok(()),
    };

    let entry = np.entry;
    let entry = match entry {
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
            let _ = add_album(&pool, &album).await;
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
            let _ = add_song(&pool, &song).await;
        }

        let history = sqlx::query!(
            r#"
            SELECT * FROM "playback_history" WHERE "username" = $1 ORDER BY "played_at"
            "#,
            song.username
        )
        .fetch_all(pool)
        .await?;

        if let Some(i) = history.last() {
            if i.song_id != song.id {
                add_playback_history(&pool, &song).await?;
            }
        } else {
            add_playback_history(&pool, &song).await?;
        }
    }

    sleep(Duration::from_millis(2000)).await;

    Ok(())
}
