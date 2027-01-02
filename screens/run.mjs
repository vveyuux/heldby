// pnpm screens [name…] : opens the app in the WebView of a Mac with a mock in the place of Rust, and checks
// both screens in both themes and both languages. Needs macOS and the command line tools of Xcode.
// `pnpm screens readme` checks nothing: it takes the pictures for docs/, see tests/readme.js.
import { execFile, execFileSync } from 'node:child_process'
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { build, preview } from 'vite'
import { icons } from '../src/films.ts'
import { th } from '../src/th.ts'
import pkg from '../package.json' with { type: 'json' }

const here = import.meta.dirname
const out = join(here, '../node_modules/.cache/screens')
const read = (path) => readFileSync(join(here, path), 'utf8')
const screens = [
  ['popover', '376', '620'],
  ['board', '1000', '655'],
]

// What `credits` of Rust answers, from the set that the app embeds, and the icons in the pictures of How it works.
const set = JSON.parse(read('../src-tauri/icon-set/icons.json')).icons
const drawn = Object.fromEntries(set.filter((i) => i.s in icons).map(({ s, t, h, b, v }) => [s, { s, t, h, b, v }]))
const credits = set
  .filter((i) => i.l)
  .map((i) => ({ title: i.t, license: i.l, source: i.from, url: i.u, notice: i.c }))
const only = process.argv.slice(2)
const names = readdirSync(join(here, 'tests')).map((file) => file.slice(0, -3))
/** `board` is all of `board.js`, `board-map.js` and so on. */
const is = (name, part) => name === part || name.startsWith(`${part}-`)
for (const part of only) if (!names.some((name) => is(name, part))) throw Error(`No check named ${part}. There are: ${names.join(', ')}`)

rmSync(out, { recursive: true, force: true })
mkdirSync(out, { recursive: true })
execFileSync('swiftc', ['-O', join(here, 'window.swift'), '-o', join(out, 'window')], { stdio: 'inherit' })
await build({ logLevel: 'error', build: { outDir: join(out, 'dist') } })
// WebKit can run the page before its styles are there. Here they always come later, so what cannot wait for them fails every time.
const late = { name: 'late', configurePreviewServer: ({ middlewares }) => void middlewares.use((ask, _, next) => setTimeout(next, ask.url.endsWith('.css') ? 100 : 0)) }
const server = await preview({ logLevel: 'error', build: { outDir: join(out, 'dist') }, preview: { port: 0, open: false }, plugins: [late] })
const url = server.resolvedUrls.local[0]

for (const language of ['en', 'th']) {
  const known = { __language: language, __version: pkg.version, __th: th, __credits: credits, __icons: drawn, __err: [] }
  const errors = `addEventListener('error',e=>__err.push(e.message));addEventListener('unhandledrejection',e=>__err.push(String(e.reason)));`
  writeFileSync(join(out, `${language}.js`), `Object.assign(window,${JSON.stringify(known)});${errors}\n${read('mock/app.js')}`)
}
for (const name of names) {
  const end = `ok('no errors',!__err.length,__err);return out.join('\\n')`
  const help = [read('help.js'), is(name, 'board') ? read('board.js') : ''].join('\n')
  writeFileSync(join(out, `${name}.js`), `${help}\ntry{\n${read(`tests/${name}.js`)}\n}catch(e){out.push('THROW '+e.message)}\n${end}`)
}

/** The pictures of the README: only when they are asked for, in English, and sharp. */
const README = 'readme'
const check = ({ name, screen: [screen, width, height], theme, language }) =>
  new Promise((done) => {
    const label = `${name} ${screen} ${theme} ${language}`
    const [mock, picture, test] = [`${language}.js`, label.replaceAll(' ', '-'), `${name}.js`].map((file) => join(out, file))
    execFile(join(out, 'window'), [`${url}?screen=${screen}&check=${name}#8`, width, height, theme, mock, picture, test, ...(name === README ? ['sharp'] : [])], { timeout: 240_000 }, (error, said) => {
      const lines = said.trim().split('\n')
      const bad = lines.filter((line) => /^(FAIL|THROW) /.test(line))
      if (error || !lines[0]) bad.push(`THROW no answer ${error?.message ?? ''}`)
      done({ label, bad, good: lines.filter((line) => line.startsWith('ok ')).length })
    })
  })

// A check with the name of a screen is only for that one.
const on = (name) => {
  const its = screens.filter(([screen]) => is(name, screen))
  return its.length ? its : screens
}
const jobs = names
  .filter((name) => (only.length ? only.some((part) => is(name, part)) : name !== README))
  .flatMap((name) => on(name).flatMap((screen) => ['dark', 'light'].flatMap((theme) => (name === README ? ['en'] : ['en', 'th']).map((language) => ({ name, screen, theme, language })))))
const again = []
let good = 0
let failed = 0
const waiting = [...jobs]
async function worker() {
  for (let job = waiting.shift(); job; job = waiting.shift()) {
    const { label, bad, ...rest } = await check(job)
    if (bad.length) again.push(job)
    else good += rest.good
    console.log(bad.length ? `?  ${label}\n     ${bad.join('\n     ')}` : `ok ${label}`)
  }
}
await Promise.all(Array.from({ length: 16 }, worker))
// The checks wait for animations, and a busy computer can be late. What fails once more, by itself, is wrong.
for (const job of again) {
  const { label, bad, ...rest } = await check(job)
  good += rest.good
  failed += bad.length
  console.log(bad.length ? `FAIL ${label}\n     ${bad.join('\n     ')}` : `ok ${label}, the second time`)
}
console.log(`${jobs.length} runs, ${good} checks passed, ${failed} failed. Pictures are in ${out}`)
await server.close()
process.exit(failed ? 1 : 0)
