import assert from 'node:assert/strict'
import { test } from 'node:test'
import { aside, digits, fresh, next, number, pick, scale, shelve } from './pick.ts'

const entry = (ports, name, o = {}) => ({
  id: `${ports}`,
  ports: [ports].flat(),
  name,
  group: 'apps',
  project: 'apps',
  kind: 'Project',
  face: { kind: 'Letter', is: name[0] },
  cmd: 'node server.js',
  dir: '',
  locked: null,
  state: 'Running',
  many: [],
  ...o,
})
const of = (folder, project = folder) => ({ group: `/Users/ann/code/${folder}`, project })
const ids = (entries) => entries.map((e) => e.id)

const four = [entry(3000, 'admin'), entry(8080, 'gateway'), entry(30001, 'docs'), entry([5432, 5433], 'postgres')]
const taken = [22, 3000, 5432, 5433, 8080, 30001]
const ask = (q, entries = four, known = taken) => {
  const { hits, free, pick: id } = pick(entries, known, q)
  return { hits: ids(hits), free, pick: id }
}

test('only apps are folded away, and no work', () => {
  const app = { kind: 'App', dev: false, db: false }
  assert.ok(aside(entry(44950, 'Figma', app)))
  for (const o of [{ id: 'docker:mail' }, { dev: true }, { db: true }, { kind: 'Project' }, { kind: 'System' }]) assert.ok(!aside(entry(1025, 'mailpit', { ...app, ...o })), JSON.stringify(o))
})

test('a number picks only the one row that holds exactly this port', () => {
  assert.deepEqual(ask('3000'), { hits: ['3000', '30001'], free: null, pick: '3000' })
  assert.deepEqual(ask('80'), { hits: ['8080'], free: null, pick: null })
  assert.deepEqual(ask('300'), { hits: ['3000', '30001'], free: null, pick: null })
  assert.equal(ask('5433').pick, '5432,5433')
  assert.equal(ask('3000', [...four, entry(3000, 'other', { id: 'other' })]).pick, null)
  assert.deepEqual(ask(''), { hits: ids(four), free: null, pick: null })
})

test('free is only said of a whole number that nobody holds, once that is known', () => {
  assert.equal(ask('3001').free, 3001)
  assert.equal(ask('9999').free, 9999)
  assert.equal(ask('9999', four, null).free, null)
  assert.deepEqual(ask('22'), { hits: [], free: null, pick: null })
  assert.equal(ask('81').free, 81)
  assert.equal(ask('80', four, [22]).free, null, 'the start of 8080')
  for (const q of ['70000', '0', '03001', '']) assert.deepEqual([ask(q).free, ask(q).pick], [null, null], q)
})

test('a number does not look at names, images or folders', () => {
  assert.deepEqual(ask('2048', [entry(5173, '2048-game', of('2048-game'))], [5173]), { hits: [], free: 2048, pick: null })
  assert.equal(ask('17', [entry(5432, 'shop-db', { cmd: 'postgres:17' })]).pick, null)
})

test('what cannot be stopped here is not picked', () => {
  for (const o of [{ locked: 'docker' }, { state: 'Stopped' }, { state: 'Starting' }, { state: 'Stopping' }]) {
    const rows = [entry(3000, 'landing', o)]
    assert.equal(ask('3000', rows, []).pick, null, JSON.stringify(o))
    assert.equal(ask('landing', rows, []).pick, null, JSON.stringify(o))
  }
  assert.equal(ask('3000', [entry(3000, 'landing', { state: 'Starting' })], []).free, null)
  assert.equal(ask('3000', [entry(3000, 'landing', { state: 'Stopped' })], []).free, 3000)
  const [old, now] = [entry([3000, 3001], 'landing', { state: 'Stopped' }), entry(3001, 'docs')]
  assert.equal(ask('3001', [old, now]).pick, '3001', 'a stopped row holds nothing')
})

const shop = [
  entry(3000, 'shop-web', { ...of('shop'), cmd: 'next dev' }),
  entry(5432, 'shop-db', { ...of('shop'), cmd: 'postgres:17' }),
  entry(6379, 'shop-cache', { ...of('shop'), cmd: 'redis:8' }),
  entry(8080, 'shop-api', { ...of('shop'), cmd: 'dotnet run' }),
  entry(5173, 'landing', { ...of('landing'), dir: '/Users/ann/code/rapid/landing' }),
]

test('a name picks the only row left, when every word starts a word of its names', () => {
  assert.equal(ask('landing', shop).pick, '5173')
  assert.equal(ask('LAND', shop).pick, '5173')
  assert.equal(ask('web', shop).pick, '3000')
  assert.deepEqual([ask('api', [shop[4]]).hits, ask('api', [shop[4]]).pick], [['5173'], null])
  assert.deepEqual([ask('redis', shop).hits, ask('redis', shop).pick], [['6379'], null])
  assert.deepEqual([ask('shop', shop).hits.length, ask('shop', shop).pick], [4, null])
  assert.equal(ask('anding', shop).pick, null)
  assert.equal(ask('nothing', shop).free, null)
  assert.equal(ask('apps', [entry(9000, 'Notes')]).pick, null, 'the apps are not a project')
})

test('words come in any order, and a name given by hand finds the same as its folder', () => {
  assert.deepEqual(ask('postgres shop', shop).hits, ['5432'])
  assert.deepEqual(ask('shop postgres', shop).hits, ['5432'])
  const named = [entry(4173, 'web', of('my-blog', 'Diary')), shop[4]]
  assert.equal(ask('diary', named).pick, '4173')
  assert.equal(ask('blog', named).pick, '4173')
  assert.equal(ask('shop', [entry(80, 'web', { group: 'compose:shop', project: 'Store' })]).pick, '80')
  assert.equal(ask('shop', [entry(80, 'web', { group: 'C:\\code\\shop', project: 'Store' })]).pick, '80')
})

test('the exact number is on top', () => {
  assert.deepEqual(ask('3000', [entry(30001, 'a'), entry(30002, 'b'), entry(3000, 'c')]).hits, ['3000', '30001', '30002'])
  assert.deepEqual(ask('300', [entry(30001, 'a'), entry(3000, 'b'), entry(300, 'c')]).hits, ['300', '30001', '3000'])
})

const claude = entry(52100, 'Claude Code', {
  id: 'claude',
  locked: 'group',
  many: Array.from({ length: 18 }, (_, i) => entry(52100 + i, 'Claude Code')),
})

test('a folded row is never picked, but one of its members is, by its port', () => {
  assert.deepEqual(ask('claude', [claude]), { hits: ['claude'], free: null, pick: null })
  assert.deepEqual(ask('52103', [claude]), { hits: ['claude'], free: null, pick: '52103' })
  assert.equal(ask('5210', [claude]).pick, null)
})

test('new data never picks a row, and lets go of one that is gone', () => {
  assert.equal(next('3000', null, four, true), '3000')
  assert.equal(next('3000', null, four, false), null)
  assert.equal(next('', '8080', four, false), '8080')
  assert.equal(next('3000', '3000', four.slice(1), false), null)
  assert.equal(next('', '52103', [claude], false), '52103')
  assert.equal(next('', 'claude', [claude], false), 'claude')
})

test('numbers typed on a Thai keyboard are numbers', () => {
  assert.equal(digits('-จจจ', false), '3000')
  assert.equal(digits('3จ', false), '30')
  assert.equal(digits('ๅ/-ภถุึคตจ', false), '1234567890')
  assert.equal(digits('จอง', false), 'จอง')
  assert.equal(digits('-จจจ', true), '-จจจ')
  assert.equal(digits('', false), '')
})

test('only the number of a port is left of what was typed or pasted', () => {
  for (const [text, is] of [['3000', '3000'], ['shop', ''], ['3a0-0 0', '3000'], [':3000', '3000'], ['http://127.0.0.1:5173/a?b=1', '5173'], ['[::1]:8080', '8080'], ['ภจจจ', '4000'], ['-/', ''], ['123456', '12345'], ['', '']])
    assert.equal(number(text), is, text)
})

test('a look at the ports is new when it began after the screen opened, also when the clock was set back', () => {
  assert.equal(fresh(5000, 5000, 0, 5100), true)
  assert.equal(fresh(4999, 5000, 1, 5100), false)
  assert.equal(fresh(4999, 5000, 2, 5100), true, 'the second one after that moment')
  assert.equal(fresh(9000, 5000, 0, 5100), false, 'an old one, from before the clock was set back')
})

const width = (mems, { mb, gap }, shown = mems.length) =>
  mems.slice(0, shown).reduce((sum, mem) => sum + Math.max(1, Math.round(mem / mb / 8)) * 3.62, 0) + gap * (shown - 1)

test('one tick is 2 MB, or as much more as it takes to fit', () => {
  assert.deepEqual(scale([412], 344), { mb: 2, gap: 5 })
  const base = [412, 290, 190, 38, 180, 96, 168, 84]
  assert.deepEqual(scale(base, 344), { mb: 2.15, gap: 5 })
  assert.equal(width(base, scale(base, 344)).toFixed(1), '342.7')
  for (const mems of [Array(60).fill(150), Array(95).fill(150), Array(12).fill(9000), [64_000, 1]]) assert.ok(width(mems, scale(mems, 344)) <= 344, `${mems.length}`)
  const many = Array(140).fill(150)
  assert.ok(width(many, scale(many, 344), 95) <= 344)
  assert.deepEqual(scale([], 344), { mb: 2, gap: 5 })
})

test('apps are in the tray until their row has something to say', () => {
  const app = (port, o = {}) => entry(port, `app${port}`, { kind: 'App', dev: false, db: false, again: 'Switch', fail: null, rest: null, many: [], ...o })
  const web = app(3000, { kind: 'Project' })
  const ids = ({ rows, apps, rest }) => [rows, apps, rest].map((some) => some.map((e) => e.id).join())
  const system = app(22, { kind: 'System', locked: 'system' })
  assert.deepEqual(ids(shelve([app(1), web, system, app(2)], null)), ['3000', '1,2', '22'])
  // containers without a project stand together, before the other work without one
  const box = (port) => app(port, { id: `docker:${port}` })
  assert.deepEqual(ids(shelve([box(4), app(5, { db: true }), box(6), { ...box(7), ...of('shop') }, app(1)], null)), ['docker:7,docker:4,docker:6,5', '1', ''])
  assert.deepEqual(ids(shelve([app(1, { state: 'Stopped' }), app(2)], '2')), ['', '1,2', ''])
  for (const o of [{ fail: { code: 'shared' } }, { rest: { gone: ['worker'], still: [] } }, { rest: { gone: [], still: ['worker'] } }, { state: 'Stopped', again: 'Copy' }])
    assert.deepEqual(ids(shelve([system, app(1), app(2, o), web], null)), ['3000,2', '1,2', '22'])
  // in the big window the chosen one has a row, and so a band
  assert.deepEqual(ids(shelve([app(1), app(2), web, system], '2', {}, true)), ['3000,2', '1,2', '22'])
  const both = app(5, { many: [app(6), app(7)] })
  assert.deepEqual(ids(shelve([both, web], null)), ['3000', '5', ''])
  // what is in the tray stays there, also when it has a row
  for (const id of ['5', '7']) assert.deepEqual(ids(shelve([both, web], id)), ['3000,5', '5', ''])
  assert.deepEqual(ids(shelve([both, web], null, { 5: true })), ['3000,5', '5', ''])
  assert.deepEqual(ids(shelve([both, web], '3000', { 5: false })), ['3000', '5', ''])
  assert.deepEqual(ids(shelve([web, { ...system, fail: { code: 'denied' } }, app(1, { fail: { code: 'denied' } })], null)), ['3000,1,22', '1', '22'])
})
