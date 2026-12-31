<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { getCurrentWindow } from '@tauri-apps/api/window'

  const current = getCurrentWindow()
  let typed = $state('')
  let before = $state<string[]>([])

  async function ready(el: HTMLInputElement) {
    el.focus()
    await current.listen('shown', () => el.focus())
    // Not on `shown`: it can come after the first digits, and clearing then would lose them.
    await current.listen('hidden', () => {
      if (typed) before.push(typed)
      typed = ''
      el.focus()
    })
    invoke('ready')
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && invoke('hide')} />

{#if current.label === 'popover'}
  <label>
    Port
    <input bind:value={typed} {@attach (el) => void ready(el)} inputmode="numeric" autocomplete="off" />
    <output>Typed: {typed}</output>
    <output>Before: {before.join(', ')}</output>
  </label>
{:else}
  <main>HeldBy</main>
{/if}

<style>
  label {
    box-sizing: border-box;
    display: grid;
    align-content: start;
    gap: 12px;
    min-height: 100vh;
    padding: 20px;
    background: Canvas;
    color: CanvasText;
  }

  input {
    font: inherit;
    font-size: 24px;
  }
</style>
