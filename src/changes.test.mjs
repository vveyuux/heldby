import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { changes } from './changes.ts'
import { help } from './help.ts'
import { th } from './th.ts'

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8')
const thai = /[ก-๙]/

test('the newest entry is the version of the app, everywhere it is written', () => {
  const { version } = changes[0]
  assert.equal(JSON.parse(read('package.json')).version, version)
  assert.equal(JSON.parse(read('src-tauri/tauri.conf.json')).version, version)
  assert.match(read('src-tauri/Cargo.toml'), new RegExp(`^version = "${version}"$`, 'm'))
})

test('the newest comes first', () => {
  const all = changes.map(({ version }) => version)
  assert.deepEqual(all, all.toSorted((a, b) => b.localeCompare(a, 'en', { numeric: true })))
  assert.equal(new Set(all).size, all.length)
  const days = changes.map(({ day }) => day)
  assert.deepEqual(days, days.toSorted().reverse())
  for (const day of days) assert.equal(new Date(day).toISOString().slice(0, 10), day)
})

test('every line of every version is there in both languages', () => {
  for (const { version, brief, new: added = [], better = [], fixed = [] } of changes) {
    const lines = [...added, ...better, ...fixed]
    assert.ok(lines.length, version)
    for (const line of [brief ?? [], lines, lines.flatMap(({ name }) => name ?? [])].flat()) assert.ok(line.en && !thai.test(line.en) && thai.test(line.th), JSON.stringify(line))
  }
})

test('both languages explain the same, in the same order', () => {
  const shape = (topics) => topics.map(({ id, group, text }) => [id, !!group, text.length])
  assert.deepEqual(shape(help.th), shape(help.en))
  assert.equal(new Set(help.en.map(({ id }) => id)).size, help.en.length)
  for (const { name, text } of help.en) for (const line of [name, ...text]) assert.ok(line && !thai.test(line), line)
  for (const { text } of help.th) for (const line of text) assert.match(line, thai)
})

test('what stands on a button is called the same in the text', () => {
  const any = (label) => label.replace(/\d+/, '{n}')
  const labels = (line) => [...line.matchAll(/\[([^\]]+)\]/g)].map(([, label]) => any(label))
  const codes = (line) => [...line.matchAll(/`([^`]+)`/g)].map(([, code]) => code)
  help.en.forEach(({ id, text }, n) =>
    text.forEach((line, i) => {
      const other = help.th[n].text[i]
      for (const label of labels(line)) assert.ok(label in th, `${id}: ${label}`)
      assert.deepEqual(labels(other).sort(), labels(line).map((label) => any(th[label])).sort(), `${id} ${i}`)
      if (id !== 'keys') assert.deepEqual(codes(other).sort(), codes(line).sort(), `${id} ${i}`)
    }),
  )
})

test('both languages give the same numbers', () => {
  const numbers = (line) => (line.replace(/\[[^\]]*\]/g, '').match(/\d+/g) ?? []).sort() // a label can have one of its own
  help.en.forEach(({ id, text }, n) => text.forEach((line, i) => assert.deepEqual(numbers(help.th[n].text[i]), numbers(line), `${id} ${i}`)))
})

// When one of these fails, the text has to change too.
test('the numbers in the text are those of the code', () => {
  for (const [id, says, file, is] of [
    ['owner', /every 2 seconds/, 'watch', /const TICK: Duration = Duration::from_secs\(2\)/],
    ['force', /10 seconds/, 'stop', /const ASKED: Duration = Duration::from_secs\(10\)/],
    ['force', /3 seconds/, 'stop', /const DEV: Duration = Duration::from_secs\(3\)/],
    ['docker', /10 seconds/, 'stop', /docker::stop\(c, Some\(ASKED\)\)/],
    ['back', /2 more seconds/, 'state', /const AFTER: Duration = Duration::from_secs\(2\)/],
    ['log', /5 MB/, 'logs', /const MOST: u64 = 5 \* 1024 \* 1024/],
    ['net', /every hour/, 'update', /const HOUR: Duration = Duration::from_secs\(3600\)/],
    ['keys', /Ctrl\+Alt\+P/, 'settings', /shortcut: "Ctrl\+Alt\+P"/],
  ]) {
    assert.match(help.en.find((topic) => topic.id === id).text.join('\n'), says)
    assert.match(read(`src-tauri/src/${file}.rs`), is)
  }
})
