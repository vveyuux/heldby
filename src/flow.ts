import type { Entry } from './api.ts'
import { awake, rests } from './awake.ts'
import { chance, solve } from './grains.ts'


export type Band = { y: number; h: number }
/** What the map has to know of a row. */
export type Line = Pick<Entry, 'id' | 'group' | 'state' | 'mem'> & { /** Its memory is not known yet. */ pale?: boolean; /** It stands in the tray below the map: its band comes from there, and is no part of the whole. */ below?: boolean }

/** How high a row is, and the name of a project, which stands above its band. */
export const ROW = 26
export const NAME = 25
/** Between two projects. */
const GAP = 20
/** Points for one MB, as long as all of it is not thicker than a bit more than half of the map. */
const THICK = 0.148
const MOST = 0.55

/** Where the bands of the map are: all of the memory, every project and every row. The rows of a project stand together.
 * `notes` is how high the text below a row is. The bands take the room that the rows leave: all of them get thinner before one row goes out of sight.
 * Only when next to nothing would be left of them is the map higher instead, and scrolls. */
export function layout(entries: Line[], height: number, notes: Record<string, number> = {}) {
  const mem = (e: Line) => (e.state === 'Stopped' ? 0 : (e.mem ?? 0) / 1e6)
  const all = entries.reduce((sum, e) => sum + mem(e), 0)
  const place = (thick: number) => {
    const rows: Record<string, Band> = {}
    const parts: Record<string, { from: number; to: number; h: number }> = {}
    let y = 0
    entries.forEach((e, i) => {
      if (i && e.group !== entries[i - 1].group) y += GAP
      const h = mem(e) * thick
      const room = Math.max(ROW, h)
      rows[e.id] = { y: y + (room - h) / 2, h }
      const part = (parts[e.group] ??= { from: y, to: y, h: 0 })
      part.to = y + room
      part.h += h
      y += Math.max(room, (room + ROW) / 2 + (notes[e.id] ?? 0))
    })
    const groups: Record<string, Band> = Object.fromEntries(Object.entries(parts).map(([group, { from, to, h }]) => [group, { y: (from + to - h) / 2, h }]))
    const top = Math.min(0, ...Object.values(groups).map((group) => group.y - NAME))
    const its = Object.values(groups)
    /** No band runs through the name of the next project. */
    const clear = its.every((group, i) => !i || group.y - NAME >= its[i - 1].y + its[i - 1].h)
    return { rows, groups, top, clear, high: y - top + 8 }
  }
  const wanted = Math.min(THICK, (height * MOST) / (all || 1))
  /** As thick as it can be on a map that is this high. */
  const within = (most: number) => {
    let [thick, over] = [0, wanted]
    for (let i = 0; i < 24; i++) {
      const next = i ? (thick + over) / 2 : over // most of the time there is room for all of it
      const { high, clear } = place(next)
      if (high <= most && clear) thick = next
      else over = next
      if (thick === over) break
    }
    return thick
  }
  const fits = within(height)
  const thick = fits < wanted / 6 ? within(Infinity) : fits
  const { rows, groups, top, high } = place(thick)
  const full = Math.max(height, high)
  const down = (full - high + 8) / 2 - top
  for (const band of [...Object.values(rows), ...Object.values(groups)]) band.y += down
  return { total: { y: (full - all * thick) / 2, h: all * thick }, groups, rows, height: full }
}

/** A row as it is on the map now: its middle, how thick it is, and how much of its light is on, which all glide to where they go. */
type Part = { line: Line; color: string; seed: number; at: number; h: number; full: number; lit: number; to: { at: number; h: number }; phase: number; back: boolean; gone: boolean }
/** One of the thin lines where the bands begin, split and end. */
type Bar = { x: number; y: number; h: number; color: string; light: number }
type Group = { at: number; to: number; lit: number; color: string; h: number }
/** What the pointer is on: one row, or a whole project. */
export type Over = { group: string; id?: string } | null

/** Where the bands begin, are split into projects, and end at the edge of the screen. The styles of the map in Board.svelte say the same. */
const across = (width: number) => [166, (152 + width) / 2, width - 14]
/** How far the pointer pushes a tick, and from how far away. */
const NEAR = 44
/** How far the light of a bar goes to each side. */
const GLOW = 24
const smooth = (t: number) => t * t * (3 - 2 * t)

/** The memory of the rows as ticks that flow from the computer to its projects and on to their ports, in a box that scrolls.
 * They move only while the window is awake. `place` puts what stands beside the bands, a row or the name of a project, at its height.
 * The canvas stays in sight, and `scroll` moves all that is beside the bands. The browser would scroll that before the next picture is ready. */
export function flow(canvas: HTMLCanvasElement, box: HTMLElement, { still, place, scroll }: { still(): boolean; place(id: string, y: number): void; scroll(y: number): void }) {
  const pen = canvas.getContext('2d')!
  /** The bars of the last picture, and what they looked like. Their glow costs a lot, and most of the time nothing about them changes. */
  const kept = document.createElement('canvas')
  let looked = ''
  let parts: Part[] = []
  const groups = new Map<string, Group>()
  let tall = 0
  let over: Over = null
  let [ink, low] = ['', '']
  let [frame, last, wait] = [0, 0, 0]
  /** On the page, and `at` on the map. */
  const pointer = { x: 0, y: 0, at: [0, 0], here: false, near: 0 }
  /** When somebody moved something, and whether all of it is where it goes: then the ticks only flow. */
  let [moved, calm] = [0, false]

  const live = () => !still() && awake()

  /** One step nearer to where all of it goes, or all the way when nothing may move. Says whether there is more to come. */
  function step(time: number) {
    const moves = live()
    const share = (rate: number) => (moves ? 1 - (1 - rate) ** (time / 16.7) : 1)
    wait = moves ? Math.max(0, wait - time) : 0
    const [glide, turn] = [wait ? 0 : share(0.12), share(0.25)]
    const toward = (from: number, to: number, part: number) => (Math.abs(to - from) < 0.02 ? to : from + (to - from) * part)
    pointer.near = still() ? 0 : toward(pointer.near, +pointer.here, share(0.2))
    let more = wait > 0
    calm = !wait && pointer.near === +pointer.here
    for (const group of groups.values()) {
      calm &&= group.at === group.to
      Object.assign(group, { at: toward(group.at, group.to, glide), h: 0 })
    }
    for (const part of parts) {
      const runs = +(!part.gone && part.line.state !== 'Stopped')
      const lit = !over || (over.id ? over.id === part.line.id : over.group === part.line.group) ? (part.line.pale ? 0.4 : 1) : 0.13
      more ||= part.full > 0 || runs > 0 || part.at !== part.to.at || part.lit !== lit
      calm &&= part.at === part.to.at && part.h === part.to.h && part.full === runs && part.lit === lit
      part.at = toward(part.at, part.to.at, glide)
      part.h = toward(part.h, part.to.h, glide)
      part.full = toward(part.full, runs, glide)
      part.lit = toward(part.lit, lit, turn)
      if (moves) part.phase += time * 0.025 * (part.back ? -13 : 1)
      part.back &&= part.full > 0
      groups.get(part.line.group)!.h += part.h
    }
    parts = parts.filter((part) => !part.gone || part.full > 0)
    for (const [id, group] of groups) {
      const lit = !over || over.group === id ? 1 : 0.25
      calm &&= group.lit === lit
      group.lit = toward(group.lit, lit, turn)
      if (!parts.some((part) => part.line.group === id)) groups.delete(id)
    }
    return more && moves
  }

  const sharp = (y: number) => Math.round(y * devicePixelRatio) / devicePixelRatio
  /** All that is beside the bands goes with them. */
  function settle() {
    scroll(-sharp(box.scrollTop))
    for (const { line, at, gone } of parts) if (!gone) place(line.id, sharp(at - ROW / 2))
    for (const [id, { at, h }] of groups) place(id, sharp(at - Math.max(3, h) / 2 - NAME))
  }

  function band({ color, h, phase, back, lit, full, seed }: Part, own: number, [xa, ya]: number[], [xb, yb]: number[], [from, to]: number[]) {
    if (Math.max(ya, yb) + h < from || Math.min(ya, yb) > to) return
    const [long, light] = [xb - xa, lit * full]
    const edge = (t: number) => ya + (yb - ya) * smooth(t)
    pen.fillStyle = color
    pen.globalAlpha = light * 0.075
    pen.beginPath()
    for (let i = 0; i <= 24; i++) pen.lineTo(xa + (long * i) / 24, edge(i / 24))
    for (let i = 24; i >= 0; i--) pen.lineTo(xa + (long * i) / 24, edge(i / 24) + h)
    pen.fill()
    const lanes = Math.max(1, Math.round(h / 4.1))
    for (let j = 0; j < lanes; j++) {
      const pace = chance(seed + own + j * 3.7)
      const off = (phase * (14 + pace * 16)) / 14 + pace * 500
      for (let k = 0; k < Math.floor(long / 9.5); k++) {
        const way = (((k * 9.5 + off) % long) + long) % long
        let x = xa + way
        let y = edge(way / long) + ((j + 0.5) * h) / lanes - 0.8
        if (y < from || y > to) continue
        const each = chance((seed + own) * 1.3 + j * 17 + Math.round((k * 9.5 + off - way) / long) * 31 + k)
        if (each < 0.2) continue
        const dx = x - pointer.at[0]
        const dy = y - pointer.at[1]
        const far = Math.sqrt(dx * dx + dy * dy)
        if (far < NEAR && far > 0) {
          const push = ((1 - far / NEAR) ** 2 * 30 * pointer.near) / far
          x += dx * push
          y += dy * push
        }
        const hot = each > 0.945 && !back
        pen.globalAlpha = light * Math.min(1, (hot ? 1 : 0.3 + each * 0.4) + (back ? 0.35 : 0)) * Math.min(1, (way / long) * 14, (1 - way / long) * 14)
        pen.fillStyle = hot ? ink : color
        pen.fillRect(x, y, back ? 9 : 5, 1.6)
      }
    }
  }

  function bar(pen: CanvasRenderingContext2D, { x, y, h, color, light }: Bar) {
    pen.save() // WebKit forgets the alpha of a shape with a shadow when the one before it had the same
    pen.globalAlpha = light
    pen.fillStyle = pen.shadowColor = color
    if (color !== low) pen.shadowBlur = 12 * devicePixelRatio
    pen.beginPath()
    pen.roundRect(x - 1.5, y, 3, h, 1.5)
    pen.fill()
    pen.restore()
  }

  /** A place of the page as the bands see it. */
  function inside(x: number, y: number) {
    const { x: left, y: top } = box.getBoundingClientRect()
    return [x - left, y - top + box.scrollTop]
  }

  /** Every band with where it is on each of the three lines. */
  function* bands() {
    const all = parts.reduce((sum, { h, line }) => sum + (line.below ? 0 : h), 0)
    let start = box.scrollTop + (box.clientHeight - all) / 2
    let low = box.scrollTop + box.clientHeight + 6 // out of sight
    const next = new Map([...groups].map(([id, { at, h }]) => [id, at - h / 2]))
    for (const part of parts) {
      const split = next.get(part.line.group)!
      yield { part, ys: [part.line.below ? low : start, split, part.at - part.h / 2] }
      if (part.line.below) low += part.h
      else start += part.h
      next.set(part.line.group, split + part.h)
    }
  }

  function paint(now: number) {
    if (document.hidden) return
    const [width, seen, dots, top] = [canvas.clientWidth, box.clientHeight, devicePixelRatio, sharp(box.scrollTop)]
    const [wide, high] = [width * dots, seen * dots].map(Math.round)
    if (canvas.width !== wide || canvas.height !== high) Object.assign(canvas, { width: wide, height: high })
    const xs = across(width)
    const range = [top - NEAR, top + seen + NEAR]
    pen.setTransform(dots, 0, 0, dots, 0, 0)
    pen.clearRect(0, 0, width, seen)
    pen.translate(0, -top)
    pointer.at = inside(pointer.x, pointer.y)
    let all = 0
    for (const { part, ys } of bands()) {
      if (!part.line.below) all += part.h
      if (!part.h || !part.full) continue
      band(part, 0, [xs[0] + 5, ys[0]], [xs[1] - 5, ys[1]], range)
      band(part, 9, [xs[1] + 5, ys[1]], [xs[2] - 5, ys[2]], range)
    }
    const bars: Bar[] = []
    const line = (x: number, middle: number, h: number, color: string, light = 1) => bars.push({ x, y: middle - Math.max(3, h) / 2, h: Math.max(3, h), color, light })
    if (parts.length) line(xs[0], box.scrollTop + seen / 2, all, all ? ink : low)
    for (const [id, { at, h, color, lit }] of groups) line(xs[1], at, h, parts.some((part) => part.line.group === id && part.full) ? color : low, lit)
    for (const { at, h, color, full, lit, gone } of parts) if (!gone) line(xs[2], at, h, full ? color : low, Math.max(0.25, lit))
    const looks = JSON.stringify([wide, high, dots, top, bars])
    if (looks !== looked) {
      looked = looks
      Object.assign(kept, { width: wide, height: high }) // which also clears it
      const pen = kept.getContext('2d')!
      pen.setTransform(dots, 0, 0, dots, 0, -top * dots)
      for (const one of bars) bar(pen, one)
    }
    pen.setTransform(1, 0, 0, 1, 0, 0)
    pen.globalAlpha = 1
    if (!wide || !high) return // a canvas without a size cannot be copied
    for (const x of xs) {
      const from = Math.round((x - GLOW) * dots)
      const part = Math.min(Math.round(GLOW * 2 * dots), wide - from)
      pen.drawImage(kept, from, 0, part, high, from, 0, part, high) // pixel for pixel
    }
  }

  /** Is the pointer on the map? Who looks at it that closely sees when pictures are left out, and when they come back. */
  function watched() {
    const [x, y] = [pointer.at[0], pointer.at[1] - box.scrollTop]
    return pointer.here && x >= 0 && x <= box.clientWidth && y >= 0 && y <= box.clientHeight
  }

  function draw(now: number) {
    if (calm && !watched() && now - moved > 200 && rests(now, last) && live()) return void (frame = requestAnimationFrame(draw))
    const more = step(Math.min(50, now - last))
    last = now
    settle()
    paint(now)
    frame = more ? requestAnimationFrame(draw) : 0
  }
  /** Goes on by itself while it may move, and is one picture else. */
  function wake() {
    moved = performance.now()
    if (live()) return void (frame ||= requestAnimationFrame(draw))
    cancelAnimationFrame(frame)
    draw(performance.now())
  }

  const listening = new AbortController()
  const point = (e: PointerEvent) => {
    Object.assign(pointer, { x: e.clientX, y: e.clientY, here: true })
    moved = performance.now()
  }
  addEventListener('pointermove', point, listening)
  document.documentElement.addEventListener('pointerleave', () => (pointer.here = false), listening)
  box.addEventListener('scroll', wake, listening)
  for (const event of ['focus', 'rest']) addEventListener(event, wake, listening)
  document.addEventListener('visibilitychange', wake, listening)
  const sized = new ResizeObserver(wake)
  sized.observe(box)

  return {
    /** Puts these on the map. A row that stops flows back, and what goes away gets thin first. */
    set(lines: (Line & { color: string })[], colors: Record<string, string>, plan: ReturnType<typeof layout>) {
      looked = '' // drawn again after every look, as the system can drop what was kept
      // In a window of another size all of it is there at once.
      const jumps = tall !== box.clientHeight
      tall = box.clientHeight
      ink = solve(canvas, 'var(--ink)')
      low = solve(canvas, '#55564f')
      const old = new Map(parts.map((part) => [part.line.id, part]))
      const next = lines.map((line): Part => {
        const { y, h } = plan.rows[line.id]
        const to = { at: y + h / 2, h }
        const was = old.get(line.id)
        const back = !!was && line.state === 'Stopped' && (was.back || was.line.state !== 'Stopped')
        if (back && !was!.back) wait = 200
        const seed = [...line.id].reduce((sum, c) => (sum * 31 + c.charCodeAt(0)) % 9973, 7)
        return { at: to.at, h: 0, full: 0, lit: 1, phase: 0, seed, ...was, ...(jumps && { at: to.at }), line, to, back, gone: false, color: solve(canvas, line.color) }
      })
      // What went away keeps its place between the others until nothing of it is left.
      parts.forEach((part, i) => {
        if (lines.some(({ id }) => id === part.line.id)) return
        const before = next.findIndex(({ line }) => line.id === parts[i - 1]?.line.id)
        next.splice(before + 1, 0, { ...part, gone: true, back: true, to: { at: part.to.at, h: 0 } })
      })
      parts = next
      for (const [id, { y, h }] of Object.entries(plan.groups)) {
        const at = y + h / 2
        groups.set(id, { at, lit: 1, h: 0, ...groups.get(id), ...(jumps && { at }), to: at, color: solve(canvas, colors[id]) })
      }
      if (live()) settle() // the new ones, before anybody sees them
      wake()
    },
    /** All but this gets dim. */
    point(next: Over) {
      over = next
      wake()
    },
    /** What is drawn at this place of the page. */
    at(x: number, y: number): Over {
      const [here, down] = inside(x, y)
      const xs = across(canvas.clientWidth)
      if (here < xs[0] || here > xs[2]) return null
      const side = here < xs[1] ? 0 : 1
      const t = smooth((here - xs[side]) / (xs[side + 1] - xs[side]))
      for (const { part, ys } of bands()) {
        const from = ys[side] + (ys[side + 1] - ys[side]) * t
        if (!part.gone && part.h && down >= from - 2 && down <= from + part.h + 2) return { group: part.line.group, ...(side && { id: part.line.id }) }
      }
      return null
    },
    destroy() {
      cancelAnimationFrame(frame)
      listening.abort()
      sized.disconnect()
    },
  }
}
