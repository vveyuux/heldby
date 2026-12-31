import assert from 'node:assert'
import { existsSync, readFileSync } from 'node:fs'
import { test } from 'node:test'

test('the app has the text of every licence of an icon', () => {
  const { icons } = JSON.parse(readFileSync(new URL('../src-tauri/icon-set/icons.json', import.meta.url), 'utf8'))
  const missing = [...new Set(icons.flatMap((i) => i.l ?? []))].filter((l) => !existsSync(new URL(`licences/${l}.txt`, import.meta.url)))
  assert.deepEqual(missing, [])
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
