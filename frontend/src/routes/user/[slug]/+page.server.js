/** @type {import('./$types').PageServerLoad} */
export async function load({ fetch, params }) {
    return fetch( `http://192.168.3.7:3000/users/${params.slug}/recent?count=10` ).then( x=> x.json() )
}
