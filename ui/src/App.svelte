<script lang="ts">
  import { onMount, tick, type Component } from 'svelte';
  import { startup, type Startup } from './lib/api';
  import { app } from './lib/app.svelte';
  import { notice, windowView, type Acknowledged } from './lib/notice.svelte';
  import { placeOf, router, type Route } from './lib/router.svelte';
  import { screenLoader } from './lib/screens';
  import { watchZoom } from './lib/zoom';
  import Prompts from './lib/dialogs/Prompts.svelte';
  import Announcer from './shell/Announcer.svelte';
  import ErrorHost from './shell/ErrorHost.svelte';
  import Notices from './shell/Notices.svelte';
  import Shell from './shell/Shell.svelte';
  import TitleBar from './shell/TitleBar.svelte';
  import NoWrite from './wizard/NoWrite.svelte';

  // Each screen is src/screens/<route>/Screen.svelte, loaded the first time it is shown; a route without one shows an
  // empty area.
  const screens = screenLoader(import.meta.glob<{ default: Component }>('./screens/*/Screen.svelte'));

  function screenOf(route: Route): Component | Promise<Component> | undefined {
    const screen = screens.get(route);
    if (screen instanceof Promise) {
      screen.catch((error: unknown) => app.fail(error));
    }
    return screen;
  }

  const Screen = $derived(screenOf(router.current));

  /** The first-run wizard is needed once, so it isn't part of every start either. */
  function wizard(): Promise<{ default: typeof import('./wizard/Wizard.svelte').default }> {
    const loading = import('./wizard/Wizard.svelte');
    loading.catch((error: unknown) => app.fail(error));
    return loading;
  }

  /** How the core started (E1 blocks everything else), and whether the app state has loaded. */
  let started = $state<Startup | null>(null);
  let loaded = $state(false);

  // Ctrl + wheel / plus / minus / 0 change the saved zoom; the core applies it to the window.
  onMount(() => watchZoom(app));

  onMount(() => {
    void startup
      .state()
      .catch((): Startup => ({ kind: 'ready' }))
      .then(async (state) => {
        started = state;
        if (state.kind === 'ready') {
          await app.start();
          loaded = true;
        }
      })
      // The core did not start: the window keeps its title bar and says why.
      .catch((error: unknown) => app.fail(error));
  });

  /** E1, the wizard (S1, F13, "Read it again") or the app. */
  const view = $derived(
    windowView({
      started,
      loaded,
      settingsRead: app.settings !== null,
      acknowledged: app.settings?.acknowledgements?.notice as Acknowledged | null | undefined,
      request: notice.current,
    }),
  );

  let shell = $state<ReturnType<typeof Shell> | null>(null);
  const place = $derived(placeOf(router.current, router.path));
  /** Where the focus went last; the place the app starts in takes it from nobody. */
  let arrived = placeOf(router.current, router.path);
  $effect(() => {
    const now = place;
    if (now !== arrived) {
      arrived = now;
      void screenShown(now);
    }
  });

  /** Moves the focus into the screen once it is there: a screen's code loads the first time it is opened. */
  async function screenShown(now: string): Promise<void> {
    await Promise.resolve(Screen).catch(() => undefined);
    await tick();
    if (now === place) {
      shell?.focusScreen();
    }
  }

  function wizardDone(route: Route | null): void {
    notice.close();
    if (route) {
      router.go(route);
    }
  }
</script>

<div class="window">
  <div class="view">
    {#if view.kind === 'blocked'}
      <NoWrite folder={view.folder} detail={view.detail} />
    {:else if view.kind === 'wizard'}
      {#await wizard() then { default: Wizard }}
        <Wizard {app} mode={view.mode} ondone={wizardDone} />
      {:catch}
        <!-- A notice says what failed. -->
      {/await}
    {:else if view.kind === 'shell'}
      <Shell bind:this={shell} {app} {router}>
        {#await Screen then Loaded}
          {#if Loaded}
            <Loaded />
          {/if}
        {:catch}
          <!-- A notice says what failed. -->
        {/await}
      </Shell>
    {:else}
      <!-- Still starting, or the core did not answer: the window can be moved and closed. -->
      <div class="starting dl-root"><TitleBar /></div>
    {/if}
  </div>
  <!-- The shell shows errors and notices itself. The wizard, E1 and the starting window have no shell, and what fails
       there must be seen too: the notices lie under them, over nothing. -->
  {#if view.kind !== 'shell'}
    <div class="dl-root outside">
      <ErrorHost {app} />
      <Notices {app} />
    </div>
  {/if}
</div>

<!-- Always there, whatever the window shows: a screen reader hears only regions it already knows. -->
<Announcer toasts={app.toasts} />

<!-- D1 and D3 answer `openLink` / `chooseNsfw` over whatever is on screen: the wizard, E1 or the shell. -->
<Prompts />

<style>
  /* The window before the app is there: the title bar on the app's background, nothing else. */
  .starting {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-app);
  }

  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .view {
    flex: 1 1 0;
    min-height: 0;
  }

  .outside {
    flex: none;
  }
</style>
