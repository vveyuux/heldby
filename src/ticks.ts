import { box, type Icon } from './tones.ts'

export type Grid = {
  width: number
  height: number
  stepX: number
  stepY: number
  tickWidth: number
  tickHeight: number
  logoWidth: number
  logoHeight: number
  columns: number
  rows: number
  left: number
  top: number
}
/** Column, row, and the top and bottom of the tick inside its place. */
export type Tick = { c: number; r: number; a: number; b: number }

/** Canvas pixels per unit of the grid. */
const FINE = 4
/** The shape is measured on a square of this size. */
const ROUGH = 320

/** As many ticks as fit inside `pad`, in the middle. The logo gets `logoWidth` by `logoHeight`. */
export function grid({ pad, ...g }: Omit<Grid, 'columns' | 'rows' | 'left' | 'top'> & { pad: number }): Grid {
  const gapX = g.stepX - g.tickWidth
  const gapY = g.stepY - g.tickHeight
  const columns = Math.floor((g.width - 2 * pad + gapX) / g.stepX)
  const rows = Math.floor((g.height - 2 * pad + gapY) / g.stepY)
  return {
    ...g,
    columns,
    rows,
    left: (g.width - (columns * g.stepX - gapX)) / 2,
    top: (g.height - (rows * g.stepY - gapY)) / 2,
  }
}

/** Cuts a picture of the whole grid into ticks. Every tick keeps the edge of the shape. */
export function slice(pixels: Uint8ClampedArray, g: Grid): Tick[] {
  const ticks: Tick[] = []
  const wide = Math.max(2, Math.round(g.tickWidth * FINE))
  const high = Math.round(g.tickHeight * FINE)
  for (let r = 0; r < g.rows; r++)
    for (let c = 0; c < g.columns; c++) {
      const left = Math.floor((g.left + c * g.stepX) * FINE)
      const top = Math.floor((g.top + r * g.stepY) * FINE)
      let first = -1
      let end = 0
      let lines = 0
      for (let y = 0; y < high; y++) {
        let alpha = 0
        for (let x = 0; x < wide; x++) alpha += pixels[((top + y) * g.width * FINE + left + x) * 4 + 3]
        if (alpha <= wide * 120) continue
        if (first < 0) first = y
        end = y + 1
        lines++
      }
      if (lines > 2) ticks.push({ c, r, a: first / FINE, b: end / FINE })
    }
  return ticks
}

export function context(width: number, height: number) {
  const canvas = Object.assign(document.createElement('canvas'), { width, height })
  return canvas.getContext('2d', { willReadFrequently: true })!
}

/** The picture, or nothing when it cannot be read. */
export function load(url: string): Promise<HTMLImageElement | null> {
  return new Promise((done) => {
    const image = new Image()
    image.onload = () => done(image)
    image.onerror = () => done(null)
    image.src = url
  })
}

/** `draw` puts the shape at 0, 0, not larger than ROUGH. It is drawn twice: to find its edges, and to fill the logo's place with it. */
function cut(draw: (to: CanvasRenderingContext2D) => void, g: Grid): Tick[] {
  const rough = context(ROUGH, ROUGH)
  draw(rough)
  const { data } = rough.getImageData(0, 0, ROUGH, ROUGH)
  let [left, top, right, bottom] = [ROUGH, ROUGH, 0, 0]
  for (let y = 0; y < ROUGH; y++)
    for (let x = 0; x < ROUGH; x++)
      if (data[(y * ROUGH + x) * 4 + 3] > 40) {
        left = Math.min(left, x)
        right = Math.max(right, x + 1)
        top = Math.min(top, y)
        bottom = Math.max(bottom, y + 1)
      }
  const width = Math.max(1, right - left)
  const height = Math.max(1, bottom - top)
  const scale = Math.min(g.logoWidth / width, g.logoHeight / height)
  const fine = context(g.width * FINE, g.height * FINE)
  fine.scale(FINE, FINE)
  fine.translate((g.width - width * scale) / 2 - left * scale, (g.height - height * scale) / 2 - top * scale)
  fine.scale(scale, scale)
  draw(fine)
  return slice(fine.getImageData(0, 0, g.width * FINE, g.height * FINE).data, g)
}

/** The logo in upright ticks, like the memory bar. An icon that cannot be read has none. */
export async function ticks(icon: Icon, g: Grid): Promise<Tick[]> {
  const [width, height] = box(icon)
  const scale = ROUGH / Math.max(width, height)
  const image = await load(
    'data:image/svg+xml,' +
      encodeURIComponent(
        `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${width * scale}" height="${height * scale}" viewBox="0 0 ${width} ${height}">${icon.b}</svg>`,
      ),
  )
  if (!image) return []
  return cut((to) => to.drawImage(image, 0, 0, width * scale, height * scale), g)
}

/** The first letter of a name, cut the same way. */
export async function letterTicks(letter: string, g: Grid): Promise<Tick[]> {
  // Alone and without its loop, as in Anuphan, a Thai ร reads as an S. The systems have a font with loops.
  const font = `500 ${ROUGH / 2}px 'Geist Variable', Tahoma, Thonburi, 'Noto Sans Thai Looped', Anuphan, sans-serif`
  await document.fonts.load(font, letter).catch(() => {})
  return cut((to) => {
    to.font = font
    to.textAlign = 'center'
    to.textBaseline = 'middle'
    to.fillText(letter, ROUGH / 2, ROUGH / 2)
  }, g)
}

/** Ticks would leave only the outline of these. */
export const isEmoji = (letter: string) => /\p{Extended_Pictographic}|\p{Regional_Indicator}/u.test(letter)

/** An emoji with its colours. */
export function letterPicture(letter: string): HTMLCanvasElement {
  const to = context(ROUGH, ROUGH)
  to.font = `${ROUGH * 0.8}px sans-serif`
  to.textAlign = 'center'
  to.textBaseline = 'middle'
  to.fillText(letter, ROUGH / 2, ROUGH / 2)
  return to.canvas
}
