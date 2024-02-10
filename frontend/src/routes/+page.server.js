export async function load({ fetch }) {
    const recent = await fetch( `http://192.168.3.7:3000/recent?count=20` );
    const top_songs = await fetch( `http://192.168.3.7:3000/top_songs?count=20` );
    //const top_artists = await fetch( `http://192.168.3.7:3000/top_artists?count=20` );
    const top_albums = await fetch( `http://192.168.3.7:3000/top_albums?count=20` );
    return {
        recent: recent.ok && (await recent.json()),
        top_songs: top_songs.ok && (await top_songs.json()),
        top_artists: fetch('http://192.168.3.7:3000/top_artists?count=20').then( x=> x.json() ),
        top_albums: top_albums.ok && (await top_albums.json()),
    };
}