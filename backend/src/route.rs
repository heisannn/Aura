use crate::api;
use std::sync::Arc;

use crate::AppState;
use axum::{
    routing::{get, post},
    Router,
};

pub fn create_router(app_state: Arc<AppState>) -> Router {
    let user_routes = Router::new()
        .route("/", get(api::users))
        .route("/:id", get(api::get_user))
        .route("/:id/update", post(api::update_user))
        .route("/:id/recent", get(api::recent_plays_user))
        .route("/:id/top_songs", get(api::top_songs_user))
        .route("/:id/top_albums", get(api::top_albums_user))
        .route("/:id/top_artists", get(api::top_artists_user));

    Router::new()
        .route("/song/:id", get(api::get_song))
        .route("/album/:id", get(api::get_album))
        .route("/artist/:id", get(api::get_artist))
        .route("/recent", get(api::recent_plays))
        .route("/top_songs", get(api::top_songs))
        .route("/top_albums", get(api::top_albums))
        .route("/top_artists", get(api::top_artists))
        .route("/np", get(api::now_playing))
        .nest("/users", user_routes)
        .route("/raw", get(api::body_json))
        .with_state(app_state)
}
