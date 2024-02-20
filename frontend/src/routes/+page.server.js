import { API_HOST, API_PORT } from "$env/static/private"

export async function load({ fetch }) {
    const recent = await fetch(`http://${API_HOST}:${API_PORT}/recent?count=20`);
    const top_songs = await fetch(`http://${API_HOST}:${API_PORT}/top_songs?count=20`);
    //const top_artists = await fetch( `http://${API_HOST}:${API_PORT}/top_artists?count=20` );
    const top_albums = await fetch(`http://${API_HOST}:${API_PORT}/top_albums?count=20`);
    return {
        recent: recent.ok && (await recent.json()),
        top_songs: top_songs.ok && (await top_songs.json()),
        top_artists: fetch(`http://${API_HOST}:${API_PORT}/top_artists?count=20`).then(x => x.json()),
        top_albums: top_albums.ok && (await top_albums.json()),
    };
}