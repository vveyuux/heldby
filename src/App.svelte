<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { cancel, hide, line, onPorts, snapshot, start, stop, stopKeeper, type Snapshot } from './api.ts'
  import { art } from './faces.svelte.ts'
  import { see } from './colours.svelte.ts'
  import { t } from './i18n.svelte.ts'
  import './look.svelte.ts'
  import Popover from './Popover.svelte'
  import Row from './Row.svelte'
  import { steadily } from './steady.ts'

  // The checks in screens/ open every screen by its name.
  const screen = new URLSearchParams(location.search).get('screen') ?? getCurrentWindow().label

  let now = $state.raw<Snapshot | null>(null)
  let picked = $state('')
  let small = $state<Popover>()
  const all = $derived(now?.entries ?? [])

  function take(next: Snapshot) {
    steadily(() => {
      const before = now
      now = next
      see(next.entries.map((e) => e.group))
      small?.took(before)
    })
  }
  void onPorts(take)
  // Events come in order, only this answer can be older than one of them. When it fails there is nothing to show yet.
  snapshot().then((first) => now || take(first), () => {})

  async function copy(id: string, text?: string) {
    const said = text === undefined ? line(id) : Promise.resolve({ text, whole: true })
    // As a promise: WebKit takes nothing that comes later than the click.
    const write = async () => navigator.clipboard.write([new ClipboardItem({ 'text/plain': said.then((l) => new Blob([l.text], { type: 'text/plain' })) })])
    const written = write().then(() => true, () => false)
    return { ...(await said), copied: await written }
  }

  const quiet = () => {} // the row says why, from the next snapshot
</script>

<svelte:window onkeydown={(e) => screen === 'popover' && e.key === 'Escape' && hide()} />

{#if screen === 'popover'}
  <Popover bind:this={small} {now} {copy} />
{:else}
  <main class="shell">
    <header data-tauri-drag-region>{t('Ports')}</header>
    <section class="card">
      {#if now && !all.length}<p>{t('No port is open')}</p>{/if}
      <ul>
        {#each all as entry (entry.id)}
          <Row
            {entry}
            {all}
            art={art(entry)}
            selected={picked === entry.id}
            onpick={() => (picked = entry.id)}
            ontoggle={() => (entry.state === 'Running' ? stop(entry.id) : start(entry.id)).catch(quiet)}
            onyes={(yes) => (entry.state === 'Starting' ? cancel(entry.id, yes) : stop(entry.id, yes)).catch(quiet)}
            onkeeper={() => stopKeeper(entry.id).catch(quiet)}
            oncancel={() => cancel(entry.id).catch(quiet)}
            oncopy={(text) => copy(entry.id, text)}
          />
        {/each}
      </ul>
    </section>
  </main>
{/if}

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    height: 100vh;
    overflow: hidden;
    border-radius: 0; /* the window has its own corners */
  }

  header {
    flex: none;
    height: 41px;
    padding: 0 16px 0 84px; /* beside the three buttons of a Mac window */
    font-size: 14.5px;
    font-weight: 450;
    line-height: 41px;
  }

  section {
    flex: 1;
    min-height: 0;
    overflow-y: scroll; /* the bar always has its place, so the rows never change their width */
  }

  ul {
    margin: 0;
    padding: 5px 0 5px 5px;
  }

  p {
    margin: 0;
    padding: 22px 17px;
    color: var(--mid);
  }
</style>
