import assert from 'node:assert/strict'
import { test } from 'node:test'
import { films, HUES } from './films.ts'
import { help } from './help.ts'
import { th } from './th.ts'

/** A pen that writes down what it is told. A letter in ticks is a full square. */
const pen = (told) =>
  new Proxy({ canvas: { width: 8, height: 8 } }, {
    get: (its, key) =>
      key in its ? its[key]
      : key === 'measureText' ? (text) => ({ width: text.length * 7, actualBoundingBoxLeft: 0, actualBoundingBoxRight: 60 })
      : key === 'getImageData' ? (x, y, w, h) => ({ data: new Uint8Array(w * h * 4).fill(255) })
      : (...given) => (told.push([key, ...given.filter((one) => typeof one !== 'object')]), { addColorStop() {} }),
    set: (its, key, value) => (told.push([key, typeof value === 'object' ? '' : value]), true),
  })
globalThis.Path2D = class {}
globalThis.document = { createElement: () => ({ getContext() { return Object.assign(pen([]), { canvas: this }) } }) }

const hues = Object.fromEntries(HUES.map((name) => [name, name]))
const drawn = (id, time, { h = 212, t = (text) => text } = {}) => {
  const told = []
  films[id].draw(pen(told), time, 596, h, hues, t)
  return told
}

test('every topic has a film, and every film a topic', () => {
  assert.deepEqual(Object.keys(films).sort(), help.en.map(({ id }) => id).sort())
})

test('a film is drawn from the time alone, and stays as it is at the end', () => {
  for (const [id, { lasts }] of Object.entries(films)) {
    assert.ok(lasts >= 2.5 && lasts <= 6.5, `${id} lasts ${lasts}`)
    const [middle, end] = [drawn(id, lasts / 2), drawn(id, lasts)]
    assert.notDeepEqual(middle, end, id)
    assert.deepEqual(drawn(id, lasts + 0.01), end, id)
    assert.deepEqual(drawn(id, lasts + 1000), end, id)
    assert.deepEqual(drawn(id, lasts / 2), middle, id)
  }
})

test('every word in a film has its Thai, and no number is broken', () => {
  for (const [id, { lasts }] of Object.entries(films))
    for (const h of [212, 180])
      for (let time = 0; time <= lasts; time += lasts / 40) {
        const told = drawn(id, time, { h, t: (text) => (assert.ok(text in th, `${id}: ${text}`), th[text]) })
        assert.ok(!told.flat().some((one) => Number.isNaN(one)), `${id} at ${time}`)
        for (const [, alpha] of told.filter(([key]) => key === 'globalAlpha')) assert.ok(alpha >= -1e-9 && alpha <= 1.0001, `${id} at ${time}: ${alpha}`)
      }
})
