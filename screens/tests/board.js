ok('nothing is clear before the ports were read', R.first.includes(said('Looking at the ports')) && !R.first.includes(said('Nothing has been left on.')), R.first)
await z(1300)

// As it opens.
look('open')
await shot('open')
ok('the header counts the ports', $('header').innerText.includes(said('{n} ports in use', { n: 9 })), $('header').innerText)
ok('the memory of the work', total() === '1.37 GB', total())
ok('the work has rows, the app is in the tray, and nothing scrolls', lines().length === 7 && $$('.tray button').length === 1 && !!app(52154) && $('.scroll').scrollHeight <= $('.scroll').clientHeight, [lines(), $('.scroll').scrollHeight, $('.scroll').clientHeight])
ok('the parts have the sizes of the design', $('.map').offsetHeight === 388 && detail.offsetHeight === 155, [$('.map').offsetHeight, detail.offsetHeight])
ok('every row is beside its band', work.every(({ ports: [port] }) => band(port) > 0.01), work.map(({ ports: [port] }) => +band(port).toFixed(2)))
ok('four buttons in the header, and the version is one', $$('main > header button').length === 4 && !$('header .version').disabled && $('header .version').innerText.trim() === __version, $('header').outerHTML)
// A label is there at once, for the pointer and for the keyboard.
{
  const [more, name] = [$('.name small', row(8080)), app(52154)],
    at = () => $('.tip').getBoundingClientRect()
  ok('+1 says at once what it stands for', tip(more).includes('8443'), tip(more))
  ok('beside what it is about', at().bottom <= more.getBoundingClientRect().top && Math.abs((at().left + at().right) / 2 - spot(more)[0]) < 2, at())
  ok('a cartridge in the tray says what it is', tip(name) === '52154 Claude Code', tip(name))
  ok('and nothing else says anything', tip($('header h1')) === '' && !$$('[title]').length)
}

ok('no ticks behind the name of a project', $$('.project').every((p) => color(getComputedStyle($('.name', p).parentElement).backgroundColor)[3] === 1))

// A project is stopped as a whole, with the number of what it stops. The apps are not one.
{
  const all = (n) => said('Stop all {n}', { n })
  ok('the buttons for a whole project', stops('shop') === all(4) && stops('blog') === all(2) && !whole('landing') && whole('shop').ariaLabel.endsWith(all(4)), $$('.project').map((p) => p.innerText))
  await put([...eight, entry(6463, 'Notes', { kind: 'App', dev: false }), entry(7000, 'Radio', { kind: 'App', dev: false })])
  ok('apps are none', $$('.tray button').length === 3 && $$('.project').length === 3 && $('.tray').innerText.startsWith(`${said('Apps')} 3`), $('.tray').innerText)
  look('three apps')
  await put([{ ...web, state: 'Starting', mem: null }, ...eight.slice(1)])
  ok('one that is starting is not counted', stops('shop') === all(3), stops('shop'))
  await z(1100)
  const before = whole('shop'),
    was = before.dataset.id
  click(before, 2)
  ok('the second click of a double click stops nothing', !count('stop_many'))
  const held = new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true, cancelable: true })
  before.dispatchEvent(held)
  ok('nor does Enter that is held', held.defaultPrevented)
  await put(eight)
  ok('another set is another button', whole('shop').dataset.id !== was && stops('shop') === all(4))
  click(whole('shop'))
  ok('which waits', !count('stop_many'))
  await z(1050)
  const it = slow('stop_many')
  click(whole('shop'))
  click(whole('shop'), 2)
  await z(20)
  click(whole('shop'), 0)
  ok('it stops the four that were there', count('stop_many') === 1 && String(last('stop_many').ids) === String([web, db, cache, api].map((e) => e.id)), R.calls.filter(([c]) => c === 'stop_many'))
  ok('and says so', whole('shop').ariaDisabled === 'true' && says() === said('Stopping {n} programs', { n: 4 }), says())
  look('stopping four')
  // One of them has to be asked. The others do not wait for it.
  const ask = fail('shared', { detail: 'turbo', ports: [4972], also: ['worker'], ask: 'warned' })
  await put(off([5432, 6379, 8080]).map((e) => (e === web ? { ...web, fail: ask } : e)))
  it.no(fail('shared'))
  await z(60)
  ok('the one that asks does it in its own row', !!note(3000, said('Stop anyway')) && [5432, 6379, 8080].every((p) => key(p).getAttribute('aria-checked') === 'false') && says() === said("Some didn't stop. Rows that are still here say why."), [row(3000).innerText, says()])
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
  ok('the first one is chosen', row(3000).matches('.selected') && $('[role=img]', detail).ariaLabel === '3000' && detail.innerText.includes('shop-web') && detail.innerText.includes('next dev') && detail.innerText.includes(web.dir), detail.innerText)
  await put(eight.slice(1))
  ok('without it the card says so', detail.innerText.includes(said('{port} closed by itself', { port: 3000 })))
  await open()
  ok('and the next time that is not news', detail.innerText.includes('shop-db'), detail.innerText)
  await put(eight)
  choose(3000)
  await z(1100)
  ok('as a scene', $$('.stage canvas', detail).length === 1)
  find(acts(), said('Open')).click()
  await z(20)
  ok('it opens in the browser', last('plugin:opener|open_url')?.url === 'http://localhost:3000', R.calls.at(-1))
  find(acts(), said('Copy link')).click()
  await z(60)
  ok('the link is copied', window.__copied === 'http://localhost:3000' && !!find(acts(), said('Copied')), [window.__copied, acts().innerText])
  window.__nocopy = true
  find(acts(), said('Copied')).click()
  await z(60)
  ok('or it says that it was not, with the link', says().includes('http://localhost:3000'), says())
  look('no copy')
  window.__nocopy = false
  answers['plugin:opener|open_url'] = () => Promise.reject('no')
  find(acts(), said('Open')).click()
  await z(60)
  ok('no browser is told too', says() === said("The browser didn't open. Copy the link instead."), says())
  answers['plugin:opener|open_url'] = null

  click(pick(8080))
  await z(20)
  ok('a click chooses another', row(8080).matches('.selected') && detail.innerText.includes('dotnet run') && !!stopIt(8080), detail.innerText)
  click(pick(8080), 2)
  await z(20)
  ok('the second click of a double click changes nothing', row(8080).matches('.selected'))
  click(pick(8080))
  await put(eight)
  ok('the same press lets go of it, and nothing else is chosen', !$('li.selected') && !acts() && detail.innerText.trim() === said('What you choose is shown here.'), detail.innerText)
  click(pick(8080))
  await z(20)
  ok('and once more chooses it', row(8080).matches('.selected') && !!stopIt(8080), detail.innerText)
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
  click(stopIt(8080) ?? acts(), 2)
  await z(20)
  ok('a double click stops once', count('stop') === n + 1 && last('stop').id === api.id && last('stop').yes === 'no', last('stop'))
  ok('while it stops its button stands still and is off', stopIt(8080)?.ariaDisabled === 'true' && says() === said('Stopping {name}', { name: 8080 }), [acts().innerText, says()])
  ok('and keeps the focus', document.activeElement === stopIt(8080), document.activeElement.outerHTML.slice(0, 80))
  const at = middle(row(8080))
  await put(off([8080]))
  it.end()
  await z(40)
  ok('the focus stays with the buttons', document.activeElement === acts(), document.activeElement.outerHTML.slice(0, 80))
  ok('it tells what came back', says() === said('{port} is free, {size} back', { port: 8080, size: '293 MB' }), says())
  await z(100)
  await shot('flows-back')
  await z(900)
  ok('its band is gone and the row stays', band(8080) < 0.02 && Math.abs(middle(row(8080)) - at) < 30, [band(8080), middle(row(8080)), at])
  ok('the memory is less', total() === '1.08 GB', total())
  ok('the project counts one less', stops('shop') === said('Stop all {n}', { n: 3 }))
  look('stopped')
  await shot('stopped')

  // And again. The new process has another id, and is the same to the person.
  answers.start = answers.stop = null
  localStorage.removeItem('log')
  const again = find(acts(), said('Start {name} again', { name: 8080 }))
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

// The switch of a project: off when all of it is stopped, and then it starts all of it again.
{
  answers.stop_many = answers.start = null
  await open()
  await put(eight)
  await z(1100)
  const n = count('stop_many'),
    starts = count('start'),
    it = slow('stop_many')
  click(whole('shop'))
  await z(1100)
  click(whole('shop'))
  click(whole('shop'), 0)
  ok('a second press while it stops does nothing', count('stop_many') === n + 1 && count('start') === starts, [count('stop_many') - n, count('start') - starts])
  await put(eight.filter((e) => e !== cache)) // one of them goes away by itself
  click(whole('shop'), 0)
  ok('also when one of them goes away', count('stop_many') === n + 1 && count('start') === starts)
  await put(off([3000, 5432, 6379, 8080]))
  it.end()
  await z(30)
  ok('then it is off', whole('shop').ariaChecked === 'false' && stops('shop') === said('Start all {n}', { n: 4 }), whole('shop').outerHTML)
  click(whole('shop'))
  ok('and a click that was on its way starts nothing', count('start') === starts)
  look('a project that is off')
  await shot('project-off')
  await z(1100)
  click(whole('shop'))
  await z(20)
  ok('it starts all of it again', count('start') === starts + 4 && whole('shop').ariaChecked === 'true', count('start') - starts)
  answers.stop_many = null
  await put(eight)
}

// One program far bigger than the others, and one whose memory nobody knows.
{
  await put([{ ...web, mem: 14.4e9 }, { ...db, mem: null }, ...work.slice(2)])
  await z(1200)
  const box = $('.scroll').getBoundingClientRect(),
    at = lines().map((p) => row(p).getBoundingClientRect())
  ok('the big one pushes nothing out of sight', $('.scroll').scrollHeight <= $('.scroll').clientHeight && at.every((r) => r.top >= box.top && r.bottom <= box.bottom), at.map((r) => r.top))
  await shot('one-big')
}
