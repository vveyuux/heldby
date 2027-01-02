// node scripts/budget.mjs [HeldBy.app] [--long] : how fast and how light HeldBy is on this Mac, and is that within the limits?
// It needs a build of its own, see docs/speed.md. Nobody sees or hears that one, and it never takes the keys.
// About three minutes, as only one thing can be measured at a time. --long looks at the memory instead, and takes about seven.
import { execFileSync, spawn } from 'node:child_process'
import { once } from 'node:events'
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:net'
import { homedir, tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { gzipSync } from 'node:zlib'

const root = join(import.meta.dirname, '..')
const long = process.argv.includes('--long')
const app = resolve(process.argv.slice(2).find((it) => !it.startsWith('--')) ?? join(root, 'src-tauri/target/release/bundle/macos/HeldBy.app'))
const program = join(app, 'Contents/MacOS/heldby')
const ID = 'app.heldby.budget'
const run = (command, ...args) => execFileSync(command, args, { encoding: 'utf8' }).trim()
const wait = (ms) => new Promise((done) => setTimeout(done, ms))

// Any other build would be the HeldBy of whoever works here.
if (!existsSync(program) || run('plutil', '-extract', 'CFBundleIdentifier', 'raw', join(app, 'Contents/Info.plist')) !== ID) throw Error(`${app} is not the build to measure, see docs/speed.md`)

const library = ['Application Support', 'Caches', 'HTTPStorages', 'Preferences', 'Saved Application State', 'WebKit'].map((it) => join(homedir(), 'Library', it))
/** What the measured app keeps, and nothing of another one. */
const forget = () => {
  for (const at of library) for (const it of existsSync(at) ? readdirSync(at) : []) if (it === ID || it.startsWith(`${ID}.`)) rmSync(join(at, it), { recursive: true, force: true })
}

const empty = createServer().listen(0, '127.0.0.1')
await once(empty, 'listening')
const { port } = empty.address()
empty.close()
const folder = mkdtempSync(join(tmpdir(), 'budget-'))
const env = { ...process.env, HELDBY_BUDGET: '1', HELDBY_BUDGET_PORT: `${port}` }

/** The running app, a server for it to stop, and what waits for a line of the app. */
let [held, server, hears] = [null, null, []]

/** The next line of the app that begins with this word, as numbers. */
function hear(word) {
  const line = new Promise((done, fail) => {
    const timer = setTimeout(() => fail(Error(`HeldBy never said "${word}"`)), 15_000)
    hears.push({ word, done: (numbers) => (clearTimeout(timer), done(numbers)) })
  })
  line.catch(() => {}) // whoever waits for it hears of it, maybe after another one that failed first
  return line
}
/** Asks the app for something, and waits for the line that begins with `word`. */
const ask = (wish, word) => {
  const heard = word && hear(word)
  held.stdin.write(`${wish}\n`)
  return heard
}

/** Starts it in the tray, and tells how long that took. */
async function start() {
  const began = Date.now()
  held = spawn(program, ['--hidden'], { env, cwd: folder, stdio: ['pipe', 'pipe', 'inherit'] })
  let rest = ''
  held.stdout.on('data', (text) => {
    const lines = (rest + text).split('\n')
    rest = lines.pop()
    for (const line of lines) {
      const [word, ...numbers] = line.split(' ')
      const at = hears.findIndex((it) => it.word === word)
      if (at >= 0) hears.splice(at, 1)[0].done(numbers.map(Number))
    }
  })
  const [at] = await hear('tray')
  return at - began
}
/** It quits by itself when nobody talks to it any more. */
async function quit() {
  const it = held
  held = null
  if (!it || it.exitCode !== null || it.signalCode) return
  const late = setTimeout(() => it.kill('SIGKILL'), 10_000)
  it.stdin.end()
  await once(it, 'exit')
  clearTimeout(late)
}

/** Starts HeldBy once more, which opens the small screen or closes it with `--small`. */
const again = () => spawn(program, ['--small'], { env, cwd: folder, stdio: 'ignore' })
async function open() {
  const [asked, drawn, began] = [hear('toggle'), hear('popover'), Date.now()]
  again()
  const [[at], [seen]] = await Promise.all([asked, drawn])
  return [seen - at, seen - began]
}
async function close() {
  const asked = hear('toggle')
  again()
  await asked
}
async function board() {
  const drawn = hear('board')
  const [at] = await ask('board', 'ask')
  return (await drawn)[0] - at
}

/** A small server on the port, in a folder that is no project. It ends with this script, however that ends. */
async function serve() {
  server = spawn(process.execPath, ['-e', `process.stdin.resume().on('end', process.exit); require('http').createServer().listen(${port}, () => console.log(1))`], { cwd: folder, stdio: ['pipe', 'pipe', 'inherit'] })
  server.gone = once(server, 'exit').then(() => Date.now())
  await once(server.stdout, 'data')
}

/** Every process of the app, and all the CPU time that they and the commands of HeldBy have used, in ms. */
async function used() {
  const [commands, ...pids] = await ask('pids', 'pids')
  const times = run('ps', '-o', 'time=', '-p', pids.join()).split('\n')
  const ms = (time) => time.trim().split(/[-:]/).reduce((all, part) => all * 60 + +part, 0) * 1000
  return { pids, ms: times.reduce((all, time) => all + ms(time), commands), at: performance.now() }
}
/** The share of one core in this many seconds. */
async function cpu(seconds = 20) {
  const before = await used()
  await wait(seconds * 1000)
  const after = await used()
  return ((after.ms - before.ms) / (after.at - before.at)) * 100
}
/** In MB, as the Activity Monitor counts it. */
async function memory() {
  const { pids } = await used()
  const sizes = run('footprint', ...pids.flatMap((pid) => ['-p', pid])).matchAll(/\]: .*Footprint: ([\d.]+) (KB|MB|GB)/g)
  const all = [...sizes].map(([, size, unit]) => size * { KB: 1 / 1024, MB: 1, GB: 1024 }[unit])
  if (all.length !== pids.length) throw Error('footprint did not tell all of them')
  return all.reduce((sum, size) => sum + size, 0)
}

let failed = false
/** One line of the table. The slowest one has to keep the limit. */
function tell(what, values, unit, limit = Infinity, digits = 0) {
  const all = [values].flat().sort((a, b) => a - b)
  const middle = (all[(all.length - 1) >> 1] + all[all.length >> 1]) / 2
  const bad = all.at(-1) > limit
  failed ||= bad
  const said = [middle, ...(all.length > 1 ? [all.at(-1)] : [])].map((n) => `${n.toFixed(digits)} ${unit}`)
  console.log(`${bad ? 'FAIL' : 'ok  '} ${what.padEnd(44)}${said[0].padStart(10)}${(said[1] ?? '').padStart(10)}${limit < Infinity ? `   at most ${limit} ${unit}` : ''}`)
}

function sizes() {
  const kb = (path) => +run('du', '-sk', path).split('\t')[0]
  const images = join(app, '../../dmg')
  const image = existsSync(images) && readdirSync(images).find((it) => it.endsWith('.dmg'))
  if (image) tell('The .dmg', statSync(join(images, image)).size / 1e6, 'MB', Infinity, 2)
  tell('The app on the disk', (kb(app) * 1024) / 1e6, 'MB', Infinity, 2)
  const assets = join(root, 'dist/assets')
  const all = (end) => readdirSync(assets).filter((it) => end.test(it)).map((it) => readFileSync(join(assets, it)))
  const sum = (files) => files.reduce((all, file) => all + file.length, 0) / 1000
  tell('JavaScript, packed', sum(all(/\.js$/).map((file) => gzipSync(file))), 'KB')
  tell('Fonts, packed', sum(all(/\.woff2?$/)), 'KB')
}

async function short() {
  sizes()
  const starts = []
  for (let i = 0; i < 10; i++) {
    await quit()
    starts.push(await start())
    await wait(300)
  }
  tell('Start, until the icon is there', starts, 'ms')
  await wait(2000)

  const [opens, whole, types, stops] = [[], [], [], []]
  for (let i = 0; i < 10; i++) {
    await serve()
    const [shown, all] = await open()
    opens.push(shown)
    whole.push(all)
    const pressed = hear('pressed')
    const [from, to] = await ask('type', 'typed')
    types.push(to - from)
    const [at] = await pressed
    stops.push((await server.gone) - at)
    await close()
    await wait(2500) // until it does not look any more who opens the server again
  }
  tell('Small screen, from the click until drawn', opens, 'ms', 150)
  tell('The same by starting HeldBy again', whole, 'ms')
  tell('Typing, until the list has changed', types, 'ms', 100)
  tell('Enter, until the port is free', stops, 'ms')
  const boards = []
  for (let i = 0; i < 10; i++) {
    boards.push(await board())
    await wait(300)
    ask('close')
    await wait(300)
  }
  tell('Big window, until drawn', boards, 'ms')
  const scans = []
  let count = 0
  for (let i = 0; i < 10; i++) {
    const [ms, processes] = await ask('scan', 'scan')
    scans.push(ms)
    count = processes
    await wait(100)
  }
  tell(`One look at ${count} processes`, scans, 'ms', Infinity, 1)

  const rest = () => wait(5000)
  await rest()
  tell('CPU, all closed', await cpu(), '%', 0.5, 2)
  tell('Memory, all closed', await memory(), 'MB')
  await open()
  await rest()
  tell('CPU, small screen open', await cpu(), '%', Infinity, 2)
  await close()
  await board()
  await rest()
  tell('CPU, big window in use', await cpu(), '%', Infinity, 2)
  tell('Memory, big window open', await memory(), 'MB')
  ask('point')
  await wait(1000)
  tell('CPU, with the pointer on its map', await cpu(), '%', Infinity, 2)
  ask('leave')
  ask('away')
  await wait(8000) // it goes on moving for a moment, see src/awake.ts
  // a whole minute, as that is how often it reads everything then
  tell('CPU, big window without the focus', await cpu(60), '%', 1.5, 2)
}

async function old() {
  await start()
  await wait(2000)
  let first = 0
  for (let i = 0; i < 50; i++) {
    await open()
    await wait(200)
    await close()
    await board()
    await wait(200)
    ask('close')
    await wait(100)
    if (i && i < 49) continue
    await wait(10_000)
    const now = await memory()
    first ||= now
    tell(i ? 'Memory, after opening both 50 times' : 'Memory, after opening both once', now, 'MB', i ? Math.round(first * 1.1) : Infinity)
  }
  await board()
  await wait(300_000)
  tell('Memory, big window open for 5 minutes', await memory(), 'MB')
}

async function clean() {
  await quit()
  server?.kill()
  await wait(500) // the pages end after the app
  forget()
  rmSync(folder, { recursive: true, force: true })
}
for (const signal of ['SIGINT', 'SIGTERM']) process.once(signal, () => void clean().finally(() => process.exit(1)))

forget()
mkdirSync(join(library[0], ID), { recursive: true })
writeFileSync(join(library[0], ID, 'settings.json'), '{"sound":false}')
try {
  console.log(`${''.padEnd(49)}${'middle'.padStart(10)}${'slowest'.padStart(10)}`)
  await (long ? old() : short())
} finally {
  await clean()
}
process.exit(failed ? 1 : 0)
