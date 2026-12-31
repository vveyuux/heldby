<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { getCurrentWindow } from '@tauri-apps/api/window'

  const current = getCurrentWindow()
  let input = $state<HTMLInputElement>()
  let typed = $state('')
  let before = $state<string[]>([])

  async function ready(el: HTMLInputElement) {
    el.focus()
    await current.listen('shown', () => el.focus())
    invoke('ready')
  }

  // Cleared when it closes: `shown` can come after the first digits, and clearing then would lose them.
  function closed() {
    if (typed) before.push(typed)
    typed = ''
    input?.focus()
  }
</script>

<svelte:window onblur={closed} onkeydown={(e) => e.key === 'Escape' && invoke('hide')} />

{#if current.label === 'popover'}
  <label>
    Port
    <input bind:this={input} bind:value={typed} {@attach (el) => void ready(el)} inputmode="numeric" autocomplete="off" />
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
