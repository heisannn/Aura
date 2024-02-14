use serde::{Deserialize, Serialize};
use std::env;

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Navidrome {
    pub subsonic_response: SubsonicResponse,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubsonicResponse {
    pub status: Option<String>,
    pub version: Option<String>,
    #[serde(rename = "type")]
    pub subsonic_response_type: Option<String>,
    pub server_version: Option<String>,
    pub open_subsonic: Option<bool>,
    pub now_playing: Option<NowPlaying>,
    pub song: Option<Song>,
    pub album: Option<Album>,
    pub artist: Option<Artist>,
}

#[derive(Serialize, Deserialize)]
pub struct NowPlaying {
    pub entry: Option<Vec<Entry>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub parent: Option<String>,
    pub is_dir: Option<bool>,
    pub title: String,
    pub album: String,
    pub artist: String,
    pub track: Option<i64>,
    pub year: Option<i16>,
    pub genre: Option<String>,
    pub genres: Option<Vec<Genre>>,
    pub cover_art: Option<String>,
    pub size: Option<i64>,
    pub content_type: Option<String>,
    pub suffix: Option<String>,
    pub duration: Option<i64>,
    pub bit_rate: Option<i64>,
    pub path: Option<String>,
    pub play_count: Option<i64>,
    pub played: Option<String>,
    pub disc_number: Option<i64>,
    pub created: Option<String>,
    pub album_id: String,
    pub artist_id: Option<String>,
    #[serde(rename = "type")]
    pub entry_type: Option<String>,
    pub is_video: Option<bool>,
    pub bpm: Option<i64>,
    pub comment: Option<String>,
    pub username: String,
    pub minutes_ago: Option<i64>,
    pub player_id: Option<i64>,
    pub player_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Genre {
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: Option<String>,
    pub parent: Option<String>,
    pub is_dir: Option<bool>,
    pub title: Option<String>,
    pub album: Option<String>,
    pub artist: Option<String>,
    pub track: Option<i64>,
    pub year: Option<i64>,
    pub genre: Option<String>,
    pub cover_art: Option<String>,
    pub size: Option<i64>,
    pub content_type: Option<String>,
    pub suffix: Option<String>,
    pub duration: Option<i64>,
    pub bit_rate: Option<i64>,
    pub path: Option<String>,
    pub disc_number: Option<i64>,
    pub created: Option<String>,
    pub album_id: Option<String>,
    pub artist_id: Option<String>,
    #[serde(rename = "type")]
    pub song_type: Option<String>,
    pub is_video: Option<bool>,
    pub bpm: Option<i64>,
    pub comment: Option<String>,
    pub sort_name: Option<String>,
    pub media_type: Option<String>,
    pub music_brainz_id: Option<String>,
    pub genres: Option<Vec<Genre>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: Option<String>,
    pub name: Option<String>,
    pub artist: Option<String>,
    pub artist_id: Option<String>,
    pub cover_art: Option<String>,
    pub song_count: Option<i16>,
    pub duration: Option<i64>,
    pub created: Option<String>,
    pub year: Option<i16>,
    pub genre: Option<String>,
    pub user_rating: Option<i64>,
    pub genres: Option<Vec<Genre>>,
    pub music_brainz_id: Option<String>,
    pub is_compilation: Option<bool>,
    pub sort_name: Option<String>,
    pub disc_titles: Option<Vec<DiscTitle>>,
    pub song: Option<Vec<Song>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscTitle {
    pub disc: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub id: Option<String>,
    pub name: Option<String>,
    pub cover_art: Option<String>,
    pub album_count: Option<i64>,
    pub artist_image_url: Option<String>,
    pub music_brainz_id: Option<String>,
    pub album: Option<Vec<Album>>,
}

pub fn get_song_from_id(song_id: &String) -> Result<Song, anyhow::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getSong.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json&id={}",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap(),
        song_id
    );
    let body: String = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(3))
        .call()?
        .into_string()?;
    let navidrome: Navidrome = serde_json::from_str(&body).unwrap();

    Ok(navidrome.subsonic_response.song.unwrap())
}

pub fn get_album_from_id(album_id: &String) -> Result<Album, anyhow::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getAlbum.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json&id={}",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap(),
        album_id
    );
    let body: String = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(3))
        .call()?
        .into_string()?;
    let navidrome: Navidrome = serde_json::from_str(&body).unwrap();

    Ok(navidrome.subsonic_response.album.unwrap())
}

pub fn get_artist_from_id(artist_id: &String) -> Result<Artist, anyhow::Error> {
    let url = format!(
        "https://music.frie.ren/rest/getArtist.view?u={}&p={}&v=1.0.3&c=FrierenRpc&f=json&id={}",
        env::var("FRIEREN_USERNAME").unwrap(),
        env::var("FRIEREN_PASSWORD").unwrap(),
        artist_id
    );
    let body: String = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(3))
        .call()?
        .into_string()?;
    let navidrome: Navidrome = serde_json::from_str(&body).unwrap();

    Ok(navidrome.subsonic_response.artist.unwrap())
}
