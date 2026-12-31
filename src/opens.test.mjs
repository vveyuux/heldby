import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

test('the pages can open a port of this computer in the browser, and nothing else', () => {
  const { permissions } = JSON.parse(readFileSync(new URL('../src-tauri/capabilities/default.json', import.meta.url), 'utf8'))
  const opens = permissions.filter((one) => (one.identifier ?? one).startsWith('opener:'))
  assert.deepEqual(opens.map((one) => one.identifier), ['opener:allow-open-url'])
  // these patterns mean the same in the language of Tauri and as a RegExp
  const may = (url) => opens[0].allow.some((one) => RegExp(`^${one.url}$`).test(url))
  for (const port of [1, 80, 443, 3000, 65535]) assert.ok(may(`http://localhost:${port}`), port)
  for (const url of ['https://example.com', 'http://example.com:3000', 'http://localhost:1@example.com', 'http://localhost', 'http://localhost:', 'mailto:a@example.com', 'file:///etc/hosts']) assert.ok(!may(url), url)
})
