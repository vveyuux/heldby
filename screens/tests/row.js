const { entry, fail, of } = R,
  rows = () => $$('li', $('ul')),
  high = screen === 'board' ? 26 : 28,
  row = (port) => rows().find((l) => parseInt($('b', l).textContent) === port),
  box = $('ul').closest('.scroll, section'),
  key = (port) => $('[role=switch]', row(port)),
  button = (port, text) => $$('.note button', row(port)).find((b) => b.innerText.includes(text)),
  put = async (rows, ms = 60) => {
    await z(5) // the small screen waits for a look that is later than the press
    R.show(rows)
    await z(ms)
  },
  rest = () => z(1050)
await z(500)

look('8 rows')
await shot('8')
ok('8 rows, and an answer that came late is left out', rows().filter((l) => !l.inert).length === 7 && // the app is in the tray
   !row(9999), rows().length)
{
  const line = row(3000).getBoundingClientRect(),
    place = key(3000).getBoundingClientRect()
  ok('the place to press', place.width === 46 && place.height === high && line.height === high && place.top === line.top && place.right <= line.right, place)
  ok('a row says how many ports it has', /8080[^]*shop-api\s*\+1/.test(row(8080).innerText), row(8080).innerText)
  ok('a switch has a name', key(3000).getAttribute('aria-label') === '3000 shop-web' && key(3000).getAttribute('aria-checked') === 'true')
}

// The ring of the focus is seen on everything that can be pressed. A window without the focus shows none, so the rule gets a second name.
for (const sheet of document.styleSheets)
  for (const rule of [...sheet.cssRules])
    if (rule.selectorText?.includes(':focus-visible')) sheet.insertRule(rule.cssText.replaceAll(':focus-visible', '[data-ring]'), sheet.cssRules.length)
for (const [name, at, part] of [
  ['row', $('.pick', row(3000)), null],
  ['switch', key(3000), '::before'],
]) {
  at.dataset.ring = ''
  const s = getComputedStyle(at, part)
  ok(`the ring of the ${name}`, s.outlineStyle === 'solid' && contrast(color(s.outlineColor).slice(0, 3), ground(row(3000))) >= 3, [s.outlineStyle, s.outlineColor])
  delete at.dataset.ring
}

// Stopping, and what does not count as a press.
await rest()
click(key(3000), 2)
ok('the second click of a double click stops nothing', !count('stop'))
const held = new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true, cancelable: true })
key(3000).dispatchEvent(held)
ok('Enter that is held presses nothing', held.defaultPrevented)
click(key(3000))
ok('a click stops', count('stop') === 1 && last('stop').id === R.eight[0].id && last('stop').yes === 'no', R.calls)

const web = entry(3000, 'shop-web', { ...of('shop'), mem: 412e6 }),
  api = entry(4972, 'shop-api', of('shop')),
  mail = entry(4975, 'shop-mail', of('shop')),
  shared = fail('shared', { detail: 'turbo', ports: [3000, 4972], also: ['worker', 'extensions'], ask: 'warned' })
await put([web, api, mail])
await rest()
await put([{ ...web, fail: shared }, api, mail])
ok('it says who else goes, but not itself', /shop-api 4972/.test(row(3000).innerText) && /worker/.test(row(3000).innerText) && !/3000 shop|shop-web 3000/.test($('.note', row(3000)).innerText), row(3000).innerText)
click(key(4972))
click(button(3000, said('Stop anyway')))
ok('a row that moved takes no click, and a new button neither', count('stop') === 1, R.calls)
const first = button(3000, said('Stop anyway'))
await put([{ ...web, fail: { ...shared } }, api, mail])
ok('the same warning keeps its button', first === button(3000, said('Stop anyway')))
await rest()
click(first)
ok('after a second it does', count('stop') === 2 && last('stop').yes === 'warned', last('stop'))
await put([{ ...web, fail: { ...shared, more: [fail('removes', { ask: 'warned' })] } }, api, mail])
const second = button(3000, said('Stop anyway'))
ok('one more warning is a new button', second !== first && $$('.note .buttons button', row(3000)).length === 1)
click(second)
ok('which waits again', count('stop') === 2)
second.click()
ok('but not for the keyboard', count('stop') === 3)
await put([{ ...web, fail: fail('slow', { ask: 'force', more: [shared] }) }, api, mail])
ok('what was accepted is not said again', !/turbo/.test(row(3000).innerText) && !button(3000, said('Stop anyway')))
button(3000, said('Force close')).click()
ok('force is asked for by name', last('stop').yes === 'force')

const opens = { ...web, state: 'Starting', mem: null }
await put([opens])
key(3000).click()
ok('a row that starts has no way to stop it at first', count('stop') === 4 && !count('start') && !$('.cancel', row(3000)))
await put([{ ...opens, cancel: true, fail: fail('slow', { ask: 'force' }) }])
$('.cancel', row(3000)).click()
ok('then it can be cancelled', last('cancel').yes === 'no')
button(3000, said('Force close')).click()
ok('and forced, by the same way', last('cancel').yes === 'force' && count('stop') === 4)
await put([{ ...web, state: 'Stopping' }])
key(3000).click()
ok('a row that stops takes no more', count('stop') === 4 && !count('start'))

await put([{ ...web, state: 'Stopped', cmd: 'cut', again: 'Copy' }])
ok('a command to copy has no switch', !key(3000))
$('.copy', row(3000)).click()
await z(60)
ok('it is copied, and says that it may not be all', __copied === 'npm run dev' && row(3000).innerText.includes(said('This command may not work as it is. Check it first.')), row(3000).innerText)
await put([{ ...web, fail: fail('came_back', { detail: 'forever' }), keeper: 'forever' }])
button(3000, said('Stop {name}', { name: 'forever' })).click()
ok('the one who opens it again can be stopped', last('stop_keeper').id === web.id)
await put([{ ...web, locked: 'docker' }])
ok('a locked row says why, and has no switch', !key(3000) && /Docker/.test($('.note', row(3000)).innerText))

// A button that has just come takes no click of the mouse, also when the row says the same as before.
const slow = fail('slow', { ask: 'force' }),
  /** Rests on the first rows, gets the next ones, and clicks at once. */
  hasty = async (name, cmd, before, after, at) => {
    for (const rows of before) await put(rows)
    await rest()
    for (const rows of after) await put(rows)
    const n = count(cmd)
    click(at())
    ok(`${name} waits`, count(cmd) === n)
    await rest()
    click(at())
    ok(`${name} counts after a second`, count(cmd) === n + 1)
  }
const force = () => button(3000, said('Force close')),
  anyway = () => button(3000, said('Stop anyway')),
  toggle = () => key(3000)
await hasty('force that comes back', 'stop', [[{ ...web, fail: slow }]], [[{ ...web, state: 'Stopping', fail: slow }], [{ ...web, fail: slow }]], force)
await hasty('cancel', 'cancel', [[opens]], [[{ ...opens, cancel: true }]], () => $('.cancel', row(3000)))
await hasty('the switch of a row that was stopped', 'stop', [[{ ...web, state: 'Stopped' }]], [[web]], toggle)
await hasty('the switch of a row that was starting', 'stop', [[opens]], [[web]], toggle)
await hasty('the switch of a row that was locked', 'stop', [[{ ...web, locked: 'docker' }]], [[web]], toggle)
await hasty('the switch in the place of the copy button', 'start', [[{ ...web, state: 'Stopped', again: 'Copy' }]], [[{ ...web, state: 'Stopped' }]], toggle)
const back = { ...web, fail: fail('came_back', { detail: 'forever' }) }
await hasty('the button for the one who opens it again', 'stop_keeper', [[back]], [[{ ...back, keeper: 'forever' }]], () => button(3000, said('Stop {name}', { name: 'forever' })))
const warned = { ...web, fail: shared },
  other = { ...api, id: 'other', name: 'postgres' }
await hasty('a warning with another name in it', 'stop', [[warned, api]], [[warned, other]], anyway)
await put([warned, api])
const read = anyway()
read.focus()
await put([warned, other])
ok('and it is another button', anyway() !== read && /postgres 4972/.test(row(3000).innerText))
ok('the focus goes to the row, not to what nobody has read', document.activeElement === $('.pick', row(3000)), document.activeElement.outerHTML.slice(0, 90))
for (const [name, at, rows] of [
  ['stop anyway', anyway, [{ ...web, state: 'Stopping' }, other]],
  ['cancel', () => $('.cancel', row(3000)), [{ ...web, state: 'Stopping' }]],
]) {
  await put(name === 'cancel' ? [{ ...opens, cancel: true }] : [warned, other])
  at().focus()
  await put(rows)
  ok(`after ${name} the focus is on the row`, document.activeElement === $('.pick', row(3000)), document.activeElement.outerHTML.slice(0, 90))
}

// Copying.
const cut = { ...web, state: 'Stopped', cmd: 'cut', again: 'Copy' },
  unsure = said('This command may not work as it is. Check it first.'),
  set = { gone: ['tsup'], still: [], line: 'npm run all', whole: true, dir: '/Users/ann/code/shop' }
await put([{ ...cut, rest: set }])
$('.copy', row(3000)).click()
await z(60)
ok('it may not be all, also beside the command for all of them', row(3000).innerText.includes(unsure), row(3000).innerText)
await put([web])
await put([{ ...cut, cmd: 'whole' }])
ok('that is forgotten when the row changes', !row(3000).innerText.includes(unsure))
window.__nocopy = true
$('.copy', row(3000)).click()
await z(60)
{
  const code = $('code', row(3000))
  ok('a copy that failed says so, and the command can be selected', code?.innerText === 'npm run dev' && getComputedStyle(code).webkitUserSelect === 'text' && !$('.copy', row(3000)).ariaLabel.startsWith(said('Copied')), [row(3000).innerText, $('.copy', row(3000)).ariaLabel])
}
await put([{ ...cut, cmd: 'whole', mem: 5e6 }])
ok('and it stays when only the numbers change', $('code', row(3000))?.innerText === 'npm run dev', row(3000).innerText)
look('a copy that failed')
await shot('copy')
window.__nocopy = false
$('.copy', row(3000)).click()
await z(60)
ok('and the next one is fine', !$('code', row(3000)))

// Only new numbers: the row is still the one that was read.
await put([{ ...web, fail: shared }, api])
await rest()
for (const [name, at] of [
  ['the switch', () => key(4972)],
  ['stop anyway', anyway],
]) {
  await put([{ ...web, fail: shared }, api])
  await rest()
  for (let i = 1; i <= 4; i++) await put([{ ...web, mem: 412e6 + i * 9e6, started: web.started - i * 60, fail: structuredClone(shared) }, { ...api, mem: 96e6 + i * 5e6, started: api.started - i * 60 }], 20)
  const n = count('stop')
  click(at())
  ok(`${name} takes a click right after new numbers`, count('stop') === n + 1, count('stop') - n)
}

// The focus that goes to the row does not scroll the list.
{
  await put([{ ...web, fail: { ...shared, also: Array.from({ length: 90 }, (_, i) => `worker-with-a-name-${i}`) } }, ...R.many])
  anyway().focus({ preventScroll: true })
  box.scrollTop = 60
  await put([{ ...web, fail: slow }, ...R.many])
  ok('the list stays where it is', document.activeElement === $('.pick', row(3000)) && box.scrollTop === 60, box.scrollTop)
  box.scrollTop = 0
}

// The clock of the computer was set back.
R.show([mail], Date.now() - 36e5)
await z(60)
ok('an event counts, whatever the clock says', !!row(4975) && !row(3000))

// The place for the colours is broken or full.
{
  const { setItem } = Storage.prototype
  let port = 7100
  for (const [name, kept] of Object.entries({ null: 'null', number: '5', text: '"x"', list: '[7]', rubbish: '{', 'wrong colours': '{"/Users/ann/code/bad-1":9,"/Users/ann/code/bad-2":"z"}' })) {
    localStorage.setItem('colours', kept)
    await put([entry(++port, 'one', of('bad-1')), entry(port + 100, 'two', of('bad-2'))]).catch(() => {})
    ok(`rows with ${name} for colours`, !!row(port) && [port, port + 100].every((p) => /--p[0-3]\)/.test(row(p).style.getPropertyValue('--c'))), $('ul').innerText)
  }
  localStorage.removeItem('colours')
  Storage.prototype.setItem = () => {
    throw Error('full')
  }
  await put([entry(7300, 'one', of('full-1')), entry(7301, 'two', of('full-2'))]).catch(() => {})
  const was = row(7301)?.style.getPropertyValue('--c')
  await put([entry(7301, 'two', of('full-2'))]).catch(() => {})
  ok('rows when the storage is full, in the same colours', !!was && row(7301)?.style.getPropertyValue('--c') === was, [was, $('ul').innerText])
  Storage.prototype.setItem = setItem
}

// A new project leaves the others their colours.
const tone = (port) => row(port).style.getPropertyValue('--c').match(/--p\d/)[0]
await put([web, api])
{
  const was = [3000, 4972].map(tone)
  await put([entry(4000, 'admin', of('aaa')), entry(4001, 'docs', of('zzz')), web, api])
  ok('a new project does not change the others', String([3000, 4972].map(tone)) === String(was) && new Set([4000, 4001, 3000].map(tone)).size === 3, [was, [4000, 4001, 3000, 4972].map(tone)])
}
ok('nothing pops up on hover', !$$('[title]').length, $$('[title]').length)

// Every way a row can look.
const long = 'a-service-with-a-name-that-is-as-long-as-a-name-can-ever-be-1',
  folder = `/Users/ann/code/a folder with spaces/${long}`
const states = [
  { ...web, fail: { ...shared, ports: [4972, 4975, 7001], also: ['worker', 'tailwindcss', 'import', 'storybook', long, 'extensions'], more: [fail('removes'), fail('containers', { detail: 'docker' })] } },
  api,
  mail,
  entry(5432, 'postgres', { fail: fail('service', { detail: 'brew services stop postgresql@17', ask: 'warned' }) }),
  entry(5433, 'QEMU', { fail: fail('machine', { detail: 'QEMU', ask: 'warned' }) }),
  entry(5434, 'Notes', { fail: fail('unsaved', { ask: 'warned' }) }),
  entry(5437, 'try-control-plane', { fail: fail('cluster', { detail: 'try', ask: 'warned' }) }),
  entry(5438, 'minikube', { fail: fail('minikube', { detail: 'minikube', ask: 'warned' }) }),
  entry(5435, 'chroma', { fail: fail('slow', { ask: 'force' }) }),
]
const others = [
  entry(5436, 'worker', { fail: fail('force', { ask: 'force' }) }),
  entry(3001, 'admin', { state: 'Starting', mem: null }),
  entry(3002, long, { ...of('shop'), state: 'Starting', mem: null, cancel: true, fail: fail('slow', { ask: 'force' }) }),
  entry(3003, 'docs', { ...of('shop'), state: 'Stopping' }),
  entry(3004, 'gateway', { ...of('shop'), state: 'Stopped', rest: { gone: ['tsup'], still: ['concurrently', 'tailwindcss'], line: 'npm run dev', whole: false, dir: folder } }),
  entry(3005, 'images', { state: 'Stopped', fail: fail('exited', { detail: "Error: Cannot find module './config'" }) }),
  entry(3006, long, { ports: [61006, 61007, 61008], state: 'Stopped', again: 'Copy' }),
  entry(3007, 'email', { state: 'Stopped', again: 'No' }),
  entry(3008, 'radio', { fail: fail('came_back', { detail: long }), keeper: long }),
  entry(3009, 'wiki', { fail: fail('moved', { detail: '5174' }) }),
]
const locks = ['docker', 'group', 'system', 'airplay', 'other_user', 'wsl', 'windows'].map((locked, i) => (locked === 'other_user' ? { ...R.nobody(5000 + i), kind: 'App' } : entry(5000 + i, `locked-${i}`, { locked })))
for (const [name, rows] of Object.entries({ warnings: states, states: others, locked: locks })) {
  await put(rows)
  box.scrollTop = 0
  look(name)
  await shot(name)
  box.scrollTop = 1e6
  await shot(`${name}-end`)
}
for (const code of 'scan gone_folder no_program no_start taken docker_failed changed locked denied still_there busy not_saved shortcut_taken icon update updating'.split(' ')) {
  await put([{ ...web, fail: fail(code, { detail: folder }) }])
  look(code)
}

// A chosen row, also one that is stopped.
await put(R.eight.map((e, i) => (i === 1 ? { ...e, state: 'Stopped' } : e)))
for (const port of [5432, 4173]) {
  $('.pick', row(port)).click()
  await z(30)
  look(`${port} is chosen`)
}
await shot('chosen')

await put(R.many, 300)
box.scrollTop = 0
look('80 rows')
await shot('80')
ok('the list scrolls, the page does not', rows().length === 80 && box.scrollHeight > box.clientHeight && document.documentElement.scrollHeight <= innerHeight)
if (screen === 'popover') {
  const field = $('input')
  field.value = '3101'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  await z(60)
  ok('the others are gone, also for the keyboard', $$('li').filter((l) => l.offsetHeight).length === 1 && $$('li:not([inert])').length === 1, $$('li:not([inert])').length)
  calm.disabled = true
  R.show(R.many.map((e, i) => (i === 1 ? { ...e, ports: [9101] } : i === 2 ? { ...e, ports: [3101] } : e)))
  const high = () => $$('li').map((l) => l.offsetHeight).join()
  const at = high()
  await z(300)
  ok('an update folds at once', high() === at && row(3101).offsetHeight === 28 && row(9101).offsetHeight === 0, at)
  field.value = '310'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  await z(50)
  const half = row(3103).offsetHeight
  ok('typing folds softly', half > 0 && half < 28, half)
  calm.disabled = false
  field.value = '3101'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  R.emit('shown', Date.now())
  ok('to open keeps what was typed', field.value === '3101')
  R.emit('hidden')
  await z(60)
  ok('to close clears it', field.value === '' && document.activeElement === field)
  document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
  ok('Escape hides', count('hide') === 1)
}

await put([])
look('0 rows')
await shot('0')
ok('no rows says so', $('main').innerText.includes(said('No port is open')))
