<script>
  export let topArtists;
</script>

{#await topArtists}
  <div class="flex overflow-auto gap-4 pb-4">
    {#each Array(20) as _, i}
      <div class="card flex-none w-auto shadow-md variant-soft-surface">
        <header class="card-header flex flex-col items-center gap-2">
          <div class="flex-none h-[150px] w-[150px] placeholder animate-pulse"></div>
          <div class="flex flex-col w-[150px] items-center placeholder animate-pulse"></div>
        </header>
        <section class="p-4 gap-4 flex flex-row w-[150px]">
          <div class="flex flex-col">
            <h6 class="text-slate-400 h6">Plays</h6>
            <div class="mt-2 placeholder animate-pulse"></div>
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
          <div class="flex-none h-[150px] w-[150px]">
            <img class="h-full w-full object-cover rounded" src={a['image_url']} alt="" />
          </div>
          <div class="flex flex-col w-[150px] items-center">
            <p class="h5 line-clamp-1">{a.name}</p>
          </div>
        </header>
        <section class="p-4 gap-4 flex flex-row w-[150px]">
          <div class="flex flex-col">
            <h6 class="text-slate-400 h6">Plays</h6>
            <p class="">{a.count}</p>
          </div>
        </section>
      </div>
    {/each}
  </div>
{/await}
