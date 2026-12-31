import assert from 'node:assert/strict'
import { test } from 'node:test'
import { rgb, tones } from './tones.ts'
import { grid, slice } from './ticks.ts'

const spread = (color) => Math.max(...rgb(color)) - Math.min(...rgb(color))

test('a black brand and no brand are the same grey', () => {
  const { base } = tones('000000')
  assert.ok(spread(base) < 0.03, base)
  assert.ok(Math.min(...rgb(base)) > 0.05, base)
  assert.deepEqual(tones(''), tones('000000'))
})

test('a light brand gets dark ink', () => {
  assert.equal(tones('FFFFFF').ink, true)
  assert.equal(tones('61DAFB').on, '#14150f')
  assert.equal(tones('4169E1').on, '#fff')
})

test('a blue brand glows blue, also with a hue below zero', () => {
  const glow = tones('4169E1').glow
  assert.match(glow, /-/)
  const [r, g, b] = rgb(glow)
  assert.ok(b > r && b > g, glow)
})

const size = { width: 20, height: 20, stepX: 5, stepY: 10, tickWidth: 3, tickHeight: 8, pad: 1, logoWidth: 18, logoHeight: 18 }

test('the grid sits in the middle', () => {
  const g = grid(size)
  assert.deepEqual([g.columns, g.rows], [4, 2])
  assert.equal(g.left, (20 - (4 * 5 - 2)) / 2)
  assert.equal(g.top, (20 - (2 * 10 - 2)) / 2)
})

test('a tick keeps the edge of the shape, and a trace of it is no tick', () => {
  const g = grid(size)
  const wide = g.width * 4
  const pixels = new Uint8ClampedArray(wide * g.height * 4 * 4)
  const fill = (from, to) => {
    for (let y = from; y < to; y++) for (let x = 0; x < wide / 2; x++) pixels[(y * wide + x) * 4 + 3] = 255
  }
  const second = (g.top + g.stepY) * 4
  fill(g.top * 4 + 8, second - 8) // the first row, without its top 2 px
  fill(second, second + 2) // only half a px of the second row
  const found = slice(pixels, g)
  assert.deepEqual(found, [
    { c: 0, r: 0, a: 2, b: 8 },
    { c: 1, r: 0, a: 2, b: 8 },
  ])
})
