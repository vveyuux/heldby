import assert from 'node:assert'
import { existsSync, readFileSync } from 'node:fs'
import { test } from 'node:test'

test('the app has the text of every licence of an icon', () => {
  const { icons } = JSON.parse(readFileSync(new URL('../src-tauri/icon-set/icons.json', import.meta.url), 'utf8'))
  const missing = [...new Set(icons.flatMap((i) => i.l ?? []))].filter((l) => !existsSync(new URL(`licences/${l}.txt`, import.meta.url)))
  assert.deepEqual(missing, [])
})
