import assert from 'node:assert/strict'
import { test } from 'node:test'
import { layout, NAME } from './flow.ts'

const row = (id, group, mb, state = 'Running') => ({ id, group, state, mem: mb === null ? null : mb * 1e6 })
const shop = [row('web', 'shop', 412), row('api', 'shop', 290), row('db', 'shop', 190), row('cache', 'shop', 38)]
const eight = [...shop, row('blog', 'blog', 180), row('old', 'blog', 96), row('landing', 'landing', 168), row('claude', 'apps', 84)]
const eleven = [
  ...[412, 220, 290, 190, 38].map((mb, i) => row(`shop${i}`, 'shop', mb)),
  ...[180, 96].map((mb, i) => row(`blog${i}`, 'blog', mb)),
  row('landing', 'landing', 168),
  ...[74, 22].map((mb, i) => row(`mail${i}`, 'mail', mb)),
  row('docs', 'wiki', 61),
]
const many = Array.from({ length: 60 }, (_, i) => row(`${i}`, `p${Math.floor(i / 8)}`, 20 + i * 9))
const middles = (plan, rows) => rows.map(({ id }) => plan.rows[id].y + plan.rows[id].h / 2)
const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-6, `${a} is not ${b}`)

test('no two rows are closer than the height of one', () => {
  for (const rows of [eight, many, many.map((e) => ({ ...e, mem: null }))]) {
    const at = middles(layout(rows, 404), rows)
    for (let i = 1; i < at.length; i++) assert.ok(at[i] - at[i - 1] > 26 - 1e-6, `${i}: ${at[i - 1]}, ${at[i]}`)
  }
})

test('a project is as thick as its rows, and all of it as thick as the projects', () => {
  for (const rows of [eight, many]) {
    const plan = layout(rows, 404)
    for (const [group, { h }] of Object.entries(plan.groups)) near(h, rows.filter((e) => e.group === group).reduce((sum, e) => sum + plan.rows[e.id].h, 0))
    assert.ok(plan.total.h > 200)
    near(plan.total.h, Object.values(plan.groups).reduce((sum, { h }) => sum + h, 0))
  }
})

test('eight rows fit, sixty scroll, and nothing gets smaller for it', () => {
  assert.equal(layout(eight, 404).height, 404)
  const plan = layout(many, 404)
  assert.ok(plan.height > 60 * 26)
  const at = middles(plan, many)
  assert.ok(at[0] >= 13 && at.at(-1) <= plan.height - 13)
})

test('a lot of memory makes the bands thinner, not the map higher', () => {
  const { total, height } = layout([row('model', 'apps', 140000), row('web', 'shop', 412)], 404)
  assert.ok(total.h < 230 && height === 404)
})

test('a stopped row has no thickness and keeps its place', () => {
  const before = layout(eight, 404)
  const after = layout(eight.map((e) => (e.id === 'cache' ? { ...e, state: 'Stopped' } : e)), 404)
  assert.equal(after.rows.cache.h, 0)
  assert.ok(Math.abs(middles(after, eight)[3] - middles(before, eight)[3]) < 4) // the others may take a bit of its room
})

test('one whose memory nobody knows has a place too', () => {
  const plan = layout([row('a', 'shop', null), row('b', 'shop', 100)], 404)
  assert.equal(plan.rows.a.h, 0)
  assert.ok(plan.rows.b.y > plan.rows.a.y)
})

test('what a row says takes its room below it, and the name of a project is above all', () => {
  const plan = layout(eight, 404, { web: 90 })
  const [web, api] = middles(plan, eight)
  assert.ok(api - web >= 13 + 90 + 13)
  assert.ok(Math.min(...Object.values(plan.groups).map(({ y }) => y)) >= 25)
})

test('without rows, or without a window yet, every number is one', () => {
  for (const plan of [layout([], 404), layout([], 0), layout(eight, 0), layout(shop.map((e) => ({ ...e, state: 'Stopped' })), 404)])
    for (const n of [plan.height, plan.total.y, plan.total.h, ...[...Object.values(plan.rows), ...Object.values(plan.groups)].flatMap(({ y, h }) => [y, h])]) assert.ok(Number.isFinite(n))
})

test('eleven rows of five projects fit, whatever they take', () => {
  for (const rows of [eleven, [row('model', 'shop', 14400), ...eleven.slice(1)], eleven.map((e) => ({ ...e, mem: 9e9 }))]) {
    const plan = layout(rows, 388)
    assert.equal(plan.height, 388)
    const at = middles(plan, rows)
    assert.ok(at[0] >= 13 && at.at(-1) <= 388 - 13, `${at[0]} to ${at.at(-1)}`)
  }
})

test('no band runs through the name of the next project', () => {
  for (const rows of [eight, eleven, many, eleven.map((e, i) => ({ ...e, group: `${i}`, mem: 9e9 }))]) {
    const groups = Object.values(layout(rows, 388).groups)
    for (let i = 1; i < groups.length; i++) assert.ok(groups[i].y - NAME >= groups[i - 1].y + groups[i - 1].h - 1e-6, `${i}`)
  }
})

test('the bands stay when the rows alone are higher than the map', () => {
  // One row in the first project, so its name stands above all of them.
  const rows = [row('web', 'one', 79), ...[12, 26, 115].map((mb, i) => row(`box-${i}`, 'apps', mb)), ...Array.from({ length: 18 }, (_, i) => row(`claude-${i}`, 'tray', 72))]
  const { rows: bands, groups } = layout(rows, 388)
  assert.ok(bands.web.h > 4 && bands['box-2'].h > 6, JSON.stringify([bands.web, bands['box-2']]))
  assert.ok(groups.one.y >= 25, 'the name of the first one is in sight')
})

test('no height makes them vanish', () => {
  const rows = [row('web', 'one', 79), ...[12, 26, 115].map((mb, i) => row(`box-${i}`, 'apps', mb)), ...Array.from({ length: 6 }, (_, i) => row(`claude-${i}`, 'tray', 72))]
  const thick = (height) => layout(rows, height).total.h
  for (let height = 290; height < 400; height++) assert.ok(thick(height) > thick(400) / 7, `${height}: ${thick(height)} of ${thick(400)}`)
})
