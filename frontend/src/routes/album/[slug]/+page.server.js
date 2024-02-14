export async function load({ fetch, params }) {
    const album = await fetch( `http://192.168.3.7:3000/album/${params.slug}` );
    return {
        album: album.ok && (await album.json()),
    };
}