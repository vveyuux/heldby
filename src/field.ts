import { prefersReducedMotion } from 'svelte/motion'
import type { Entry } from './api.ts'
import { colours } from './colours.svelte.ts'
import { shade } from './format.ts'
import { chance, solve, type Dot } from './grains.ts'
import { isDark } from './look.svelte.ts'
import { COLUMN, columns, pick, scale } from './pick.ts'

const WIDTH = 328
const HEIGHT = 62
const ROWS = 8
const LINE = 7.4
const [TICK, HIGH] = [2.1, 5]
/** How near the pointer has to be to push a tick. */
const NEAR = 24

/** The part of one row. `x` moves to `to`, `full` and `lit` go from 0 to 1. */
type Part = { entry: Entry; color: string; wide: number; x: number; to: number; full: number; lit: number; on: boolean; gone: boolean }

const is = (entry: Entry, id: string | null) => entry.id === id || entry.many.some((one) => one.id === id)

/** The memory of the rows, as ticks. */
export function field(canvas: HTMLCanvasElement) {
  const sharp = Math.min(3, devicePixelRatio)
  canvas.width = WIDTH * sharp
  canvas.height = HEIGHT * sharp
  const pen = canvas.getContext('2d')!
  pen.scale(sharp, sharp)

  let parts: Part[] = []
  let mb = 2
  /** Every place of a tick in the colour of an empty one, drawn again after every look, as the system can drop what was in it. */
  const empty = document.createElement('canvas')
  let [frame, last, clock] = [0, 0, 0]
  /** The light that runs along when a row goes. */
  let wave = WIDTH * 2
  const pointer = { x: 0, y: 0, here: false, near: 0 }
  /** Nothing moves, only the light goes up and down. */
  let calm = false

  function grid(color: string) {
    empty.width = canvas.width // which also clears it
    empty.height = canvas.height
    const pen = empty.getContext('2d')!
    pen.scale(sharp, sharp)
    pen.fillStyle = color
    for (let i = 0; i * COLUMN + TICK <= WIDTH; i++) for (let j = 0; j < ROWS; j++) pen.fillRect(i * COLUMN, j * LINE + 2, TICK, HIGH)
  }

  function draw(now: number) {
    // slow light looks the same with half as many pictures
    if (calm && now - last < 30) return void (frame = requestAnimationFrame(draw))
    const still = prefersReducedMotion.current
    const time = Math.min(50, now - last)
    last = now
    if (document.hasFocus()) clock += time
    const toward = (from: number, to: number, speed: number) => (still ? to : from + (to - from) * (1 - (1 - speed) ** (time / 16.7)))
    pointer.near = still ? 0 : toward(pointer.near, +pointer.here, 0.2)
    wave += still ? WIDTH * 2 : time * 0.54
    const night = isDark()

    pen.globalAlpha = 1
    pen.clearRect(0, 0, WIDTH, HEIGHT)
    pen.drawImage(empty, 0, 0, canvas.width / sharp, canvas.height / sharp) // pixel for pixel, also at 125 %

    parts = parts.filter((part) => !part.gone || part.full > 0.02)
    for (const part of parts) {
      part.x = toward(part.x, part.to, 0.14)
      part.full = toward(part.full, +!part.gone, part.gone ? 0.2 : 0.07)
      part.lit = toward(part.lit, part.on ? 1 : 0.17, 0.25)
      pen.fillStyle = part.color
      for (let i = 0; i < part.wide; i++)
        for (let j = 0; j < ROWS; j++) {
          const own = chance(part.entry.ports[0] + i * 13 + j * 57)
          if (own > part.full) continue
          let x = part.x + i * COLUMN
          let y = j * LINE + 2
          const glow = still ? 0.5 : Math.sin(clock / 620 + own * 40 + i * 0.35) * 0.5 + 0.5
          const light = (night ? 0.42 + glow * 0.5 + (own > 0.93 ? 0.2 : 0) : 0.62 + glow * 0.38) * part.lit
          const dx = x - pointer.x
          const dy = y - pointer.y
          const far = Math.sqrt(dx * dx + dy * dy)
          if (far < NEAR && far > 0) {
            const push = ((1 - far / NEAR) * 9 * pointer.near) / far
            x += dx * push
            y += dy * push
          }
          pen.globalAlpha = Math.min(1, light + Math.max(0, 1 - Math.abs(x - wave) / 26) * 0.7)
          pen.fillRect(x, y, TICK, HIGH)
        }
    }
    const close = (one: number, other: number) => Math.abs(one - other) < 0.01
    const pushes = pointer.near > 0.01 && pointer.y > -NEAR && pointer.y < HEIGHT + NEAR
    calm = !pushes && wave > WIDTH * 1.5 && parts.every((part) => !part.gone && close(part.x, part.to) && close(part.full, 1) && close(part.lit, part.on ? 1 : 0.17))
    frame = still ? 0 : requestAnimationFrame(draw)
  }

  const listening = new AbortController()
  const move = (e: PointerEvent) => {
    const box = canvas.getBoundingClientRect()
    Object.assign(pointer, { x: e.clientX - box.x, y: e.clientY - box.y, here: true })
  }
  addEventListener('pointermove', move, listening)
  document.documentElement.addEventListener('pointerleave', () => (pointer.here = false), listening)

  return {
    /** Draws these rows. What was not asked for is dim, and so is all but the row in `focus`. */
    set(entries: Entry[], q: string, focus: string | null) {
      const shown = entries.filter((e) => e.state !== 'Stopped' && e.mem !== null)
      const hits = new Set(pick(entries, null, q).hits)
      if (!entries.some((e) => is(e, focus))) focus = null // that one is in the tray
      const fits = scale(shown.map((e) => e.mem! / 1e6), WIDTH)
      mb = fits.mb
      grid(solve(canvas, 'light-dark(#00000012, #ffffff0c)'))
      const old = new Map(parts.map((part) => [part.entry.id, part]))
      let to = 0
      const next = shown.flatMap((entry) => {
        const wide = columns(entry.mem! / 1e6, mb)
        if (to + (wide - 1) * COLUMN + TICK > WIDTH) return []
        const on = hits.has(entry) && (!focus || is(entry, focus))
        const { x = to, full = 0, lit = on ? 1 : 0.17 } = old.get(entry.id) ?? {}
        old.delete(entry.id)
        const part = { entry, color: solve(canvas, shade(entry, entries, colours())), wide, x, to, full, lit, on, gone: false }
        to += wide * COLUMN + fits.gap
        return part
      })
      for (const part of old.values()) {
        if (!part.gone) wave = part.x
        next.push({ ...part, gone: true })
      }
      parts = next
      calm = false
      frame ||= requestAnimationFrame(draw)
    },
    /** Where the ticks of a row are on the page. One of a folded row has the last ones of it. */
    dots(id: string): Dot[] {
      const part = parts.find(({ entry, gone }) => !gone && is(entry, id))
      if (!part) return []
      const box = canvas.getBoundingClientRect()
      const own = part.entry.many.find((one) => one.id === id)
      const wide = own ? Math.min(part.wide, columns((own.mem ?? 0) / 1e6, mb)) : part.wide
      return Array.from({ length: wide * ROWS }, (_, n) => {
        const i = Math.floor(n / ROWS)
        return { x: box.x + part.x + (part.wide - wide + i) * COLUMN, y: box.y + (n % ROWS) * LINE + 2, color: part.color, size: 1.9, turn: i / wide }
      })
    },
    destroy() {
      cancelAnimationFrame(frame)
      listening.abort()
    },
  }
}
