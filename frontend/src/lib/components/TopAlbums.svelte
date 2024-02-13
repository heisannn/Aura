<script>
  export let topAlbums;

  function getImageUrl(id, size = 128) {
    let url = `https://music.frie.ren/rest/getCoverArt?u=debug&p=aPbE2q5Pt8rAzk&f=json&v=1.0.3&c=FrierenRpc&id=al-${id}&size=${size}`;

    return url;
  }
</script>

<div class="flex overflow-auto gap-4 pb-4">
  {#each topAlbums as a}
    <a href="/album/{a.album_id}">
      <div class="card flex-none w-auto shadow-md variant-soft-surface hover:variant-soft-primary">
        <header class="card-header flex flex-col items-center gap-2">
          <div class="flex-none h-[150px] w-[150px]">
            <img
              class="h-full w-full object-cover rounded"
              src={getImageUrl(a.album_id, 256)}
              alt=""
            />
          </div>
          <div class="flex flex-col w-[150px] items-center">
            <p class="h5 line-clamp-1">{a.name}</p>
            <p class="text-slate-300 line-clamp-1">{a.artist}</p>
          </div>
        </header>
        <section class="p-4 gap-4 flex flex-row w-[150px]">
          <div class="flex flex-col">
            <h6 class="text-slate-400 h6">Plays</h6>
            <p class="">{a.count}</p>
          </div>
        </section>
      </div>
    </a>
  {/each}
</div>
