const { entry, nobody, fail, of, eight, answers } = R,
  [web, db, cache, api, blog, old, landing, claude] = eight,
  row = (port) => $$('li[data-id]').find((l) => parseInt($('b', l).textContent) === port),
  lines = () => $$('li[data-id]').map((l) => parseInt($('b', l).textContent)),
  key = (port) => $('[role=switch]', row(port)),
  pick = (port) => $('.pick', row(port)),
  project = (name) => $$('.project').find((p) => p.innerText.trim().startsWith(name)),
  /** The button that stops a whole project. */
  whole = (name) => $('button.gh', project(name)),
  note = (port, text) => $$('.note button', row(port)).find((b) => b.innerText.includes(text)),
  detail = $('.detail'),
  older = $('.older'),
  find = (box, text) => $$('button', box).find((b) => shown(b) && b.innerText.trim() === text),
  says = () => $('header [role=status]').innerText.trim(),
  stopIt = (port) => find(detail, said('Stop {name}', { name: port })),
  put = async (rows, at) => {
    await z(5)
    R.show(rows, at)
    await z(40)
  },
  /** Closes the window and opens it again. */
  open = async () => {
    R.emit('hidden')
    await z(20)
    R.emit('shown', Date.now())
    await z(20)
  },
  off = (ports, rows = eight) => rows.map((e) => (ports.includes(e.ports[0]) ? { ...e, state: 'Stopped', old: false } : e)),
  size = (width, height) => webkit.messageHandlers.size.postMessage([width, height]),
  /** The next one ends when `end()` is called, and until then nothing answers. */
  slow = (cmd = 'stop') => {
    const it = {}
    answers[cmd] = () => new Promise((end, no) => Object.assign(it, { end, no }))
    return it
  },
  tap = (key, o = {}) => {
    const e = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...o })
    document.activeElement.dispatchEvent(e)
    return e
  },
  /** Where the middle of it is on the page. */
  spot = (e) => {
    const { left, right, top, bottom } = e.getBoundingClientRect()
    return [(left + right) / 2, (top + bottom) / 2]
  },
  /** A click on whatever is there now, as that of a hand. */
  hit = ([x, y], detail = 1) => document.elementFromPoint(x, y).dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail, clientX: x, clientY: y })),
  middle = (e) => {
    const { top, bottom } = e.getBoundingClientRect()
    return (top + bottom) / 2
  },
  /** How much is drawn in a part of the map, in points of the page: 0 is nothing. */
  ink = (left, top, width, height, least = 60) => {
    const land = $('.map canvas'),
      box = land.getBoundingClientRect(),
      d = land.width / box.width,
      data = land.getContext('2d').getImageData((left - box.x) * d, (top - box.y) * d, width * d, height * d).data
    return data.reduce((sum, v, i) => sum + (i % 4 === 3 && v > least ? 1 : 0), 0) / (width * height * d * d)
  },
  /** The band just before the bar of a row. */
  band = (port) => ink(row(port).getBoundingClientRect().x - 80, middle(row(port)) - 8, 50, 16)
ok('nothing is clear before the ports were read', R.first.includes(said('Looking at the ports')) && !R.first.includes(said('Nothing has been left on.')), R.first)
await z(1300)

// As it opens.
look('open')
await shot('open')
ok('the header counts them', $('header').innerText.includes(said('{n} in use', { n: 8 })), $('header').innerText)
ok('all of the memory', /1\.46\s*GB/.test($('.total').innerText), $('.total').innerText)
ok('eight rows, and nothing scrolls', lines().length === 8 && $('.scroll').scrollHeight <= $('.scroll').clientHeight, [lines(), $('.scroll').scrollHeight, $('.scroll').clientHeight])
ok('the parts have the sizes of the design', $('.map').offsetHeight === 404 && detail.offsetHeight === 196, [$('.map').offsetHeight, detail.offsetHeight])
ok('every row is beside its band', eight.every(({ ports: [port] }) => band(port) > 0.03), eight.map(({ ports: [port] }) => +band(port).toFixed(2)))
ok('buttons without a window yet cannot be pressed', $$('header button').length === 2 && $$('header button').every((b) => b.disabled) && $('header').innerText.includes('0.1.0'), $('header').outerHTML)
ok('nothing pops up on hover', !$$('[title]').length)

ok('no ticks behind the name of a project', $$('.project').every((p) => color(getComputedStyle($('.name', p).parentElement).backgroundColor)[3] === 1))

// A project is stopped as a whole, with the number of what it stops. The apps are not one.
{
  const all = (n) => said('Stop all {n}', { n })
  ok('the buttons for a whole project', whole('shop').innerText === all(4) && whole('blog').innerText === all(2) && !whole('landing'), $$('.project').map((p) => p.innerText))
  await put([...eight, entry(6463, 'Notes', { kind: 'App', dev: false }), entry(7000, 'Radio', { kind: 'App', dev: false })])
  ok('three apps have no such button', project(said('Apps')) && !$('button', project(said('Apps'))), project(said('Apps'))?.innerHTML)
  look('three apps')
  await put([{ ...web, state: 'Starting', mem: null }, ...eight.slice(1)])
  ok('one that is starting is not counted', whole('shop').innerText === all(3), whole('shop').innerText)
  await z(1100)
  const before = whole('shop')
  click(before, 2)
  ok('the second click of a double click stops nothing', !count('stop_many'))
  const held = new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true, cancelable: true })
  before.dispatchEvent(held)
  ok('nor does Enter that is held', held.defaultPrevented)
  await put(eight)
  ok('another set is another button', whole('shop') !== before && whole('shop').innerText === all(4))
  click(whole('shop'))
  ok('which waits', !count('stop_many'))
  await z(1050)
  const it = slow('stop_many')
  click(whole('shop'))
  click(whole('shop') ?? before, 2)
  await z(20)
  ok('it stops the four that were there', count('stop_many') === 1 && String(last('stop_many').ids) === String([web, db, cache, api].map((e) => e.id)), R.calls.filter(([c]) => c === 'stop_many'))
  ok('and says so', !whole('shop') && says() === said('Stopping {n} programs', { n: 4 }), says())
  look('stopping four')
  // One of them has to be asked. The others do not wait for it.
  const ask = fail('shared', { detail: 'turbo', ports: [4972], also: ['worker'], ask: 'warned' })
  await put(off([5432, 6379, 8080]).map((e) => (e === web ? { ...web, fail: ask } : e)))
  it.no(fail('shared'))
  await z(60)
  ok('the one that asks does it in its own row', !!note(3000, said('Stop anyway')) && [5432, 6379, 8080].every((p) => key(p).getAttribute('aria-checked') === 'false') && says() === said("Some didn't stop. The reason is in their rows."), [row(3000).innerText, says()])
  await z(900)
  ok('and has room for it', row(5432).getBoundingClientRect().top >= row(3000).getBoundingClientRect().bottom, [row(3000).getBoundingClientRect(), row(5432).getBoundingClientRect()])
  look('one asks')
  await shot('asks')
  answers.stop_many = null
  await z(300)
  click(note(3000, said('Stop anyway')))
  ok('and is stopped from there', last('stop').id === web.id && last('stop').yes === 'warned', last('stop'))
  await put(eight)
}

// The chosen row, big.
{
  await open()
  await put(eight)
  await z(1100)
  ok('the first one is chosen', row(3000).matches('.selected') && detail.innerText.includes('shop-web') && detail.innerText.includes('next dev') && detail.innerText.includes(web.dir), detail.innerText)
  await put(eight.slice(1))
  ok('without it the card says so', detail.innerText.includes(said('{port} closed by itself', { port: 3000 })))
  await open()
  ok('and the next time that is not news', detail.innerText.includes('shop-db'), detail.innerText)
  await put(eight)
  pick(3000).click()
  await z(1100)
  ok('as a scene', $$('canvas', detail).length === 1)
  find(detail, said('Open')).click()
  await z(20)
  ok('it opens in the browser', last('plugin:opener|open_url')?.url === 'http://localhost:3000', R.calls.at(-1))
  find(detail, said('Copy link')).click()
  await z(60)
  ok('the link is copied', window.__copied === 'http://localhost:3000' && !!find(detail, said('Copied')), [window.__copied, detail.innerText])
  window.__nocopy = true
  find(detail, said('Copied')).click()
  await z(60)
  ok('or it says that it was not, with the link', says().includes('http://localhost:3000'), says())
  look('no copy')
  window.__nocopy = false
  answers['plugin:opener|open_url'] = () => Promise.reject('no')
  find(detail, said('Open')).click()
  await z(60)
  ok('no browser is told too', says() === said("The browser didn't open. Copy the link instead."), says())
  answers['plugin:opener|open_url'] = null

  click(pick(8080))
  await z(20)
  ok('a click chooses another', row(8080).matches('.selected') && detail.innerText.includes('dotnet run') && !!stopIt(8080), detail.innerText)
  const sounds = R.sounds
  await z(900)
  ok('its cartridge clicks into the slot', R.sounds > sounds, R.sounds)
  look('8080')
  await shot('8080')
  const seated = R.sounds
  for (let i = 1; i < 4; i++) await put(eight.map((e) => ({ ...e, mem: e.mem + i * 1e6 })))
  await z(900)
  ok('and stays there when only the numbers are new', R.sounds === seated, R.sounds - seated)
}

// Stopping one, from the big card.
{
  const n = count('stop'),
    it = slow()
  stopIt(8080).focus()
  click(stopIt(8080))
  click(stopIt(8080) ?? detail, 2)
  await z(20)
  ok('a double click stops once', count('stop') === n + 1 && last('stop').id === api.id && last('stop').yes === 'no', last('stop'))
  ok('while it stops its button stands still and is off', stopIt(8080)?.ariaDisabled === 'true' && says() === said('Stopping {name}', { name: 8080 }), [detail.innerText, says()])
  ok('and keeps the focus', document.activeElement === stopIt(8080), document.activeElement.outerHTML.slice(0, 80))
  const at = middle(row(8080))
  await put(off([8080]))
  it.end()
  await z(40)
  ok('the focus stays in the card', document.activeElement === detail, document.activeElement.outerHTML.slice(0, 80))
  ok('it tells what came back', says() === said('{port} is free, {size} back', { port: 8080, size: '293 MB' }), says())
  await z(100)
  await shot('flows-back')
  await z(900)
  ok('its band is gone and the row stays', band(8080) < 0.02 && Math.abs(middle(row(8080)) - at) < 30, [band(8080), middle(row(8080)), at])
  ok('the memory is less', /1\.17\s*GB/.test($('.total').innerText), $('.total').innerText)
  ok('the project counts one less', whole('shop').innerText === said('Stop all {n}', { n: 3 }))
  look('stopped')
  await shot('stopped')

  // And again. The new process has another id, and is the same to the person.
  answers.start = answers.stop = null
  localStorage.removeItem('log')
  const again = find(detail, said('Start again'))
  click(again)
  await z(20)
  ok('it starts again', last('start').id === api.id && key(8080).getAttribute('aria-checked') === 'true', detail.innerText)
  await put([web, db, cache, { ...api, id: '8080:new', started: api.started + 9 }, blog, old, landing, claude])
  ok('and is still the chosen one', row(8080).matches('.selected') && !!stopIt(8080), detail.innerText)
  ok('the first time it tells about the log', says() === said("{name} runs again. Its log won't show in the old terminal.", { name: 'shop-api' }), says())
  look('the log')
  click(stopIt(8080))
  ok('the new button waits', count('stop') === n + 1)
  await put(off([5173]))
  key(5173).click()
  await put(eight)
  ok('and the second time not', !says().includes('landing'), says())
}

// What goes away by itself is not replaced under the pointer.
{
  await open()
  await put(eight)
  pick(5173).click()
  await z(20)
  await put(eight.filter((e) => e !== landing))
  ok('it closed by itself, and nothing else is chosen', detail.innerText.includes(said('{port} closed by itself', { port: 5173 })) && !$$('button', detail).filter(shown).length && !$('li.selected'), detail.innerText)
  look('closed by itself')
  await shot('gone')
  await put(eight)
  const n = count('stop')
  await put([entry(2999, 'admin', of('admin')), ...eight])
  click(key(3000))
  ok('a row that was pushed down takes no click', count('stop') === n)
  await z(1050)
  click(key(3000))
  ok('and does a second later', count('stop') === n + 1)
  await put(eight)
}

// The second click lands where the first one did, whatever is there by then.
{
  const opens = () => count('plugin:opener|open_url')
  answers.stop = null
  for (const side of ['left', 'middle', 'right']) {
    await open()
    await put(eight)
    pick(8080).click()
    await z(1100)
    window.__copied = ''
    const [n, o, box] = [count('stop'), opens(), stopIt(8080).getBoundingClientRect()],
      at = [{ left: box.left + 6, middle: box.left + box.width / 2, right: box.right - 6 }[side], box.top + 14],
      it = slow()
    hit(at)
    await z(120)
    hit(at, 2)
    await z(120)
    hit(at)
    await z(30)
    ok(`Stop on its ${side} copies and opens nothing`, count('stop') === n + 1 && window.__copied === '' && opens() === o, [count('stop') - n, window.__copied, opens() - o])
    if (side === 'middle') {
      look('while it stops')
      await shot('stopping')
    }
    await put(off([8080]))
    it.end()
    await z(30)
    hit(at)
    ok(`nor starts it again`, !count('start') || last('start').id !== api.id, last('start'))
    answers.stop = null
  }

  const long = 'a-project-with-a-name-that-is-as-long-as-a-name-can-ever-be',
    rows = eight.map((e) => (e.project === 'shop' ? { ...e, project: long } : e))
  await open()
  await put(rows)
  await z(1100)
  const it = slow('stop_many'),
    n = count('stop_many'),
    box = whole('a-pro').getBoundingClientRect()
  for (const x of [box.left + 6, box.right - 6]) {
    hit([x, box.top + 10])
    await z(120)
    hit([x, box.top + 10], 2)
    await z(200)
    ok('Stop all does not open Rename', count('stop_many') === n + 1 && !$('dialog'), [count('stop_many') - n, !!$('dialog')])
  }
  await put(off([3000, 5432, 6379, 8080], rows))
  it.end()
  await z(500)
  hit([box.left + 6, box.top + 10])
  await z(30)
  ok('nor when it is done', !$('dialog'))
  answers.stop_many = null
}

// While something starts.
{
  await open()
  await put([{ ...web, state: 'Starting', mem: null }, ...eight.slice(1)])
  pick(3000).click()
  await z(20)
  ok('no way to stop it at first', !find(detail, said('Cancel')) && !stopIt(3000), detail.innerText)
  look('starting')
  await put([{ ...web, state: 'Starting', mem: null, cancel: true }, ...eight.slice(1)])
  const n = count('cancel')
  click(find(detail, said('Cancel')))
  ok('Cancel waits when it comes', count('cancel') === n)
  await z(1050)
  click(find(detail, said('Cancel')))
  ok('and then cancels', count('cancel') === n + 1 && last('cancel').id === web.id)
  look('can be cancelled')
}

// Folded rows of one app.
{
  const many = Array.from({ length: 18 }, (_, i) => ({ ...claude, id: `one-${i}`, ports: [52100 + i], mem: 84e6 })),
    group = { ...claude, id: 'group:claude', ports: many.map((e) => e.ports[0]), locked: 'group', mem: 1512e6, many }
  await open()
  await put([...eight.slice(0, 7), group])
  ok('a folded row has no switch', lines().length === 8 && row(52100).innerText.includes('×18') && !key(52100), row(52100).innerText)
  await z(1100)
  click(pick(52100))
  await z(900)
  ok('a click opens it', lines().length === 26 && !!key(52117) && $('.scroll').scrollHeight > $('.scroll').clientHeight, lines().length)
  ok('and the card says what it is', detail.innerText.includes('×18') && !stopIt(52100), detail.innerText)
  look('unfolded')
  await shot('unfolded')
  click(pick(52100), 2)
  await z(20)
  ok('the second click of a double click does not close it', lines().length === 26)
  pick(52100).click()
  await z(20)
  ok('but another one does', lines().length === 8)

  // The map gets shorter, and all of it moves on the screen.
  const box = $('.scroll'),
    wrong = []
  answers.stop = null
  for (const from of [0, 60, 150, 260, 1e4]) {
    if (lines().length === 8) pick(52100).click()
    await z(700)
    box.scrollTop = from
    if (from === 1e4) box.scrollTop = middle(row(52100)) - box.getBoundingClientRect().top + box.scrollTop - 30
    await z(1100)
    const { right, top } = row(52100).getBoundingClientRect(),
      at = [right - 28, top + 15],
      n = count('stop')
    if (!document.elementFromPoint(...at)?.closest('li')?.contains(pick(52100))) continue
    hit(at)
    for (const wait of [250, 300, 300]) {
      await z(wait)
      const e = document.elementFromPoint(...at).closest('li')
      if (e?.dataset.id !== group.id) hit(at)
    }
    if (count('stop') !== n || !row(52100).matches('.selected')) wrong.push([from, count('stop') - n, $('li.selected')?.innerText])
    await put([...eight.slice(0, 7), group])
  }
  ok('no click lands on what the shorter map brought under the pointer', !wrong.length, wrong)

  // An update does the same, when the text below a row goes away.
  const warned = { ...claude, fail: fail('shared', { detail: 'turbo', also: Array.from({ length: 24 }, (_, i) => `worker-${i}`), ask: 'warned' }) }
  let others = 0
  const sees = box.getBoundingClientRect(),
    n = count('stop')
  for (const { ports: [port], id } of eight) {
    await put([...eight.slice(0, 7), warned])
    await z(300)
    box.scrollTop = 1e6
    const [at, was] = [spot(key(port)), box.scrollTop]
    if (at[1] < sees.top + 10 || at[1] > sees.bottom - 10) continue
    await z(1100)
    await put(eight)
    await z(100)
    const under = document.elementFromPoint(...at).closest('li')?.dataset.id
    if (under && under !== id && box.scrollTop < was - 12) others++
    hit(at)
  }
  ok('nor after an update', others > 1 && count('stop') === n, [others, count('stop') - n])

  // Of two sessions one is stopped, and there is no group any more.
  const two = { ...group, many: many.slice(0, 2), ports: [52100, 52101] }
  await put([...eight.slice(0, 7), two])
  if (lines().length === 8) pick(52100).click()
  pick(52100).click()
  pick(52100).click()
  await z(20)
  $$('[role=switch]', $('ul')).find((s) => s.closest('li').dataset.id === 'one-0').click()
  await put([...eight.slice(0, 7), { ...many[0], state: 'Stopped' }, many[1]])
  ok('the one that is left is chosen', $('li.selected')?.dataset.id === 'one-1' && !detail.innerText.includes(said('{port} closed by itself', { port: 52100 })), detail.innerText)
}

// A container that goes away when it is stopped.
{
  await open()
  await put(eight)
  pick(6379).click()
  await z(20)
  const it = slow()
  key(6379).click()
  await put(eight.filter((e) => e !== cache))
  it.end()
  await z(30)
  ok('what was stopped here did not close by itself', !detail.innerText.includes(said('{port} closed by itself', { port: 6379 })) && !$$('button', detail).some(shown), detail.innerText)
  answers.stop = null
}

// Stopped here, and started again in a terminal: the old row goes and another one has its port.
{
  await open()
  await put(eight)
  pick(8080).click()
  await z(20)
  stopIt(8080).click()
  await put(off([8080]))
  await put([...eight.filter((e) => e !== api), { ...api, id: '8080:terminal' }])
  const says = detail.innerText.toLowerCase()
  ok('one that was started again elsewhere is not called stopped', says.includes(said('{port} just changed. Choose it again.', { port: 8080 }).toLowerCase()) && !says.includes(said('stopped')) && !says.includes('0 mb'), detail.innerText)
  look('started elsewhere')
}

// What happened while the window was closed is not news. Rust sends nothing to it then.
{
  await open()
  await put(eight)
  pick(5173).click()
  await z(20)
  R.emit('hidden')
  await z(300)
  const at = Date.now()
  R.emit('shown', at)
  R.show(eight, at - 60000) // the last one it had
  await z(20)
  await put(eight.filter((e) => e !== landing))
  ok('and the first look chooses again', !!$('li.selected') && detail.innerText.includes('shop-web'), detail.innerText)
}

// The system, and what nobody knows.
{
  const system = [entry(5000, 'ControlCenter', { kind: 'System', locked: 'airplay', mem: 31e6 }), nobody(88), entry(135, 'svchost', { ...nobody(135), id: 'port:135', name: 'svchost' })],
    more = () => $('.more')
  await open()
  await put([...eight, ...system])
  ok('the system is folded away', lines().length === 8 && more().innerText.includes(said('{n} more', { n: 3 })) && more().getAttribute('aria-expanded') === 'false', $('.map').innerText)
  await z(700)
  ok('and not counted', /1\.46\s*GB/.test($('.total').innerText))
  look('more')
  more().click()
  await z(900)
  ok('it opens, and says why these cannot be stopped', lines().length === 11 && /AirPlay/.test(row(5000).innerText) && !key(5000) && row(88).innerText.includes(__language === 'th' ? 'ไม่รู้เจ้าของ' : 'Unknown owner') && row(135).innerText.includes('svchost'), $('ul').innerText)
  $('.scroll').scrollTop = 1e6
  await z(100)
  look('more, open')
  await shot('more')
  pick(88).click()
  await z(20)
  ok('what is not known is not made up', detail.innerText.split(said('not known')).length > 2 && !$$('button', detail).some(shown), detail.innerText)
  look('nobody')
  await shot('nobody')
  click(more(), 1)
  await z(20)
  click(more(), 2)
  await z(20)
  ok('a double click folds it once', lines().length === 8, lines().length)
  $('.scroll').scrollTop = 0
}

// Left on for more than a day.
{
  await open()
  await put(off([4173]))
  await put(eight)
  const both = () => find(older, said('Stop both')),
    n = count('stop_many')
  ok('they are listed', /4173[^]*2 (DAYS|วัน)[^]*4175/i.test(older.innerText) && /276 MB/.test(older.innerText), older.innerText)
  click(both())
  ok('the button has just come', count('stop_many') === n)
  await z(1050)
  const it = slow('stop_many')
  both().focus()
  click(both())
  await z(20)
  ok('it stops both', String(last('stop_many').ids) === String([blog.id, old.id]) && !both() && document.activeElement === older, [last('stop_many'), document.activeElement.className])
  await put(off([4173, 4175]))
  it.end()
  await z(30)
  ok('nothing is left on', older.innerText.includes(said('Nothing has been left on.')) && says() === said('{n} stopped, {size} back', { n: 2, size: '276 MB' }), [older.innerText, says()])
  look('all clear')
  await shot('clear')
  answers.stop_many = null
  await z(8200)
  ok('the result does not stay until it is wrong', says() === '', says())
  await put(eight.filter((e) => e !== old))
  ok('one has its number on the button', !!find(older, said('Stop {name}', { name: 4173 })), older.innerText)
  await put([...eight, ...Array.from({ length: 9 }, (_, i) => entry(4300 + i, `wiki-${i}`, { ...of('wiki'), old: true, started: blog.started }))])
  ok('many of them scroll in their card', older.offsetHeight === 196 && $('ul', older).scrollHeight > $('ul', older).clientHeight, $('ul', older)?.scrollHeight)
  look('many old')
}

// Quitting.
{
  const bar = () => $('[role=alertdialog]')
  await open()
  await put([...off([3000, 8080], eight.slice(0, 7))])
  pick(5173).focus()
  R.emit('show', 'quit')
  await z(40)
  ok('it asks, with the number', bar()?.innerText.includes(said("After this, HeldBy can't start the {n} you stopped again.", { n: 2 })), bar()?.innerText)
  ok('the safe button has the focus', document.activeElement === find(bar(), said('Not yet')))
  look('quit')
  await z(700)
  await shot('quit')
  R.emit('show', 'quit')
  await z(20)
  click(find(bar(), said('Not yet')))
  await z(20)
  ok('not yet', !bar() && !count('quit') && document.activeElement === pick(5173), document.activeElement.outerHTML.slice(0, 80))
  R.emit('show', 'quit')
  await z(20)
  click(find(bar(), said('Quit HeldBy')))
  ok('a button that has just come does not quit', !count('quit'))
  tap('Escape')
  await z(20)
  ok('Escape is not yet', !bar())
  R.emit('show', 'quit')
  await z(20)
  find(bar(), said('Quit HeldBy')).click()
  ok('and then it quits', count('quit') === 1)
  await open()
  ok('an old question is not there the next time', !bar())

  // Over the window with the name of a project.
  await put(off([3000]))
  $('.name', project('blog')).focus()
  $('.name', project('blog')).click()
  await z(250)
  R.emit('show', 'quit')
  await z(400)
  ok('it closes what is over it, and has the focus', !$('dialog') && document.activeElement === find(bar(), said('Not yet')), document.activeElement.outerHTML.slice(0, 80))
  tap('Escape')
  await z(30)
  ok('and gives it back', !bar() && document.activeElement === $('.name', project('blog')), document.activeElement.outerHTML.slice(0, 80))
}

// The name of a project.
{
  const box = () => $('dialog'),
    names = () => $$('.project .name').map((n) => n.innerText),
    begin = async (name) => {
      $('.name', project(name)).focus()
      $('.name', project(name)).click()
      await z(200)
    },
    write = async (text) => {
      $('input', box()).value = text
      $('input', box()).dispatchEvent(new Event('input', { bubbles: true }))
      await z(20)
    }
  await open()
  await put(eight)
  await begin('shop')
  ok('it opens with the name and the folder', $('input', box()).value === 'shop' && document.activeElement === $('input', box()) && box().innerText.includes('/Users/ann/code/shop'), box()?.innerText)
  look('rename')
  await shot('rename')
  box().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(250)
  ok('Escape closes it, and nothing is changed', !box() && !count('rename') && document.activeElement === $('.name', project('shop')), document.activeElement.outerHTML.slice(0, 90))
  // Enter that is held down.
  const held = (e) => {
      const down = new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true, cancelable: true })
      e.dispatchEvent(down)
      return down.defaultPrevented
    }
  ok('a held Enter opens it once', held($('.name', project('shop'))))
  await begin('shop')
  ok('and does not save', held($('input', box())))
  $('form', box()).requestSubmit()
  await z(250)
  ok('the same name only closes', !box() && !count('rename'))
  await begin('shop')
  await write('  ')
  ok('it needs a name', find(box(), said('Save')).disabled)
  await write(' The store ')
  answers.rename = () => Promise.reject(fail('not_saved', { detail: 'disk is full' }))
  $('form', box()).requestSubmit()
  await z(40)
  ok('it says when it was not saved', /disk is full/.test($('[role=alert]', box())?.innerText), box().innerText)
  look('not saved')
  answers.rename = null
  $('form', box()).requestSubmit()
  await z(250)
  ok('it is saved', !box() && last('rename').group === '/Users/ann/code/shop' && last('rename').name === 'The store', last('rename'))
  const long = 'a-project-with-a-name-that-is-as-long-as-a-name-can-ever-be'
  await put(eight.map((e) => (e.project === 'shop' ? { ...e, project: long } : e.project === 'blog' ? { ...e, project: 'ร้านขายของชำข้างบ้านที่เปิดทุกวันไม่มีวันหยุดเลย' } : e)))
  ok('a long name is cut, and the button beside it is whole', $('.name', project('a-pro')).scrollWidth > $('.name', project('a-pro')).clientWidth && whole('a-pro').scrollWidth <= whole('a-pro').clientWidth, names())
  await z(300)
  await shot('names')
  await begin('a-pro')
  find(box(), said('Use the folder name')).click()
  await z(250)
  ok('back to the name of the folder', last('rename').name === null, last('rename'))
  await put([entry(1, 'one', { group: 'compose:mail', project: 'mail' }), entry(2, 'two', { group: 'compose:mail', project: 'mail' })])
  await begin('mail')
  ok('one of compose has no folder', !!find(box(), said('Use the Compose name')) && !box().innerText.includes('compose:'), box().innerText)
  look('rename compose')
  box().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(250)
}

// The pointer.
{
  await open()
  await put(eight)
  await z(1300)
  const place = row(4173).getBoundingClientRect(),
    at = (target, x, y) => target.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: x, clientY: y }))
  at(pick(4173), place.x + 60, middle(row(4173)))
  await z(300)
  ok('the others get dim, and nothing moves', row(3000).matches('.dim') && !row(4173).matches('.dim') && project('shop').matches('.dim') && !project('blog').matches('.dim') && row(4173).getBoundingClientRect().y === place.y)
  await shot('hover')
  const bright = (port) => {
    const canvas = $('.map canvas'),
      box = canvas.getBoundingClientRect(),
      d = canvas.width / box.width
    return canvas.getContext('2d').getImageData((row(port).getBoundingClientRect().x - 12 - box.x) * d, (middle(row(port)) - box.y) * d, 1, 1).data[3]
  }
  ok('also the bars beside them', bright(4173) > 200 && [3000, 5432, 4175, 5173].every((p) => bright(p) < 90), [4173, 3000, 5432, 4175, 5173].map(bright))
  const [x, y] = [place.x - 60, middle(row(3000))]
  at($('.scroll'), x, y)
  await z(20)
  ok('the band of a row is the row', !row(3000).matches('.dim') && row(4173).matches('.dim'))
  const full = ink(x - 8, y - 6, 16, 12)
  await z(500)
  ok('the ticks dodge the pointer', ink(x - 8, y - 6, 16, 12) < 0.05, [full, ink(x - 8, y - 6, 16, 12)])
  at($('.scroll'), 300, middle($('.map')))
  await z(20)
  ok('that of a project is the project', $$('.map li:not(.dim)').length > 0 && new Set($$('.map li:not(.dim)').map((l) => R.eight.find((e) => e.id === l.dataset.id).group)).size === 1, $$('.map li:not(.dim)').length)
  $('.scroll').dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 1, clientX: x, clientY: y }))
  await z(20)
  ok('a click on a band chooses its row', row(3000).matches('.selected'))
  at(pick(5173), place.x + 60, middle(row(5173)))
  await put(eight.filter((e) => e !== landing))
  ok('nothing is dim for a row that went away', !$$('.map .dim:not(i)').length, $$('.map .dim').length)
  await put(eight)
  $('.map').dispatchEvent(new PointerEvent('pointerleave'))
  document.documentElement.dispatchEvent(new PointerEvent('pointerleave'))
  await z(600)
  ok('and then all is as before', !$$('.dim:not(i)').length && ink(x - 8, y - 6, 16, 12) > 0.05, ink(x - 8, y - 6, 16, 12))
}

// Without the focus nothing moves, and new data is drawn once.
{
  R.asleep = true
  dispatchEvent(new Event('blur'))
  await z(100)
  let n = R.frames()
  await z(300)
  ok('it stands still without the focus', R.frames() === n, R.frames() - n)
  const was = band(5173)
  await put(off([5173]))
  ok('but new data is drawn', was > 0.05 && band(5173) < 0.02, [was, band(5173)])
  await shot('no-focus')
  ok('at once', R.frames() - n < 5, R.frames() - n)
  R.asleep = false
  dispatchEvent(new Event('focus'))
  n = R.frames()
  await z(200)
  ok('and goes on with it', R.frames() - n > 5, R.frames() - n)

  R.emit('hidden')
  await z(100)
  n = R.frames()
  await put(eight)
  await z(300)
  ok('a closed window draws nothing', R.frames() - n < 2 && !$('canvas'), [R.frames() - n, $$('canvas').length])
  R.emit('shown', Date.now())
  await z(20)

  R.still = true
  await open()
  await put(eight)
  await z(800)
  n = R.frames()
  await z(300)
  ok('nothing moves for who wants less motion', R.frames() - n < 3, R.frames() - n)
  await put(off([3000]))
  ok('it is all the way there at once', band(3000) < 0.02 && /1\.0(4|5)\s*GB/.test($('.total').innerText), [band(3000), $('.total').innerText])
  R.still = false
}

// A computer that cannot draw the scene, or too slowly.
{
  const { getContext } = HTMLCanvasElement.prototype
  HTMLCanvasElement.prototype.getContext = function (kind, o) {
    return kind === 'webgl2' ? null : getContext.call(this, kind, o)
  }
  await open()
  await put(eight)
  pick(3000).click()
  await z(60)
  const box = () => $('.stage > i', detail)?.getBoundingClientRect()
  ok('without WebGL2 there is the small one, big', box()?.width === 105 && !$('canvas', detail) && !!stopIt(3000), box())
  look('no scene')
  await shot('no-scene')
  HTMLCanvasElement.prototype.getContext = getContext
  R.pace = 150
  await open()
  await z(2600)
  ok('nor does a slow one crawl', !!box() && !$('canvas', detail), detail.innerHTML.slice(0, 200))
  R.pace = 0
  await open()
  await z(100)
  ok('the next time it tries again', !box() && !!$('canvas', detail))
}

// The floor of the scene is the card, by day and by night.
{
  R.still = true
  await open()
  await put(eight)
  await z(100)
  const page = document.documentElement,
    night = matchMedia('(prefers-color-scheme: dark)')
  for (const theme of ['light', 'dark']) {
    R.night = theme === 'dark'
    page.style.colorScheme = theme
    night.dispatchEvent(new Event('change'))
    for (let i = 0; i < 20; i++) await null
    pen.drawImage($('canvas', detail), 0, 0, 1, 1, 0, 0, 1, 1)
    const [a, b] = [[...pen.getImageData(0, 0, 1, 1).data], color(getComputedStyle(detail).backgroundColor).map((v) => v * 255)]
    ok(`the scene by ${theme}`, a.slice(0, 3).every((v, i) => Math.abs(v - b[i]) < 4), [a, b])
  }
  R.still = false

  // While it runs, nobody has to tell it.
  await open()
  await put(eight)
  await z(1200)
  page.dataset.tint = 'Ocean'
  await z(60)
  await shot('tint')
  // The graphics card takes everything away, and the theme changes before it comes back.
  const lost = $('canvas', detail).getContext('webgl2').getExtension('WEBGL_lose_context')
  lost.loseContext()
  await z(60)
  delete page.dataset.tint
  R.night = false
  page.style.colorScheme = 'light'
  night.dispatchEvent(new Event('change'))
  await z(30)
  lost.restoreContext()
  await z(200)
  ok('the context is back', !$('canvas', detail).getContext('webgl2').isContextLost())
  await shot('restored')
  R.night = undefined
  page.style.colorScheme = ''
  night.dispatchEvent(new Event('change'))
}

// Letters and pictures on the big cartridge.
{
  const letters = [entry(7001, 'ร้านค้า', { ...of('shop'), face: { kind: 'Letter', is: 'ร' } }), entry(7002, '🦊 fox', { ...of('shop'), face: { kind: 'Letter', is: '🦊' } }), entry(7003, 'broken', { ...of('shop'), id: 'broken', face: { kind: 'App' } })]
  answers.app_icon = ({ id }) => (id === 'broken' ? 'data:image/png;base64,AAAA' : null)
  await put(letters)
  for (const [port, name] of [[7001, 'thai'], [7002, 'emoji'], [7003, 'broken']]) {
    pick(port).click()
    await z(1500)
    await shot(`letter-${name}`)
  }
  ok('a broken picture is a letter', $('.name i', row(7003)).innerText === 'b' && !$('.name img', row(7003)), $('.name', row(7003)).innerHTML)
  if (__language === 'th') look('letters')
}

// None, many, and small windows.
{
  await open()
  await put([])
  await z(700)
  ok('no port is open', $('.map').innerText.includes(said('No port is open')) && /0\s*MB/.test($('.total').innerText) && !detail.innerText.includes('undefined'), $('main').innerText)
  look('none')
  await z(700)
  await shot('none')
  await put(R.many.slice(0, 60))
  await z(1000)
  const box = $('.scroll')
  ok('sixty rows scroll', lines().length === 60 && box.scrollHeight > 60 * 30 && row(3101).offsetHeight === 30 && document.documentElement.scrollHeight <= innerHeight, [lines().length, box.scrollHeight])
  const at = lines().map((p) => row(p).getBoundingClientRect())
  ok('and none lies on another', at.every(({ top }, i) => !i || top >= at[i - 1].bottom - 0.5), at.map((r) => r.top))
  look('sixty')
  await shot('sixty')
  // Many are stopped, and one far below says no.
  {
    box.scrollTop = 0
    await z(1100)
    const it = slow('stop_many'),
      asks = R.many[45]
    find(older, said('Stop all {n}', { n: $$('li', older).length })).click()
    await z(20)
    it.no(fail('shared'))
    await z(30)
    await put(R.many.slice(0, 60).map((e) => (e === asks ? { ...e, state: 'Running', fail: fail('shared', { detail: 'turbo', ask: 'warned' }) } : e)))
    await z(900)
    const [a, b] = [row(asks.ports[0]), box].map((e) => e.getBoundingClientRect())
    ok('the row with the reason comes into sight', a.top >= b.top && a.bottom <= b.bottom, [a, b])

    // An old one does not scroll the list later: not after the window was closed, nor after another press.
    const some = R.many.slice(0, 60),
      reason = some.map((e) => (e === asks ? { ...e, state: 'Running', fail: fail('shared', { detail: 'turbo', ask: 'warned' }) } : e)),
      all = () => find(older, said('Stop all {n}', { n: $$('li', older).length })).click()
    for (const name of ['closed', 'another press']) {
      answers.stop_many = null
      await put(some)
      box.scrollTop = 0
      await z(50)
      const it = slow('stop_many')
      all()
      await z(20)
      if (name === 'closed') R.emit('hidden')
      it.no(fail('shared'))
      await z(30)
      if (name === 'closed') R.emit('shown', Date.now())
      else key(3101).click()
      await z(20)
      await put(reason)
      await z(700)
      ok(`an old failure scrolls nothing after ${name}`, box.scrollTop === 0, box.scrollTop)
    }
    answers.stop_many = null
    await put(some)
    box.scrollTop = 0
  }
  // A row that has something to say is in sight with all of it.
  box.scrollTop = middle(row(3131)) - box.getBoundingClientRect().bottom + 20
  await z(1100)
  answers.stop = () => Promise.reject(fail('shared', { detail: 'turbo', also: ['worker', 'import', 'storybook'], ask: 'warned' }))
  click(key(3131))
  await z(150)
  const stops = count('stop')
  click(key(3130))
  ok('no click counts while it comes into sight', count('stop') === stops)
  await z(900)
  answers.stop = null
  ok('what a row says is in sight', !!note(3131, said('Stop anyway')) && note(3131, said('Stop anyway')).getBoundingClientRect().bottom < box.getBoundingClientRect().bottom, [row(3131).getBoundingClientRect(), box.getBoundingClientRect()])
  box.scrollTop = 900
  await z(150)
  // Its bar, as a thin band can have a gap anywhere.
  const drawn = (l) => ink(l.getBoundingClientRect().x - 14, middle(l) - 2, 4, 4) > 0.3,
    seen = lines().map(row).filter((l) => l.getBoundingClientRect().top > $('.map').getBoundingClientRect().top + 20 && l.getBoundingClientRect().bottom < $('.map').getBoundingClientRect().bottom - 20 && !l.matches('.off') && /[MG]B/.test(l.innerText))
  ok('the bands go with the rows', seen.length > 3 && seen.every(drawn), seen.map(drawn))
  await shot('sixty-below')
  box.scrollTop = 0
  await put([...R.many, ...R.many.slice(0, 20).map((e) => ({ ...e, id: `${e.id}b`, ports: [e.ports[0] - 1000], group: '/Users/ann/code/more', project: 'more' }))])
  await z(900)
  ok('a hundred rows', lines().length === 100)
  look('a hundred')
  const long = __language === 'en' ? 'a-service-with-a-name-that-is-as-long-as-a-name-can-ever-be-and-then-some' : 'บริการที่มีชื่อยาวมากๆจนไม่รู้จะยาวไปถึงไหนแล้วแต่ก็ยังยาวต่อไปได้อีก',
    rows = [{ ...eight[0], name: long, dir: `/Users/ann/code/${long}/${long}`, cmd: `npm run ${long}` }, ...eight.slice(1)]
  await put(rows)
  pick(3000).click()
  await z(700)
  look('a long name')
  await shot('long')
  const [folder, command] = [$('.info p', detail), $$('dd', detail).at(-1)]
  ok('a long folder and command have two lines, and can be selected', [folder, command].every((e) => getComputedStyle(e).webkitUserSelect === 'text' && e.clientHeight > 30 && e.clientHeight < 40), [folder, command].map((e) => [getComputedStyle(e).webkitUserSelect, e.clientHeight]))
  for (const [width, height] of [[880, 480], [1500, 940], [560, 360]]) {
    await size(width, height)
    await z(900)
    const parts = [$('.map'), detail, older].map((e) => e.getBoundingClientRect())
    ok(`the parts fit at ${width} by ${height}`, parts.every((r) => r.height > 100 && r.width > 200) && parts[0].bottom <= parts[1].top && parts[1].right <= parts[2].left && $('.window').scrollWidth <= Math.max(width, 880), parts)
    if (width > 700) look(`${width} wide`)
    ok(`and the bands still end at the rows at ${width}`, band(3000) > 0.05, band(3000))
    await shot(`${width}`)
  }
  await size(1000, 655)
}
