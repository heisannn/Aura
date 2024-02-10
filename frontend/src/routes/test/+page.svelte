<script>
  export let data;

  function getImageUrl(id, size = 128) {
    let url = `https://music.frie.ren/rest/getCoverArt?u=debug&p=aPbE2q5Pt8rAzk&f=json&v=1.0.3&c=FrierenRpc&id=al-${id}&size=${size}`;

    return url;
  }
</script>

<div class="py-12 container h-full mx-auto flex justify-center items-center">
  <div class="space-y-4 flex flex-col w-11/12 md:w-4/5">
    <h3 class="h3 pt-2">Top Artists</h3>
    {#await data.top_artists}
      <div class="flex overflow-auto gap-4 pb-4">
        {#each Array(5) as _, i}
          <div class="card flex-none w-auto shadow-md variant-soft-surface">
            <header class="card-header flex flex-col items-center gap-2">
              <div class="flex-none h-[192px] w-[192px] placeholder animate-pulse"></div>
              <div class="flex flex-col w-[192px] items-center placeholder animate-pulse"></div>
            </header>
            <section class="p-4 gap-4 flex flex-row w-[192px]">
              <div class="flex flex-col">
                <h6 class="text-slate-400 h6">Plays</h6>
                <div class="placeholder animate-pulse" />
              </div>
            </section>
          </div>
        {/each}
      </div>
    {:then resolveData}
      <div class="flex overflow-auto gap-4 pb-4">
        {#each resolveData as a}
          <div class="card flex-none w-auto shadow-md variant-soft-surface">
            <header class="card-header flex flex-col items-center gap-2">
              <div class="flex-none h-[192px] w-[192px]">
                <img class="h-full w-full object-cover rounded" src={a['image_url']} alt="" />
              </div>
              <div class="flex flex-col w-[192px] items-center">
                <p class="h5 px-4 line-clamp-1">{a.name}</p>
              </div>
            </header>
            <section class="p-4 gap-4 flex flex-row w-[192px]">
              <div class="flex flex-col">
                <h6 class="text-slate-400 h6">Plays</h6>
                <p class="">{a.count}</p>
              </div>
            </section>
          </div>
        {/each}
      </div>
    {/await}
  </div>
</div>
