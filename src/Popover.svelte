<script lang="ts">
  import { tick, type ComponentProps } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import { fit, hide, onHidden, onShown, openBoard, quit, type Entry, type Fail, type Snapshot, type Yes } from './api.ts'
  import Acts from './Acts.svelte'
  import { Desk, type Job } from './desk.svelte.ts'
  import { art } from './faces.svelte.ts'
  import { field } from './field.ts'
  import { called, sum, team, weight } from './format.ts'
  import { grains, type Dot } from './grains.ts'
  import { language, t } from './i18n.svelte.ts'
  import { MAC } from './keys.ts'
  import { look } from './look.svelte.ts'
  import Num from './Num.svelte'
  import { aside, flat, fresh, held as count, holders, isPort, next, number as only, pick, shelve, stoppable, tucked } from './pick.ts'
  import Row from './Row.svelte'
  import { eject, ejectAll, fill, free, held as owned, key, pick as touch } from './sound.ts'
  import { spell } from './spell.ts'
  import { moved, press, spot, steadily } from './steady.ts'
  import Tray from './Tray.svelte'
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
  /** Folded rows that were opened or closed by hand. */
  let opened = $state.raw<Record<string, boolean>>({})
  let away = $state(false)

  /** Stopped, but their ticks still stand until the letters arrive. */
  let leaving = $state.raw<Entry[]>([])

  const all = $derived(desk.all)
  const q = $derived(typed.trim())
  const found = $derived(pick(all, known ? now!.taken : null, q))
  const main = $derived(all.filter((e) => !tucked(e)))
  const ports = $derived(count(all))
  /** Apps are in the tray until something was typed. Then what was found is a row. */
  const shelf = $derived(shelve(all, picked, opened))

  const isOpen = (e: Entry) => opened[e.id] ?? (isPort(q) && e.many.some((one) => one.ports.includes(+q)))
  /** Every row in its place, the hidden ones too. Only the ones that were found change places, the best first. */
  const lines = $derived.by(() => {
    const hits = new Set(found.hits)
    const best = found.hits.values()
    const left = (part: Entry[]) => part.filter((e) => !shelf.rows.includes(e))
    return [shelf.rows, left(shelf.apps), left(shelf.rest)].flatMap((part) =>
      part.flatMap((e, i) => {
        const row = q && hits.has(e) ? best.next().value! : e
        const hit = q ? hits.has(e) : part === shelf.rows
        const inside = hit && isOpen(row)
        /** The first one of a project has room above it. */
        const apart = !q && hit && i > 0 && team(e) !== team(part[i - 1])
        return [{ e: row, hit, apart }, ...row.many.map((one) => ({ e: one, apart: false, hit: inside && (!isPort(q) || one.ports.some((p) => `${p}`.startsWith(q))) }))]
      }),
    )
  })
  const seen = $derived(lines.filter((line) => line.hit).map((line) => line.e))

  // The number that was typed.
  const port = $derived(isPort(q) && `${+q}` === q && +q > 0 && +q < 65536 ? +q : null)
  const held = $derived(port === null ? [] : holders(all, port))
  const used = $derived(held.length > 0 || (port !== null && known && now!.taken.includes(port)))
  /** Without a selection, and with the caret at the end, a number shows as ticks. Else the field itself, which knows what is selected. */
  let ends = $state(true)
  const ticked = $derived(isPort(q) && typed === q && q.length < 6 && ends)
  const STEP = 3.6
  const blank = $derived.by(() => {
    if (!now) return fail ? words(fail, 0, [], language.now) : t('Looking at the ports')
    if (seen.length) return ''
    if (!q) return t(all.length ? 'None of your projects holds a port' : 'No port is open')
    if (port === null) return t('Ports go from 1 to 65535.')
    if (found.free) return t('Nothing uses {port}. It is yours.', { port })
    return used ? t("{port} is in use, but the system doesn't say by what.", { port }) : t('Checking {port}', { port })
  })

  // The bar below.
  const chosen = $derived([...seen, ...(q ? [] : [...shelf.apps, ...shelf.rest])].find((e) => e.id === picked))
  const target = $derived(chosen && stoppable(chosen) ? chosen : null)
  /** The number on the button: the one that was typed, when it is one of its. */
  const number = $derived(target && port !== null && target.ports.includes(port) ? port : undefined)
  const old = $derived(flat(main).filter((e) => e.old && stoppable(e)))
  const olds = $derived(`old:${old.map((e) => e.id).join()}`)
  const stops = $derived(old.length ? `${old.length > 1 ? t('Stop all {n}', { n: old.length }) : t('Stop {name}', { name: old[0].ports[0] })} · ${t('{size} back', { size: weight(sum(old)) })}` : undefined)
  /** All of the old ones are being stopped. */
  const resting = $derived(!old.length && desk.jobs.some((job) => job.entries.every((e) => e.old)))
  const says = $derived.by(() => {
    const { said } = desk
    if (!said || said.lost || desk.clock - said.at < 3000) if (desk.says) return desk.says
    if (chosen?.many.length && !isOpen(chosen)) return t('↵ opens it')
    return q && !chosen && seen.length > 1 ? t('↑↓ to choose') : ''
  })

  let input: HTMLInputElement
  let value: HTMLElement
  let ticks = $state.raw<ReturnType<typeof field> | null>(null)
  let flight: ReturnType<typeof grains> | undefined

  const bars = $derived.by(() => {
    const still = new Map([...desk.jobs.flatMap((job) => job.entries), ...leaving].map((e) => [e.id, e]))
    return all.filter((e) => !(aside(e) || tucked(e)) || (q && found.hits.includes(e))).map((e) => still.get(e.id) ?? e)
  })
  $effect(() => {
    void look.tint
    ticks?.set(bars, q, over ?? picked)
  })
  /** What the screen says beside the field: who holds the number, which row is chosen, or how much the work uses. */
  const by = $derived.by((): [string, string] => {
    if (held.length) return [t('Held by'), [...new Set(held.map((e) => called(e, language.now)))].join(', ')]
    if (used) return [t('Held by'), t('another program')]
    if (found.free) return [t('Nobody holds it'), t('Free')]
    if (chosen) return [`${chosen.ports[0]}`, called(chosen, language.now)]
    return q ? ['', ''] : [t('Your work uses'), weight(total.current)]
  })
  const total = Tween.of(() => sum(bars.filter((e) => e.state !== 'Stopped')), { duration: () => (prefersReducedMotion.current ? 0 : 600) })

  function halt(entries: Entry[], text = '', yes: Yes = 'no') {
    void desk.halt(entries, { yes, text, port: entries.length === 1 && text && number ? number : undefined })
    picked = null
    waiting = false
  }

  function freed({ entries, text }: Job) {
    const mine = !!text && text === typed
    leave(entries, mine)
    if (mine) typed = before = ''
    folding = false
  }

  /** What was typed, as dots. */
  function typing(): Dot[] {
    const { places, width } = spell(q)
    const box = input.getBoundingClientRect()
    return places.map((at) => ({ x: box.x + at.x * STEP, y: box.y + 1 + at.y * STEP, color: getComputedStyle(value).color, size: 2.2, turn: at.x / width }))
  }

  /** The letters fly to the ticks of the row, and those fly to the number of the memory. All of it takes 1.2 seconds. */
  function leave(entries: Entry[], mine: boolean) {
    const dots = () => entries.flatMap((e) => ticks?.dots(e.id) ?? [])
    const to = dots()
    const moves = !prefersReducedMotion.current && to.length > 0
    const wait = moves && mine ? 300 : 0
    if (wait) {
      flight?.fly(typing(), (i) => to[(i * 7) % to.length], { long: 300, spread: 100, bow: 26 })
      fill()
    }
    const mbs = entries.map((e) => (e.mem ?? 0) / 1e6)
    if (mbs.length > 1) ejectAll(mbs)
    else eject(mbs[0], wait / 1000)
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

  const caret = () => (ends = input.selectionStart === input.value.length)

  let before = ''
  function type() {
    caret()
    typed = only(typed)
    folding = waiting = true
    desk.said = null
    opened = {}
    picked = next(q, null, all, true)
    // What was typed is heard, and what it found. Not what was deleted.
    if (typed.length > before.length) {
      key(+q.at(-1)!)
      if (held.length) owned()
      else if (found.free) free()
    }
    before = typed
  }

  /** When something was chosen, in ms: the window grows then for the button below all else. */
  let chose = -Infinity
  function choose(id: string | null) {
    chose = performance.now()
    if (id) touch()
    picked = id
    waiting = false
    desk.said = null
    // On a low screen the list gives way to the button that comes.
    if (id) void tick().then(() => steadily(() => desk.reveal(id)))
  }

  const toggle = (e: Entry) => (opened = { ...opened, [e.id]: !isOpen(e) })

  function keys(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return // of an input method, WebKit does not always say so
    // The keys of the digits, also on a keyboard that has other characters there, such as a Thai one.
    if (/^Digit\d$/.test(e.code) && !/^\d$/.test(e.key) && !e.shiftKey && !e.metaKey && !e.ctrlKey && !e.altKey) {
      e.preventDefault()
      input.focus()
      return void document.execCommand('insertText', false, e.code[5])
    }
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
    } else if (e.target !== input && e.key.length === 1 && e.key !== ' ' && !e.metaKey && !e.ctrlKey && !e.altKey) input.focus()
  }

  // What had the keys may be gone after a change. Then the field has them.
  $effect.pre(() => {
    void [picked, olds, told(), updates.ready]
    const at = document.activeElement
    if (at?.closest('.part, .new')) void tick().then(() => at.isConnected || input.focus())
  })

  /** How high the list gets: eleven rows of five projects. */
  const LIST = 342
  /** Has to be called when the page changes while it is hidden, as nothing watches it then. `again`: also when the height is the same. */
  let measure = (_again = false) => {}
  /** Asks for a window as high as all that is in it: what is below stays free to click. It grows before the rows do, and shrinks after them.
   * On a low screen Rust gives less, and then the list gives way. */
  function fits(el: HTMLElement) {
    let [sent, timer, hold] = [0, 0, 0]
    const grown = () => (el.style.maxHeight = '')
    addEventListener('resize', grown)
    const send = (height: number, again = false) => {
      if (height === sent && !again) return
      // A window above a taskbar goes up when it grows, with all that is in it. `steadily` cannot see that.
      // After a choice only that button is new, in its own place. On a Mac the window hangs from the top, and nothing else moves.
      const own = performance.now() - chose < 400
      // Until the window has grown the list would give way, and jump back. On a low screen it has to.
      if (height > sent && innerHeight >= sent) {
        el.style.maxHeight = `${height}px`
        clearTimeout(hold)
        hold = setTimeout(grown, 150)
      }
      if (height > sent + 12 && !folding && !(own && MAC)) moved([...document.querySelectorAll<HTMLElement>(own ? 'main > :not(.act) [data-id]' : '[data-id]')].map((it) => spot(it).id), performance.now())
      void fit((sent = height)).catch(quiet)
    }
    const box = el.querySelector<HTMLElement>('.list')!
    const rows = box.querySelector('div')!
    measure = (again = false) => {
      const rest = el.offsetHeight - box.offsetHeight
      // What is in a row, as the row itself may still be folding.
      const parts = [...rows.querySelectorAll('li:not([inert]) > .all > *, :scope > p')]
      const gaps = rows.querySelectorAll('.apart').length * 8
      const soon = Math.ceil(rest + Math.min(LIST, parts.reduce((all, part) => all + part.getBoundingClientRect().height, 2 + gaps)))
      if (soon > sent || again) send(soon, again)
      clearTimeout(timer)
      timer = setTimeout(() => send(Math.ceil(rest + Math.min(LIST, rows.getBoundingClientRect().height))), 200)
    }
    const watch = new ResizeObserver(() => measure())
    watch.observe(rows)
    return () => {
      watch.disconnect()
      removeEventListener('resize', grown)
    }
  }

  /** The body opens for the button of the chosen row, and closes over it. The window is high enough all that time, and clear where the body does not reach.
   * shortcut: only on a Mac, where the window hangs from the top. Above a taskbar all of it goes up at once, so there only the button comes softly, see Acts. */
  function opens(el: HTMLElement) {
    const body = el.closest('main')!
    const high = el.offsetHeight + 8
    if (!MAC || !desk.open || prefersReducedMotion.current) return { duration: 0 }
    return {
      delay: 30, // the window has grown by then
      duration: chosen ? 220 : 150,
      easing: cubicOut,
      // The button has its own corners, and the edge of the body below it, all the way.
      tick(_: number, left: number) {
        body.style.clipPath = left ? `inset(0 0 ${left * high}px round 14px)` : ''
        el.style.clipPath = left ? `inset(0 0 ${left * high}px round 6px)` : ''
        el.style.setProperty('--said', left ? `${Math.max(0, 1 - left * 2.4)}` : '') // no text that is cut in half
      },
    }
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
      desk.open = known = folding = away = false
      typed = before = ''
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
  }

  const quiet = () => {}
  const version = $derived(updates.ready ? t('HeldBy {version} is ready', { version: updates.ready }) : t('Check for updates'))
  /** The big window asks first when stopped programs would be lost, as it does for a menu. */
  const end = () => void (now?.restartable ? openBoard('quit') : quit()).catch(quiet)
</script>

<!-- A click leaves the keys in the field. Only a command can be selected. -->
<svelte:document onselectionchange={caret} />
<svelte:window onkeydown={keys} onmousedown={(e) => (e.target as Element).closest('input, code') || e.preventDefault()} />

<main class="shell" {@attach fits}>
  <section class="screen hero">
    <div class="top">
      <label>
        {#if ticked}
          <!-- The number in ticks lies over the field, whose own text is clear then. -->
          <span class="shown" aria-hidden="true"><Num text={q} step={STEP} color={found.free ? 'var(--ok)' : 'var(--ink)'} still={!desk.open} />{#if !away}<i></i>{/if}</span>
        {/if}
        <input
          bind:this={input}
          bind:value={typed}
          oninput={type}
          onfocus={() => (away = false)}
          {@attach (el) => void listen(el)}
          class={{ ticked }}
          aria-label={t('Port')}
          placeholder={t(away ? 'Click here to type' : 'Type a port')}
          inputmode="numeric"
          autocomplete="off"
          spellcheck="false"
        />
      </label>
      <div class="by">
        <span>{by[0]}</span>
        <b class={{ free: found.free }} bind:this={value}>{by[1]}</b>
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
    class="list"
    onpointerover={(e) => (over = (e.target as Element).closest<HTMLElement>('[data-id]')?.dataset.id ?? null)}
    onpointerleave={() => (over = null)}
  >
    <div>
      <ul style:--fold={folding ? '0.18s' : null}>
        {#each lines as { e: entry, hit, apart } (entry.id)}
          <Row
            {entry}
            {all}
            {hit}
            {apart}
            {q}
            art={art(entry)}
            selected={picked === entry.id}
            open={entry.many.length ? isOpen(entry) : undefined}
            onpick={() => {
              choose(picked === entry.id && !entry.many.length ? null : entry.id)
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

  {#if !q && shelf.apps.length + shelf.rest.length}
    <div class="part" {@attach below}><Tray apps={shelf.apps} rest={shelf.rest} {picked} stack onpick={(id) => choose(picked === id ? null : id)} /></div>
  {/if}
  {#if !q && (old.length || resting)}
    <div class="part old" {@attach below}>
      <span>{t('Older than a day')}</span>
      <span class="m">{old.length || ''}</span>
      <button
        class="switch"
        role="switch"
        aria-checked={!resting}
        aria-disabled={resting}
        aria-label={[t('Older than a day'), stops].filter(Boolean).join(', ')}
        data-id={olds}
        data-tip={stops}
        {...press(olds, () => resting || (input.focus(), halt(old)))}
      ></button>
    </div>
  {/if}
  <footer class="part" {@attach below}>
    <span class={{ m: !says }} role="status">{says || t(ports === 1 ? '{n} port in use' : '{n} ports in use', { n: ports })}</span>
    <!-- What the menu of an icon has: on a Mac and on Windows there is none. -->
    <div>
      <button class="ic" data-id="quit" aria-label={t('Quit HeldBy')} data-tip={t('Quit HeldBy')} {...press('quit', end)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2.3v5.2M4.9 4.4a5 5 0 1 0 6.2 0" /></svg>
      </button>
      {#if updates.able}
        <button class="ic" aria-label={version} data-tip={version} onclick={() => openBoard('update').catch(quiet)}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13 8a5 5 0 1 1-1.5-3.6M13.2 2.2v2.7h-2.7" /></svg>
        </button>
      {/if}
      <button class="ic" aria-label={t('Open the window')} data-tip={t('Open the window')} onclick={() => openBoard().catch(quiet)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 2.5h4v4M13.2 2.8 9 7M6.5 13.5h-4v-4M2.8 13.2 7 9" /></svg>
      </button>
    </div>
  </footer>
  {#if chosen}
    <!-- Once more when it is there, as a Mac draws the shadow only with a new size. -->
    <div class="part act" transition:opens onintroend={() => measure(true)} onoutroend={(e) => (e.currentTarget.closest('main')!.style.clipPath = '')} {@attach below}>
      <Acts
        entry={chosen}
        port={number}
        brief
        told={seen.includes(chosen)}
        {copy}
        say={(text) => desk.say(text)}
        onstop={(entry) => (input.focus(), halt([entry], typed))}
        onstart={(entry) => (input.focus(), run(entry))}
        oncancel={(entry) => desk.cancel(entry.id)}
      />
    </div>
  {/if}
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
    gap: 8px;
    max-height: 100vh;
  }

  .hero,
  .part,
  .new {
    flex: none;
  }

  .stale {
    padding: 10px 16px;
  }

  .hero {
    padding: 14px 14px 12px;
  }

  .top {
    display: flex;
    gap: 12px;
    justify-content: space-between;
    height: 52px;
  }

  label {
    position: relative;
    flex: 1;
    min-width: 0;
  }

  .shown {
    position: absolute;
    top: 1px;
    left: 0;
    display: flex;
    gap: 5px;
    pointer-events: none;
  }

  /* Where the next digit comes. */
  .shown i {
    width: 2px;
    background: var(--mid);
  }

  input {
    width: 100%;
    height: 40px;
    outline: 0;
    caret-color: var(--ink);
    font-size: 27px;
    font-weight: 450;
    letter-spacing: -0.03em;
  }

  .ticked {
    color: transparent;
    caret-color: transparent;
  }

  input::placeholder {
    color: var(--low);
  }

  .by {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 56%;
    font-size: 12px;
    text-align: right;
    white-space: nowrap;
    color: var(--low);
  }

  .by b {
    display: block;
    overflow: hidden;
    font-size: 17px;
    font-weight: 500;
    line-height: 1.5;
    text-overflow: ellipsis;
    color: var(--ink);
  }

  .by .free {
    color: var(--ok);
  }

  .ticks canvas {
    display: block;
    width: 328px;
    height: 62px;
  }

  .ticks {
    height: 62px;
  }

  /* Its bar is beside the rows, in the edge of the window. */
  .list {
    flex: 0 1 auto; /* all but the list keeps its height */
    min-height: 0;
    max-height: 342px; /* LIST */
    margin-right: -7px;
    overflow-y: scroll; /* the bar always has its place, so the rows never change their width */
  }

  ul {
    margin: 0;
    padding: 1px 2px 1px 0;
  }

  p {
    margin: 0;
    padding: 4px 8px 5px;
    color: var(--mid);
  }

  .old {
    --high: 28px;
    display: flex;
    gap: 8px;
    align-items: center;
    height: 28px;
    padding: 0 3px 0 8px; /* the switch stands below those of the rows */
  }

  .old .switch {
    margin-left: auto;
  }

  footer {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    min-height: 28px;
    padding: 0 10px 0 8px;
  }

  footer span {
    font-size: 12px;
    overflow-wrap: anywhere;
    white-space: normal;
  }

  footer div {
    display: flex;
    flex: none;
    gap: 4px;
  }

  .fx {
    position: absolute;
    inset: 0 auto auto 0;
    width: 100%;
    height: 300px; /* never higher than the screen, which grows while the grains fly */
    pointer-events: none;
  }
</style>
