import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pressed, spoken } from './keys.ts'

const press = (code, ...held) => pressed({ code, key: '', ...Object.fromEntries(['ctrl', 'alt', 'shift', 'meta'].map((k) => [`${k}Key`, held.includes(k)])) }, true)

test('two keys are held and a third is pressed', () => {
  assert.equal(press('KeyP', 'ctrl', 'alt'), 'Ctrl+Alt+P')
  assert.equal(press('Digit5', 'meta', 'shift'), 'Shift+Super+5')
  assert.equal(press('Space', 'ctrl', 'shift'), 'Ctrl+Shift+Space')
  assert.equal(press('F5', 'ctrl', 'meta'), 'Ctrl+Super+F5')
  // what other apps need, what is not over yet, and what no system takes
  for (const [code, ...held] of [['KeyP'], ['KeyC', 'ctrl'], ['KeyC', 'meta'], ['KeyA', 'shift'], ['KeyP', 'alt', 'shift'], ['AltLeft', 'ctrl', 'alt'], ['Escape', 'ctrl', 'alt'], ['IntlBackslash', 'ctrl', 'alt'], ['', 'ctrl', 'alt']])
    assert.equal(press(code, ...held), null, code)
})

test('by the letter where the system takes letters', () => {
  // The key right of Tab on a French keyboard. A Mac takes the place, Windows and X11 the letter.
  const e = { code: 'KeyQ', key: 'a', ctrlKey: true, altKey: false, shiftKey: true, metaKey: false }
  assert.deepEqual([pressed(e, true), pressed(e, false)], ['Ctrl+Shift+Q', 'Ctrl+Shift+A'])
  assert.equal(pressed({ ...e, code: 'Semicolon', key: 'M' }, false), 'Ctrl+Shift+M')
  // neither AltGr nor another script has a letter that counts
  for (const key of ['@', 'ๆ', 'é', 'Dead']) assert.equal(pressed({ ...e, key }, false), 'Ctrl+Shift+Q', key)
})

test('they are written as on the keyboard', () => {
  assert.equal(spoken('Ctrl+Alt+P', true), '⌃⌥P')
  assert.equal(spoken('Ctrl+Alt+P', false), 'Ctrl+Alt+P')
  assert.equal(spoken('Shift+Super+BracketLeft', true), '⇧⌘[')
  assert.equal(spoken('Shift+Super+ArrowUp', false), 'Shift+Win+↑')
})
