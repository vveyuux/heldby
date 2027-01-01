<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion'
  import { awake } from './awake.ts'
  import { chance, solve } from './grains.ts'
  import { look } from './look.svelte.ts'
  import { ROWS, spell, WIDE } from './spell.ts'

  /** A number in ticks. They glide to the next number, and more than half of them go dark when what it stands for does not run. */
  type Props = { text: string; /** How high one row of ticks is. */ step: number; off?: boolean; color?: string; /** Nobody sees it: it is there at once. */ still?: boolean }
  let { text, step, off = false, color = 'var(--ink)', still = false }: Props = $props()

  type Tick = { x: number; y: number; light: number; from: { x: number; y: number; light: number }; to: { x: number; y: number; light: number }; late: number }
  const LONG = 340

  let canvas: HTMLCanvasElement
  let fonts = $state(false)
  void document.fonts.load("650 20px 'Geist Variable'").finally(() => (fonts = true))
  const word = $derived(fonts ? spell(text) : null)
  /** It never gets narrower, or the ticks on their way would be cut off. */
  let wide = $state(0)
  const width = $derived((word?.width ?? 0) * step)
  const height = $derived(ROWS * step)
  let ticks: Tick[] = []
  let [frame, began] = [0, 0]

  $effect(() => {
    if (!word) return
    const { places } = word
    const many = Math.max(places.length, ticks.length)
    ticks = Array.from({ length: many }, (_, i) => {
      const at = places[Math.floor((i * places.length) / many)] ?? { x: 0, y: 0 }
      const was = ticks[Math.floor((i * ticks.length) / many)]
      const own = chance(i * 3.1)
      const to = { ...at, light: !places.length ? 0 : !off ? 1 : own > 0.42 ? 0.16 : 0.42 }
      const from = was ? { x: was.x, y: was.y, light: was.light } : { ...at, light: 0 }
      return { ...from, from, to, late: at.x * 4 + own * 60 }
    })
    wide = Math.max(wide, Math.ceil(width) + 2)
    began = performance.now()
  })
  $effect(() => {
    void [word, off, wide, look.tint]
    if (!wide) return
    const dots = Math.max(2, devicePixelRatio)
    Object.assign(canvas, { width: wide * dots, height: height * dots })
    const pen = canvas.getContext('2d')!
    pen.scale(dots, dots)
    pen.fillStyle = solve(canvas, color)
    const draw = (now: number) => {
      pen.clearRect(0, 0, wide, height)
      let more = false
      for (const tick of ticks) {
        const part = still || prefersReducedMotion.current || !awake() ? 1 : Math.min(1, Math.max(0, (now - began - tick.late) / LONG))
        const way = 1 - (1 - part) ** 3
        more ||= part < 1
        for (const key of ['x', 'y', 'light'] as const) tick[key] = tick.from[key] + (tick.to[key] - tick.from[key]) * way
        pen.globalAlpha = tick.light
        pen.fillRect(tick.x * step, tick.y * step, step * WIDE * 0.84, step * 0.62)
      }
      frame = more ? requestAnimationFrame(draw) : 0
    }
    draw(performance.now())
    return () => cancelAnimationFrame(frame)
  })
</script>

<span role="img" aria-label={text} style:width="{width}px" style:height="{height}px"><canvas bind:this={canvas} style:width="{wide}px" style:height="{height}px"></canvas></span>

<style>
  span {
    display: block;
    flex: none;
    position: relative;
  }

  canvas {
    position: absolute;
    top: 0;
    left: 0;
    pointer-events: none;
  }
</style>
