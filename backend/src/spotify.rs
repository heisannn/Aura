use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spotify {
    pub artists: Artists,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artists {
    pub href: Option<String>,
    pub items: Vec<Item>,
    pub limit: Option<i64>,
    pub next: Option<serde_json::Value>,
    pub offset: Option<i64>,
    pub previous: Option<serde_json::Value>,
    pub total: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub external_urls: Option<ExternalUrls>,
    pub followers: Option<Followers>,
    pub genres: Option<Vec<String>>,
    pub href: Option<String>,
    pub id: Option<String>,
    pub images: Option<Vec<Image>>,
    pub name: String,
    pub popularity: Option<i64>,
    #[serde(rename = "type")]
    pub item_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalUrls {
    pub spotify: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Followers {
    pub href: Option<serde_json::Value>,
    pub total: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub height: Option<i64>,
    pub url: String,
    pub width: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub access_token: Option<String>,
    pub token_type: Option<String>,
    pub expires_in: Option<i64>,
}

pub fn get_access_token() -> anyhow::Result<String, anyhow::Error> {
    let resp = ureq::post("https://accounts.spotify.com/api/token")
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_form(&[
            ("grant_type", "client_credentials"),
            ("client_id", "32c104c860a245e68fc0ebeb807b5764"),
            ("client_secret", "20551eb4250d40eab132aa849a4eef5a"),
        ])?
        .into_string()?;

    let token: Token = serde_json::from_str(&resp)?;

    Ok(token.access_token.unwrap_or_default())
}

pub fn get_artist_image(
    artist_name: &str,
    token: &String,
) -> anyhow::Result<Option<String>, anyhow::Error> {
    let resp = ureq::get("https://api.spotify.com/v1/search")
        .set("Authorization", format!("Bearer {token}").as_str())
        .query("q", artist_name)
        .query("type", "artist")
        .query("market", "JP")
        .query("limit", "5")
        .query("locale", "ja_JP")
        .call()?
        .into_string()?;

    let spotify: Spotify = serde_json::from_str(&resp)?;
    let artists = spotify.artists.items;
    let same_name_artists: Vec<&Item> = artists.iter().filter(|&x| x.name == artist_name).collect();

    if !same_name_artists.is_empty() {
        for artist in same_name_artists {
            if let Some(image) = &artist.images {
                if let Some(i) = image.first() {
                    return Ok(Some(i.url.to_owned()));
                }
            }
        }
    } else if let Some(artist) = artists.first() {
        if let Some(image) = &artist.images {
            if let Some(i) = image.first() {
                return Ok(Some(i.url.to_owned()));
            }
        }
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use crate::spotify::get_access_token;

    use super::get_artist_image;

    #[test]
    fn it_works() {
        let token = get_access_token().unwrap();
        let artist_image_url = get_artist_image("鹿乃", &token)
            .unwrap()
            .unwrap_or_default();

        println!("{}", artist_image_url);
    }
}
