<script>
  export let topSongs;

  function getImageUrl(id, size = 128) {
    let url = `https://music.frie.ren/rest/getCoverArt?u=debug&p=aPbE2q5Pt8rAzk&f=json&v=1.0.3&c=FrierenRpc&id=al-${id}&size=${size}`;

    return url;
  }
</script>

<div class="flex flex-col gap-2">
  {#each topSongs as a}
    <a href="/song/{a.song_id}">
      <div
        class="col-auto card card-hover p-2 drop-shadow-md variant-glass-surface hover:variant-glass-primary"
      >
        <div class="flex items-center gap-4">
          <a href="/album/{a.album_id}">
            <div class="flex-none h-[48px] w-[48px]">
              <img
                class="h-full w-full object-cover rounded"
                src={getImageUrl(a['album_id'])}
                alt=""
              />
            </div>
          </a>
          <div class="grow">
            <p class="h5 line-clamp-1">{a.title}</p>
            <p class="text-slate-400 line-clamp-1">{a.artist}</p>
          </div>
          <div class="flex-none pr-2">
            <p class="text-slate-400">{a.count} plays</p>
          </div>
        </div>
      </div>
    </a>
  {/each}
</div>
