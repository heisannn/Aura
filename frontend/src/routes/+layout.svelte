<script>
  import '../app.postcss';
  import { AppShell, AppBar } from '@skeletonlabs/skeleton';
  import 'iconify-icon';
  import { page, navigating } from '$app/stores';
  import { afterNavigate } from '$app/navigation';
  import NProgress from 'nprogress';
  import 'nprogress/nprogress.css';

  NProgress.configure({
    showSpinner: false // スピナーを表示しない
  });

  $: {
    if ($navigating) {
      // プログレスバーの表示を開始する
      NProgress.start();
    }
    if (!$navigating) {
      // プログレスバーを完了する
      NProgress.done();
    }
  }

  afterNavigate((params) => {
    const isNewPage = params.from?.url.pathname !== params.to?.url.pathname;
    const elemPage = document.querySelector('#page');
    if (isNewPage && elemPage !== null) {
      elemPage.scrollTop = 0;
    }
  });
</script>

<!-- App Shell -->
<AppShell>
  <svelte:fragment slot="header">
    <!-- App Bar -->
    <AppBar class="shadow-lg">
      <svelte:fragment slot="lead">
        <a href="/">
          <strong class="text-xl uppercase">Aura</strong>
        </a>
      </svelte:fragment>
      <svelte:fragment slot="trail">
        {#if $page.data.session}
          {#if $page.data.session.user?.image}
            <a href="/user/heisannn">
              <img class="size-[48px] object-cover rounded-full" src={$page.data.session.user.image} alt="" />
            </a>
          {/if}
          <span>
            <small>Signed in as</small><br />
            <a href="/account">
              <strong>{$page.data.session.user?.name}</strong>
            </a>
          </span>
          <a href="/auth/signout" class="button" data-sveltekit-preload-data="off">Sign out</a>
        {:else}
          <span class="notSignedInText">You are not signed in</span>
          <a href="/auth/signin" class="buttonPrimary" data-sveltekit-preload-data="off">Sign in</a>
        {/if}
      </svelte:fragment>
    </AppBar>
  </svelte:fragment>
  <!-- Page Route Content -->
  <slot />
</AppShell>
