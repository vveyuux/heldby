import assert from 'node:assert/strict'
import { test } from 'node:test'
import { age, called, hue, hues, list, shade, size, team } from './format.ts'
import { others, reasons, why, words } from './why.ts'
import { th } from './th.ts'

test('a time has one unit, in both languages', () => {
  const said = (lang) => [5, 1080, 10800, 86400, 172800].map((s) => age(s, lang))
  assert.deepEqual(said('en'), ['now', '18m', '3h', '1 day', '2 days'])
  assert.deepEqual(said('th'), ['เมื่อกี้', '18 นาที', '3 ชม.', '1 วัน', '2 วัน'])
  assert.equal(age(-3, 'en'), 'now') // the clock was set back
})

test('only a row without a name has no known owner', () => {
  assert.deepEqual([called({ name: '' }, 'en'), called({ name: '' }, 'th'), called({ name: 'svchost' }, 'th')], ['Unknown owner', 'ไม่รู้เจ้าของ', 'svchost'])
})

test('memory never says 1000 MB, and never 0 for a program that runs', () => {
  assert.deepEqual(size(412e6), ['412', 'MB'])
  assert.deepEqual(size(1.44e9), ['1.44', 'GB'])
  assert.deepEqual(size(999.7e6), ['1.00', 'GB'])
  assert.deepEqual(size(2e5), ['1', 'MB'])
  assert.deepEqual(size(0), ['0', 'MB'])
})

test('names are joined the way people say them', () => {
  assert.equal(list([], 'en'), '')
  assert.equal(list(['api'], 'en'), 'api')
  assert.equal(list(['api', 'web'], 'en'), 'api and web')
  assert.equal(list(['api', 'web', 'worker'], 'th'), 'api, web กับ worker')
})

test('a project keeps its colour, and a new one gets the colour that is used least', () => {
  const first = hues(['/shop', 'apps', '/blog', '/shop', '/landing'], {})
  assert.deepEqual(first, { '/shop': 0, '/blog': 1, '/landing': 2 })
  const more = hues(['/aaa', '/landing', '/bbb', '/blog', '/shop'], first)
  assert.deepEqual(['/shop', '/blog', '/landing', '/aaa', '/bbb'].map((g) => hue(g, more)), [0, 1, 2, 3, 0])
  assert.equal(hue('apps', more), -1)
  // Those on the screen count first: /blog and /aaa are away, so 1 and 3 are free, and /bbb already took 0 from /shop.
  assert.equal(hue('/new', hues(['/shop', '/landing', '/new'], more)), 1)
  assert.equal(hue('/blog', hues(['/shop'], more)), 1)
})

test('the colours do not grow without end, and none on the screen is forgotten', () => {
  let known = {}
  for (let i = 0; i < 500; i++) known = hues(['/shop', `/p${i}`], known)
  assert.equal(Object.keys(known).length, 200)
  assert.ok('/shop' in known && '/p499' in known && !('/p0' in known))
  const crowd = Array.from({ length: 300 }, (_, i) => `/c${i}`)
  assert.equal(Object.keys(hues(crowd, known)).length, 300)
})

test('the rows of a project go from its full colour towards the card', () => {
  const rows = Array.from({ length: 5 }, (_, i) => ({ id: `${i}`, group: '/a' }))
  assert.deepEqual(
    rows.map((row) => shade(row, rows, { '/a': 2 })),
    [0, 15, 30, 45, 45].map((n) => `color-mix(in oklab, var(--card) ${n}%, var(--p2))`),
  )
  assert.equal(shade({ id: 'x', group: 'apps' }, rows, {}), 'var(--apps)')
})

test('containers without a project are a group with a colour', () => {
  const rows = [{ id: 'x', group: 'apps' }, { id: 'docker:a', group: 'apps' }, { id: 'docker:b', group: 'apps' }, { id: 'docker:c', group: '/a' }]
  assert.deepEqual(rows.map(team), ['apps', 'docker', 'docker', '/a'])
  assert.equal(shade(rows[2], rows, hues(rows.map(team), {})), 'color-mix(in oklab, var(--card) 15%, var(--p0))')
})

const codes =
  'scan gone_folder no_program no_start exited taken docker_failed changed locked denied still_there slow force removes cluster minikube machine shared containers service not_saved unsaved busy broken moved came_back shortcut_taken icon update update_net update_look update_key update_place update_denied update_gone update_none update_moved update_wait updating ' +
  'locked_docker locked_group locked_system locked_airplay locked_other_user locked_wsl locked_windows'

test('no promise about the old keys, as those can be taken too', () => {
  assert.doesNotMatch(why.shortcut_taken.en, /old ones/)
})

const holes = (text) => [...new Set(text.match(/\{\w+\}/g))].sort()

test('every code has a text in both languages, with the same things in it', () => {
  assert.deepEqual(Object.keys(why).sort(), codes.split(' ').sort())
  for (const [code, { en, th }] of Object.entries(why)) {
    assert.ok(en && /[ก-๙]/.test(th), code)
    assert.deepEqual(holes(en), holes(th), code)
    for (const hole of holes(en)) assert.ok(['{detail}', '{port}', '{others}'].includes(hole), code)
  }
})

test('every other text has its Thai, with the same things in it', () => {
  for (const [en, thai] of Object.entries(th)) {
    assert.ok(thai, en)
    assert.deepEqual(holes(thai), holes(en), en)
  }
})

const fail = (o) => ({ code: 'shared', detail: 'turbo', ports: [], also: [], ask: 'warned', more: [], ...o })
const row = (o) => ({ id: o.name, group: 'a', state: 'Running', many: [], ...o })

test('a warning names who else goes, once, and never the row itself', () => {
  const web = row({ name: 'web', ports: [3000, 4972] })
  const all = [
    web,
    row({ name: 'api', ports: [4972, 4973] }),
    row({ name: 'old', ports: [4972], state: 'Stopped' }),
    row({ name: 'Tool', ports: [9000], many: [row({ name: 'one', ports: [9000] }), row({ name: 'two', ports: [9001] })] }),
  ]
  const said = (o, lang = 'en') => others(fail(o), web, all, lang)
  assert.deepEqual(said({ ports: [4972, 4973], also: ['worker', 'api'] }), ['api 4972 4973', 'worker'])
  assert.deepEqual(said({ ports: [9001] }), ['two 9001'])
  assert.deepEqual(said({ ports: [3000] }), [])
  assert.deepEqual(said({ ports: [7777] }), ['port 7777'])
  all.push(row({ id: 'port:22', name: '', ports: [22] }))
  assert.deepEqual([said({ ports: [22] }), said({ ports: [22] }, 'th')], [['Unknown owner 22'], ['ไม่รู้เจ้าของ 22']])
  assert.deepEqual(said({ also: ['extensions'] }), ['all extensions'])
  assert.deepEqual(said({ also: ['extensions'] }, 'th'), ['extension ทั้งหมด'])
})

test('a text has no holes and no loose ends', () => {
  const said = (o, names = []) => words(fail(o), 3000, names, 'en')
  assert.equal(said({}, ['api 4972', 'worker']), 'turbo may also close api 4972 and worker.')
  assert.equal(said({}), 'turbo may also close other programs.')
  assert.match(said({ code: 'taken', detail: '' }), /^3000 is in use by another program\./)
  assert.equal(said({ code: 'exited', detail: '' }), said({ code: 'exited', detail: '' }).trim())
  assert.equal(said({ code: 'exited', detail: 'Error: no {port}' }).split('\n')[1], 'Error: no {port}')
  assert.equal(said({ code: 'brand_new', detail: 'x' }), 'brand_new x')
})

test('all warnings are read at once, but not those that were accepted before', () => {
  const more = [fail({ code: 'removes' })]
  assert.deepEqual(reasons(fail({ more })).map((r) => r.code), ['shared', 'removes'])
  assert.deepEqual(reasons(fail({ code: 'slow', more })).map((r) => r.code), ['slow'])
  assert.deepEqual(reasons(fail({ code: 'force', more })).map((r) => r.code), ['force'])
  assert.deepEqual(reasons(null), [])
})
