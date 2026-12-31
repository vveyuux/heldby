import assert from 'node:assert/strict'
import { test } from 'node:test'
import { find } from './find.ts'
import { th } from './th.ts'
import { may, stopAllOf, sure, ways } from './ways.ts'

const fill = (text, values = {}) => text.replace(/\{(\w+)\}/g, (_, k) => values[k])
const en = (key, values) => fill(key, values)
const thai = (key, values) => fill(th[key], values)

const row = (port, name, o = {}) => ({
  id: `${port}:1`, ports: [port], name, group: '/Users/ann/code/shop', project: 'shop', kind: 'Project', face: { kind: 'Letter', is: 'S' },
  cmd: 'node server.js', dir: '/Users/ann/code/shop', locked: null, state: 'Running', again: 'Switch', many: [], ...o,
})
const web = row(3000, 'shop-web')
const api = row(8080, 'shop-api', { ports: [8080, 8443] })
const eight = [web, api]
const members = [row(52154, 'Claude Code', { group: 'apps', project: 'apps', kind: 'App' }), row(52155, 'Claude Code', { group: 'apps', project: 'apps', kind: 'App' })]
const folded = row(52154, 'Claude Code', { id: 'many:claude', group: 'apps', project: 'apps', kind: 'App', many: members })

const search = (rows, q, text = en) => find(ways(rows, text), q)
const first = (rows, q, text) => search(rows, q, text)[0]?.act
const picks = (rows, q, text) => sure(search(rows, q, text), rows, q)
const has = (rows, what, id) => ways(rows, en).some((w) => w.act.do === what && (id === undefined || w.act.id === id))

test('a number goes to the row, the word stops it', () => {
  assert.deepEqual(first(eight, '3000'), { do: 'show', id: web.id })
  for (const q of ['stop 3000', 'หยุด 3000']) for (const text of [en, thai]) assert.deepEqual(first(eight, q, text), { do: 'stop', id: web.id }, q)
  assert.notEqual(first(eight, 'shop').do, 'stopAll')
  assert.notEqual(first([row(3000, 'x'), row(3001, 'y')], 'shop').do, 'stopAll')
})

test('the apps have no Stop all and no name to change', () => {
  const apps = [row(6000, 'Notes', { group: 'apps', project: 'apps', kind: 'App' }), row(7000, 'Radio', { group: 'apps', project: 'apps', kind: 'App' })]
  assert.ok(!has(apps, 'stopAll') && !has(apps, 'rename'))
  assert.ok(has(eight, 'stopAll', web.group) && has(eight, 'rename', web.group))
})

test('commands are found in both languages', () => {
  for (const text of [en, thai]) {
    assert.equal(first(eight, 'dark', text).do, 'theme')
    assert.equal(first(eight, 'มืด', text).do, 'theme')
    assert.deepEqual(first(eight, 'rename shop', text), { do: 'rename', id: web.group })
    assert.equal(first(eight, 'เปลี่ยนชื่อ', text).do, 'rename')
    assert.equal(first(eight, 'copy 8080', text).do, 'copy')
    assert.equal(first(eight, 'คัดลอก 8080', text).do, 'copy')
    assert.equal(first(eight, 'open 8080', text).do, 'open')
  }
})

test('what a row offers', () => {
  assert.ok(!has([row(3000, 'a', { locked: 'docker' })], 'stop'))
  assert.ok(!has([folded], 'stop', folded.id) && has([folded], 'stop', members[0].id))
  const stopped = row(3000, 'a', { state: 'Stopped' })
  assert.ok(has([stopped], 'start') && !has([stopped], 'stop') && !has([stopped], 'open') && !has([stopped], 'copy'))
  assert.ok(!has([row(3000, 'a', { state: 'Stopped', again: 'Copy' })], 'start'))
  const starting = row(3000, 'a', { state: 'Starting' })
  assert.ok(!has([starting], 'start') && !has([starting], 'stop') && has([starting], 'show'))
  const system = row(22, 'sshd', { group: 'apps', kind: 'System' })
  assert.ok(!has([system], 'open') && !has([system], 'copy') && has([system], 'show'))
  assert.equal(ways([row(22, '', { kind: 'Unknown' })], en)[0].label, '22 Unknown owner')
})

test('Stop all takes what can be stopped now', () => {
  const rows = [web, api, row(4000, 'a', { state: 'Starting' }), row(4001, 'b', { locked: 'docker' }), row(4002, 'c', { state: 'Stopped' }), { ...folded, group: web.group }]
  assert.deepEqual(stopAllOf(rows, web.group).map((e) => e.id), [web.id, api.id])
  assert.equal(search(rows, 'stop all')[0].label, 'Stop all 2 of shop')
  assert.ok(!has([web, row(4000, 'a', { state: 'Starting' })], 'stopAll'))
})

test('a row is asked again before anything is done to it', () => {
  assert.ok(may('stop', web) && may('open', web) && may('copy', web))
  for (const o of [{ state: 'Stopping' }, { state: 'Starting' }, { state: 'Stopped' }, { locked: 'docker' }]) assert.ok(!may('stop', { ...web, ...o }), JSON.stringify(o))
  assert.ok(may('start', { ...web, state: 'Stopped' }) && !may('start', web) && !may('start', { ...web, state: 'Starting' }))
})

test('a stop is chosen only when there is no doubt', () => {
  assert.equal(picks(eight, 'stop 3000'), 0)
  assert.equal(picks(eight, 'หยุด 3000'), 0)
  assert.equal(picks(eight, '3000 stop'), 0)
  assert.equal(picks(eight, 'stop 8443'), 0)
  assert.deepEqual(first([api], 'stop 80'), { do: 'stop', id: api.id })
  assert.equal(picks([api], 'stop 80'), -1)
  const stopped = [{ ...web, state: 'Stopped' }, row(30001, 'other')]
  assert.equal(picks(stopped, 'stop 3000'), -1)
  assert.equal(picks([web, row(30001, 'other')], 'stop 3000'), 0)
  assert.equal(picks([web, row(3000, 'twin', { id: 'docker:x' })], 'stop 3000'), -1)
  assert.equal(picks([web, row(3000, 'twin', { id: 'docker:x', locked: 'docker' })], 'stop 3000'), -1)
  assert.equal(picks(eight, 'stop 3000 8080'), -1)
  assert.equal(picks(eight, 'stop 03000'), -1)
  assert.equal(picks(eight, 'stop shop'), -1)
  assert.equal(picks(eight, 'stop web'), 0)
  assert.equal(picks(eight, 'stop eb'), -1) // the middle of a word
  assert.equal(picks([web], 'stop'), -1) // nothing was named
  assert.equal(picks([web], 'หยุด'), -1)
  assert.equal(picks(eight, 'stop all'), -1)
  assert.equal(picks(eight, 'stop all 2'), -1)
  assert.equal(picks(eight, 'stop all shop'), 0)
  assert.equal(picks(eight, 'หยุด ทั้ง shop'), 0)
  assert.equal(picks(eight, 'stop web 3000'), 0)
  assert.equal(picks(eight, 'stop api 3000'), -1)
  assert.equal(picks([row(5000, 'x', { cmd: 'node rapid.js' })], 'stop rapid'), -1) // only the command has it
})

test('what stops nothing is chosen, and nothing is chosen from nothing', () => {
  for (const q of ['3000', '', 'dark', 'rename shop']) assert.equal(picks(eight, q), 0, q)
  assert.equal(picks(eight, 'nothing at all'), -1)
  assert.equal(ways(eight, en)[0].act.do, 'show')
})
