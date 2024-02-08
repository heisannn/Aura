/** @type {import('./$types').PageServerLoad} */
export async function load({ fetch, params }) {
    const recent = await fetch( `http://192.168.3.7:3000/users/${params.slug}/recent?count=300` );
    const top_songs = await fetch( `http://192.168.3.7:3000/users/${params.slug}/top_songs?count=10` );
    const top_artists = await fetch( `http://192.168.3.7:3000/users/${params.slug}/top_artists?count=20` );
    const top_albums = await fetch( `http://192.168.3.7:3000/users/${params.slug}/top_albums?count=20` );
    return {
        recent: recent.ok && (await recent.json()),
        top_songs: top_songs.ok && (await top_songs.json()),
        top_artists: top_artists.ok && (await top_artists.json()),
        top_albums: top_albums.ok && (await top_albums.json())
    };
}
