import { API_HOST, API_PORT } from "$env/static/private"

export async function load({ fetch, params }) {
    const album = await fetch(`http://${API_HOST}:${API_PORT}/album/${params.slug}`);
    return {
        album: album.ok && (await album.json()),
    };
}