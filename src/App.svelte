<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { line, onPorts, snapshot, type Fail, type Snapshot } from './api.ts'
  import Board from './Board.svelte'
  import { see } from './colours.svelte.ts'
  import './look.svelte.ts'
  import Popover from './Popover.svelte'
  import { mend } from './settings.svelte.ts'
  import { steadily } from './steady.ts'
  import { follow } from './update.svelte.ts'

  // The checks in screens/ open every screen by its name.
  const screen = new URLSearchParams(location.search).get('screen') ?? getCurrentWindow().label

  if (screen !== 'popover') mend()

  let now = $state.raw<Snapshot | null>(null)
  /** Why nothing was read yet. Whatever broke, it is tried again every 2 seconds. */
  let first = $state.raw<Fail | null>(null)
  const fail = $derived(now ? now.fail : first)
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
  follow().catch(() => {})
  // Events come in order, only this answer can be older than one of them.
  snapshot().then((next) => now || take(next), (why) => (first = { ...why, code: 'scan' }))

  async function copy(id: string, text?: string) {
    const said = text === undefined ? line(id) : Promise.resolve({ text, whole: true })
    // As a promise: WebKit takes nothing that comes later than the click.
    const write = async () => navigator.clipboard.write([new ClipboardItem({ 'text/plain': said.then((l) => new Blob([l.text], { type: 'text/plain' })) })])
    const written = write().then(() => true, () => false)
    return { ...(await said), copied: await written }
  }

  /** Where a text is cut off, resting the pointer on it shows all of it. */
  function whole(e: PointerEvent) {
    for (let at = e.target as HTMLElement | null, i = 0; at instanceof HTMLElement && i < 2; at = at.parentElement, i++) {
      const { textOverflow, webkitLineClamp } = getComputedStyle(at)
      if (textOverflow !== 'ellipsis' && !(+webkitLineClamp > 0)) continue
      if (at.scrollWidth > at.clientWidth || at.scrollHeight > at.clientHeight) at.title = at.innerText.replace(/\s+/g, ' ').trim()
      else at.removeAttribute('title')
    }
  }

  /** WebKit gives no focus to a button that is clicked, nor to a choice, and then no key gets there. */
  function hold(e: MouseEvent) {
    document.documentElement.dataset.hand = ''
    if (screen === 'popover' || e.defaultPrevented) return // there the field keeps the keys
    const at = e.target as Element
    const one = at.closest('label')?.querySelector<HTMLElement>('[type=radio]') ?? at.closest('button')
    if (!one) return
    e.preventDefault() // or it takes the focus away again
    one.focus({ preventScroll: true })
  }
</script>

<!-- Only the keyboard needs a ring, see app.css. -->
<svelte:window onpointerover={whole} onmousedown={hold} onkeydowncapture={() => delete document.documentElement.dataset.hand} />

{#if screen === 'popover'}
  <Popover bind:this={shown} {now} {fail} {copy} />
{:else}
  <Board bind:this={shown} {now} {fail} {copy} />
{/if}
