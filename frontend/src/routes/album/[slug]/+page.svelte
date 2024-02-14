<script>
  export let data;
  let album = data.album;
  let topSongs = album.song;
  function getCoverArt(id, size = 128) {
    let url = `https://music.frie.ren/rest/getCoverArt?u=debug&p=aPbE2q5Pt8rAzk&f=json&v=1.0.3&c=FrierenRpc&id=${id}&size=${size}`;

    return url;
  }

  function formatSeconds(seconds) {
    const date = new Date(seconds * 1000);
    const minutes = date.getMinutes();
    const secondsRemaining = date.getSeconds();
    return `${minutes.toString()}:${secondsRemaining.toString().padStart(2, '0')}`;
  }
</script>

<div class="py-8 md:py-12 container h-full mx-auto flex justify-center">
  <div class="space-y-8 flex flex-col w-11/12 md:max-w-screen-lg">
    <div class="flex space-x-4 md:space-x-8">
      <div class="flex-none size-[180px] md:size-[300px]">
        <img
          class="h-full w-full object-cover rounded drop-shadow-lg"
          src={getCoverArt(album.cover_art, 300)}
          alt=""
        />
      </div>
      <div class="flex flex-col justify-center">
        <p class="h3 flex-none">Album</p>
        <h2 class="h2 flex-none">{album.name}</h2>
        <p class="h4 flex-none">{album.artist}</p>
        <p class="flex-none">{album.year}年 · {album.song_count} songs</p>
      </div>
    </div>
    <div>
      {#each Array(album.disc_count) as _, i}
        <h4 class="h4 pt-4">Disk {i + 1}</h4>
        <div class="flex flex-col gap-2 pt-4">
          {#each topSongs[i] as a}
            <a
              class="col-auto card card-hover p-2 drop-shadow-md variant-glass-surface hover:variant-glass-primary"
              href="/song/{a.id}"
            >
              <div class="flex items-center gap-4 px-3">
                <div class="w-[16px] flex-none">
                  <p class="text-slate-400">{a.track}</p>
                </div>
                <div class="grow">
                  <p class="h5 line-clamp-1">{a.title}</p>
                  <p class="text-slate-400 line-clamp-1">{a.artist}</p>
                </div>
                <div class="flex-none pr-1">
                  <p class="text-slate-400">{formatSeconds(a.duration)}</p>
                </div>
              </div>
            </a>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>
