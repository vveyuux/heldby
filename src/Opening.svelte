<script lang="ts">
  import { onMount } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { keys } from './api.ts'
  import { solve } from './grains.ts'
  import { t } from './i18n.svelte.ts'
  import { MAC, spoken } from './keys.ts'
  import { isDark, look } from './look.svelte.ts'
  import { chosen } from './settings.svelte.ts'
  import { context } from './ticks.ts'

  /** The first thing anybody sees. Ticks gather to HELD BY, and under it to one program after the other that holds a port now. */
  type Props = { names: { text: string; color: string }[]; leaving: boolean; onstart: () => void }
  let { names, leaving, onstart }: Props = $props()

  /** Rows of ticks in a line of text, and how much wider than high one place is. */
  const ROWS = 11
  /** How high the capitals are, in rows, and in parts of the size of Geist. */
  const [HIGH, CAPITAL] = [9, 0.71]
  const WIDE = 1.5
  const FINE = 8
  type Place = { x: number; y: number }
  type Tick = Place & { vx: number; vy: number; to: Place; color: number[]; goal: number[]; wait: number; size: number }

  /** The places of a text in ticks, from left to right, so one word turns into the next without its ticks crossing.
   * Every letter begins and ends at the edge of a place, or its strokes would not be equally thick. */
  function spell(text: string): { places: Place[]; width: number } {
    const font = `650 ${(HIGH * FINE) / CAPITAL}px 'Geist Variable', sans-serif`
    const rough = context(1, 1)
    rough.font = font
    const places: Place[] = []
    let from = 0
    for (const letter of text) {
      const { actualBoundingBoxLeft: left, actualBoundingBoxRight: right } = rough.measureText(letter)
      const columns = Math.round((left + right) / FINE / WIDE)
      if (letter === ' ' || !columns) {
        from += 3
        continue
      }
      const pen = context(columns * FINE * WIDE, ROWS * FINE)
      pen.font = font
      pen.scale(pen.canvas.width / (left + right), 1)
      pen.fillText(letter, left, (HIGH + 1) * FINE)
      const { data } = pen.getImageData(0, 0, pen.canvas.width, pen.canvas.height)
      for (let x = 0; x < columns; x++)
        for (let y = 0; y < ROWS; y++) {
          let full = 0
          for (let i = 0; i < FINE * WIDE; i++) for (let j = 0; j < FINE; j++) full += data[((y * FINE + j) * pen.canvas.width + x * FINE * WIDE + i) * 4 + 3]
          if (full > 255 * FINE * FINE * WIDE * 0.5) places.push({ x: (from + x) * WIDE, y })
        }
      from += columns + 1
    }
    return { places, width: (from - 1) * WIDE }
  }

  let canvas: HTMLCanvasElement
  let [width, height] = $state([0, 0])
  let turn = $state(0)
  let fonts = $state(false)
  /** Null while nobody knows whether the keys work. */
  let works = $state<boolean | null>(null)

  const words = $derived(fonts ? names.map(({ text, color }) => ({ ...spell(text), color })) : [])
  const name = $derived(fonts ? spell('HELD BY') : null)
  const step = $derived(Math.min(10, (width * 0.8) / Math.max(name?.width ?? 1, ...words.map((w) => w.width)), (height * 0.42) / (ROWS * 2.5)))
  const top = $derived(Math.max(40, (height - ROWS * 2.5 * step - 210) / 2))

  let upper: Tick[] = []
  let lower: Tick[] = []
  let [frame, last, born, left] = [0, 0, 0, 0]
  const pointer = { x: -1e4, y: -1e4 }
  const rgb = (css: string) => {
    const pen = context(1, 1)
    pen.fillStyle = solve(canvas, css)
    pen.fillRect(0, 0, 1, 1)
    return [...pen.getImageData(0, 0, 1, 1).data.slice(0, 3)]
  }

  /** Sends the ticks to a text. A longer text gets more of them, out of the line above. */
  function send(ticks: Tick[], { places, width: long }: { places: Place[]; width: number }, down: number, color: string, from?: Tick[]) {
    const goal = rgb(color)
    const many = Math.max(ticks.length, places.length)
    for (let i = 0; i < many; i++) {
      const at = places[Math.floor((i * places.length) / many)]
      const to = { x: (width - long * step) / 2 + at.x * step, y: down + at.y * step }
      const by = from?.[Math.floor((i * from.length) / many)]
      ticks[i] ??= { x: by?.x ?? Math.random() * width, y: by?.y ?? Math.random() * height, vx: 0, vy: 0, to, color: [...goal], goal, wait: by ? 0 : at.x * 3, size: 0 }
      Object.assign(ticks[i], { to, goal })
    }
  }

  $effect(() => {
    if (!width || !height || !name || leaving) return
    void [look.tint, isDark()]
    Object.assign(canvas, { width: width * devicePixelRatio, height: height * devicePixelRatio })
    send(upper, name, top, 'var(--ink)')
    if (words.length) {
      const word = words[turn % words.length]
      send(lower, word, top + ROWS * 1.5 * step, word.color, upper)
    }
    wake()
  })

  $effect(() => {
    if (!leaving) return
    left = performance.now()
    for (const tick of [...upper, ...lower]) Object.assign(tick, { vx: (Math.random() - 0.5) * 260, vy: -Math.random() * 320 })
    wake()
  })

  function wake() {
    if (frame) return
    last = performance.now()
    frame = requestAnimationFrame(draw)
  }

  function draw(now: number) {
    born ||= now
    const time = Math.min(Math.max(0, now - last), 32) / 1000
    last = now
    const still = prefersReducedMotion.current
    let moves = leaving
    const pen = canvas.getContext('2d')!
    pen.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0)
    pen.clearRect(0, 0, width, height)
    const ease = still ? 1 : 1 - Math.exp(-time / 0.14)
    for (const tick of [...upper, ...lower]) {
      if (!still && now - born < tick.wait) {
        moves = true
        continue
      }
      if (still) Object.assign(tick, tick.to, { vx: 0, vy: 0 })
      else if (leaving) tick.vy += 2600 * time
      else {
        tick.vx += ((tick.to.x - tick.x) * 260 - tick.vx * 24) * time
        tick.vy += ((tick.to.y - tick.y) * 260 - tick.vy * 24) * time
        const [dx, dy] = [tick.x - pointer.x, tick.y - pointer.y]
        const far = Math.hypot(dx, dy) || 1
        if (far < 70) {
          const push = ((1 - far / 70) * 7000 * time) / far
          tick.vx += dx * push
          tick.vy += dy * push
        }
      }
      tick.x += tick.vx * time
      tick.y += tick.vy * time
      tick.size += (1 - tick.size) * ease
      tick.color = tick.color.map((c, i) => c + (tick.goal[i] - c) * ease)
      moves ||= Math.abs(tick.vx) + Math.abs(tick.vy) > 1 || tick.size < 0.99 || Math.abs(tick.goal[0] - tick.color[0]) > 1
      pen.globalAlpha = leaving ? Math.max(0, 1 - (now - left) / 450) : tick.size
      pen.fillStyle = `rgb(${tick.color.map(Math.round).join(' ')})`
      pen.fillRect(tick.x, tick.y, step * WIDE * 0.84, step * 0.62)
    }
    frame = moves ? requestAnimationFrame(draw) : 0
  }

  // Every word stays equally long, and a hidden window waits. The words are new ones after each look at the ports, their number mostly not.
  const many = $derived(words.length)
  $effect(() => {
    if (leaving || many < 2) return
    const timer = setInterval(() => document.hidden || turn++, 2400)
    return () => clearInterval(timer)
  })

  onMount(() => {
    void document.fonts.load("650 20px 'Geist Variable'").finally(() => (fonts = true))
    keys().then((now) => (works = now.works), () => (works = false))
    return () => cancelAnimationFrame(frame)
  })
  const focus = (el: HTMLElement) => el.focus({ preventScroll: true })
</script>

<svelte:window onpointermove={(e) => (Object.assign(pointer, { x: e.clientX, y: e.clientY }), leaving || wake())} />

<section class={{ leaving }} bind:clientWidth={width} bind:clientHeight={height} data-tauri-drag-region="deep">
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <div style:top="{top + ROWS * 2.5 * step + 38}px">
    <h1>{t('See what holds a port, and stop only that')}</h1>
    <p>
      {MAC ? t('HeldBy lives in the menu bar.') : t('HeldBy lives in the tray.')}<br />
      {works === null ? '' : works ? t('Press {keys} in any app, type a port, then Enter.', { keys: spoken(chosen.shortcut, MAC) }) : t('Open it there, type a port, then press Enter.')}
    </p>
    <button class="go" {@attach focus} onclick={onstart}>{t('See your ports')}</button>
  </div>
</section>

<style>
  section {
    position: fixed;
    inset: 0;
    z-index: 1;
    overflow: hidden;
    background: var(--shell);
  }

  @media (prefers-reduced-motion: no-preference) {
    section {
      transition: background-color 0.25s;

      @starting-style {
        background-color: transparent;
      }
    }
  }

  .leaving {
    background: none;
    pointer-events: none;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  div {
    position: absolute;
    inset: 0 24px auto;
    display: grid;
    gap: 10px;
    justify-items: center;
    text-align: center;
    transition: opacity 0.14s;
  }

  .leaving div {
    opacity: 0;
  }

  h1 {
    margin: 0;
    font-size: 27px;
    font-weight: 500;
    line-height: 1.2;
    letter-spacing: -0.02em;
    text-wrap: balance;
  }

  h1:lang(th) {
    line-height: 1.45;
  }

  p {
    max-width: 460px;
    min-height: 3em; /* the keys are known a moment later */
    margin: 0;
    font-size: 14.5px;
    line-height: 1.5;
    text-wrap: balance;
    color: var(--mid);
  }

  .go {
    height: 38px;
    margin-top: 8px;
    padding: 0 20px;
    font-size: 14px;
  }
</style>
