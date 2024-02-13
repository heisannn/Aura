<script>
  import TopAlbums from '$lib/components/TopAlbums.svelte';
  import TopArtists from '$lib/components/TopArtists.svelte';
  import RecentTracks from '$lib/components/RecentTracks.svelte';
  import TopSongs from '$lib/components/TopSongs.svelte';

  export let data;
  let recent = data.recent;
  let topSongs = data.top_songs;
  let topAlbums = data.top_albums;
</script>

<div class="py-12 container h-full mx-auto flex justify-center items-center">
  <div class="space-y-4 flex flex-col w-11/12 md:w-4/5">
    <div class="card mx-auto min-w-60 drop-shadow-xl">
      <header class="card-header flex flex-row items-center">
        <iconify-icon icon="mdi:user-circle" width="72"></iconify-icon>
        <h3 class="h3 px-4">{recent.username}</h3>
      </header>
      <section class="p-4 gap-4 flex flex-row">
        <div class="flex flex-col">
          <h6 class="h6">Scrobbles</h6>
          <p class="text-slate-300">{recent.scrobbles}</p>
        </div>
        <div class="flex flex-col">
          <h6 class="h6">Songs</h6>
          <p class="text-slate-300">{recent.song_count}</p>
        </div>
      </section>
    </div>
    <h3 class="h3 pt-6">Top Albums</h3>
    <TopAlbums {topAlbums} />
    <h3 class="h3 pt-2">Top Artists</h3>
    <TopArtists topArtists={data.top_artists} />
    <h3 class="h3 pt-2">Top Songs</h3>
    <TopSongs {topSongs} />
    <h3 class="h3 pt-2">Recent Tracks</h3>
    <RecentTracks {recent} />
    <h3 class="h3 pt-2">Top Songs</h3>
    <TopSongs {topSongs} />
  </div>
</div>
