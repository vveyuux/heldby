<script lang="ts">
  import type { Fail } from './api.ts'
  import Dialog from './Dialog.svelte'
  import { t } from './i18n.svelte.ts'
  import Why from './Why.svelte'

  /** `save` without a name goes back to that of the folder. `ongone` comes when all of it is gone and the focus is back. */
  let { group, name, save, onclose, ongone }: { group: string; name: string; save: (name: string | null) => Promise<void>; onclose: () => void; ongone: () => void } = $props()

  const folder = $derived(!group.startsWith('compose:'))
  // svelte-ignore state_referenced_locally
  let typed = $state(name)
  /** Rust keeps 60 characters. The field counts an emoji as two, Rust as one. */
  const most = $derived(60 + typed.length - [...typed].length)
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
</script>

<Dialog title={t('Name of the project')} wide={420} ends {onclose} {ongone}>
  <form
    onsubmit={(e) => {
      e.preventDefault()
      if (typed.trim() === name) onclose()
      else if (typed.trim()) void put(typed.trim())
    }}
  >
    <div class="card">
      <input bind:value={typed} aria-label={t('Name of the project')} maxlength={most} autocomplete="off" spellcheck="false" />
      <span class="m">{t(folder ? 'Folder' : 'Docker Compose')}</span>
      <p>{folder ? group : group.slice('compose:'.length)}</p>
      <p>{t('Only HeldBy shows this name. Nothing in the project changes.')}</p>
      {#if fail}
        <Why {fail} />
      {/if}
    </div>
    <footer>
      <button type="button" class="gh" onclick={() => put(null)}>{t(folder ? 'Use the folder name' : 'Use the Compose name')}</button>
      <button type="button" class="gh" onclick={onclose}>{t('Cancel')}</button>
      <button class="go" disabled={!typed.trim()}>{t('Save')}</button>
    </footer>
  </form>
</Dialog>

<style>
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
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }

  p + p {
    margin-top: 10px;
    color: var(--mid);
  }

  .card :global([role='alert']) {
    margin-top: 10px;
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
