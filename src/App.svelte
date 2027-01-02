<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { line, onPorts, snapshot, type Fail, type Snapshot } from './api.ts'
  import Board from './Board.svelte'
  import { see } from './colours.svelte.ts'
  import { team } from './format.ts'
  import './look.svelte.ts'
  import Popover from './Popover.svelte'
  import { mend } from './settings.svelte.ts'
  import { copied } from './sound.ts'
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
      see(next.entries.map(team))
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
    const took = await written
    if (took) copied()
    return { ...(await said), copied: took }
  }

  /** Not there yet when the first focus comes, as the opening screen takes it at once. */
  let tip: HTMLElement | undefined
  /** What the label is about. It stays while the pointer is on the same. */
  let about: Element | null = null
  function hush() {
    about = null
    if (tip?.matches(':popover-open')) tip.hidePopover()
  }
  /** All of a text that is cut off, or nothing. */
  function cut(el: HTMLElement) {
    const { textOverflow, webkitLineClamp } = getComputedStyle(el)
    if (textOverflow !== 'ellipsis' && !(+webkitLineClamp > 0)) return
    if (el.scrollWidth > el.clientWidth || el.scrollHeight > el.clientHeight) return el.innerText.replace(/\s+/g, ' ').trim()
  }
  /** Says at once what a mark stands for, and all of a text that is cut off. */
  function tell(e: Event) {
    const from = e.target as HTMLElement
    if (!(from instanceof HTMLElement) || (e.type === 'focusin' && !from.matches(':focus-visible'))) return hush()
    let at = from.closest<HTMLElement>('[data-tip]')
    let text = at?.dataset.tip
    for (let el: HTMLElement | null = from, i = 0; !text && el && i < 2; el = el.parentElement, i++) if ((text = cut(el))) at = el
    // The keyboard gets to the whole button only, so that tells of all that is in it.
    if (!text && e.type === 'focusin') {
      text = [...from.querySelectorAll<HTMLElement>('*')].flatMap((el) => el.dataset.tip ?? cut(el) ?? []).join(' · ')
      at = from
    }
    if (!at || !text || !tip) return hush()
    if (at === about && tip.textContent === text) return
    hush()
    about = at
    tip.textContent = text
    tip.showPopover() // it lies over a dialog too
    const [its, own] = [at.getBoundingClientRect(), tip.getBoundingClientRect()]
    const left = Math.max(6, Math.min(innerWidth - own.width - 6, its.x + its.width / 2 - own.width / 2))
    const top = its.top - own.height - 6
    Object.assign(tip.style, { left: `${left}px`, top: `${top < 6 ? its.bottom + 6 : top}px` })
  }

  /** WebKit gives no focus to a button that is clicked, nor to a choice, and then no key gets there. */
  function hold(e: MouseEvent) {
    document.documentElement.dataset.hand = ''
    hush()
    if (screen === 'popover' || e.defaultPrevented) return // there the field keeps the keys
    const at = e.target as Element
    const one = at.closest('label')?.querySelector<HTMLElement>('[type=radio]') ?? at.closest('button')
    if (!one) return
    e.preventDefault() // or it takes the focus away again
    one.focus({ preventScroll: true })
  }
</script>

<!-- Only the keyboard needs a ring, see app.css. Keys that are held for another one move nothing here: a picture of the screen would have a ring around the whole map. -->
<svelte:window onpointerover={tell} onfocusin={tell} onfocusout={hush} onscrollcapture={hush} onmousedown={hold} onkeydowncapture={(e) => (hush(), e.metaKey || e.ctrlKey || e.altKey || e.key === 'Shift' || delete document.documentElement.dataset.hand)} />
<svelte:document onpointerleave={hush} />

{#if screen === 'popover'}
  <Popover bind:this={shown} {now} {fail} {copy} />
{:else}
  <Board bind:this={shown} {now} {fail} {copy} />
{/if}

<div class="tip" popover="manual" aria-hidden="true" bind:this={tip}></div>
