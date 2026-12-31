<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { line, onPorts, snapshot, type Snapshot } from './api.ts'
  import Board from './Board.svelte'
  import { see } from './colours.svelte.ts'
  import './look.svelte.ts'
  import Popover from './Popover.svelte'
  import { steadily } from './steady.ts'

  // The checks in screens/ open every screen by its name.
  const screen = new URLSearchParams(location.search).get('screen') ?? getCurrentWindow().label

  let now = $state.raw<Snapshot | null>(null)
  let shown = $state<Popover | Board>()

  function take(next: Snapshot) {
    steadily(() => {
      const before = now
      now = next
      see(next.entries.map((e) => e.group))
      shown?.took(before)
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
</script>

{#if screen === 'popover'}
  <Popover bind:this={shown} {now} {copy} />
{:else}
  <Board bind:this={shown} {now} {copy} />
{/if}
