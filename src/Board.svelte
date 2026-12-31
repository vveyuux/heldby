<script lang="ts">
  import { tick, type ComponentProps } from 'svelte'
  import type { Attachment } from 'svelte/attachments'
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import { version } from '../package.json'
  import { onHidden, onShow, onShown, openBoard, quit, ready, rename, type Entry, type Fail, type Snapshot } from './api.ts'
  import Appearance from './Appearance.svelte'
  import Changes from './Changes.svelte'
  import { colours } from './colours.svelte.ts'
  import { Desk } from './desk.svelte.ts'
  import Detail from './Detail.svelte'
  import { art } from './faces.svelte.ts'
  import { flow, layout, ROW, type Over } from './flow.ts'
  import { called, hue, shade, size, sum, weight } from './format.ts'
  import Help from './Help.svelte'
  import { language, t } from './i18n.svelte.ts'
  import { isDark, look } from './look.svelte.ts'
  import { changed, fold, folds, meet, met, versions } from './news.svelte.ts'
  import Older from './Older.svelte'
  import Opening from './Opening.svelte'
  import Palette from './Palette.svelte'
  import { aside, flat, fresh, stoppable, tucked } from './pick.ts'
  import Rename from './Rename.svelte'
  import Row from './Row.svelte'
  import Settings from './Settings.svelte'
  import { fill, pour, thud } from './sound.ts'
  import { moved, press, shifted, steadily, type Spot } from './steady.ts'
  import Update from './Update.svelte'
  import { told, updates } from './update.svelte.ts'
  import type { Pane } from './ways.ts'
  import Why from './Why.svelte'
  import { words } from './why.ts'

  type Props = { now: Snapshot | null; fail: Fail | null; copy: (id: string, text?: string) => ReturnType<ComponentProps<typeof Row>['oncopy']> }
  let { now, fail, copy }: Props = $props()

  const desk = new Desk(() => now, () => {
    thud()
    pour(0.05)
  })
  desk.stay = 5000 // nothing else needs the place where it tells
  let picked = $state<string | null>(null)
  /** The chosen row as it was last. When it goes away by itself this is what is left of it. */
  let kept = $state.raw<Entry | null>(null)
  let more = $state(false)
  let folded = $state(folds())
  /** Folded rows that are open. */
  let opened = $state.raw<Record<string, boolean>>({})
  let over = $state.raw<Over>(null)
  /** What the pointer went to last. It counts once the pointer rests there, so nothing blinks on the way over the rows. */
  let aimed: Over = null
  let rest = 0
  function aim(next: Over, again = false) {
    if (!again && next?.group === aimed?.group && next?.id === aimed?.id) return
    aimed = next
    clearTimeout(rest)
    rest = setTimeout(() => (over = aimed), 90)
  }
  let renaming = $state.raw<Entry | null>(null)
  /** The window that lies over this one, besides Rename and the list of Cmd+K. */
  let pane = $state<Pane | null>(null)
  let asking = $state(false)
  /** The opening screen: by itself once on every computer, and after that with its button. The ticks fall while all else comes in behind them. */
  let opening = $state<'' | 'on' | 'leaving'>(met() ? '' : 'on')
  const lives = $derived(desk.open && opening !== 'on')
  function home() {
    if (opening) return // the last ticks still fall
    desk.said = over = aimed = null
    clearTimeout(rest)
    fill()
    opening = 'on'
  }
  function enter() {
    if (opening !== 'on') return
    meet()
    pour()
    opening = 'leaving'
    setTimeout(() => (opening = ''), 480)
    document.documentElement.dataset.hand = '' // no ring around the whole map
    void tick().then(() => box?.focus({ preventScroll: true }))
  }
  let finding = $state(false)
  /** The windows that are there, and Cmd+K offers them. */
  const panes: Partial<Record<Pane, () => void>> = $derived({
    settings: () => (pane = 'settings'),
    appearance: () => (pane = 'appearance'),
    help: () => (pane = 'help'),
    changes: () => (pane = 'changes'),
    ...(updates.able && { update: () => (pane = 'update') }),
    home: () => (then = home),
    quit: () => (then = () => ask(true)),
  })

  const all = $derived(desk.all)
  const hidden = $derived(all.filter(tucked))
  const main = $derived(all.filter((e) => !tucked(e)))
  /** Any row by its id, also one in a folded row. */
  const find = (id: string | null) => all.flatMap((e) => [e, ...e.many]).find((e) => e.id === id) ?? null
  const chosen = $derived(find(picked))
  /** What became of a chosen row that is gone. One that was being stopped did not close by itself. */
  const news = $derived.by(() => {
    if (chosen || !kept) return ''
    const port = kept.ports[0]
    if (now?.taken.includes(port)) return t('{port} just changed. Choose it again.', { port })
    return [kept, ...kept.many].some((e) => e.state !== 'Running') ? '' : t('{port} closed by itself', { port })
  })
  /** Those that hold a port now, for the opening screen. Longer names would be too small in ticks, and Thai marks need more rows. */
  const holding = $derived.by(() => {
    const names = new Map(flat(main).filter((e) => e.state !== 'Stopped').map((e) => [called(e, language.now).toLocaleUpperCase(), shade(e, all, colours())]))
    const some = [...names].filter(([text]) => /^[ -~]{1,12}$/.test(text)).slice(0, 8).map(([text, color]) => ({ text, color }))
    return some.length ? some : ['NODE', 'DOCKER', 'PYTHON'].map((text, i) => ({ text, color: `var(--p${i})` }))
  })
  const old = $derived(flat(main).filter((e) => e.old && stoppable(e)))
  const says = $derived(desk.said && desk.clock - desk.said.at >= 3000 ? '' : desk.says)

  // The map.
  /** The row that opens the hidden ones, and the group they are in. No row or project of Rust is called that. */
  const [MORE, OTHERS] = ['more', 'others']
  /** The same for the apps, which are the last ones of their group. */
  const [FOLD, APPS] = ['fold', 'apps']
  const unfold = (entries: Entry[], group?: string) =>
    entries.flatMap((e) => [e, ...(opened[e.id] ? e.many : [])]).map((entry) => ({ entry, group: group ?? entry.group }))
  const apps = $derived.by(() => {
    const all = main.filter(aside)
    return all.length > 1 ? all : [] // one alone is not worth a row above it
  })
  /** What was pressed, or has something to say, is seen also when the others are folded. */
  const away = $derived(folded ? apps.filter((e) => e.state === 'Running' && !e.fail) : [])
  const rows = $derived(unfold(main.filter((e) => !apps.includes(e))))
  const inside = $derived(unfold(apps.filter((e) => !away.includes(e))))
  const others = $derived(more ? unfold(hidden, OTHERS) : [])
  const sums = (entries: Entry[]) => sum(entries.filter((e) => e.state !== 'Stopped'))
  const projects = $derived([
    ...[...new Set(main.map((e) => e.group))].map((group) => {
      const its = main.filter((e) => e.group === group)
      const none = group === APPS
      const stop = none ? [] : its.filter(stoppable)
      const stopping = none ? 0 : its.filter((e) => e.state === 'Stopping').length
      return {
        group,
        name: none ? t('Apps') : its[0].project,
        own: none ? null : its[0],
        mem: sums(its.filter((e) => !away.includes(e))),
        off: its.every((e) => e.state === 'Stopped'),
        stop,
        stopping,
        /** The name is another button when the one beside it comes or goes, as it slides then. */
        slides: `name:${group}:${stop.length > 1 || stopping > 1}`,
      }
    }),
    ...(hidden.length ? [{ group: OTHERS, name: t('Others'), own: null, mem: more ? sums(hidden) : 0, off: false, stop: [], stopping: 0, slides: '' }] : []),
  ])
  const stopped = $derived(now?.restartable ?? 0)
  const total = Tween.of(() => projects.reduce((all, { mem }) => all + mem, 0), { duration: () => (prefersReducedMotion.current || !desk.open || !document.hasFocus() ? 0 : 600) })

  let box = $state<HTMLElement>()
  let list: HTMLElement
  let slide: HTMLElement
  let map = $state.raw<ReturnType<typeof flow> | null>(null)
  let height = $state(0)
  /** What stands beside the bands: a row by its id, a project by its group. */
  const placed: Record<string, HTMLElement> = {}
  /** How high the text below a row is. */
  let notes = $state.raw<Record<string, number>>({})
  const sized = new ResizeObserver(() => {
    const high = Object.entries(placed).map(([id, el]) => [id, el.offsetHeight - ROW] as const)
    notes = Object.fromEntries(high.filter(([, extra]) => extra > 0))
  })
  const place = (id: string): Attachment<HTMLElement> => (el) => {
    placed[id] = el
    return () => void (placed[id] === el && delete placed[id])
  }
  /** Always the same one, so it runs once for a row. */
  const placeRow: Attachment<HTMLLIElement> = (el) => {
    sized.observe(el)
    const gone = place(el.dataset.id!)(el)
    return () => {
      sized.unobserve(el)
      gone?.()
    }
  }

  // An open row leaves its memory to those in it.
  const streams = $derived([
    ...rows,
    ...(apps.length ? [{ group: APPS, entry: null, id: FOLD }] : []),
    ...inside,
    ...(hidden.length ? [{ group: OTHERS, entry: null, id: MORE }] : []),
    ...others,
  ].map((line) => line.entry
    ? { id: line.entry.id, group: line.group, state: line.entry.state, mem: opened[line.entry.id] ? null : line.entry.mem, color: shade(line.entry, all, colours()) }
    : { id: line.id, group: line.group, state: 'Stopped' as const, mem: null, color: 'var(--apps)' }))
  const plan = $derived(layout(streams, height, notes))
  function color(group: string) {
    const at = group === OTHERS ? -1 : hue(group, colours())
    return at < 0 ? 'var(--apps)' : `var(--p${at})`
  }
  $effect(() => {
    void [look.tint, isDark(), prefersReducedMotion.current]
    map?.set(streams, Object.fromEntries(projects.map(({ group }) => [group, color(group)])), plan)
  })
  $effect(() => map?.point(lit))

  /** The button that stops a project is another one when it stops others. */
  const whole = (stop: Entry[]) => `all:${stop.map((e) => e.id).join()}`
  // The rows glide to their places, and only the plan knows at once how far. When it gets shorter the browser scrolls up,
  // and then rows that keep their place on the map move on the screen all the same.
  let spots: Spot[] = []
  let scrolled = 0
  $effect.pre(() => {
    void plan
    scrolled = box?.scrollTop ?? 0
  })
  $effect(() => {
    const next = [
      ...streams.map(({ id }) => ({ id, y: plan.rows[id].y + plan.rows[id].h / 2 })),
      ...projects.filter(({ stop }) => stop.length > 1).map(({ group, stop }) => ({ id: whole(stop), y: plan.groups[group].y })),
    ]
    const up = scrolled - (box?.scrollTop ?? 0)
    moved(shifted(spots, next.map(({ id, y }) => ({ id, y: y + up }))), performance.now())
    spots = next
  })

  // By the plan, as the rows still glide, and after this frame, as the text below a row has its room only then.
  desk.reveal = (id) =>
    void requestAnimationFrame(() =>
      setTimeout(() => {
        const at = plan.rows[id]
        if (!at || !box) return
        const top = at.y + (at.h - ROW) / 2
        const to = Math.max(0, Math.min(top - 12, Math.max(box.scrollTop, top + ROW + (notes[id] ?? 0) + 12 - box.clientHeight)))
        if (Math.abs(to - box.scrollTop) < 1) return
        moved(spots.map((spot) => spot.id), performance.now())
        box.scrollTo({ top: to, behavior: prefersReducedMotion.current ? 'auto' : 'smooth' })
      }),
    )

  function point(e: MouseEvent): Over {
    const at = (e.target as Element).closest<HTMLElement>('li, .project')?.dataset
    if (!at) return map?.at(e.clientX, e.clientY) ?? null
    return { group: at.group ?? [...rows, ...inside, ...others].find(({ entry }) => entry.id === at.id)!.group, id: at.id }
  }
  /** What is under the pointer can go away, and the pointer hears nothing of it. */
  const lit = $derived(streams.some(({ id, group }) => (over?.id ? id === over.id : group === over?.group)) ? over : null)
  const dim = (group: string, id?: string) => !!lit && (lit.id && id ? lit.id !== id : lit.group !== group)

  function choose(id: string) {
    picked = id
    desk.said = null
  }
  /** Shows a row, wherever it is folded away. */
  export function select(id: string) {
    const outer = all.find((e) => e.id === id || e.many.some((one) => one.id === id))
    if (!outer) return
    if (tucked(outer)) more = true
    if (away.includes(outer)) folded = false // only for now: the next start has them as they were left
    if (outer.id !== id) opened = { ...opened, [outer.id]: true }
    choose(id)
    void tick().then(() => desk.reveal(id))
  }

  $effect.pre(() => {
    if (chosen) kept = chosen
  })
  /** When it opened, on the clock of Rust, and how many looks there were then. Until a later look comes, what is gone is not news: nobody watched. */
  let since = { at: 0, looks: 0 }
  let known = false
  /** After every look at the ports, with the one before. */
  export function took(before: Snapshot | null) {
    const was = kept && picked === kept.id ? kept : null
    desk.look(before)
    if (!known && !chosen) picked = null
    known ||= fresh(now!.at, since.at, desk.looks - since.looks, Date.now())
    // One of two was stopped, so there is no group any more: the one that still runs, or the other.
    if (was?.many.length && !chosen) {
      const left = was.many.flatMap(({ id }) => find(id) ?? [])
      picked = (left.find((e) => e.state === 'Running') ?? left[0])?.id ?? picked
    }
    // It gets a new process when it starts again, and maybe another port.
    if (was?.state === 'Starting' && !chosen) {
      const known = new Set(flat(before?.entries ?? []).map((e) => e.id))
      picked = flat(main).find((e) => !known.has(e.id) && e.group === was.group && e.name === was.name)?.id ?? picked
    }
    picked ??= main[0]?.id ?? null
    if (!picked) kept = null
    desk.settle()
  }

  // What had the focus may be gone after a change. Then the part it was in has it.
  $effect.pre(() => {
    void [all, more, folded, opened, picked, asking, told(), updates.ready]
    const at = document.activeElement
    const home = at?.closest<HTMLElement>('[tabindex="-1"]')
    if (home) void tick().then(() => document.activeElement === document.body && !at!.isConnected && (home.isConnected ? home : box)?.focus({ preventScroll: true }))
  })

  function openAsk(el: HTMLElement) {
    const from = document.activeElement as HTMLElement | null
    el.querySelector('button')!.focus()
    return () => void tick().then(() => from?.focus())
  }
  const quiet = () => {}
  const ask = (now: boolean) => steadily(() => (asking = now))
  /** What waits until the window over this one is gone, which gives the focus back then. */
  let then: (() => void) | undefined
  const gone = () => {
    then?.()
    then = undefined
  }

  async function listen() {
    if (!document.hidden) desk.open = true
    await onShown((at) => {
      desk.open = true
      since = { at, looks: desk.looks }
      known = false
      if (!chosen) steadily(() => (kept = find((picked = main[0]?.id ?? null))))
    })
    await onHidden(() => {
      desk.open = asking = finding = false
      desk.said = renaming = pane = over = aimed = null
      clearTimeout(rest)
      then = undefined
      desk.forget()
    })
    await onShow((what) => {
      enter()
      if (what !== 'quit') {
        if (finding) then = () => (pane = what)
        else if (free()) pane = what
        finding = false
        return
      }
      if (!renaming && !pane && !finding) return ask(true)
      renaming = pane = null
      finding = false
      then = () => ask(true)
    })
    if (changed() || opening) await openBoard()
  }
  void listen().catch(quiet).then(ready).catch(quiet)

  /** The Latin letter on a key, also when the keyboard writes Thai. */
  const letter = ({ key, code }: KeyboardEvent) => (/^[a-z]$/i.test(key) ? key : code.startsWith('Key') ? code[3] : '').toLowerCase()
  function hotkey(e: KeyboardEvent) {
    if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey || letter(e) !== 'k') return
    e.preventDefault()
    if (e.repeat) return
    finding = !finding && free()
  }
  /** No other dialog or question, and none on its way. */
  const free = () => opening !== 'on' && !renaming && !pane && !asking && !then
</script>

<!-- Not every system says when it opens this window. -->
<svelte:document onvisibilitychange={() => document.hidden || (desk.open = true)} />
<svelte:window onkeydown={(e) => (e.key === 'Escape' && !renaming && !pane && asking ? ask(false) : e.key === 'Escape' ? enter() : hotkey(e))} />

<div class="window">
  <main class={{ shell: true, waits: opening === 'on' }} inert={opening === 'on'}>
    <header class={{ lights: /Mac/.test(navigator.userAgent) }} data-tauri-drag-region="deep">
      <h1>{t('Ports')}</h1>
      <span class="chip">{t('{n} in use', { n: flat(main).filter((e) => e.state !== 'Stopped').length })}</span>
      <span class="says" role="status">{says}</span>
      <button class="ic" aria-label={t('Opening screen')} onclick={() => free() && home()}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 7.5L8 2.8l5.5 4.7M4 6.4v6.8h8V6.4M6.6 13.2V9.4h2.8v3.8" /></svg>
      </button>
      <button class="ic" aria-label={t('Find')} aria-keyshortcuts="Meta+K Control+K" onclick={(e) => e.detail < 2 && free() && (finding = true)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.2" /><path d="M10.2 10.2L13.5 13.5" /></svg>
      </button>
      <button class="m version" aria-label="{t('Version {version}', { version })}{versions.unread ? `, ${t("What's new")}` : ''}" onclick={(e) => e.detail < 2 && free() && (pane = 'changes')}>
        {version}
        {#if versions.unread}<i></i>{/if}
      </button>
      <button class="ic" aria-label={t('Settings')} onclick={() => free() && (pane = 'settings')}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 5h6M12.5 5h1M2.5 11h1M7.5 11h6" /><circle cx="10.5" cy="5" r="1.9" /><circle cx="5.5" cy="11" r="1.9" /></svg>
      </button>
    </header>

    {#if asking}
      <div class="card ask" role="alertdialog" aria-labelledby="ask" {@attach openAsk}>
        <span id="ask">{now?.restartable ? t("After this, HeldBy can't start the {n} you stopped again.", { n: now.restartable }) : t('Quit HeldBy?')}</span>
        <button class="gh" onclick={() => ask(false)}>{t('Not yet')}</button>
        <button class="go" data-id="quit" {...press('quit', () => void quit().catch(quiet))}>{t('Quit HeldBy')}</button>
      </div>
    {:else if told()}
      <div class="card new" tabindex="-1"><Update {stopped} open={desk.open} later /></div>
    {/if}

    {#if now && fail}
      <div class="card new stale"><Why {fail} /></div>
    {/if}

    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <section
      class="card map"
      onpointermove={(e) => {
        const next = point(e)
        // A press on a band chooses its row. What stands beside the bands has a pointer of its own.
        e.currentTarget.style.cursor = next?.id && !(e.target as Element).closest('li, .project') ? 'pointer' : ''
        // Between two rows it is still on the last one.
        aim(next ?? (e.clientX > list.getBoundingClientRect().left ? aimed : null))
      }}
      onpointerleave={() => aim(null)}
      onclick={(e) => {
        const id = (e.target as Element).closest('li, .project') ? undefined : point(e)?.id
        if (id) choose(id)
      }}
    >
      <div class="scroll" tabindex="-1" bind:this={box} bind:clientHeight={height} onscroll={() => aim(aimed, true)}>
        <div style:height="{plan.height}px">
          <div class="sight" style:height="{height}px">
            {#if lives}
              <canvas
                aria-hidden="true"
                {@attach (el) => {
                  const it = flow(el, el.closest<HTMLElement>('.scroll')!, {
                    still: () => prefersReducedMotion.current,
                    night: isDark,
                    place: (id, y) => placed[id]?.style.setProperty('translate', `0px ${y}px`),
                    scroll: (y) => slide.style.setProperty('translate', `0px ${y}px`),
                  })
                  map = it
                  return () => {
                    map = null
                    it.destroy()
                  }
                }}
              ></canvas>
            {/if}
            <div class="slide" bind:this={slide}>
              {#each projects as { group, name, own, mem, off, stop, stopping, slides } (group)}
                <div class={{ project: true, dim: dim(group) }} data-group={group} tabindex="-1" {@attach place(group)}>
                  <span class="label">
                    {#if own}
                      <button class="name" data-id={slides} aria-label={t('Rename {name}', { name })} {...press(slides, () => (renaming = own))}>{name}</button>
                    {:else}
                      <span class="name">{name}</span>
                    {/if}
                    <span class="m">{off ? t('stopped') : mem ? weight(mem) : ''}</span>
                  </span>
                  {#if stop.length > 1}
                    {#key whole(stop)}
                      <button class="gh" data-id={whole(stop)} {...press(whole(stop), () => desk.halt(stop))}>{t('Stop all {n}', { n: stop.length })}</button>
                    {/key}
                  {:else if stopping > 1}
                    <!-- Its place stays, or the name would slide under the second click. -->
                    <span class="gh" aria-hidden="true">{t('Stop all {n}', { n: stopping })}</span>
                  {/if}
                </div>
              {/each}
              <ul bind:this={list}>
                {@render lines(rows)}
                {#if apps.length}
                  <li class={{ dim: dim(APPS, FOLD) }} data-group={APPS} {@attach place(FOLD)}>
                    <button class="more apps" aria-expanded={!folded} onclick={(e) => e.detail < 2 && fold((folded = !folded))}>
                      {t('{n} apps', { n: apps.length })}
                      <span class="m">{away.length ? weight(sums(away)) : ''}</span>
                      <svg viewBox="0 0 16 16" aria-hidden="true"><path d={folded ? 'M6.5 4l4 4-4 4' : 'M4 6.5l4 4 4-4'} /></svg>
                    </button>
                  </li>
                {/if}
                {@render lines(inside)}
                {#if hidden.length}
                  <li class={{ dim: dim(OTHERS, MORE) }} data-group={OTHERS} {@attach place(MORE)}>
                    <button class="more" aria-expanded={more} onclick={(e) => e.detail < 2 && (more = !more)}>
                      {t('{n} more', { n: hidden.length })}
                      <svg viewBox="0 0 16 16" aria-hidden="true"><path d={more ? 'M4 6.5l4 4 4-4' : 'M6.5 4l4 4-4 4'} /></svg>
                    </button>
                  </li>
                {/if}
                {@render lines(others)}
              </ul>
            </div>
          </div>
        </div>
      </div>
      <div class="total">
        <span class="m">{t('Memory of this list')}</span>
        <b>{size(total.current)[0]} <small>{size(total.current)[1]}</small></b>
      </div>
      {#if !all.length}<p>{!now && fail ? words(fail, 0, [], language.now) : t(now ? 'No port is open' : 'Looking at the ports')}</p>{/if}
    </section>

    <div class="low">
      <Detail
        entry={chosen ?? kept}
        gone={!chosen}
        {news}
        open={lives}
        {copy}
        say={(text) => desk.say(text)}
        onstop={(entry) => desk.halt([entry])}
        onstart={(entry) => desk.run(entry)}
        oncancel={(entry) => desk.cancel(entry.id)}
      />
      <Older entries={now && old} onstop={(entries) => desk.halt(entries)} />
    </div>
  </main>
</div>

{#snippet lines(some: typeof rows)}
  {#each some as { entry, group } (entry.id)}
    <Row
      {entry}
      {all}
      art={art(entry)}
      selected={picked === entry.id}
      open={entry.many.length ? !!opened[entry.id] : undefined}
      place={placeRow}
      dim={dim(group, entry.id)}
      onpick={() => {
        choose(entry.id)
        if (entry.many.length) opened = { ...opened, [entry.id]: !opened[entry.id] }
      }}
      ontoggle={() => void (entry.state === 'Running' ? desk.halt([entry]) : desk.run(entry))}
      onyes={(yes) => void (entry.state === 'Starting' ? desk.cancel(entry.id, yes) : desk.halt([entry], { yes }))}
      onkeeper={() => desk.stopKeeper(entry.id)}
      oncancel={() => desk.cancel(entry.id)}
      oncopy={(text) => copy(entry.id, text)}
    />
  {/each}
{/snippet}

{#if opening && desk.open}
  <Opening names={holding} leaving={opening === 'leaving'} onstart={enter} />
{/if}

{#if finding}
  <Palette {desk} {panes} {copy} onshow={select} onrename={(entry) => (renaming = entry)} onclose={() => (finding = false)} ongone={gone} />
{/if}

{#if renaming}
  <Rename group={renaming.group} name={renaming.project} save={(name) => rename(renaming!.group, name)} onclose={() => (renaming = null)} ongone={gone} />
{/if}
{#if pane === 'settings'}
  <Settings copy={(text) => copy('', text)} {stopped} onclose={() => (pane = null)} ongone={gone} />
{:else if pane === 'appearance'}
  <Appearance onclose={() => (pane = null)} ongone={gone} />
{:else if pane === 'help'}
  <Help onclose={() => (pane = null)} ongone={gone} />
{:else if pane === 'changes' || pane === 'update'}
  <Changes {stopped} look={pane === 'update'} onclose={() => (pane = null)} ongone={gone} />
{/if}

<style>
  /* Below its smallest size the window scrolls, and nothing in it gets smaller. */
  .window {
    height: 100vh;
    overflow: auto;
  }

  main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 880px;
    height: 100%;
    min-height: 480px;
    border-radius: 0; /* the window has its own corners */
  }

  .waits > * {
    opacity: 0;
  }

  @media (prefers-reduced-motion: no-preference) {
    main > * {
      transition: opacity 0.35s;
    }
  }

  header,
  .ask,
  .new,
  .low {
    flex: none;
  }

  header {
    display: flex;
    gap: 10px;
    align-items: center;
    height: 41px;
    padding: 0 10px 0 12px;
  }

  .stale {
    padding: 10px 17px;
  }

  .lights {
    padding-left: 80px; /* beside the three buttons of a Mac window */
  }

  h1 {
    margin: 0;
    font-size: 14.5px;
    font-weight: 450;
  }

  .version {
    position: relative;
    height: 26px;
    padding: 0 8px;
    border-radius: 8px;
  }

  .version:hover {
    background: light-dark(#00000012, #ffffff12);
    color: var(--ink);
  }

  /* Outside of the text, so the number stays where it is. */
  .version i {
    position: absolute;
    top: 4px;
    right: 0;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--go);
  }

  .says {
    flex: 1;
    overflow: hidden;
    font-size: 12.5px;
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ask {
    display: flex;
    gap: 6px;
    align-items: center;
    height: 48px;
    padding: 0 10px 0 17px;
  }

  @media (prefers-reduced-motion: no-preference) {
    .ask,
    .new {
      transition: opacity 0.15s;

      @starting-style {
        opacity: 0;
      }
    }
  }

  .ask span {
    flex: 1;
  }

  .ask .go {
    height: 28px;
  }

  .map {
    flex: 1;
    position: relative;
    min-height: 0;
    overflow: hidden;
  }

  .scroll {
    height: 100%;
    overflow-y: scroll; /* the bar always has its place, so the bands never change their width */
    scroll-padding: 12px 0;
  }

  .scroll:focus-visible,
  .project:focus-visible {
    outline-offset: -2px;
    border-radius: 18px;
  }

  /* It stays where it is, and only what is in it scrolls, see flow(). */
  .sight {
    position: sticky;
    top: 0;
    overflow: clip;
  }

  .slide {
    position: absolute;
    inset: 0;
    will-change: transform;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  /* The three lines are where across() in flow.ts has them. */
  .total {
    position: absolute;
    top: 50%;
    left: 26px;
    translate: 0 -50%;
    pointer-events: none;
  }

  .total b {
    display: block;
    font-size: 33px;
    font-weight: 500;
    letter-spacing: -0.04em;
    line-height: 1.3;
  }

  small {
    font-size: 14px;
    font-weight: 400;
    letter-spacing: 0;
    color: var(--mid);
  }

  .project {
    position: absolute;
    top: 0;
    left: calc(50.4% - 60px - 120px);
    display: flex;
    gap: 8px;
    align-items: center;
    justify-content: center;
    width: 240px;
    height: 20px;
    transition: opacity 0.2s;
  }

  /* No ticks run through what has to be read. */
  .label {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
    margin: 0 -4px;
    padding: 0 6px;
    border-radius: 8px;
    background: var(--card);
  }

  span.gh {
    line-height: 20px;
    opacity: 0.5;
  }

  .name {
    overflow: hidden;
    border-radius: 6px;
    font-weight: 450;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  button.name:hover {
    color: var(--mid);
  }

  .project .gh {
    flex: none;
    height: 20px;
    padding: 0 9px;
    font-size: 11.5px;
  }

  ul {
    position: absolute;
    top: 0;
    right: 12px;
    width: 262px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: absolute;
    top: 0;
    width: 100%;
    transition: opacity 0.2s;
  }

  .more {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    height: 30px;
    padding: 0 19px 0 8px;
    border-radius: 10px;
    color: var(--mid);
  }

  .more:hover {
    color: var(--ink);
  }

  .more .m {
    margin: 0 14px 0 auto;
  }

  .more:focus-visible {
    outline-offset: -2px;
  }

  .dim {
    opacity: 0.55;
  }

  .map p {
    position: absolute;
    inset: 50% 0 auto;
    margin: 0;
    translate: 0 -50%;
    text-align: center;
    color: var(--mid);
    pointer-events: none;
  }

  .low {
    display: grid;
    grid-template-columns: minmax(572px, 1fr) minmax(290px, 336px);
    gap: 3px;
  }
</style>
