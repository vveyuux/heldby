import type { Entry } from './api.ts'
import { chance, solve } from './grains.ts'


export type Band = { y: number; h: number }
/** What the map has to know of a row. */
export type Line = Pick<Entry, 'id' | 'group' | 'state' | 'mem'>

/** How high the text of a row is, and that of a project, which stands above its band. */
export const ROW = 30
export const NAME = 25
/** Points for one MB, as long as all of it is not thicker than a bit more than half of the map. */
const THICK = 0.148
const MOST = 0.55

/** Where the bands of the map are: all of the memory, every project and every row. The rows of a project stand together.
 * `notes` is how high the text below a row is. The map gets higher than `height` when that is not enough, so nothing gets smaller. */
export function layout(entries: Line[], height: number, notes: Record<string, number> = {}) {
  const mem = (e: Line) => (e.state === 'Stopped' ? 0 : (e.mem ?? 0) / 1e6)
  const all = entries.reduce((sum, e) => sum + mem(e), 0)
  const thick = Math.min(THICK, (height * MOST) / (all || 1))
  const rows: Record<string, Band> = {}
  const parts: Record<string, { from: number; to: number; h: number }> = {}
  let y = 0
  entries.forEach((e, i) => {
    if (i) y += e.group === entries[i - 1].group ? 8 : 22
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
  const high = Math.max(height, y - top + 12)
  const down = (high - y - top) / 2
  for (const band of [...Object.values(rows), ...Object.values(groups)]) band.y += down
  return { total: { y: (high - all * thick) / 2, h: all * thick }, groups, rows, height: high }
}

/** A row as it is on the map now: its middle, how thick it is, and how much of its light is on, which all glide to where they go. */
type Part = { line: Line; color: string; seed: number; at: number; h: number; full: number; lit: number; to: { at: number; h: number }; phase: number; back: boolean; gone: boolean }
type Group = { at: number; to: number; lit: number; color: string; h: number }
/** What the pointer is on: one row, or a whole project. */
export type Over = { group: string; id?: string } | null

/** Where the bands begin, are split into projects, and end at the rows. The styles of the map in Board.svelte say the same. */
const across = (width: number) => [170, 0.504 * width - 60, width - 286]
/** How much more than what is in sight is drawn, above and below it, as the page scrolls before the next picture is ready. */
const MORE = 400
/** As long as the bands only flow, that part gets a new picture this often, in ms, and what is in sight every time. */
const REST = 500
/** How far the pointer pushes a tick, and from how far away. */
const NEAR = 44
const smooth = (t: number) => t * t * (3 - 2 * t)

/** The memory of the rows as ticks that flow from the computer to its projects and on to their ports, in a box that scrolls.
 * They move only while the window has the focus. `place` puts what stands beside the bands, a row or the name of a project, at its height. */
export function flow(canvas: HTMLCanvasElement, box: HTMLElement, { still, night, place }: { still(): boolean; night(): boolean; place(id: string, y: number): void }) {
  const pen = canvas.getContext('2d')!
  let parts: Part[] = []
  const groups = new Map<string, Group>()
  let [height, tall] = [0, 0]
  let over: Over = null
  let [ink, low] = ['', '']
  let [frame, last, wait] = [0, 0, 0]
  /** When all of the canvas was drawn, how far the page was scrolled then, and whether more than the ticks moves. */
  let [whole, scrolled, glides] = [0, -1, false]
  /** On the page, and `at` on the map. */
  const pointer = { x: 0, y: 0, at: [0, 0], here: false, near: 0 }

  const live = () => !still() && !document.hidden && document.hasFocus()

  /** One step nearer to where all of it goes, or all the way when nothing may move. Says whether there is more to come. */
  function step(time: number) {
    const moves = live()
    const share = (rate: number) => (moves ? 1 - (1 - rate) ** (time / 16.7) : 1)
    wait = moves ? Math.max(0, wait - time) : 0
    const [glide, turn] = [wait ? 0 : share(0.12), share(0.25)]
    const toward = (from: number, to: number, part: number) => (Math.abs(to - from) < 0.02 ? to : from + (to - from) * part)
    pointer.near = still() ? 0 : toward(pointer.near, +pointer.here, share(0.2))
    let more = wait > 0
    glides = !moves || more
    for (const group of groups.values()) Object.assign(group, { at: toward(group.at, group.to, glide), h: 0 })
    for (const part of parts) {
      const runs = +(!part.gone && part.line.state !== 'Stopped')
      const lit = !over || (over.id ? over.id === part.line.id : over.group === part.line.group) ? 1 : 0.13
      more ||= part.full > 0 || part.at !== part.to.at || part.lit !== lit
      glides ||= part.full !== runs || part.lit !== lit || Math.abs(part.to.at - part.at) > 1 || Math.abs(part.to.h - part.h) > 1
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
      group.lit = toward(group.lit, !over || over.group === id ? 1 : 0.25, turn)
      if (!parts.some((part) => part.line.group === id)) groups.delete(id)
    }
    glides ||= !more // the last picture is a whole one
    return more && moves
  }

  /** All that is beside the bands goes with them. */
  function settle() {
    const sharp = (y: number) => Math.round(y * devicePixelRatio) / devicePixelRatio
    for (const { line, at, gone } of parts) if (!gone) place(line.id, sharp(at - ROW / 2))
    for (const [id, { at, h }] of groups) place(id, sharp(at - Math.max(3, h) / 2 - NAME))
  }

  function band({ color, h, phase, back, lit, full, seed }: Part, own: number, [xa, ya]: number[], [xb, yb]: number[], [from, to]: number[]) {
    if (Math.max(ya, yb) + h < from || Math.min(ya, yb) > to) return
    const [dark, long, light] = [night(), xb - xa, lit * full]
    const edge = (t: number) => ya + (yb - ya) * smooth(t)
    pen.fillStyle = color
    pen.globalAlpha = light * (dark ? 0.075 : 0.1)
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
        pen.globalAlpha = light * Math.min(1, (hot ? 1 : (dark ? 0.3 : 0.45) + each * 0.4) + (back ? 0.35 : 0)) * Math.min(1, (way / long) * 14, (1 - way / long) * 14)
        pen.fillStyle = hot ? ink : color
        pen.fillRect(x, y, back ? 9 : 5, 1.6)
      }
    }
  }

  function bar(x: number, y: number, h: number, color: string, light = 1) {
    pen.save() // WebKit forgets the alpha of a shape with a shadow when the one before it had the same
    pen.globalAlpha = light
    pen.fillStyle = pen.shadowColor = color
    if (night() && color !== low) pen.shadowBlur = 12 * devicePixelRatio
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
    const all = parts.reduce((sum, part) => sum + part.h, 0)
    let start = box.scrollTop + (box.clientHeight - all) / 2
    const next = new Map([...groups].map(([id, { at, h }]) => [id, at - h / 2]))
    for (const part of parts) {
      const split = next.get(part.line.group)!
      yield { part, ys: [start, split, part.at - part.h / 2] }
      start += part.h
      next.set(part.line.group, split + part.h)
    }
  }

  function paint(now: number) {
    if (document.hidden) return
    const [width, seen, sharp] = [canvas.clientWidth, box.clientHeight, devicePixelRatio]
    const high = Math.min(height, seen + 2 * MORE)
    const top = Math.max(0, Math.min(height - high, Math.round(box.scrollTop) - MORE))
    const [wide, tall] = [width * sharp, high * sharp].map(Math.round)
    const sized = canvas.width !== wide || canvas.height !== tall
    if (sized) Object.assign(canvas, { width: wide, height: tall })
    canvas.style.height = `${high}px`
    canvas.style.translate = `0px ${top}px`
    const full = sized || glides || box.scrollTop !== scrolled || now - whole > REST
    if (full) [whole, scrolled] = [now, box.scrollTop]
    const xs = across(width)
    const range = full ? [top, top + high] : [Math.max(top, box.scrollTop - NEAR), Math.min(top + high, box.scrollTop + seen + NEAR)]
    pen.setTransform(sharp, 0, 0, sharp, 0, 0)
    pen.translate(0, -top)
    pen.save()
    pen.beginPath()
    pen.rect(0, range[0], width, range[1] - range[0])
    pen.clip()
    pen.clearRect(0, range[0], width, range[1] - range[0])
    pointer.at = inside(pointer.x, pointer.y)
    let all = 0
    for (const { part, ys } of bands()) {
      all += part.h
      if (!part.h || !part.full) continue
      band(part, 0, [xs[0] + 5, ys[0]], [xs[1] - 5, ys[1]], range)
      band(part, 9, [xs[1] + 5, ys[1]], [xs[2] - 5, ys[2]], range)
    }
    const line = (x: number, middle: number, h: number, color: string, light = 1) => bar(x, middle - Math.max(3, h) / 2, Math.max(3, h), color, light)
    if (parts.length) line(xs[0], box.scrollTop + seen / 2, all, all ? ink : low)
    for (const [id, { at, h, color, lit }] of groups) line(xs[1], at, h, parts.some((part) => part.line.group === id && part.full) ? color : low, lit)
    for (const { at, h, color, full, lit, gone } of parts) if (!gone) line(xs[2], at, h, full ? color : low, Math.max(0.25, lit))
    pen.restore()
  }

  function draw(now: number) {
    const more = step(Math.min(50, now - last))
    last = now
    settle()
    paint(now)
    frame = more ? requestAnimationFrame(draw) : 0
  }
  /** Goes on by itself while it may move, and is one picture else. */
  function wake() {
    if (live()) return void (frame ||= requestAnimationFrame(draw))
    cancelAnimationFrame(frame)
    draw(performance.now())
  }

  const listening = new AbortController()
  addEventListener('pointermove', (e) => void Object.assign(pointer, { x: e.clientX, y: e.clientY, here: true }), listening)
  document.documentElement.addEventListener('pointerleave', () => (pointer.here = false), listening)
  box.addEventListener('scroll', wake, listening)
  for (const event of ['focus', 'blur']) addEventListener(event, wake, listening)
  document.addEventListener('visibilitychange', wake, listening)
  const sized = new ResizeObserver(wake)
  sized.observe(box)

  return {
    /** Puts these on the map. A row that stops flows back, and what goes away gets thin first. */
    set(lines: (Line & { color: string })[], colors: Record<string, string>, plan: ReturnType<typeof layout>) {
      height = plan.height
      // In a window of another size all of it is there at once.
      const jumps = tall !== box.clientHeight
      tall = box.clientHeight
      ink = solve(canvas, 'var(--ink)')
      low = solve(canvas, 'light-dark(#b4b5ae, #55564f)')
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
