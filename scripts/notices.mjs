// node scripts/notices.mjs : collects the licence files of every package that is in HeldBy into src/licences/packages.json, which Credits shows.
// Run it when `pnpm test` says that a package is missing. scripts/notices.left-out.txt has the crates that are only there to build or to test.
// node scripts/notices.mjs <toolchain> : the same, and reads the notices of Rust's standard library again, into scripts/notices.std.json.
// That is a folder of rustup, such as ~/.rustup/toolchains/stable-..., after `rustup component add rust-src`. The Rust of Homebrew has no whole list.
import assert from 'node:assert'
import { execFileSync } from 'node:child_process'
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { basename, dirname, join } from 'node:path'
import { build } from 'vite'

const root = join(import.meta.dirname, '..')
const targets = ['aarch64-apple-darwin', 'x86_64-apple-darwin', 'x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']
const ours = join(root, 'src-tauri/Cargo.toml')
const cargo = (manifest, ...args) => execFileSync('cargo', [...args, '--locked', '--manifest-path', manifest], { encoding: 'utf8', maxBuffer: 1e9, env: { ...process.env, RUSTC_BOOTSTRAP: '1' } })
/** By code, so that it is the same on every computer. */
const sorted = (all) => [...all].sort((a, b) => (a < b ? -1 : +(a > b)))

/** Not the graph of `cargo metadata`: that one mixes in what only the tests and the build turn on. What is in a folder here is not a package of others. */
const tree = (manifest, ...features) =>
  new Set(
    targets
      .flatMap((target) => cargo(manifest, 'tree', '--target', target, '-e', 'normal,no-proc-macro', '--prefix', 'none', '-f', '{p}', ...features).split('\n'))
      .filter((line) => line && !line.includes(' (/'))
      .map((line) => line.split(' ').slice(0, 2).join(' ').replace(' v', ' ')),
  )
const shipped = tree(ours)
const crates = JSON.parse(cargo(ours, 'metadata', '--format-version', '1')).packages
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

const words = (text) => text.replace(/\s+/g, ' ').trim()
const isNotice = (path) => /^((un)?licen[sc]e|copying|notice|copyright)/i.test(basename(path)) && !path.endsWith('.rs')
/** The licence files in a folder, but not those in `vendor`: libdbus-sys takes the D-Bus of the system, and Rust has packages for every system there. */
const filesOf = (folder) => sorted(readdirSync(folder, { recursive: true }).filter((it) => isNotice(it) && !/^vendor\b/.test(it) && statSync(join(folder, it)).isFile()))

/** The same text once, with all the packages that have it. `from` is for a text that was not in the package, by its address. */
const texts = new Map()
function add(name, raw, from) {
  const text = raw.replaceAll('\r', '').trim()
  const same = words(text)
  if (!texts.has(same)) texts.set(same, { of: new Set(), from: {}, text })
  const it = texts.get(same)
  it.of.add(name)
  if (from) (it.from[from] ??= []).push(name)
}

/** These name no repository. The one here has the very commit that the crate names, as does its sister crate libappindicator, which has the same files. */
const HOMES = { 'libappindicator-sys': 'https://github.com/tauri-apps/libappindicator-rs' }
const asked = new Map()
const get = async (url) => {
  const answer = await fetch(url)
  if (!answer.ok) throw Error(`${url}: HTTP ${answer.status}`)
  return answer
}
/** The licence files at the top of the repository a crate was made from, as they were then. */
async function atHome({ name, repository, folder }) {
  const home = (repository ?? HOMES[name])?.match(/^https:\/\/github\.com\/([^/]+\/[^/.]+)/)?.[1]
  const info = join(folder, '.cargo_vcs_info.json')
  if (!home || !existsSync(info)) return []
  const commit = JSON.parse(readFileSync(info, 'utf8')).git.sha1
  const list = `https://api.github.com/repos/${home}/contents?ref=${commit}`
  if (!asked.has(list)) {
    const files = (await (await get(list)).json()).filter(({ type, name }) => type === 'file' && isNotice(name))
    asked.set(list, await Promise.all(files.map(async ({ html_url, download_url }) => ({ from: html_url, text: await (await get(download_url)).text() }))))
  }
  return asked.get(list)
}

/** webview2-com-sys puts a library of Microsoft into the .exe, and has no notice of it. Its version is WEBVIEW2_VERSION in crates/update-bindings/src/main.rs of webview2-rs. */
const SDK = '1.0.3800.47'
const LIBRARY = 'x64/WebView2LoaderStatic.lib'
async function microsoft({ folder }) {
  const temp = mkdtempSync(join(tmpdir(), 'heldby-webview2-'))
  try {
    const pack = join(temp, 'sdk.zip')
    writeFileSync(pack, Buffer.from(await (await get(`https://www.nuget.org/api/v2/package/Microsoft.Web.WebView2/${SDK}`)).arrayBuffer()))
    const inside = (file) => execFileSync('unzip', ['-p', pack, file], { maxBuffer: 1e9 })
    assert(inside(`build/native/${LIBRARY}`).equals(readFileSync(join(folder, LIBRARY))), `webview2-com-sys has another WebView2 SDK than ${SDK}`)
    for (const file of ['LICENSE.txt', 'NOTICE.txt']) add(`Microsoft WebView2 SDK ${SDK}`, inside(file).toString(), `https://www.nuget.org/packages/Microsoft.Web.WebView2/${SDK}`)
  } finally {
    rmSync(temp, { recursive: true, force: true })
  }
}
await microsoft(packages.find(({ name }) => name === 'webview2-com-sys'))

const std = join(root, 'scripts/notices.std.json')
if (process.argv[2]) {
  const [rust, doc] = ['lib/rustlib/src/rust/library', 'share/doc/rust'].map((it) => join(process.argv[2], it))
  const version = readFileSync(join(process.argv[2], 'lib/rustlib/multirust-channel-manifest.toml'), 'utf8').match(/^\[pkg\.rustc\]\nversion = "([\d.]+)/m)[1]
  // The rest of that file is about every package for building and testing the library on every system. Those that are in it come from their own files.
  const own = readFileSync(join(doc, 'COPYRIGHT-library.html'), 'utf8').split('<h2 id="out-of-tree-dependencies">')[0].split('<h2 id="short-version">')[1]
  const said = `<h2>${own}`.replace(/<[^>]+>/g, '').replace(/[ \t]+$/gm, '').replace(/^ +/gm, '  ').replace(/\n{3,}/g, '\n\n')
  const named = readdirSync(join(doc, 'licenses')).filter((file) => said.includes(file.replace('.txt', '')))
  const inside = [...tree(join(rust, 'std/Cargo.toml'), '--features', 'backtrace,panic-unwind')].map((name) => join('vendor', name.replace(' ', '-')))
  const files = [...named.map((file) => join(doc, 'licenses', file)), ...['.', ...inside].flatMap((folder) => filesOf(join(rust, folder)).map((file) => join(rust, folder, file)))]
  const all = [said, ...files.map((file) => readFileSync(file, 'utf8'))]
  const once = [...new Map(all.map((text) => [words(text), text])).values()]
  writeFileSync(std, `${JSON.stringify({ name: `Rust standard library ${version}`, inside: sorted(inside.map((folder) => basename(folder))), texts: once }, null, 1)}\n`)
}
const library = JSON.parse(readFileSync(std, 'utf8'))
for (const text of library.texts) add(library.name, text)

const [bare, sources] = [[], []]
for (const { name, version, license, authors, repository, folder, url } of packages) {
  const called = `${name} ${version}`
  const files = filesOf(folder)
  for (const file of files) add(called, readFileSync(join(folder, file), 'utf8'))
  const others = files.length ? [] : await atHome({ name, repository, folder })
  for (const { from, text } of others) add(called, text, from)
  if (!files.length && !others.length) bare.push({ name: called, licence: license, by: authors.map((it) => it.replace(/ *<.*>/, '')).join(', '), url: repository ?? url })
  if (/MPL|GPL/.test(license)) sources.push({ name: called, licence: license, url })
}
const byName = (all) => all.sort((a, b) => (a.name < b.name ? -1 : 1))
const list = [...texts.values()].map(({ of, from, text }) => ({ of: sorted(of), ...(Object.keys(from).length && { from }), text })).sort((a, b) => (`${a.of}` < `${b.of}` ? -1 : 1))

const out = join(root, 'src/licences/packages.json')
const before = existsSync(out) ? statSync(out).size : 0
writeFileSync(out, `${JSON.stringify({ sources: byName(sources), bare: byName(bare), texts: list }, null, 1)}\n`)
writeFileSync(join(root, 'scripts/notices.left-out.txt'), `${sorted(locked.filter((name) => !shipped.has(name))).join('\n')}\n`)
console.log(`${packages.length} packages, ${list.length} texts, ${bare.length} without a licence file, ${before} -> ${statSync(out).size} bytes`)
for (const { name, licence, by } of bare) console.log(`  ${name}: ${licence} ${by}`)
