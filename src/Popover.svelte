<script lang="ts">
  import { tick, type ComponentProps } from 'svelte'
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import { fit, hide, onHidden, onShown, openBoard, ready, type Entry, type Fail, type Snapshot, type Yes } from './api.ts'
  import { Desk, type Job } from './desk.svelte.ts'
  import { art } from './faces.svelte.ts'
  import { field } from './field.ts'
  import { called, sum, weight } from './format.ts'
  import { grains, letters } from './grains.ts'
  import { language, t } from './i18n.svelte.ts'
  import { look } from './look.svelte.ts'
  import { bar, digits, flat, fresh, holders, isPort, next, pick, stoppable, tucked } from './pick.ts'
  import Row from './Row.svelte'
  import { fill, pour, thud } from './sound.ts'
  import { moved, ok, steadily } from './steady.ts'
  import Update from './Update.svelte'
  import { told, updates } from './update.svelte.ts'
  import Why from './Why.svelte'
  import { words } from './why.ts'

  type Props = { now: Snapshot | null; fail: Fail | null; copy: (id: string, text?: string) => ReturnType<ComponentProps<typeof Row>['oncopy']> }
  let { now, fail, copy }: Props = $props()

  const desk = new Desk(() => now, freed)
  /** The ports were read since the screen opened. Until then nothing is free. */
  let known = $state(false)
  /** When it opened, on the clock of Rust, and how many looks there were then. */
  let since = { at: 0, looks: 0 }

  let typed = $state('')
  let picked = $state<string | null>(null)
  /** Neither Enter nor a choice since the last letter: then the first look after opening chooses like typing does. */
  let waiting = true
  /** Only typing folds the rows softly. After an update they stand where `steadily` finds them. */
  let folding = $state(false)
  let over = $state<string | null>(null)
  let more = $state(false)
  /** Folded rows that were opened or closed by hand. */
  let opened = $state.raw<Record<string, boolean>>({})
  let away = $state(false)

  /** Stopped, but their ticks still stand until the letters arrive. */
  let leaving = $state.raw<Entry[]>([])

  const all = $derived(desk.all)
  const q = $derived(typed.trim())
  const found = $derived(pick(all, known ? now!.taken : null, q))
  const hidden = $derived(all.filter(tucked))
  const main = $derived(all.filter((e) => !tucked(e)))

  const isOpen = (e: Entry) => opened[e.id] ?? (isPort(q) && e.many.some((one) => one.ports.includes(+q)))
  /** Every row in its place, the hidden ones too. Only the ones that were found change places, the best first. */
  const lines = $derived.by(() => {
    const hits = new Set(found.hits)
    const best = found.hits.values()
    return [...main, ...hidden].flatMap((e) => {
      const row = q && hits.has(e) ? best.next().value! : e
      const hit = q ? hits.has(e) : more || !tucked(e)
      const inside = hit && isOpen(row)
      return [{ e: row, hit }, ...row.many.map((one) => ({ e: one, hit: inside && (!isPort(q) || one.ports.some((p) => `${p}`.startsWith(q))) }))]
    })
  })
  const seen = $derived(lines.filter((line) => line.hit).map((line) => line.e))

  // The number that was typed.
  const port = $derived(isPort(q) && `${+q}` === q && +q > 0 && +q < 65536 ? +q : null)
  const by = $derived(port === null ? [] : holders(all, port))
  const used = $derived(by.length > 0 || (port !== null && known && now!.taken.includes(port)))
  const blank = $derived.by(() => {
    if (!now) return fail ? words(fail, 0, [], language.now) : t('Looking at the ports')
    if (seen.length || (!q && hidden.length)) return ''
    if (!q) return t('No port is open')
    if (!isPort(q)) return t('Nothing by that name.')
    if (port === null) return t('Ports go from 1 to 65535.')
    if (found.free) return t('Nothing uses {port}. It is yours.', { port })
    return used ? t("{port} is in use, but the system doesn't say by what.", { port }) : t('Checking {port}', { port })
  })

  // The bar below.
  const chosen = $derived(seen.find((e) => e.id === picked))
  const target = $derived(chosen && stoppable(chosen) ? chosen : null)
  /** The number on the button: the one that was typed, when it is one of its. */
  const number = $derived(target && (port !== null && target.ports.includes(port) ? port : target.ports[0]))
  const old = $derived(flat(main).filter((e) => e.old && stoppable(e)))
  const shows = $derived(
    bar({ q, pick: target && target.id, lost: !!chosen || !!desk.said?.lost, busy: desk.jobs.length > 0, saidAt: desk.said?.at ?? 0, old: old.length, now: desk.clock }),
  )
  const says = $derived.by(() => {
    if (chosen) {
      const now = { Running: '', Starting: t('starting'), Stopping: t('stopping'), Stopped: t('stopped') }[chosen.state]
      const more = chosen.many.length ? (isOpen(chosen) ? '' : t('↵ opens it')) : now
      return called(chosen, language.now) + (more && ` · ${more}`)
    }
    if (desk.says) return desk.says
    if (found.free) return t('Port {port} is free', { port: found.free })
    return seen.length ? t('↑↓ to choose') : ''
  })
  /** A button is another one when it stops something else. */
  const button = $derived(shows === 'said' ? '' : shows === 'stop' ? `stop:${picked}` : `old:${old.map((e) => e.id).join()}`)

  let input: HTMLInputElement
  let foot: HTMLElement
  let value: HTMLElement
  let ticks = $state.raw<ReturnType<typeof field> | null>(null)
  let flight: ReturnType<typeof grains> | undefined

  const bars = $derived.by(() => {
    const still = new Map([...desk.jobs.flatMap((job) => job.entries), ...leaving].map((e) => [e.id, e]))
    return all.filter((e) => !tucked(e) || more || (q && found.hits.includes(e))).map((e) => still.get(e.id) ?? e)
  })
  $effect(() => {
    void look.tint
    ticks?.set(bars, q, over ?? picked)
  })
  const total = Tween.of(() => sum(bars.filter((e) => e.state !== 'Stopped')), { duration: () => (prefersReducedMotion.current ? 0 : 600) })

  /** `long` is how many ms more than 3 seconds it stays, when there is another thing to show. */
  function halt(entries: Entry[], text = '', yes: Yes = 'no') {
    void desk.halt(entries, { yes, text, port: entries.length === 1 && text && number ? number : undefined })
    picked = null
    waiting = false
  }

  function freed({ entries, text }: Job) {
    const mine = !!text && text === typed
    leave(entries, mine)
    if (mine) typed = ''
    folding = false
  }

  /** The letters fly to the ticks of the row, and those fly to the number of the memory. All of it takes 1.2 seconds. */
  function leave(entries: Entry[], mine: boolean) {
    const dots = () => entries.flatMap((e) => ticks?.dots(e.id) ?? [])
    const to = dots()
    const moves = !prefersReducedMotion.current && to.length > 0
    const wait = moves && mine ? 300 : 0
    if (wait) {
      flight?.fly(letters(input), (i) => to[(i * 7) % to.length], { long: 300, spread: 100, bow: 26 })
      fill()
    }
    thud(wait / 1000)
    pour(wait / 1000 + 0.05)
    leaving = [...leaving, ...entries]
    const sky = flight
    setTimeout(() => {
      if (moves && sky === flight) {
        const { x, y, width, height } = value.getBoundingClientRect()
        const end = () => ({ x: x + width / 2 + (Math.random() - 0.5) * 50, y: y + height / 2 + (Math.random() - 0.5) * 8 })
        flight?.fly(dots(), end, { long: 520, spread: 200, bow: 70, lift: 26, last: getComputedStyle(value).color })
      }
      leaving = leaving.filter((e) => !entries.includes(e))
    }, wait)
  }

  function run(entry: Entry) {
    void desk.run(entry)
    picked = null // it gets a new id
    waiting = false
  }

  /** After every look at the ports, with the one before. */
  export function took(before: Snapshot | null) {
    desk.look(before)
    folding = false
    const first = desk.open && !known && fresh(now!.at, since.at, desk.looks - since.looks, Date.now())
    known ||= first
    const was = picked
    picked = next(q, picked, all, first && waiting)
    if (was && !picked && !next('', was, all, false)) {
      const port = flat(before?.entries ?? []).find((e) => e.id === was)?.ports[0]
      const again = port && now!.taken.includes(port)
      if (port) desk.say(() => t(again ? '{port} just changed. Choose it again.' : '{port} closed by itself', { port }), { lost: true })
    }
    desk.settle()
  }

  function type() {
    typed = digits(typed, pick(all, null, q).hits.length > 0)
    folding = waiting = true
    desk.said = null
    opened = {}
    picked = next(q, null, all, true)
  }

  function choose(id: string | null) {
    picked = id
    waiting = false
    desk.said = null
  }

  const toggle = (e: Entry) => (opened = { ...opened, [e.id]: !isOpen(e) })

  function keys(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return // of an input method, WebKit does not always say so
    const free = e.target === input || e.target === document.body
    if (e.key === 'Escape') void hide()
    else if (e.key === 'Enter') {
      if (!free || e.repeat) return
      waiting = false
      if (chosen?.many.length) toggle(chosen)
      else if (target) halt([target], typed)
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      input.focus()
      const at = seen.findIndex((row) => row.id === picked)
      const to = e.key === 'ArrowDown' ? at + 1 : at < 0 ? -1 : at - 1
      const row = seen.at(to % seen.length)
      if (!row) return
      choose(row.id)
      desk.reveal(row.id)
    } else if (e.target !== input && e.key.length === 1 && e.key !== ' ' && !e.metaKey && !e.ctrlKey && !e.altKey) input.focus()
  }

  /** For the buttons in the bar. The field gets the keys back, as the button goes away. */
  const press = (run: () => void) => (e: MouseEvent) => {
    if (!ok(button, e.detail, performance.now())) return
    input.focus()
    run()
  }
  $effect.pre(() => {
    void [button, told(), updates.ready]
    const at = document.activeElement
    if (foot?.contains(at) || at?.closest('.new')) void tick().then(() => at!.isConnected || input.focus())
  })

  /** How high the list gets: eight rows. */
  const LIST = 322
  /** Has to be called when the page changes while it is hidden, as nothing watches it then. `again`: also when the height is the same. */
  let measure = (_again = false) => {}
  /** Asks for a window as high as all that is in it: what is below stays free to click. It grows before the rows do, and shrinks after them.
   * On a low screen Rust gives less, and then the list gives way. */
  function fits(el: HTMLElement) {
    let [sent, timer] = [0, 0]
    const send = (height: number, again = false) => {
      if (height === sent && !again) return
      // A window above a taskbar goes up when it grows, with all that is in it. `steadily` cannot see that.
      if (height > sent + 12 && !folding) moved([...document.querySelectorAll<HTMLElement>('[data-id]')].map((it) => it.dataset.id!), performance.now())
      void fit((sent = height)).catch(quiet)
    }
    const box = el.querySelector<HTMLElement>('.list')!
    const rows = box.querySelector('div')!
    measure = (again = false) => {
      const rest = el.offsetHeight - box.offsetHeight
      // What is in a row, as the row itself may still be folding.
      const parts = [...rows.querySelectorAll('li:not([inert]) > .all > *, li > .more, :scope > p')]
      const soon = Math.ceil(rest + Math.min(LIST, parts.reduce((all, part) => all + part.getBoundingClientRect().height, 10)))
      if (soon > sent || again) send(soon, again)
      clearTimeout(timer)
      timer = setTimeout(() => send(Math.ceil(rest + Math.min(LIST, rows.getBoundingClientRect().height))), 200)
    }
    const watch = new ResizeObserver(() => measure())
    watch.observe(rows)
    return () => watch.disconnect()
  }

  /** What comes below the bar, or gets longer there. */
  function below(el: HTMLElement) {
    const watch = new ResizeObserver(() => measure())
    watch.observe(el)
    return () => {
      watch.disconnect()
      void tick().then(() => measure())
    }
  }

  async function listen(el: HTMLInputElement) {
    el.focus()
    await onShown((at) => {
      desk.open = true
      since = { at, looks: desk.looks }
      known = !!now && fresh(now.at, at, 0, Date.now())
      el.focus()
      measure(true) // only an open window is surely on its screen
      // Some systems open a window without giving it the keys.
      setTimeout(() => (away = desk.open && !document.hasFocus()), 400)
    })
    // Not on `shown`: it can come after the first digits, and clearing then would lose them.
    await onHidden(() => {
      desk.open = known = folding = more = away = false
      typed = ''
      picked = over = desk.said = null
      opened = {}
      waiting = true
      desk.forget()
      el.focus()
      void tick().then(() => {
        document.querySelector('.list')!.scrollTop = 0
        measure()
      })
    })
    measure()
    void ready()
  }

  const quiet = () => {}
</script>

<!-- A click leaves the keys in the field. Only a command can be selected. -->
<svelte:window onkeydown={keys} onmousedown={(e) => (e.target as Element).closest('input, code') || e.preventDefault()} />

<main class="shell" {@attach fits}>
  <header>
    <h1>{t('Ports')}</h1>
    <span class="chip">{t('{n} in use', { n: flat(main).filter((e) => e.state !== 'Stopped').length })}</span>
    <button class="ic" aria-label={t('Open the window')} onclick={() => openBoard().catch(quiet)}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 2.5h4v4M13.2 2.8 9 7M6.5 13.5h-4v-4M2.8 13.2 7 9" /></svg>
    </button>
  </header>

  <section class="card hero">
    <div class="top">
      <label>
        <span class="m">{t('Port')}</span>
        <span class="in">
          <input
            bind:this={input}
            bind:value={typed}
            oninput={type}
            onfocus={() => (away = false)}
            {@attach (el) => void listen(el)}
            class={{ number: isPort(q) }}
            style:--n={q.length}
            aria-label={t('Port or project')}
            placeholder={t(away ? 'Click here to type' : 'Type a port')}
            autocomplete="off"
            spellcheck="false"
          />
          {#if used}<span class="pill use">{t('In use')}</span>{:else if found.free}<span class="pill free">{t('Free')}</span>{/if}
        </span>
      </label>
      <div class="value">
        <span class="m">{t(by.length ? 'Held by' : 'Memory in use')}</span>
        <b bind:this={value}>{by.length ? [...new Set(by.map((e) => called(e, language.now)))].join(', ') : weight(total.current)}</b>
      </div>
    </div>
    <div class="ticks">
      {#if desk.open}
        <canvas
          aria-hidden="true"
          {@attach (el) => {
            const it = (ticks = field(el))
            return () => {
              ticks = null
              it.destroy()
            }
          }}
        ></canvas>
      {/if}
    </div>
  </section>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <section
    class="card list"
    onpointerover={(e) => (over = (e.target as Element).closest<HTMLElement>('[data-id]')?.dataset.id ?? null)}
    onpointerleave={() => (over = null)}
  >
    <div>
      <ul style:--fold={folding ? '0.18s' : null}>
        {#each lines as { e: entry, hit } (entry.id)}
          {#if !q && entry === hidden[0]}
            <li>
              <button class="more" aria-expanded={more} onclick={(e) => e.detail < 2 && (more = !more)}>
                {t('{n} more', { n: hidden.length })}
                <svg viewBox="0 0 16 16" aria-hidden="true"><path d={more ? 'M4 6.5l4 4 4-4' : 'M6.5 4l4 4-4 4'} /></svg>
              </button>
            </li>
          {/if}
          <Row
            {entry}
            {all}
            {hit}
            {q}
            art={art(entry)}
            selected={picked === entry.id}
            open={entry.many.length ? isOpen(entry) : undefined}
            onpick={() => {
              choose(picked === entry.id ? null : entry.id)
              if (entry.many.length) toggle(entry)
            }}
            ontoggle={() => (entry.state === 'Running' ? halt([entry]) : run(entry))}
            onyes={(yes) => {
              input.focus()
              if (entry.state === 'Starting') void desk.cancel(entry.id, yes)
              else halt([entry], '', yes)
            }}
            onkeeper={() => {
              input.focus()
              void desk.stopKeeper(entry.id)
            }}
            oncancel={() => desk.cancel(entry.id)}
            oncopy={(text) => copy(entry.id, text)}
          />
        {/each}
      </ul>
      {#if blank}<p>{blank}</p>{/if}
    </div>
  </section>

  <footer bind:this={foot}>
    <span class={{ m: !!chosen || shows === 'old' || !desk.says }} role="status">
      {#if target}
        {called(target, language.now)}{target.mem === null ? '' : ` · ${weight(target.mem)}`}
      {:else if shows === 'old'}
        {t('{n} older than a day', { n: old.length })} · {weight(sum(old))}
      {:else}
        {says}
      {/if}
    </span>
    {#key button}
      {#if target}
        <button class="go" data-id={button} onclick={press(() => halt([target], typed))}>
          {t('Stop {name}', { name: number! })} <kbd aria-hidden="true">↵</kbd>
        </button>
      {:else if shows === 'old'}
        <button class="go" data-id={button} onclick={press(() => halt(old))}>
          {old.length === 1 ? t('Stop {name}', { name: old[0].ports[0] }) : old.length === 2 ? t('Stop both') : t('Stop all {n}', { n: old.length })}
        </button>
      {/if}
    {/key}
  </footer>
  {#if now && fail}
    <section class="card new stale" {@attach below}><Why {fail} /></section>
  {/if}
  {#if told()}
    <section class="card new" {@attach below}><Update stopped={now?.restartable ?? 0} open={desk.open} later /></section>
  {/if}

  {#if desk.open}
    <canvas class="fx" width="0" height="0" aria-hidden="true" {@attach (el) => (flight = grains(el)).destroy}></canvas>
  {/if}
</main>

<style>
  main {
    position: relative;
    display: flex;
    flex-direction: column;
    max-height: 100vh;
  }

  header,
  .hero,
  footer,
  .new {
    flex: none;
  }

  .stale {
    padding: 10px 16px;
  }

  .ic {
    margin-left: auto;
  }

  header {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 44px;
    padding: 0 14px 3px 16px;
  }

  h1 {
    margin: 0;
    font-size: 14.5px;
    font-weight: 450;
  }

  .hero {
    padding: 14px 16px 15px;
  }

  .top {
    display: flex;
    gap: 12px;
    justify-content: space-between;
    height: 55px;
  }

  label {
    flex: 1;
    min-width: 0;
  }

  .m {
    display: block;
  }

  .in {
    display: flex;
    gap: 9px;
    align-items: center;
    height: 36px;
  }

  input {
    flex: 1;
    min-width: 0;
    height: 36px;
    outline: 0;
    caret-color: var(--go);
    font-size: 29px;
    font-weight: 500;
    letter-spacing: -0.035em;
  }

  .number {
    flex: none;
    width: min(calc(var(--n) * 17px + 6px), 100%);
  }

  input::placeholder {
    color: light-dark(#80817a, #70716a);
  }

  .value {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 50%;
    text-align: right;
  }

  .value b {
    display: block;
    overflow: hidden;
    font-size: 17px;
    font-weight: 450;
    letter-spacing: -0.015em;
    line-height: 32px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ticks {
    height: 62px;
    margin-top: 8px;
  }

  .ticks canvas {
    display: block;
    width: 344px;
    height: 62px;
  }

  .list {
    flex: 0 1 auto; /* all but the list keeps its height */
    min-height: 0;
    max-height: 322px; /* LIST */
    margin-top: 3px;
    overflow-y: scroll; /* the bar always has its place, so the rows never change their width */
    scroll-padding: 5px 0;
  }

  ul {
    margin: 0;
    padding: 5px 0 5px 5px;
  }

  li {
    list-style: none;
  }

  .more {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    height: 39px;
    padding: 0 19px;
    border-radius: 13px;
    color: var(--mid);
  }

  .more:hover {
    color: var(--ink);
  }

  .more:focus-visible {
    outline-offset: -2px;
  }

  p {
    margin: 0;
    padding: 12px 17px 14px;
    color: var(--mid);
  }

  footer {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    height: 52px;
    padding: 0 10px 0 17px;
  }

  footer span {
    display: -webkit-box;
    overflow: hidden;
    font-size: 12.5px;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
  }

  footer .m {
    display: block;
    font-size: 10.5px;
    text-overflow: ellipsis;
  }

  footer .m:lang(th) {
    font-size: 12px;
  }

  kbd {
    font: 500 11px 'Geist Mono Variable', ui-monospace, monospace;
    opacity: 0.7;
  }

  .fx {
    position: absolute;
    inset: 0 auto auto 0;
    width: 100%;
    height: 300px; /* never higher than the screen, which grows while the grains fly */
    pointer-events: none;
  }
</style>
