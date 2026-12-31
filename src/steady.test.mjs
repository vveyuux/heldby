import assert from 'node:assert/strict'
import { test } from 'node:test'
import { moved, ok, shifted } from './steady.ts'

test('a click right after its row moved does not count', () => {
  moved(['a'], 5000)
  assert.equal(ok('a', 1, 5999), false)
  assert.equal(ok('a', 1, 6000), true)
  assert.equal(ok('b', 1, 5001), true)
})

test('the keyboard always counts, the second click of a double click never', () => {
  moved(['a'], 9000)
  assert.equal(ok('a', 0, 9001), true)
  assert.equal(ok('a', 2, 99999), false)
  assert.equal(ok('b', 3, 99999), false)
})

test('only what came or moved away from under the pointer is named', () => {
  const at = (...ids) => ids.map((id, i) => ({ id, y: i * 39 }))
  const before = at('a', 'b', 'c')
  assert.deepEqual(shifted(before, before.map((s) => ({ ...s, y: s.y + 5 }))), [])
  assert.deepEqual(shifted(before, at('a', 'b', 'c', 'new')), ['new'])
  assert.deepEqual(shifted(before, at('new', 'a', 'b', 'c')), ['new', 'a', 'b', 'c'])
  assert.deepEqual(shifted([{ id: 'all:a,b', y: 9 }], [{ id: 'all:a,b,c', y: 9 }]), ['all:a,b,c'])
})
