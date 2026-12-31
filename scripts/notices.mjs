// node scripts/notices.mjs : collects the licence files of every package that is in HeldBy into src/licences/packages.json, which Credits shows.
// Run it when `pnpm test` says that a package is missing. scripts/notices.left-out.txt has the crates that are only there to build or to test.
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { basename, dirname, join } from 'node:path'
import { build } from 'vite'

const root = join(import.meta.dirname, '..')
const targets = ['aarch64-apple-darwin', 'x86_64-apple-darwin', 'x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']
const cargo = (...args) => execFileSync('cargo', [...args, '--locked', '--manifest-path', join(root, 'src-tauri/Cargo.toml')], { encoding: 'utf8', maxBuffer: 1e9 })
/** By code, so that it is the same on every computer. */
const sorted = (all) => [...all].sort((a, b) => (a < b ? -1 : +(a > b)))

/** Not the graph of `cargo metadata`: that one mixes in what only the tests and the build turn on. */
const shipped = new Set(
  targets
    .flatMap((target) => cargo('tree', '--target', target, '-e', 'normal,no-proc-macro', '--prefix', 'none', '-f', '{p}').split('\n'))
    .map((line) => line.split(' ').slice(0, 2).join(' ').replace(' v', ' '))
    .filter((name) => name && !name.startsWith('heldby ')),
)
const crates = JSON.parse(cargo('metadata', '--format-version', '1')).packages
const locked = crates.filter(({ source }) => source).map(({ name, version }) => `${name} ${version}`)

/** What Vite puts into the pages. The fonts have their own place in Credits. */
const { output } = [await build({ root, logLevel: 'error', build: { write: false, license: { fileName: 'licences.json' } } })].flat()[0]
const modules = JSON.parse(output.find(({ fileName }) => fileName === 'licences.json').source).map(({ name }) => join(root, 'node_modules', name))

const packages = [
  ...crates
    .filter(({ name, version }) => shipped.has(`${name} ${version}`))
    .map((it) => ({ ...it, folder: dirname(it.manifest_path), url: `https://crates.io/crates/${it.name}/${it.version}` })),
  ...modules.map((folder) => ({ ...JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8')), folder, authors: [], url: '' })),
]

/** The same text once, with all the packages that have it. */
const texts = new Map()
const [bare, sources] = [[], []]
for (const { name, version, license, authors, repository, folder, url } of packages) {
  const called = `${name} ${version}`
  // libdbus-sys has the source of D-Bus with it, but takes the one of the system
  const files = readdirSync(folder, { recursive: true }).filter((it) => /^((un)?licen[sc]e|copying|notice|copyright)/i.test(basename(it)) && !/\.rs$|^vendor\b/.test(it) && statSync(join(folder, it)).isFile())
  for (const file of sorted(files)) {
    const text = readFileSync(join(folder, file), 'utf8').replaceAll('\r', '').trim()
    const same = text.replace(/\s+/g, ' ')
    if (!texts.has(same)) texts.set(same, { of: new Set(), text })
    texts.get(same).of.add(called)
  }
  if (!files.length) bare.push({ name: called, licence: license, by: authors.map((it) => it.replace(/ *<.*>/, '')).join(', '), url: repository ?? url })
  if (/MPL|GPL/.test(license)) sources.push({ name: called, licence: license, url })
}
const byName = (all) => all.sort((a, b) => (a.name < b.name ? -1 : 1))
const list = [...texts.values()].map(({ of, text }) => ({ of: sorted(of), text })).sort((a, b) => (`${a.of}` < `${b.of}` ? -1 : 1))

const out = join(root, 'src/licences/packages.json')
const before = existsSync(out) ? statSync(out).size : 0
writeFileSync(out, `${JSON.stringify({ sources: byName(sources), bare: byName(bare), texts: list }, null, 1)}\n`)
writeFileSync(join(root, 'scripts/notices.left-out.txt'), `${sorted(locked.filter((name) => !shipped.has(name))).join('\n')}\n`)
console.log(`${packages.length} packages, ${list.length} texts, ${bare.length} without a licence file, ${before} -> ${statSync(out).size} bytes`)
for (const { name, licence, by } of bare) console.log(`  ${name}: ${licence} ${by}`)
