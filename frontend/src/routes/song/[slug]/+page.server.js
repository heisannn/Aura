import { API_HOST, API_PORT } from "$env/static/private"

export async function load({ fetch, params }) {
    const song = await fetch(`http://${API_HOST}:${API_PORT}/song/${params.slug}`);
    return {
        song: song.ok && (await song.json()),
    };
}