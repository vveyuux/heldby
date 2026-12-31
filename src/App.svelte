<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { flushSync } from 'svelte'
  import { cancel, hide, line, onPorts, onShown, snapshot, start, stop, stopKeeper, type Entry, type Snapshot } from './api.ts'
  import { art } from './faces.svelte.ts'
  import { see } from './colours.svelte.ts'
  import { t } from './i18n.svelte.ts'
  import './look.svelte.ts'
  import Row from './Row.svelte'
  import { moved, shifted } from './steady.ts'

  // The checks in screens/ open every screen by its name.
  const screen = new URLSearchParams(location.search).get('screen') ?? getCurrentWindow().label

  let now = $state.raw<Snapshot | null>(null)
  let typed = $state('')
  let picked = $state('')
  /** Only typing folds the rows softly. After an update they stand where `spots` finds them. */
  let folding = $state(false)
  const all = $derived(now?.entries ?? [])
  const hit = (e: Entry) => e.ports.some((p) => `${p}`.startsWith(typed)) || e.name.toLowerCase().includes(typed.toLowerCase())

  const spots = () => [...document.querySelectorAll<HTMLElement>('[data-id]')].map((el) => ({ id: el.dataset.id!, y: el.getBoundingClientRect().top }))
  function take(next: Snapshot) {
    const before = spots()
    flushSync(() => {
      now = next
      see(next.entries.map((e) => e.group))
      folding = false
    })
    moved(shifted(before, spots()), performance.now())
  }
  void onPorts(take)
  // Events come in order, only this answer can be older than one of them. When it fails there is nothing to show yet.
  snapshot().then((first) => now || take(first), () => {})

  async function ready(el: HTMLInputElement) {
    el.focus()
    await onShown(() => el.focus())
    // Not on `shown`: it can come after the first digits, and clearing then would lose them.
    await getCurrentWindow().listen('hidden', () => {
      typed = ''
      folding = false
      el.focus()
    })
    void invoke('ready')
  }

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

<main class="shell {screen}">
  <header data-tauri-drag-region={screen === 'board' ? '' : undefined}>{t('Ports')}</header>
  {#if screen === 'popover'}
    <label class="card">
      <span class="m">{t('Port')}</span>
      <input bind:value={typed} oninput={() => (folding = true)} {@attach (el) => void ready(el)} placeholder={t('Type a port')} autocomplete="off" spellcheck="false" />
    </label>
  {/if}
  <section class="card">
    {#if now && !all.length}<p>{t('No port is open')}</p>{/if}
    <ul style:--fold={folding ? '0.18s' : null}>
      {#each all as entry (entry.id)}
        <Row
          {entry}
          {all}
          art={art(entry)}
          selected={picked === entry.id}
          hit={hit(entry)}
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

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    height: 100vh;
    overflow: hidden;
  }

  .board {
    border-radius: 0; /* the window has its own corners */
  }

  header {
    flex: none;
    height: 41px;
    padding: 0 16px;
    font-size: 14.5px;
    font-weight: 450;
    line-height: 41px;
  }

  .board header {
    padding-left: 84px; /* beside the three buttons of a Mac window */
  }

  label {
    flex: none;
    padding: 14px 16px 15px;
  }

  input {
    display: block;
    width: 100%;
    height: 36px;
    outline: 0;
    caret-color: var(--go);
    font-size: 29px;
    font-weight: 500;
    letter-spacing: -0.035em;
  }

  input::placeholder {
    color: light-dark(#80817a, #70716a);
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
