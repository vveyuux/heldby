import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { LOGOS, PLATES, COLOURS, mark, svg } from './logo.ts'

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8')

test('nine logos in every colour, and none has a hole', () => {
  assert.deepEqual([LOGOS, PLATES], [['Loose', 'Grip', 'Lift'], ['night', 'paper', 'tone']])
  const all = new Set()
  for (const tint of Object.keys(COLOURS))
    for (const plate of PLATES)
      for (const logo of LOGOS) {
        const one = svg(logo, plate, tint)
        assert.match(one, /^<svg [^>]*viewBox="0 0 128 128"[^]*<\/svg>$/)
        assert.doesNotMatch(one, /undefined|null|NaN|var\(|currentColor/, `${logo} ${plate} ${tint}`)
        all.add(one)
      }
  assert.equal(all.size, 9 * 6)
})

test('the colours are those of the app', () => {
  const css = read('app.css')
  const names = [...read('look.svelte.ts').match(/TINTS = \[(.*)\]/)[1].matchAll(/'(\w+)'/g)].map((m) => m[1])
  assert.deepEqual(Object.keys(COLOURS), names)
  for (const [name, [tint, on]] of Object.entries(COLOURS)) {
    if (name === 'Mono') continue // greys of its own, the same by day and by night
    const rule = css.slice(css.indexOf(`[data-tint='${name}']`)).split('}')[0]
    assert.deepEqual([rule.includes(`--tint: ${tint};`), rule.includes(`--ongo: ${on};`)], [true, true], name)
  }
})

test('the mark has no colour of its own', () => {
  for (const logo of LOGOS) {
    const one = mark(logo)
    assert.doesNotMatch(one, /#|undefined|rgb|oklch|gradient/, logo)
    assert.match(one, /currentColor/)
  }
})
