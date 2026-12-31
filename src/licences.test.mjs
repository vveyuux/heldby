import assert from 'node:assert'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'

test('the app has the text of every licence of an icon', () => {
  const { icons } = JSON.parse(readFileSync(new URL('../src-tauri/icon-set/icons.json', import.meta.url), 'utf8'))
  const missing = [...new Set(icons.flatMap((i) => i.l ?? []))].filter((l) => !existsSync(new URL(`licences/${l}.txt`, import.meta.url)))
  assert.deepEqual(missing, [])
})

test('every package in the app is in the credits, with its licence or what it says about itself', () => {
  const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8').replaceAll('\r', '')
  const { sources, bare, texts } = JSON.parse(read('licences/packages.json'))
  const shown = new Set([...bare.map(({ name }) => name), ...texts.flatMap((one) => one.of)])
  const leftOut = new Set(read('../scripts/notices.left-out.txt').trim().split('\n'))
  const again = 'run node scripts/notices.mjs'

  const crates = [...read('../src-tauri/Cargo.lock').matchAll(/name = "(.+)"\nversion = "(.+)"\nsource/g)].map(([, name, version]) => `${name} ${version}`)
  assert.ok(crates.length > 400)
  assert.deepEqual(crates.filter((name) => !shown.has(name) && !leftOut.has(name)), [], again)
  assert.deepEqual([...leftOut].filter((name) => shown.has(name) || !crates.includes(name)), [], again)
  // One that only the tests had can go into the app, and then Cargo.lock stays as it is.
  const parts = read('../src-tauri/Cargo.toml').split(/^\[(.+)\]$/m)
  const direct = parts.flatMap((part, i) => (/^(target\..*\.)?dependencies$/.test(parts[i - 1]) ? [...part.matchAll(/^([\w-]+) = /gm)].map(([, name]) => name) : []))
  assert.ok(direct.length > 12)
  const named = (name) => [...shown].some((one) => one.startsWith(`${name} `))
  assert.deepEqual(direct.filter((name) => !named(name)), [], again)

  // The fonts have a test of their own.
  const pages = readdirSync(new URL('.', import.meta.url)).filter((file) => /\.(ts|svelte)$/.test(file))
  const imports = pages.flatMap((file) => [...read(file).matchAll(/from '((?:@[^/']+\/)?[^./'][^/']*)/g)].map(([, name]) => name))
  const { dependencies } = JSON.parse(read('../package.json'))
  const modules = new Set([...imports, ...Object.keys(dependencies)].filter((name) => !name.startsWith('@fontsource')))
  assert.ok(modules.has('svelte'))
  assert.deepEqual([...modules].map((name) => `${name} ${JSON.parse(read(`../node_modules/${name}/package.json`)).version}`).filter((name) => !shown.has(name)), [], again)

  // A text from elsewhere is that of the commit or the version that the package was made from, so it cannot change.
  const taken = texts.flatMap(({ of, from = {} }) => Object.entries(from).flatMap(([url, names]) => names.map((name) => [url, name, of.includes(name)])))
  assert.ok(taken.length > 25)
  assert.deepEqual(taken.filter(([url, , its]) => !its || !/^https:\/\/(github\.com\/[^/]+\/[^/]+\/blob\/[0-9a-f]{40}\/[^/]+|www\.nuget\.org\/packages\/[\w.]+\/[\d.]+)$/.test(url)), [])
  // It is in the library that webview2-com-sys links into the .exe.
  assert.ok(taken.some(([url, name]) => url.includes('/Microsoft.Web.WebView2/') && name.startsWith('Microsoft WebView2 SDK ')))
  const library = JSON.parse(read('../scripts/notices.std.json'))
  assert.ok(shown.has(library.name) && library.inside.length > 5)
  assert.ok(texts.filter((one) => one.of.includes(library.name)).length > 10)

  assert.ok(texts.every(({ text }) => text.length > 100) && bare.every(({ licence, url }) => licence && url))
  assert.deepEqual(sources.map(({ url }) => url), ['https://crates.io/crates/option-ext/0.2.0'], 'who asks for it is told where the source is')
})

test('every font of the app is in the credits, with its own copyright line and the text of its licence', () => {
  const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8')
  const fonts = [...new Set([...read('app.css').matchAll(/@import '(@fontsource[^/]*\/[^/']+)/g)].map(([, name]) => name))]
  const { dependencies } = JSON.parse(read('../package.json'))
  assert.deepEqual(fonts.sort(), Object.keys(dependencies).filter((name) => name.startsWith('@fontsource')).sort())
  const credits = read('Credits.svelte')
  /** Without the lines, as they break elsewhere. */
  const words = (text) => text.slice(text.indexOf('SIL OPEN FONT LICENSE')).replace(/\s+/g, ' ').trim()
  for (const font of fonts) {
    const { license } = JSON.parse(read(`../node_modules/${font}/package.json`))
    const own = read(`../node_modules/${font}/LICENSE`)
    const name = font.split('/')[1].replace(/(^|-)(\w)/g, (_, gap, letter) => (gap && ' ') + letter.toUpperCase())
    assert.ok(credits.includes(`['${name}', '${license}', '${own.split('\n')[0].trim()}']`), `${font} is not in Credits.svelte as in its LICENSE`)
    assert.equal(words(read(`licences/${license}.txt`)), words(own), `${font} has another text`)
  }
})
