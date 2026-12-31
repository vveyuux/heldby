<script lang="ts">
  import { tick } from 'svelte'
  import { fade } from 'svelte/transition'
  import { prefersReducedMotion } from 'svelte/motion'
  import type { Fail } from './api.ts'
  import { language, t } from './i18n.svelte.ts'
  import { reasons, words } from './why.ts'

  /** `save` without a name goes back to that of the folder. `ongone` comes when all of it is gone and the focus is back. */
  let { group, name, save, onclose, ongone }: { group: string; name: string; save: (name: string | null) => Promise<void>; onclose: () => void; ongone: () => void } = $props()

  const folder = $derived(!group.startsWith('compose:'))
  // svelte-ignore state_referenced_locally
  let typed = $state(name)
  let busy = $state(false)
  let fail = $state.raw<Fail | null>(null)

  async function put(name: string | null) {
    if (busy) return
    busy = true
    fail = null
    try {
      await save(name)
      onclose()
    } catch (why) {
      fail = why as Fail
    }
    busy = false
  }

  function open(el: HTMLDialogElement) {
    const from = document.activeElement as HTMLElement | null
    el.showModal()
    el.querySelector('input')!.select()
    return () =>
      void tick().then(() => {
        from?.focus()
        ongone()
      })
  }
  const quick = $derived({ duration: prefersReducedMotion.current ? 0 : 130 })
</script>

<dialog
  class="shell"
  aria-labelledby="rename"
  transition:fade|global={quick}
  {@attach open}
  oncancel={(e) => {
    e.preventDefault()
    onclose()
  }}
  onclick={(e) => e.target === e.currentTarget && onclose()}
  onkeydown={(e) => e.repeat && e.key === 'Enter' && e.preventDefault()}
>
  <form
    onsubmit={(e) => {
      e.preventDefault()
      if (typed.trim() === name) onclose()
      else if (typed.trim()) void put(typed.trim())
    }}
  >
    <h2 id="rename">{t('Name of the project')}</h2>
    <div class="card">
      <input bind:value={typed} aria-label={t('Name of the project')} maxlength="80" autocomplete="off" spellcheck="false" />
      <span class="m">{t(folder ? 'Folder' : 'Docker Compose')}</span>
      <p>{folder ? group : group.slice('compose:'.length)}</p>
      <p>{t('Only HeldBy shows this name. Nothing in the project changes.')}</p>
      {#if fail}
        <p class="warn" role="alert">{reasons(fail).map((one) => words(one, 0, [], language.now)).join('\n')}</p>
      {/if}
    </div>
    <footer>
      <button type="button" class="gh" onclick={() => put(null)}>{t(folder ? 'Use the folder name' : 'Use the Compose name')}</button>
      <button type="button" class="gh" onclick={onclose}>{t('Cancel')}</button>
      <button class="go" disabled={!typed.trim()}>{t('Save')}</button>
    </footer>
  </form>
</dialog>

<style>
  dialog {
    width: 420px;
    max-width: calc(100vw - 24px);
    border: 0;
    color: var(--ink);
    box-shadow: 0 0 0 1px light-dark(#00000024, #ffffff1c), 0 40px 80px -20px light-dark(#0006, #000e);
  }

  dialog::backdrop {
    background: light-dark(#0000001f, #00000059);
  }

  h2 {
    margin: 0;
    padding: 10px 13px 12px;
    font-size: 14.5px;
    font-weight: 450;
  }

  .card {
    display: grid;
    gap: 2px;
    padding: 14px 16px 16px;
  }

  input {
    height: 36px;
    margin-bottom: 12px;
    padding: 0 12px;
    border-radius: 12px;
    background: var(--well);
    font-size: 14.5px;
    caret-color: var(--go);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
    white-space: pre-line;
    user-select: text;
    -webkit-user-select: text;
  }

  p + p {
    margin-top: 10px;
    color: var(--mid);
  }

  p.warn {
    color: var(--warn);
  }

  footer {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 10px 8px 6px;
  }

  footer .gh:first-child {
    margin-right: auto;
  }

  .go {
    height: 28px;
  }

  .go:disabled {
    background: var(--tile);
    color: var(--mid);
  }
</style>
