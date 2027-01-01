<script module lang="ts">
  let asked = false
  let ready = $state(false)
  /** What can be drawn only when it is there. Without it a film has other letters, and the first letter of a name for an icon. */
  function prepare() {
    if (asked) return
    asked = true
    const fonts = ["650 20px 'Geist Variable'", "450 12px 'Geist Mono Variable'", '450 12px Anuphan', '550 12px Anuphan'].map((font) => document.fonts.load(font, 'aก'))
    const found = Object.keys(icons).map(async (slug) => (icons[slug] = await icon(slug)))
    void Promise.allSettled([...fonts, ...found]).then(() => (ready = true))
  }
</script>

<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion'
  import { icon } from './api.ts'
  import { films, HUES, icons, type Hues } from './films.ts'
  import { solve } from './grains.ts'
  import { t } from './i18n.svelte.ts'
  import { look } from './look.svelte.ts'

  /** Plays once. The text below says the same, so a screen reader skips it. */
  let { id }: { id: string } = $props()
  prepare()

  let canvas: HTMLCanvasElement
  let [width, height] = $state([0, 0])
  let hidden = $state(document.hidden)
  /** Seconds of it that were shown, so that another language or size does not begin it again. */
  let seen = 0

  $effect(() => {
    void look.tint
    if (!ready || !width || hidden) return
    const { lasts, draw } = films[id]
    const dots = Math.max(2, devicePixelRatio)
    Object.assign(canvas, { width: width * dots, height: height * dots })
    const hues = Object.fromEntries(HUES.map((name) => [name, solve(canvas, `var(--${name})`)])) as Hues
    const pen = canvas.getContext('2d')!
    pen.scale(dots, dots)
    if (prefersReducedMotion.current) seen = lasts
    let last = performance.now()
    let frame = 0
    const step = (now: number) => {
      seen += Math.max(0, now - last) / 1000
      last = now
      pen.clearRect(0, 0, width, height)
      draw(pen, seen, width, height, hues, t)
      if (seen < lasts) frame = requestAnimationFrame(step)
    }
    step(last)
    return () => cancelAnimationFrame(frame)
  })
</script>

<svelte:document onvisibilitychange={() => (hidden = document.hidden)} />

<div bind:clientWidth={width} bind:clientHeight={height}><canvas bind:this={canvas} aria-hidden="true"></canvas></div>

<style>
  div {
    position: relative;
    height: 100%;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
