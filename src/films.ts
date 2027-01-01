import { chance } from './grains.ts'
import type { Text } from './i18n.svelte.ts'
import { MAC, spoken } from './keys.ts'
import { spell } from './spell.ts'
import { box, tones, type Icon } from './tones.ts'

/** The colours of a screen that the films use, by their names in app.css. */
export const HUES = ['ink', 'mid', 'low', 'line', 'well', 'key', 'key2', 'screen', 'go', 'ongo', 'ok', 'slot', 'knob', 'p0', 'p1', 'p2'] as const
export type Hues = Record<(typeof HUES)[number], string>
type Words = (text: Text, values?: Record<string, string | number>) => string
export type Film = {
  /** In seconds. After that the picture stays as it is. */
  lasts: number
  draw(pen: CanvasRenderingContext2D, time: number, w: number, h: number, hues: Hues, t: Words): void
}

/** What the cartridges show, as Rust sends it. One without an icon has the first letter of its name. */
export const icons: Record<string, Icon | null> = { nextdotjs: null, postgresql: null, redis: null, googlechrome: null, homebrew: null, docker: null, github: null }

/** Every film is drawn on a stage of this size, in the middle of its screen. Above it at the right is `Play again`: nothing goes there. */
const [W, H] = [590, 180]

// A film is drawn in one go, and for that long these are its own. Every piece needs them.
let pen: CanvasRenderingContext2D
let c: Hues
let t: Words
/** The time of all that flows. In the last second it slows down, so that nothing stops with a jerk. */
let flow = 0

const film = (lasts: number, play: (time: number) => void): Film => ({
  lasts,
  draw(to, time, w, h, hues, words) {
    ;[pen, c, t] = [to, hues, words]
    const now = Math.min(time, lasts)
    flow = now - Math.max(0, now - lasts + 1) ** 2 / 2
    const fit = Math.min(1, w / W, h / H)
    pen.save()
    pen.translate((w - W * fit) / 2, (h - H * fit) / 2)
    pen.scale(fit, fit)
    play(now)
    pen.restore()
  },
})

// ---- time ----
const part = (time: number, at: number, long: number) => Math.min(1, Math.max(0, (time - at) / long))
const smooth = (p: number) => p * p * (3 - 2 * p)
/** Comes, and slows down. */
const come = (time: number, at: number, long = 0.4) => 1 - (1 - part(time, at, long)) ** 3
/** Goes there, slow at both ends. */
const go = (time: number, at: number, long = 0.5) => smooth(part(time, at, long))
/** Out of the slot, with a small swing. */
const spring = (time: number, at: number) => {
  const p = Math.max(0, time - at)
  return 1 - Math.exp(-p * 9) * Math.cos(p * 13)
}
/** Down into the slot, and one small bounce. */
const drop = (time: number, at: number) => {
  const [p, b] = [part(time, at, 0.24), part(time, at + 0.24, 0.2)]
  return p < 1 ? 1 - p * p : 0.5 * b * (1 - b)
}

// ---- pieces ----
function plate(x: number, y: number, w: number, h: number, color: string, alpha = 1, round = 6) {
  pen.globalAlpha = alpha
  pen.fillStyle = color
  pen.beginPath()
  pen.roundRect(x, y, w, h, round)
  pen.fill()
  pen.globalAlpha = 1
}

type Said = { color?: string; alpha?: number; size?: 12 | 13.5 | 17; left?: boolean; mono?: boolean }
/** Text around `x`, or from there. */
function say(text: string, x: number, y: number, { color = c.mid, alpha = 1, size = 12, left = false, mono = false }: Said = {}) {
  pen.font = `450 ${size}px ${mono ? "'Geist Mono Variable'" : "'Geist Variable'"}, Anuphan`
  pen.fillStyle = color
  pen.globalAlpha = alpha
  pen.textBaseline = 'middle'
  const wide = pen.measureText(text).width
  pen.fillText(text, left ? x : x - wide / 2, y)
  pen.globalAlpha = 1
  return wide
}

const spelled = new Map<string, ReturnType<typeof spell>>()
type Written = { step?: number; color?: string; alpha?: number; /** 0 to 1: more than half of the ticks fall. */ lost?: number; left?: boolean }
/** In ticks, `y` is the top. */
function number(text: string, x: number, y: number, { step = 1.6, color = c.ink, alpha = 1, lost = 0, left = false }: Written = {}) {
  if (!spelled.has(text)) spelled.set(text, spell(text))
  const { places, width } = spelled.get(text)!
  pen.fillStyle = color
  places.forEach((place, i) => {
    const own = chance(i * 3.1)
    const fall = own < 0.6 ? smooth(Math.min(1, lost * (1 + own))) : 0
    pen.globalAlpha = alpha * (1 - fall) * (1 - lost * 0.6)
    pen.fillRect(x + (place.x - (left ? 0 : width / 2)) * step, y + place.y * step + fall * 16, step * 1.26, step * 0.62)
  })
  pen.globalAlpha = 1
  return width * step
}

const SHAPE = 'M4 0H17Q21 0 21 4V6.6L19.7 7.5V9.9L21 10.8V20Q21 21 20 21H18.6V23H2.4V21H1Q0 21 0 20V10.8L1.3 9.9V7.5L0 6.6V4Q0 0 4 0ZM6 20.4V23H6.9V20.4ZM10.05 20.4V23H10.95V20.4ZM14.1 20.4V23H15V20.4Z'
let shape: Path2D
/** A cartridge as in Cartridge.svelte, 21 by 23 times `size`. `on` is its light, without it is grey. */
function plastic(name: string, x: number, top: number, size: number, on = 1, alpha = 1) {
  const icon = icons[name]
  const tone = tones(icon?.h ?? '')
  shape ??= new Path2D(SHAPE)
  const shine = pen.createLinearGradient(0, 0, 0, 23)
  for (const [at, color] of [[0, '#ffffff14'], [0.5, '#0000001a'], [0.62, '#ffffff00'], [1, '#ffffff6b']] as const) shine.addColorStop(at, color)
  const seen = alpha * (0.3 + on * 0.7)
  pen.save()
  pen.translate(x - 10.5 * size, top)
  pen.scale(size, size)
  for (const [color, much] of [[tones('').base, 1], [tone.base, on], [shine, 1]] as const) {
    pen.globalAlpha = seen * much
    pen.fillStyle = color
    pen.fill(shape, 'evenodd')
  }
  // Dark on a light brand, and that would be lost on the grey one.
  pen.globalAlpha = seen
  pen.fillStyle = on < 0.5 ? '#fff' : tone.on
  if (icon) {
    const [w, h] = box(icon)
    const fit = 12 / Math.max(w, h)
    pen.translate(10.5 - (w * fit) / 2, 10.6 - (h * fit) / 2)
    pen.scale(fit, fit)
    for (const [, d] of icon.b.matchAll(/ d="([^"]+)"/g)) pen.fill(new Path2D(d))
  } else {
    pen.font = "600 12.5px 'Geist Variable'"
    pen.textBaseline = 'middle'
    const letter = name[0].toUpperCase()
    pen.fillText(letter, 10.5 - pen.measureText(letter).width / 2, 11)
  }
  pen.restore()
}

/** The light of a slot, as ticks on the floor. */
function light(x: number, y: number, on: number, color: string) {
  pen.fillStyle = color
  for (let i = 0; i < 22; i++) {
    const [far, low] = [(i % 11) - 5, i > 10]
    pen.globalAlpha = on * (1 - Math.abs(far) / 6) * (0.35 + chance(i + x) * 0.6) * (low ? 0.5 : 1)
    pen.fillRect(x + far * 8.5 - 2.5 + (low ? 4 : 0), y + (low ? 5 : 0), 5, 1.6)
  }
  pen.globalAlpha = 1
}

const SIZE = 2.2
const OUT = 24
type Cart = { /** 0 is in the slot, 1 is out of it. */ up?: number; on?: number; glow?: string; size?: number; alpha?: number; bare?: boolean }
/** A cartridge in its slot. What is below the edge of the slot cannot be seen. */
function cart(name: string, x: number, floor: number, { up = 0, on = 1, glow = c.p0, size = SIZE, alpha = 1, bare = false }: Cart = {}) {
  const wide = 21 * size
  if (!bare) {
    plate(x - wide / 2 - 6, floor - 2, wide + 12, 7, c.well, 1, 3)
    light(x, floor + 10, on * alpha, glow)
  }
  pen.save()
  pen.beginPath()
  pen.rect(x - wide, floor - 200, wide * 2, 202)
  pen.clip()
  plastic(name, x, floor + 5 - 23 * size - up * OUT, size, on, alpha)
  pen.restore()
  if (!bare) plate(x - wide / 2 - 2, floor + 1, wide + 4, 2, '#000', 1, 1)
}

/** Ticks that flow from one place to another. `gone`, 0 to 1, takes them away from the far end. */
type Stream = { color?: string; seed?: number; alpha?: number; gone?: number; /** How far they have come, in seconds. */ run?: number }
function stream([xa, ya]: number[], [xb, yb]: number[], h: number, { color = c.mid, seed = 1, alpha = 1, gone = 0, run = flow }: Stream = {}) {
  if (alpha <= 0 || h <= 0 || gone >= 1) return
  const [long, way] = [Math.abs(xb - xa), Math.sign(xb - xa)]
  const edge = (p: number) => ya + (yb - ya) * smooth(p)
  pen.fillStyle = color
  pen.globalAlpha = 0.09 * alpha * (1 - gone)
  pen.beginPath()
  for (let i = 0; i <= 24; i++) pen.lineTo(xa + way * long * (i / 24), edge(i / 24) - h / 2)
  for (let i = 24; i >= 0; i--) pen.lineTo(xa + way * long * (i / 24), edge(i / 24) + h / 2)
  pen.fill()
  const lanes = Math.max(1, Math.round(h / 4.4))
  for (let j = 0; j < lanes; j++)
    for (let k = 0; k < Math.floor(long / 10); k++) {
      const p = ((k * 10 + run * (24 + chance(seed + j) * 22) + chance(j + seed * 2) * 90) % long) / long
      const own = chance(seed + j * 17 + k * 31)
      if (own < 0.18 || p > 1 - gone) continue
      pen.fillStyle = own > 0.94 ? c.ink : color
      pen.globalAlpha = alpha * (own > 0.94 ? 1 : 0.4 + own * 0.4) * Math.min(1, p * 12, (1 - p) * 12)
      pen.fillRect(xa + way * long * p - 2.5, edge(p) - h / 2 + ((j + 0.5) * h) / lanes - 0.8, 5, 1.6)
    }
  pen.globalAlpha = 1
}

/** A line of ticks with gaps, as text that is not there to be read. */
function line(x: number, y: number, wide: number, seed: number, alpha = 1, color = c.low) {
  pen.fillStyle = color
  pen.globalAlpha = alpha
  for (let i = 0; i * 7 < wide * (0.6 + chance(seed) * 0.4); i++) if (!i || chance(seed * 7 + i) > 0.2) pen.fillRect(x + i * 7, y, 5, 1.6)
  pen.globalAlpha = 1
}

/** What falls out of something, and is gone. */
function dust(x: number, y: number, w: number, h: number, p: number, color = c.ink) {
  if (p <= 0 || p >= 1) return
  pen.fillStyle = color
  for (let i = 0; i < 34; i++) {
    const late = chance(i * 5.3) * 0.3
    const own = part(p, late, 0.7)
    pen.globalAlpha = Math.min(1, own * 8) * (1 - own)
    pen.fillRect(x + chance(i) * w, y + chance(i * 2.7) * h + own * own * 44, 4, 1.6)
  }
  pen.globalAlpha = 1
}

/** A button, pressed at `at`. Then it has done its work, and is not the one to press any more. A `quiet` one is a key, or belongs to another app. */
function button(text: string, x: number, y: number, time: number, at: number, { left = false, alpha = 1, quiet = false } = {}) {
  const press = part(time, at, 0.1) - part(time, at + 0.16, 0.18)
  const used = quiet ? 1 : come(time, at + 0.3)
  pen.font = "550 13.5px 'Geist Variable', Anuphan"
  const wide = pen.measureText(text).width + 28
  pen.save()
  pen.translate(left ? x + wide / 2 : x, y)
  pen.scale(1 - press * 0.07, 1 - press * 0.07)
  plate(-wide / 2, -14, wide, 28, quiet ? c.key2 : c.key, alpha)
  plate(-wide / 2, -14, wide, 28, c.go, alpha * (1 - used))
  for (const [color, much] of [[c.ongo, 1 - used], [quiet ? c.ink : c.mid, used]] as const) {
    pen.globalAlpha = alpha * much
    pen.fillStyle = color
    pen.textBaseline = 'middle'
    pen.fillText(text, 14 - wide / 2, 1)
  }
  pen.restore()
  return wide
}

/** As .switch in app.css, `x` is its left edge. */
function toggle(x: number, y: number, on: number, alpha = 1) {
  plate(x, y - 7.5, 27, 15, c.slot, alpha * (0.34 + on * 0.66), 5)
  plate(x + 2 + on * 12, y - 5.5, 11, 11, c.slot, alpha, 3)
  plate(x + 2 + on * 12, y - 5.5, 11, 11, c.knob, alpha * on, 3)
}

function tick(x: number, y: number, color: string, alpha: number) {
  pen.strokeStyle = color
  pen.globalAlpha = alpha
  pen.lineWidth = 1.6
  pen.lineCap = pen.lineJoin = 'round'
  pen.beginPath()
  pen.moveTo(x - 5, y)
  pen.lineTo(x - 1.5, y + 3.5)
  pen.lineTo(x + 5, y - 3.5)
  pen.stroke()
  pen.globalAlpha = 1
}

/** The port and the name below a slot. When the program is gone at `gone`, the port is free. */
function tag(port: string, name: string, x: number, floor: number, time = 0, gone = Infinity) {
  number(port, x, floor + 25, { alpha: 1 - come(time, gone + 0.6, 0.3), lost: part(time, gone, 0.7) })
  say(t('Free'), x, floor + 34, { color: c.ok, size: 17, alpha: come(time, gone + 0.75) })
  say(name, x, floor + 57, { color: c.low })
}

// ---- films ----
/** A number is typed, its owner comes into sight, Enter, and the port is free. */
const start = film(5, (time) => {
  const [found, enter] = [1.35, 2.7]
  const off = enter + 0.12
  const floor = 110
  plate(70, 24, 210, 66, c.well, 1, 8)
  const typed = '3000'.slice(0, Math.floor(part(time, 0.3, 0.75) * 4))
  const wide = number(typed, 92, 35, { step: 4, left: true })
  plate(92 + wide + (typed ? 8 : 0), 35, 2, 38, c.mid, 1 - come(time, enter), 1)
  stream([284, 57], [422, floor - 24], 13, { color: c.p0, seed: 3, gone: time < off ? 1 - go(time, found, 0.5) : go(time, off, 0.4) })
  const seen = come(time, found + 0.3, 0.5)
  cart('nextdotjs', 456, floor, { up: +(time > off) && spring(time, off), on: seen * (1 - part(time, off, 0.18)), alpha: 0.25 + seen * 0.75 })
  say('shop-web', 456, floor + 33, { color: c.ink, size: 13.5, alpha: seen })
  say(t('stopped'), 456, floor + 52, { color: c.low, alpha: come(time, off + 0.6) })
  say(t('in use by {name}', { name: 'shop-web' }), 71, 110, { size: 13.5, left: true, alpha: seen * (1 - come(time, off, 0.3)) })
  say(t('Free'), 71, 111, { color: c.ok, size: 17, left: true, alpha: come(time, off + 0.5) })
  button('Enter ↵', 70, 150, time, enter, { left: true, quiet: true, alpha: come(time, found + 0.6) })
})

/** From the port to the program, to its folder, to the project. */
const owner = film(5, (time) => {
  const y = 76
  const at = (i: number) => 0.3 + i * 0.95
  const seen = (i: number) => come(time, at(i), 0.5)
  const flows = (from: number, to: number, i: number) => stream([from, y], [to, y], 11, { color: c.p0, seed: i * 4, gone: 1 - go(time, at(i) - 0.5, 0.6) })
  number('3000', 76, y - 14, { step: 2.6, alpha: seen(0) })
  flows(132, 176, 1)
  cart('nextdotjs', 212, y + 24, { on: seen(1), alpha: 0.2 + seen(1) * 0.8 })
  flows(248, 292, 2)
  plate(298, y - 24, 128, 48, c.well, seen(2), 8)
  say('~/code/shop', 362, y, { color: c.ink, mono: true, alpha: seen(2) })
  flows(434, 484, 3)
  plate(494, y - 11, 3, 22, c.p0, seen(3), 1)
  say('shop', 506, y, { color: c.ink, size: 17, left: true, alpha: seen(3) })
  for (const [i, [name, x]] of ([['Port', 76], ['Program', 212], ['Folder', 362], ['Project', 518]] as const).entries()) say(t(name), x, 140, { color: c.low, alpha: seen(i) })
})

/** The same memory twice: as a number, and as how thick the band is. Then the thick one stops, and that much comes back. */
const memory = film(5.4, (time) => {
  const off = 2.9
  const [left, right] = [180, 424]
  const grow = come(time, 0.2, 0.9)
  const back = go(time, off, 0.7)
  const [big, mid, tiny] = [60 * grow * (1 - back), 26 * grow, 5 * grow]
  const all = big + mid + tiny
  const top = H / 2 - all / 2
  const bar = (x: number, y: number, tall: number, color: string) => plate(x - 1.5, y - Math.max(3, tall) / 2, 3, Math.max(3, tall), color, 1, 1.5)
  stream([left + 6, top + big / 2], [right - 6, 48], big, { color: c.p0, seed: 5 })
  stream([left + 6, top + big + mid / 2], [right - 6, 112], mid, { color: c.p1, seed: 11 })
  stream([left + 6, top + big + mid + tiny / 2], [right - 6, 156], tiny, { color: c.p2, seed: 23 })
  bar(left, H / 2, all, c.ink)
  number(`${Math.round((412 * (1 - back) + 180 + 38) * grow)}`, left - 72, H / 2 - 15, { step: 2.9 })
  say('MB', left - 72, H / 2 + 28, { color: c.low })
  say(t('{size} back', { size: '412 MB' }), left - 72, H / 2 - 36, { color: c.ok, size: 13.5, alpha: come(time, off + 0.8) })
  for (const [name, mb, y, tall, color] of [['shop-web', 412, 48, big, back === 1 ? c.low : c.p0], ['my-blog', 180, 112, mid, c.p1], ['shop-cache', 38, 156, tiny, c.p2]] as const) {
    const gone = mb === 412 ? back : 0
    bar(right, y, tall, color)
    say(name, right + 14, y - 8, { color: c.ink, size: 13.5, left: true, alpha: 1 - gone * 0.5 })
    say(gone > 0.5 ? t('stopped') : `${mb} MB`, right + 14, y + 9, { color: c.low, left: true })
  }
})

/** Up from the folder of the program to the one with .git. That is the project, and it can have another name here. */
const names = film(6, (time) => {
  const stairs = [[40, 132], [130, 92], [220, 52]]
  const way = go(time, 0.5, 1.5)
  const [found, named] = [1.9, 3.3]
  for (const [i, [x, y]] of stairs.entries()) {
    const lit = come(way, i * 0.5 - 0.1, 0.2)
    plate(x, y, 130, 28, c.well, 1)
    plate(x, y, 130, 28, c.key, lit * (i === 2 ? 1 : 0.5))
    say(['web', 'apps', 'shop'][i], x + 12, y + 14, { color: lit ? c.ink : c.mid, mono: true, left: true })
  }
  say('.git', 305, 66, { color: c.ink, mono: true, left: true, alpha: 0.35 + come(time, found) * 0.65 })
  plastic('nextdotjs', 62, 132 - 23 * 1.4, 1.4)
  // The way up, along the edges of the stairs.
  const turns = [[84, 126], [122, 126], [122, 86], [212, 86], [212, 46], [330, 46]]
  let far = way * 326
  pen.fillStyle = c.p0
  turns.slice(1).forEach(([x, y], i) => {
    const [xa, ya] = turns[i]
    const long = Math.abs(x - xa) + Math.abs(y - ya)
    for (let d = 4; d < long - 2 && d < far; d += 8) {
      const up = y < ya
      pen.fillRect(up ? x - 2.5 : xa + d - 2.5, up ? ya - d : y, 5, 1.6)
    }
    far -= long
  })
  stream([356, 66], [398, 66], 11, { color: c.p0, seed: 2, gone: 1 - go(time, found, 0.5) })
  const seen = come(time, found + 0.4)
  const name = "Ann's shop".slice(0, Math.ceil(part(time, named, 0.9) * 10))
  plate(408, 55, 3, 22, c.p0, seen, 1)
  const wide = say(time < named ? 'shop' : name, 420, 66, { color: c.ink, size: 17, left: true, alpha: seen })
  plate(422 + wide, 57, 1.5, 18, c.mid, part(time, named - 0.4, 0.1) * (1 - part(time, named + 1.1, 0.2)), 0)
  say(t('only in HeldBy'), 420, 92, { color: c.low, left: true, alpha: come(time, named + 1.1) })
})

/** Two keys are held, a third is pressed, and the small screen is there, over any app. */
const keys = film(4, (time) => {
  const open = come(time, 1.55, 0.45)
  const caps = MAC ? [...spoken('Ctrl+Alt+P', true)] : ['Ctrl', 'Alt', 'P']
  caps.forEach((cap, i) => {
    const down = come(time, [0.4, 0.75, 1.35][i], 0.16) - come(time, 2.5, 0.3)
    const x = 44 + i * 62
    plate(x, 65, 54, 50, c.well, 1, 8)
    plate(x, 61 + down * 4, 54, 48, c.key, 1, 8)
    plate(x, 61 + down * 4, 54, 48, c.key2, down, 8)
    say(cap, x + 27, 86 + down * 4, { color: c.ink, size: MAC ? 17 : 13.5 })
  })
  say(t('from any app'), 133, 140, { color: c.low })
  plate(276, 38, 270, 130, c.well, 1, 8)
  for (let i = 0; i < 9; i++) line(292, 54 + i * 12, 236, i + 3, 0.5 - open * 0.25, c.slot)
  if (!open) return
  const [x, y] = [342, 44 - (1 - open) * 10]
  plate(x - 1, y - 1, 140, 120, c.screen, open, 9)
  plate(x, y, 138, 118, c.key, open, 8)
  plate(x + 6, y + 6, 126, 42, c.screen, open)
  number('3000', x + 16, y + 16, { step: 2, left: true, alpha: open })
  for (const [i, name] of ['nextdotjs', 'redis', 'postgresql'].entries()) {
    const at = y + 62 + i * 20
    plastic(name, x + 16, at - 7, 0.62, 1, open)
    line(x + 30, at - 1, 62, [14, 45, 11][i], open, c.mid)
    toggle(x + 103, at, 1, open)
  }
})

/** One of three leaves its slot. The browser that looks at it, and its neighbours, keep their light. */
const stop = film(4.4, (time) => {
  const [floor, press] = [110, 1.15]
  const off = press + 0.12
  const [chrome, web, api, db] = [95, 228, 361, 494]
  stream([chrome + 32, floor - 22], [web - 32, floor - 22], 13, { seed: 3, gone: come(time, off, 0.45) })
  cart('googlechrome', chrome, floor, { glow: c.mid })
  cart('nextdotjs', web, floor, { up: +(time > off) && spring(time, off), on: 1 - part(time, off, 0.18) })
  cart('shop-api', api, floor)
  cart('postgresql', db, floor)
  say('Chrome', chrome, floor + 34, { size: 13.5 })
  say(t('still open'), chrome, floor + 57, { color: c.low, alpha: come(time, off + 1) })
  tag('3000', 'shop-web', web, floor, time, off)
  tag('8080', 'shop-api', api, floor)
  tag('5432', 'shop-db', db, floor)
  button(t('Stop {name}', { name: '3000' }), web, 18, time, press)
})

/** Asked first. It gets ten seconds, and only then there is a button that ends it at once. */
const force = film(6.4, (time) => {
  const [ask, waits, end] = [0.7, 1.3, 4.7]
  const [x, floor] = [468, 112]
  const off = end + 0.12
  button(t('Stop anyway'), 40, 32, time, ask, { left: true })
  const told = say(t('asks it to close'), 168, 32, { size: 13.5, left: true, alpha: come(time, ask + 0.2) })
  const asked = go(time, ask + 0.2, 0.3) * (1 - go(time, ask + 0.9, 0.4))
  stream([180 + told, 34], [x - 36, floor - 26], 9, { alpha: asked, seed: 9, run: flow * 2.4 })
  for (let i = 0; i < 10; i++) {
    plate(40 + i * 30, 80, 24, 5, c.well, 1, 2)
    plate(40 + i * 30, 80, 24 * part(time, waits + i * 0.24, 0.24), 5, c.ink, 1, 2)
  }
  say(t('still runs after 10 seconds'), 40, 101, { left: true, color: c.low, alpha: come(time, waits + 2.4) })
  const ready = come(time, waits + 2.5)
  button(t('Force close'), 40, 146, time, end, { left: true, alpha: ready })
  say(t('ends it at once'), 168, 146, { size: 13.5, left: true, alpha: come(time, end + 0.2) })
  const nudge = Math.sin(part(time, ask + 0.6, 0.5) * Math.PI) * 0.14
  cart('postgresql', x, floor, { up: time > off ? spring(time, off) : nudge, on: 1 - part(time, off, 0.1) })
  dust(x - 22, floor - 60, 44, 40, part(time, off, 1))
  say('shop-db', x, floor + 32, { color: c.ink, size: 13.5 })
  say(t('stopped'), x, floor + 51, { color: c.low, alpha: come(time, off + 0.5) })
})

/** Many containers stand on one Docker. One of them goes, Docker and the others stay. */
const docker = film(4.4, (time) => {
  const [floor, flip] = [92, 1.3]
  plate(40, floor - 1, 510, 32, c.well, 1, 8)
  plastic('docker', 66, floor + 4, 1)
  say('Docker', 84, floor + 15, { color: c.ink, size: 13.5, left: true })
  stream([140, floor + 21], [540, floor + 21], 8, { color: c.p0, seed: 6 })
  for (const [i, [name, icon]] of ([['db', 'postgresql'], ['cache', 'redis'], ['mail', 'mail'], ['search', 'search']] as const).entries()) {
    const x = 200 + i * 98
    const off = i === 1 ? flip + 0.12 : Infinity
    const on = 1 - part(time, off, 0.18)
    plate(x - 26, floor - 1, 52, 4, '#000', 1, 1)
    cart(icon, x, floor, { bare: true, up: on < 1 ? spring(time, off) : 0, on })
    toggle(x - 13.5, 142, 1 - go(time, i === 1 ? flip : Infinity, 0.2))
    say(name, x, 166, { color: on ? c.ink : c.low, size: 13.5 })
  }
})

/** It is held in its slot, so nothing can take it out. In the list it has no switch. */
const locked = film(4.2, (time) => {
  const [x, floor, size] = [150, 130, 4]
  const shut = go(time, 0.5, 0.5)
  // It is pulled twice, and comes as far as the bolts let it.
  const pull = Math.sin(part(time, 1.4, 0.5) * Math.PI) + Math.sin(part(time, 2, 0.5) * Math.PI)
  cart('airplay', x, floor, { size, up: pull * 0.12, glow: c.mid })
  for (const side of [-1, 1]) {
    plate(x + side * 74 - 5, floor - 66, 10, 71, c.key, 1, 3)
    const reach = 18 + shut * 19
    plate(side < 0 ? x - 74 : x + 74 - reach, floor - 62, reach, 11, c.slot, 1, 3)
  }
  for (const [i, [port, name]] of ([['3000', 'shop-web'], ['5000', 'AirPlay']] as const).entries()) {
    const y = 72 + i * 44
    plate(290, y - 18, 260, 36, i ? c.key : c.well)
    number(port, 304, y - 8, { step: 1.5, left: true })
    say(name, 372, y, { color: c.ink, size: 13.5, left: true })
    if (!i) toggle(511, y, 1)
  }
  say(t('part of the system, so no switch'), 304, 152, { left: true, alpha: come(time, 2.6) })
})

/** Something pushes it back in, until that one is told to stop. */
const back = film(6.4, (time) => {
  const [floor, brew, x] = [110, 180, 410]
  const [first, again, tell] = [0.95, 2.1, 3.7]
  const ended = tell + 1.2
  const off = ended + 0.25
  const up = time < first ? 0 : time < again ? spring(time, first) : time < off ? drop(time, again) : spring(time, off)
  const on = time < again + 0.24 ? 1 - part(time, first, 0.15) : 1 - part(time, off, 0.15)
  const pushes = go(time, again - 0.5, 0.35) * (1 - go(time, again + 0.6, 0.5))
  stream([brew + 32, floor - 22], [x - 32, floor - 22 - up * 14], 13, { alpha: pushes, seed: 7, run: flow * 2.4 })
  cart('homebrew', brew, floor, { up: +(time > ended) && spring(time, ended), on: 1 - part(time, ended, 0.18), glow: c.mid })
  cart('redis', x, floor, { up, on, glow: c.p1 })
  say('brew services', brew, floor + 33, { color: c.ink, size: 13.5 })
  const over = come(time, ended + 0.3)
  say(t('opens it again'), brew, floor + 52, { color: c.low, alpha: come(time, again - 0.4) * (1 - part(time, ended, 0.3)) })
  say(t('stopped'), brew, floor + 52, { color: c.low, alpha: over })
  tag('6379', 'redis', x, floor, time, off)
  button(t('Stop anyway'), x, 18, time, first - 0.12, { alpha: 1 - part(time, tell - 0.6, 0.3) })
  const typed = come(time, tell - 0.2, 0.3)
  plate(196, 4, 198, 28, c.well, typed)
  const command = 'brew services stop redis'
  say(command.slice(0, Math.ceil(part(time, tell, 1) * command.length)), 209, 18, { color: c.ink, mono: true, left: true, alpha: typed })
})

/** What it needs to start comes out of memory, and nowhere else is it kept. */
const again = film(5.8, (time) => {
  const [flip, lands, quit] = [0.9, 2.1, 3.6]
  const [x, floor] = [440, 110]
  const gone = part(time, quit, 0.8)
  plate(44, 30, 232, 92, c.well, 1, 8)
  for (const [i, name] of ['DATABASE_URL', 'API_KEY', 'PORT'].entries()) {
    say(name, 60, 52 + i * 24, { mono: true, left: true, alpha: 1 - go(gone, 0, 0.6) })
    for (let k = 0; k < [10, 8, 3][i]; k++) plate(166 + k * 9, 49.5 + i * 24, 5, 5, c.p0, 1 - go(gone, 0, 0.3), 1)
  }
  dust(60, 40, 200, 60, gone, c.p0)
  const given = go(time, flip + 0.2, 0.5) * (1 - go(time, lands + 0.5, 0.5))
  stream([280, 76], [x - 34, floor - 26], 15, { color: c.p0, seed: 4, alpha: given, run: flow * 2 })
  cart('nextdotjs', x, floor, { up: drop(time, lands), on: part(time, lands + 0.2, 0.2) })
  toggle(x + 42, floor - 24, go(time, flip, 0.2), 1 - part(time, quit, 0.4))
  number('3000', x, floor + 25, { alpha: 0.35 + part(time, lands + 0.2, 0.2) * 0.65 })
  say('shop-web', x, floor + 57, { color: c.low })
  say(t('in memory only'), 60, 140, { color: c.ink, size: 13.5, left: true })
  say(t('gone when HeldBy quits'), 60, 160, { color: c.low, left: true, alpha: come(time, quit + 0.3) })
})

/** What it prints goes into a file. At 5 MB the file is emptied, and starts again. */
const log = film(5.8, (time) => {
  const [full, floor] = [3.2, 104]
  const [first, next] = [part(time, 0.3, full - 0.7), part(time, full + 0.7, 1.6) * 0.25]
  const fill = time < full ? first : next
  cart('nextdotjs', 84, floor)
  say('shop-web', 84, floor + 33, { color: c.ink, size: 13.5 })
  stream([118, floor - 24], [234, 78], 15, { color: c.p0, seed: 8 })
  plate(240, 14, 168, 126, c.well, 1, 8)
  for (let i = 0; i < 12; i++) line(254, 126 - i * 9, 144, i + 40, part(fill * 12, i, 0.6), c.mid)
  dust(254, 30, 140, 96, part(time, full, 0.9), c.mid)
  say('rerun-3000.log', 324, 158, { color: c.ink, mono: true })
  const size = number(`${Math.floor(fill * 5 + 0.01)}`, 432, 46, { step: 3.4, left: true })
  say('MB', 440 + size, 76, { color: c.low, left: true })
  say(t('emptied at 5 MB'), 432, 106, { size: 13.5, left: true, alpha: come(time, full + 0.3) })
})

/** HeldBy goes, with its list. What runs does not need it. */
const quit = film(4.8, (time) => {
  const press = 1.3
  const gone = go(time, press + 0.25, 0.6)
  pen.strokeStyle = c.key
  pen.lineWidth = 1.5
  pen.beginPath()
  pen.roundRect(40, 6, 236, 168, 8)
  pen.stroke()
  plate(40, 6, 236, 168, c.key, 0.6 * (1 - gone), 8)
  say(t('HeldBy has quit'), 158, 90, { size: 13.5, alpha: come(time, press + 0.9) })
  for (const [i, [name, icon, port]] of ([['shop-web', 'nextdotjs', '3000'], ['shop-cache', 'redis', '6379'], ['shop-db', 'postgresql', '5432']] as const).entries()) {
    const [y, on] = [28 + i * 40, i < 2 ? 1 : 0]
    plate(48, y - 16, 220, 33, c.screen, 0.7 * (1 - gone))
    number(port, 60, y - 8, { step: 1.4, left: true, alpha: (on ? 1 : 0.4) * (1 - gone) })
    say(name, 122, y, { color: on ? c.ink : c.low, size: 13.5, left: true, alpha: 1 - gone })
    toggle(232, y, on, 1 - gone)
    const at = 34 + i * 54
    stream([280, y], [350, at], 9, { color: on ? c.p0 : c.low, seed: i + 2, alpha: on, gone })
    plastic(icon, 378, at - 20, 1.75, on, on || 1 - gone)
    if (!on) dust(360, at - 18, 36, 30, part(time, press + 0.25, 0.9), c.mid)
    say(name, 410, at - 8, { color: on ? c.ink : c.low, size: 13.5, left: true })
    say(t(on ? 'keeps running' : 'gone from the list'), 410, at + 10, { color: c.low, left: true, alpha: come(time, press + 0.9) })
    if (!on) say(t('stopped'), 410, at + 10, { color: c.low, left: true, alpha: 1 - part(time, press + 0.25, 0.4) })
  }
  button(t('Quit HeldBy'), 158, 152, time, press, { alpha: 1 - go(time, press + 0.5, 0.5) })
})

/** All are free, but over some of them Windows holds a lid. */
const free = film(5.4, (time) => {
  const floor = 92
  const at = (i: number) => 70 + i * 90
  const [hit, goes, lands] = [0.9, 2.3, 3.3]
  const used = part(time, lands + 0.2, 0.2)
  for (let i = 0; i < 6; i++) {
    plate(at(i) - 29, floor - 2, 58, 7, c.well, 1, 3)
    plate(at(i) - 25, floor + 1, 50, 2, '#000', 1, 1)
    say(`${8080 + i}`, at(i), floor + 27, { color: c.ink, size: 13.5 })
    say(t('Free'), at(i), floor + 45, { color: c.ok, alpha: i === 4 ? 1 - used : 1 })
  }
  say('shop-web', at(4), floor + 45, { color: c.low, alpha: used })
  light(at(4), floor + 9, used, c.p0)
  plate(at(1) - 36, floor - 8, 252, 11, c.slot, 1, 3)
  pen.fillStyle = c.screen
  for (let i = 0; i < 27; i++) pen.fillRect(at(1) - 31 + i * 9, floor - 3.5, 5, 1.6)
  // Down onto the lid, a bounce, and over to one without it.
  const over = go(time, goes, 0.8)
  const bounce = Math.abs(Math.sin(part(time, hit + 0.24, 0.9) * Math.PI * 2)) * (1 - part(time, hit + 0.24, 0.9)) * 0.45
  const up = time < hit + 0.24 ? 0.55 + drop(time, hit) * 0.9 : time < lands ? 0.55 + bounce + Math.sin(over * Math.PI) * 0.35 + over * 0.4 : 0.95 * drop(time, lands)
  const x = at(1) + (at(4) - at(1)) * over
  cart('nextdotjs', x, floor, { bare: true, up, on: 0.45 + used * 0.55 })
  plate(at(4) - 25, floor + 1, 50, 2, '#000', 1, 1)
  const said = come(time, hit + 0.5)
  plate(at(1) - 36, floor + 58, 252, 1.5, c.slot, said, 0)
  say(t('kept by Windows'), at(2), floor + 73, { color: c.ink, size: 13.5, alpha: said })
})

/** The way to the folder is open after an answer, not before. */
const folders = film(4.6, (time) => {
  const [asks, press] = [0.9, 2.3]
  const y = 90
  const open = press + 0.3
  const read = go(time, open + 0.3, 0.6)
  cart('HeldBy', 76, y + 24, { glow: c.mid })
  say('HeldBy', 76, y + 57, { color: c.ink, size: 13.5 })
  stream([108, y], [166, y], 11, { seed: 3, gone: 1 - go(time, 0.3, 0.5) })
  const seen = come(time, asks)
  plate(172, 36, 246, 108, c.key, 0.7 * seen, 8)
  say('macOS', 190, 54, { color: c.low, left: true, alpha: seen })
  say(t('HeldBy wants to read Documents'), 190, 78, { color: c.ink, size: 13.5, left: true, alpha: seen })
  const wide = button(t("Don't allow"), 190, 120, 0, Infinity, { left: true, quiet: true, alpha: seen })
  const yes = button(t('Allow'), 198 + wide, 120, time, press, { left: true, quiet: true, alpha: seen })
  tick(198 + wide + yes + 12, 120, c.ink, come(time, open))
  stream([424, y], [456, y], 11, { seed: 5, gone: 1 - go(time, open, 0.4) })
  plate(462, 50, 110, 80, c.well, 1, 8)
  plate(462, 42, 44, 16, c.well, 1, 5)
  for (let i = 0; i < 4; i++) line(476, 70 + i * 14, 84, i + 60, 0.25 + part(read, i * 0.2, 0.4) * 0.75, read ? c.ink : c.low)
  say('Documents', 517, y + 57, { color: c.ink, size: 13.5 })
})

/** Four small files stand in a tray, and that is all. */
const files = film(4.2, (time) => {
  const floor = 136
  const [wide, tall] = [122, 104]
  for (const [i, name] of ['settings.json', 'names.json', 'icon.png', 'tray.png'].entries()) {
    const at = 0.3 + i * 0.45
    const down = 1 - come(time, at, 0.5)
    const [x, y] = [36 + i * 132, floor - tall + 8 - down * 24]
    const seen = come(time, at, 0.3)
    plate(x, y, wide, floor + 4 - y, c.key, 0.8 * seen)
    say(name, x + 12, y + 18, { color: c.ink, mono: true, left: true, alpha: seen })
    const middle = y + 62
    if (i === 0)
      for (const row of [0, 1]) {
        line(x + 12, middle - 11 + row * 22, 56, 11 + row * 3, seen, c.low)
        toggle(x + 82, middle - 10 + row * 22, +!row, seen)
      }
    if (i === 1) {
      say('shop', x + 12, middle - 10, { color: c.low, size: 13.5, left: true, alpha: seen })
      say("Ann's shop", x + 12, middle + 12, { color: c.ink, size: 13.5, left: true, alpha: seen })
    }
    if (i === 2) plastic('HeldBy', x + wide / 2, middle - 24, 2, 1, seen)
    if (i === 3) plastic('HeldBy', x + wide / 2, middle - 12, 1, 1, seen)
  }
  plate(26, floor, 538, 10, c.well, 1, 4)
  plate(30, floor + 2, 530, 2, '#000', 1, 1)
  say(t('all on this computer'), W / 2, 164, { size: 13.5, alpha: come(time, 2.3) })
})

/** Everything stays inside, but for one question. */
const net = film(5, (time) => {
  const floor = 104
  const asks = 1.5
  pen.strokeStyle = c.slot
  pen.lineWidth = 1.5
  pen.beginPath()
  pen.roundRect(24, 10, 376, 160, 8)
  pen.stroke()
  say(t('this computer'), 40, 28, { left: true })
  const [web, db, own, hub] = [80, 196, 330, 510]
  stream([web + 30, floor - 22], [db - 30, floor - 22], 13, { color: c.p0, seed: 2 })
  cart('nextdotjs', web, floor)
  cart('postgresql', db, floor)
  cart('HeldBy', own, floor, { glow: c.mid })
  const out = go(time, asks, 0.8)
  // The one way out.
  plate(396, floor - 32, 8, 20, c.screen, go(time, asks - 0.3, 0.3), 0)
  stream([own + 30, floor - 22], [hub - 30, floor - 22], 6, { color: c.ink, seed: 5, gone: 1 - out })
  cart('github', hub, floor, { glow: c.mid, on: 0.3 + out * 0.7 })
  for (const [name, x] of [['shop-web', web], ['shop-db', db], ['HeldBy', own], ['GitHub', hub]] as const) say(name, x, floor + 34, { color: c.ink, size: 13.5 })
  say(t('Is there a new version?'), 495, floor + 55, { alpha: come(time, asks + 0.6) })
})

/** It comes, is checked at the gate, and takes the place of the old one. */
const update = film(6.4, (time) => {
  const [press, leaves, lands] = [0.7, 2.2, 5]
  const floor = 112
  const [from, gate, to] = [100, 290, 480]
  const here = part(time, press + 0.4, 1.1)
  const way = go(time, leaves, 0.8) * 0.5 + go(time, leaves + 1.8, 0.9) * 0.5
  const x = from + (to - from) * way
  const signed = come(time, leaves + 1.35)
  const off = leaves + 1.8
  const lifted = smooth(part(way, 0.6, 0.3))
  stream([50, floor + 8], [428, floor + 8], 6, { seed: 4, alpha: 0.8 })
  const seated = part(time, lands + 0.2, 0.2)
  cart('HeldBy', to, floor, { up: +(time > off) && spring(time, off), on: 1 - part(time, off, 0.18), alpha: 1 - go(time, off + 0.3, 0.4), glow: c.mid })
  light(to, floor + 10, seated, c.mid)
  // It grows from below, as far as it has been downloaded.
  const high = 23 * SIZE
  const top = time < lands ? floor + 2 - high - lifted * 32 : floor + 5 - high - drop(time, lands) * 35
  pen.save()
  pen.beginPath()
  pen.rect(0, top + high * (1 - here), W, floor + 2 - top - high * (1 - here))
  pen.clip()
  plastic('HeldBy', x, top, SIZE, 1)
  pen.restore()
  plate(gate - 34, 38, 5, floor - 32, c.key, 1, 2)
  plate(gate + 29, 38, 5, floor - 32, c.key, 1, 2)
  plate(gate - 34, 34, 68, 7, signed ? c.slot : c.key, 1, 3)
  const scan = part(time, leaves + 0.7, 0.7)
  if (scan > 0 && scan < 1) for (let i = 0; i < 7; i++) plate(gate - 26 + i * 8, 46 + smooth(scan) * 60, 5, 1.6, c.ink, Math.sin(scan * Math.PI), 0)
  button(t('Update'), from, 24, time, press)
  say(t('downloaded'), from, 148, { size: 13.5, color: c.ink, alpha: come(time, press + 1.5) })
  const wide = say(t('signed by HeldBy'), gate + 8, 148, { size: 13.5, color: c.ok, alpha: signed })
  tick(gate - wide / 2 - 4, 148, c.ok, signed)
  number(time < lands ? '0.1.0' : '0.2.0', to, 139, { color: c.ink, alpha: time < lands ? 1 - part(time, off, 0.4) : seated })
})

/** One for every topic of help.ts, by its id. */
export const films: Record<string, Film> = { start, owner, memory, names, keys, stop, force, docker, locked, back, again, log, quit, free, folders, files, net, update }
