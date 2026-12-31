// The last check of a release, with the throwaway key and the signatures of update.rs.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { after, before, test } from 'node:test'
import { NAMES, problems, signed } from '../.github/signed.mjs'

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8')
const rust = read('src-tauri/src/update.rs')
const [KEY, GOOD, OLD, OTHER, FILE] = ['KEY', 'GOOD', 'OLD', 'OTHER', 'FILE'].map((name) => rust.match(new RegExp(`const ${name}: &str =\\s*"([^"]+)"`))[1])

let url, asked
/** GitHub sends the one who asks for a file to another place. */
const store = createServer((ask, answer) => {
  asked.push(['store', ask.headers.authorization])
  answer.end(FILE)
})
const server = createServer((ask, answer) => {
  asked.push([ask.url, ask.headers.authorization])
  if (ask.url === '/file') answer.end(FILE)
  else if (ask.url === '/moved') answer.writeHead(302, { Location: `http://127.0.0.1:${store.address().port}/` }).end()
  else if (ask.url === '/changed') answer.end('another HeldBy')
  else answer.writeHead(404).end()
})
before(async () => {
  await new Promise((done) => store.listen(0, '127.0.0.1', done))
  await new Promise((done) => server.listen(0, '127.0.0.1', done))
  url = `http://127.0.0.1:${server.address().port}`
})
after(() => (server.close(), store.close()))

/** A whole release, and what is different in it. */
const look = (change = {}, { version = '0.2.0', key = KEY } = {}) => {
  asked = []
  const all = Object.fromEntries(NAMES.map((name) => [name, { url: `${url}/file`, signature: GOOD }]))
  return problems(JSON.parse(JSON.stringify({ version, platforms: { ...all, ...change } })), key, '0.2.0', 'token')
}

test('a whole release has no problem, and each file is opened once', async () => {
  assert.deepEqual(await look(), [])
  assert.deepEqual(asked, [['/file', 'Bearer token']])
})

test('the token stays at GitHub', async () => {
  assert.deepEqual(await look(Object.fromEntries(NAMES.map((name) => [name, { url: `${url}/moved`, signature: GOOD }]))), [])
  assert.deepEqual(asked, [['/moved', 'Bearer token'], ['store', undefined]])
})

test('every name that an installed HeldBy looks for has to be there', async () => {
  for (const name of NAMES) assert.deepEqual(await look({ [name]: undefined }), [`${name} is not in latest.json`])
})

test('they are those of the bundles that can update themselves', () => {
  const { targets } = JSON.parse(read('src-tauri/tauri.conf.json')).bundle
  assert.deepEqual([...new Set(NAMES.map((name) => name.split('-').at(-1)))].sort(), targets.filter((one) => !['dmg', 'pacman'].includes(one)).sort())
})

test('a file that is gone, changed, old, or by someone else', async () => {
  const name = 'linux-x86_64-deb'
  const says = async (its) => (await look({ [name]: { url: `${url}/file`, signature: GOOD, ...its } })).join()
  assert.match(await says({ url: `${url}/deleted` }), /^linux-x86_64-deb: .*\/deleted does not open, 404$/)
  assert.match(await says({ url: 'http://127.0.0.1:1/' }), /does not open/)
  for (const its of [{ url: `${url}/changed` }, { signature: OTHER }, { signature: OLD }, { signature: '' }, { signature: 'nothing' }]) {
    assert.equal(await says(its), `${name} is not signed for 0.2.0 with the key in tauri.conf.json`, JSON.stringify(its))
  }
  // also under a name that is only there for others
  assert.equal((await look({ 'linux-x86_64': { url: `${url}/file`, signature: OTHER } })).length, 1)
})

test('another version, another key, or none', async () => {
  assert.deepEqual(await look({}, { version: '0.1.9' }), ['latest.json is for 0.1.9, not for 0.2.0'])
  for (const key of ['', OTHER]) assert.equal((await look({}, { key })).length, NAMES.length)
})

test('base64 that the updater does not take', () => {
  const takes = (signature, key) => signed(Buffer.from(FILE), signature, key, '0.2.0')
  assert.ok(takes(GOOD, KEY))
  const broken = (text) => [`${text}\n`, `${text} `, ` ${text}`, text.replace(/^.{40}/, '$&\n'), `${text}=`]
  for (const text of broken(KEY)) assert.ok(!takes(GOOD, text), JSON.stringify(text))
  // without its padding, and with a bit too many in the last letter
  for (const text of [...broken(GOOD), GOOD.replace(/==$/, ''), GOOD.replace(/g==$/, 'h==')]) assert.ok(!takes(text, KEY), JSON.stringify(text))
  // the lines inside are base64 too
  const inside = (text, line) => Buffer.from(Buffer.from(text, 'base64').toString().replace(line, '$& ')).toString('base64')
  assert.ok(!takes(GOOD, inside(KEY, /^RW.+$/m)) && !takes(inside(GOOD, /^RU.+$/m), KEY))
})

test('the version in a signature cannot be written by hand', () => {
  const text = (from, to) => Buffer.from(Buffer.from(from, 'base64').toString().replace(...to)).toString('base64')
  assert.ok(signed(Buffer.from(FILE), OLD, KEY, '0.1.5'))
  assert.ok(!signed(Buffer.from(FILE), text(OLD, ['version:0.1.5', 'version:0.2.0']), KEY, '0.2.0'))
})

test('the release runs only actions that nobody can change afterwards, and nothing from a cache', () => {
  const text = readFileSync(new URL('../.github/workflows/release.yml', import.meta.url), 'utf8')
  const uses = [...text.matchAll(/uses: (.*)/g)].map(([, action]) => action)
  assert.ok(uses.length > 5)
  assert.deepEqual(uses.filter((action) => !/^[\w/-]+@[0-9a-f]{40} # \S/.test(action)), [])
  const versions = [...text.matchAll(/^ *(?:node-)?version: (.*)/gm)].map(([, version]) => version.trim())
  assert.deepEqual(versions.filter((version) => !/^\d+\.\d+\.\d+$/.test(version)), [])
  assert.equal(versions.length, 3)
  assert.ok(!/^ *(cache|- uses: .*cache.*):/m.test(text) && !uses.some((action) => /cache/.test(action)))
})
