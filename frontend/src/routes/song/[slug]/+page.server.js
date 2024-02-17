export async function load({ fetch, params }) {
    const song = await fetch( `http://192.168.3.7:3000/song/${params.slug}` );
    return {
        song: song.ok && (await song.json()),
    };
}