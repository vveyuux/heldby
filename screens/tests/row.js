const { entry, fail, of } = R,
  row = (port) => $$('li').find((l) => $('b', l).firstChild.data.trim() === `${port}`),
  key = (port) => $('[role=switch]', row(port)),
  button = (port, text) => $$('.note button', row(port)).find((b) => b.innerText.includes(text)),
  put = async (rows, ms = 60) => {
    R.show(rows)
    await z(ms)
  },
  rest = () => z(1050)
await z(500)

look('8 rows')
await shot('8')
ok('8 rows', $$('li').length === 8, $$('li').length)
{
  const line = row(3000).getBoundingClientRect(),
    place = key(3000).getBoundingClientRect()
  ok('the place to press', place.width === 46 && place.height === 39 && line.height === 39 && place.top === line.top && place.right <= line.right, place)
  ok('a row says how many ports it has', /8080\s*\+1/.test(row(8080).innerText), row(8080).innerText)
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
ok('it is copied, and says that it may not be all', __copied === 'npm run dev' && row(3000).innerText.includes(said('This command may not be complete.')), row(3000).innerText)
await put([{ ...web, fail: fail('came_back', { detail: 'forever' }), keeper: 'forever' }])
button(3000, said('Stop {name}', { name: 'forever' })).click()
ok('the one who opens it again can be stopped', last('stop_keeper').id === web.id)
await put([{ ...web, locked: 'docker' }])
ok('a locked row says why, and has no switch', !key(3000) && /Docker/.test($('.note', row(3000)).innerText))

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
const locks = ['docker', 'group', 'system', 'airplay', 'other_user', 'wsl', 'windows'].map((locked, i) => entry(5000 + i, `locked-${i}`, { locked, kind: 'System' }))
for (const [name, rows] of Object.entries({ warnings: states, states: others, locked: locks })) {
  await put(rows)
  look(name)
  await shot(name)
  $('section').scrollTop = 1e6
  await shot(`${name}-end`)
}
for (const code of 'scan gone_folder no_program no_start taken docker_failed changed locked denied still_there busy not_saved shortcut_taken icon update'.split(' ')) {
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
look('80 rows')
await shot('80')
ok('the list scrolls, the page does not', $$('li').length === 80 && $('section').scrollHeight > $('section').clientHeight && document.documentElement.scrollHeight <= innerHeight)
if (screen === 'popover') {
  const field = $('input')
  field.value = '3101'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  await z(60)
  ok('the others are gone, also for the keyboard', $$('li').filter((l) => l.offsetHeight).length === 1 && $$('li:not([inert])').length === 1, $$('li:not([inert])').length)
  R.emit('shown', Date.now())
  ok('to open keeps what was typed', field.value === '3101')
  R.emit('hidden')
  await z(60)
  ok('to close clears it', field.value === '' && document.activeElement === field)
  document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
  ok('Escape hides', count('hide') === 1 && count('ready') === 1)
}

await put([])
look('0 rows')
await shot('0')
ok('no rows says so', $('main').innerText.includes(said('No port is open')))
