import assert from 'node:assert/strict'
import { test } from 'node:test'
import { th } from './th.ts'
import { may, search as inOrder, sections, stopAllOf, sure, ways } from './ways.ts'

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

const search = (rows, q, text = en) => inOrder(ways(rows, text), rows, q)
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

test('HeldBy can be quit from here, as not every Linux has a tray', () => {
  for (const text of [en, thai]) for (const q of ['quit', 'exit', 'ออก']) assert.deepEqual(first(eight, q, text), { do: 'quit' }, q)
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

/** What Enter does with a question that was only typed, or null. */
const enter = (rows, q, text) => search(rows, q, text)[picks(rows, q, text)]?.act ?? null
const both = (rows, q, check) => [en, thai].forEach((text) => check(enter(rows, q, text), q))
const nothing = (rows, ...qs) => qs.forEach((q) => both(rows, q, (act) => assert.ok(!['stop', 'stopAll', 'start'].includes(act?.do), `${q}: ${act?.do} ${act?.id}`)))
const goes = (rows, id, ...qs) => qs.forEach((q) => both(rows, q, (act) => assert.deepEqual(act, { do: 'show', id }, q)))
const stops = (rows, id, ...qs) => qs.forEach((q) => both(rows, q, (act) => assert.deepEqual(act, { do: 'stop', id }, q)))
const other = (port, name, project, o = {}) => row(port, name, { id: `${port}:${name}`, project, group: `/Users/ann/code/${project}`, dir: `/Users/ann/code/${project}`, ...o })
const states = [{}, { state: 'Stopped' }, { locked: 'docker' }]

test('a port alone goes to its row, whatever state it is in and whichever port it is', () => {
  for (const o of states) {
    const two = row(8080, 'a-rather-long-name', { ports: [8080, 8443], ...o })
    goes([two], two.id, '8080', '8443')
    goes([web, two], two.id, '8443')
    const renamed = other(3000, 'web', 'Storefront', { group: '/Users/ann/code/shop-repo', dir: '/Users/ann/code/shop-repo', ...o })
    goes([renamed], renamed.id, 'repo', 'shop-repo')
  }
})

test('the row that holds the port comes before a project with that number as its name', () => {
  const rows = [other(5000, 'web', '3000'), other(5001, 'api', '3000'), other(3000, 'x', 'other')]
  goes(rows, rows[2].id, '3000')
})

test('only a whole stop word stops', () => {
  for (const o of states) {
    const rows = [{ ...web, ...o }, api]
    nothing(rows, 'sto web', 's web', '3000 s', '3000 st', 's 3000', 'st web', 'all shop', 'ทั้ง shop', 'a shop', 'all', 'sto', 'ห web', 'หยุ 3000', 'sta 3000', '3000 ใหม่')
  }
  stops([web, api], web.id, 'stop 3000', 'หยุด 3000', 'stop web', 'หยุด web')
  nothing([web, api], 'all stop', 'หยุดทั้', 'stopp shop')
  for (const q of ['stop all shop', 'หยุดทั้ง shop', 'หยุด ทั้ง shop']) both([web, api], q, (act) => assert.deepEqual(act, { do: 'stopAll', id: web.group }, q))
})

test('a start needs its whole word too', () => {
  const rows = [{ ...web, state: 'Stopped' }, api]
  for (const q of ['start 3000', 'เปิดใหม่ 3000', 'เปิด 3000 ใหม่']) both(rows, q, (act) => assert.deepEqual(act, { do: 'start', id: web.id }, q))
  nothing(rows, 'st 3000', 'star 3000', 'เปิดให 3000')
})

test('a row that cannot be stopped now still counts as doubt', () => {
  const admin = [other(4000, 'web', 'shop-admin'), other(4001, 'api', 'shop-admin'), other(4002, 'db', 'shop-admin')]
  nothing([other(3000, 'shop', 'shop'), ...admin], 'stop all shop', 'stop shop', 'หยุดทั้ง shop')
  for (const o of [{ state: 'Stopped' }, { state: 'Stopping' }, { state: 'Starting' }, { locked: 'docker' }]) {
    nothing([other(3000, 'web', 'shop', o), other(4000, 'web', 'blog')], 'stop web', 'หยุด web')
    nothing([other(3000, 'shop', 'shop', o), other(3001, 'shop-worker', 'shop')], 'stop shop', 'หยุด shop')
  }
  const down = [other(3000, 'a', 'shop', { state: 'Stopped' }), other(3001, 'b', 'shop', { state: 'Stopped' })]
  nothing([...down, ...[other(4000, 'a', 'shop-admin'), other(4001, 'b', 'shop-admin')]], 'stop all shop')
})

test('no beginning of a question stops before the stop word is whole', () => {
  // The rows of screens/mock/app.js.
  const at = (port, name, project) => (project ? other(port, name, project) : other(port, name, 'apps', { group: 'apps', kind: 'App' }))
  const mock = [
    at(3000, 'shop-web', 'shop'), at(5432, 'shop-db', 'shop'), at(6379, 'shop-cache', 'shop'), at(8080, 'shop-api', 'shop'),
    at(4173, 'my-blog', 'blog'), at(4175, 'my-blog', 'blog'), at(5173, 'landing', 'landing'), at(52154, 'Claude Code'),
  ]
  const typed = ['stop shop-web', 'หยุด shop-web', 'stop all shop', ...mock.flatMap((e) => [`${e.ports[0]}`, e.name])]
  const whole = /(^| )(stop|หยุด|หยุดทั้ง|kill|ปิด|ปิดทั้ง)( |$)/
  for (const state of states) {
    const rows = [{ ...mock[0], ...state }, ...mock.slice(1)]
    for (const full of typed) for (let n = 1; n <= full.length; n++) if (!whole.test(full.slice(0, n))) nothing(rows, full.slice(0, n))
  }
  stops(mock, mock[0].id, 'stop shop-web', 'หยุด shop-web')
})

test('ปิด and kill ask for a stop, and never for what opens', () => {
  for (const o of states) {
    const rows = [{ ...web, ...o }, api]
    for (const q of ['ปิด 3000', 'kill 3000', 'ปิด web']) for (const text of [en, thai]) assert.ok(!search(rows, q, text).some((w) => ['open', 'start'].includes(w.act.do)), q)
  }
  stops([web, api], web.id, 'ปิด 3000', 'kill 3000', 'ปิด web', 'kill web')
  for (const q of ['ปิดทั้ง shop', 'ปิด ทั้ง shop', 'kill all shop']) both([web, api], q, (act) => assert.deepEqual(act, { do: 'stopAll', id: web.group }, q))
  nothing([web, api], 'ปิ 3000', 'kil 3000', 'ปิด 30', 'ปิด shop', 'ปิด')
  for (const q of ['เปิด 3000', 'open 3000']) assert.equal(first([web, api], q).do, 'open', q)
})

test('a command names the number that was typed when the row holds it', () => {
  const label = (q, text = en, rows = [web, api]) => search(rows, q, text)[0].label
  assert.equal(label('stop 8443'), 'Stop 8443')
  assert.equal(label('หยุด 8443', thai), 'หยุด 8443')
  assert.equal(label('open 8443'), 'Open 8443')
  assert.equal(label('start 8443', en, [{ ...api, state: 'Stopped' }]), 'Start 8443 again')
  assert.equal(label('copy 8443'), 'Copy link to 8443')
  assert.equal(label('stop 8080'), 'Stop 8080')
  assert.equal(label('stop 844'), 'Stop 8080')
  assert.deepEqual(first([web, api], 'stop 8443'), { do: 'stop', id: api.id })
})

test('"stop all" never means one program', () => {
  for (const name of ['allure', 'all']) {
    const rows = [other(5000, name, 'reports'), other(3000, 'x', 'other')]
    nothing(rows, 'stop all', 'kill all', 'หยุดทั้ง', 'หยุด ทั้ง', 'ปิดทั้ง', 'stop all 5000', `stop all ${name}`)
    stops(rows, rows[0].id, name === 'all' ? 'stop 5000' : 'stop allure')
  }
})

test('Thai is typed without spaces too', () => {
  const rows = [row(3000, 'เว็บ'), api]
  stops(rows, rows[0].id, 'หยุด3000', 'ปิดเว็บ', 'หยุดเว็บ')
  both(rows, 'เปิด3000', (act) => assert.deepEqual(act, { do: 'open', id: rows[0].id }))
  both(rows, 'หยุดทั้งshop', (act) => assert.deepEqual(act, { do: 'stopAll', id: web.group }))
  both([{ ...rows[0], state: 'Stopped' }, api], 'เปิดใหม่3000', (act) => assert.deepEqual(act, { do: 'start', id: rows[0].id }))
  nothing(rows, 'หยุด30', 'หยุดทั้ง')
  const gold = [other(3000, 'ปิดทอง', 'ปิดทอง'), other(4000, 'ทอง', 'mine')]
  nothing(gold, 'ปิด', 'ปิดท', 'ปิดทอ', 'ปิดทอง')
  goes(gold, gold[0].id, 'ปิดทอง')
  stops(gold, gold[0].id, 'หยุดปิดทอง', 'หยุด ปิดทอง')
})

test('other words for "stop all" never mean one program either', () => {
  const rows = [other(5000, 'allure', 'reports'), other(6000, 'หมดอายุ', 'mine'), other(3000, 'x', 'other')]
  nothing(rows, 'หยุด all', 'หยุดall', 'ปิด all', 'ปิดall', 'หยุดทั้งหมด', 'ปิดทั้งหมด', 'หยุด ทั้งหมด', 'ปิด ทั้งหมด')
  for (const q of ['หยุดทั้งหมด shop', 'ปิดทั้งหมด shop', 'หยุด all shop']) both([web, api], q, (act) => assert.deepEqual(act, { do: 'stopAll', id: web.group }, q))
})

test('after a verb without a space only a whole name or port stops', () => {
  const gold = [other(4000, 'ทองคำ', 'mine')] // ปิดทอง is gone
  nothing(gold, 'ปิดทอง', 'หยุดทอง', 'ปิดทองค')
  stops(gold, gold[0].id, 'ปิดทองคำ', 'ปิด ทอง', 'หยุดmine', 'หยุด4000')
  const rows = [row(3000, 'เว็บ'), api]
  stops(rows, rows[0].id, 'ปิดเว็บ')
  for (const text of [en, thai]) assert.equal(first(rows, 'ปิดเว็', text).do, 'stop')
  nothing(rows, 'ปิดเว็', 'หยุดทั้งsho')
})

test('the list is in sections, as on the map, and the best one is still the first', () => {
  const app = (port, name, o = {}) => row(port, name, { group: 'apps', project: 'apps', kind: 'App', ...o })
  const rows = [app(22, 'sshd', { kind: 'System' }), app(5000, 'Radio'), app(5432, 'db', { id: 'docker:db' }), app(5433, 'pg', { db: true }), web, other(4173, 'my-blog', 'blog'), folded]
  const names = (q) => sections(search(rows, q)).map(({ name }) => name)
  assert.deepEqual(names(''), ['shop', 'blog', 'Docker', 'No project', 'Apps', 'Others', 'Projects', 'Commands', 'HeldBy'])
  for (const q of ['', '3000', 'stop 3000', 'o']) {
    const all = sections(search(rows, q))
    assert.deepEqual(all[0].ways[0].act, search(rows, q)[0].act, q)
    assert.equal(new Set(all.map(({ name }) => name)).size, all.length, q)
    assert.equal(all.flatMap(({ ways }) => ways).length, search(rows, q).length, q)
  }
  // the folded row and the first one in it have the same port and name
  const claude = ways(rows, en).filter((w) => w.label === '52154 Claude Code')
  assert.deepEqual(claude.map((w) => w.kind), ['×2', ''])
})
