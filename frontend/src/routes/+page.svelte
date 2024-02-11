<script>
  export let data;
  let recent = data['recent'];
  let topSongs = data['top_songs'];
  let topAlbums = data['top_albums'];
  function millisToMinutes(millis) {
    var minutes = Math.floor(millis / 60000);
    if (minutes >= 60 * 24) {
      return Math.floor(minutes / (60 * 24)) + '日前';
    } else if (minutes >= 60) {
      return Math.floor(minutes / 60) + '時間前';
    }
    return minutes + '分前';
  }

  function getDate(a) {
    let utcDate = new Date(a['played_at']);
    const timezoneOffset = new Date().getTimezoneOffset() + 9 * 60 * 60 * 1000;
    let date = new Date(utcDate.getTime() + timezoneOffset);
    let now = Date.now();
    let elapsed = now - date;

    return millisToMinutes(elapsed);
  }

  function getImageUrl(id, size = 128) {
    let url = `https://music.frie.ren/rest/getCoverArt?u=debug&p=aPbE2q5Pt8rAzk&f=json&v=1.0.3&c=FrierenRpc&id=al-${id}&size=${size}`;

    return url;
  }
</script>

<div class="py-12 container h-full mx-auto flex justify-center items-center">
  <div class="space-y-4 flex flex-col w-11/12 md:w-4/5">
    <div class="card mx-auto min-w-60 drop-shadow-xl">
      <header class="card-header flex flex-row items-center">
        <iconify-icon icon="mdi:user-circle" width="72"></iconify-icon>
        <h3 class="h3 px-4">music.frie.ren</h3>
      </header>
      <section class="p-4 gap-4 flex flex-row">
        <div class="flex flex-col">
          <h6 class="h6">Scrobbles</h6>
          <p class="text-slate-300">{recent['scrobbles']}</p>
        </div>
        <div class="flex flex-col">
          <h6 class="h6">Songs</h6>
          <p class="text-slate-300">{recent['song_count']}</p>
        </div>
      </section>
    </div>
    <h3 class="h3 pt-6">Top Albums</h3>
    <div class="flex overflow-auto gap-4 pb-4">
      {#each topAlbums as a}
        <div class="card flex-none w-auto shadow-md variant-soft-surface">
          <header class="card-header flex flex-col items-center gap-2">
            <div class="flex-none h-[150px] w-[150px]">
              <img
                class="h-full w-full object-cover rounded"
                src={getImageUrl(a['album_id'], 256)}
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
      {/each}
    </div>
    <h3 class="h3 pt-2">Top Artists</h3>
    {#await data.top_artists}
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
    <h3 class="h3 pt-2">Recent Tracks</h3>
    <div class="flex flex-col gap-2">
      {#each recent['songs'] as a}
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
                <p class="text-slate-400">
                  <a href="/user/{a.username}">{a.username}</a> • {getDate(a)}
                </p>
              </div>
            </div>
          </div>
        </a>
      {/each}
    </div>
    <h3 class="h3 pt-2">Top Songs</h3>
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
  </div>
</div>
