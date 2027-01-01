import { context } from './ticks.ts'

/** Rows of ticks in a line of text, and how much wider than high one place is. */
export const ROWS = 11
export const WIDE = 1.5
/** How high the capitals are, in rows, and in parts of the size of Geist. */
const [HIGH, CAPITAL] = [9, 0.71]
const FINE = 8
export type Place = { x: number; y: number }

/** The places of a text in ticks, from left to right, so one word turns into the next without its ticks crossing.
 * Every letter begins and ends at the edge of a place, or its strokes would not be equally thick. */
export function spell(text: string): { places: Place[]; width: number } {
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
  return { places, width: Math.max(0, from - 1) * WIDE }
}
