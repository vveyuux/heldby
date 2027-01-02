const { entry, nobody, fail, of, eight, answers } = R,
  field = $('input'),
  row = (port) => $$('li[data-id]').find((l) => parseInt($('b', l).textContent) === port && !l.inert),
  key = (port) => $('[role=switch]', row(port)),
  lines = () => $$('li[data-id]:not([inert])').map((l) => parseInt($('b', l).textContent)),
  /** The big button for the chosen one, and the switch for those that are left on. */
  go = () => $('.act:not([inert]) .go'),
  old = () => $('.old .switch'),
  app = (port) => $$('.tray button').find((b) => b.ariaLabel.startsWith(`${port} `)),
  bar = () => $('footer').innerText.replace(/\s+/g, ' ').trim(),
  /** What the screen says of the number. */
  sign = () => ($('.by .free') ? 'free' : $('.by span').innerText === said('Held by') ? 'held' : ''),
  chosen = () => $$('li.selected').map((l) => parseInt($('b', l).textContent)).join(),
  tap = (key, o = {}) => {
    const e = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...o })
    document.activeElement.dispatchEvent(e)
    return e
  },
  type = async (text) => {
    field.focus()
    field.value = text
    field.dispatchEvent(new Event('input', { bubbles: true }))
    await z(30)
  },
  put = async (rows, at, taken) => {
    R.show(rows, at, taken)
    await z(40)
  },
  /** Closes the screen and opens it again. */
  open = async (at = Date.now()) => {
    R.emit('hidden')
    await z(20)
    R.emit('shown', at)
    await z(20)
  },
  /** Rust does as it is told: a stopped row stays, switched off. */
  off = (ports, rows = eight) => rows.map((e) => (ports.includes(e.ports[0]) ? { ...e, state: 'Stopped', old: false } : e)),
  /** The next stop ends when `end()` is called, and until then nothing answers. */
  slow = (cmd = 'stop') => {
    const it = {}
    answers[cmd] = () => new Promise((end, no) => Object.assign(it, { end, no }))
    return it
  },
  web = eight[0]
await z(500)
{
  ok('Rust knows the height', count('fit') > 0)
}
await put(eight)

// As it opens.
look('open')
await shot('open')
ok('it counts the ports, also the second one of a program', bar() === said('{n} ports in use', { n: 9 }), bar())
ok('which a screen reader hears too', old().ariaLabel.endsWith(old().dataset.tip), old().outerHTML)
ok('a switch for the old ones', old().dataset.tip === `${said('Stop all {n}', { n: 2 })} · ${said('{size} back', { size: '276 MB' })}`, old().outerHTML)
ok('apps are in the tray, and are not counted as work', lines().length === 7 && $$('.tray button').length === 1, lines())
{
  const box = $('main').getBoundingClientRect()
  await z(300)
  ok('the window is as high as the screen in it', last('fit')?.height === Math.ceil(box.height) && box.height < innerHeight, [last('fit'), box.height])
  ok('the rows fit without a scrollbar', $('section.list').scrollHeight <= $('section.list').clientHeight)
}
{
  const pen = $('.ticks canvas'),
    data = pen.getContext('2d').getImageData(0, 0, pen.width, pen.height).data
  await z(600)
  ok('the memory is drawn', data.some((v, i) => i % 4 === 3 && v > 120))

  // The ticks get out of the way of the pointer, and come back.
  const box = pen.getBoundingClientRect(),
    [x, y] = [60, 31],
    near = () => {
      const d = pen.width / 328,
        around = pen.getContext('2d').getImageData((x - 7) * d, (y - 7) * d, 14 * d, 14 * d).data
      return around.reduce((sum, v, i) => sum + (i % 4 === 3 && v > 80 ? 1 : 0), 0) / d / d
    }
  const full = near()
  dispatchEvent(new PointerEvent('pointermove', { clientX: box.x + x, clientY: box.y + y }))
  await z(400)
  const less = near()
  await shot('dodge')
  document.documentElement.dispatchEvent(new PointerEvent('pointerleave'))
  await z(500)
  ok('the ticks dodge the pointer, and come back', less < full * 0.5 && near() > full * 0.8, [full, less, near()])

  const context = pen.getContext('2d')
  let pictures = 0
  context.drawImage = (...all) => (pictures++, CanvasRenderingContext2D.prototype.drawImage.apply(context, all))
  await z(600)
  delete context.drawImage
  ok('light alone takes half as many pictures', pictures > 3 && pictures < 25, pictures)
}
{
  const below = (text) => $$('footer button').find((b) => b.ariaLabel === said(text))
  ok('the last of the three opens the big window', $$('footer button').length === 3 && $$('footer button').at(-1) === below('Open the window'), $$('footer button').map((b) => b.ariaLabel))
  below('Open the window').click()
  ok('the big window opens', count('open_board') === 1 && !last('open_board').show)
  below('Check for updates').click()
  ok('and looks for a new version', count('open_board') === 2 && last('open_board').show === 'update', last('open_board'))
  below('Quit HeldBy').click()
  ok('nothing would be lost, so it quits', count('quit') === 1 && count('open_board') === 2)
  await R.show(eight.map((e, i) => (i ? e : { ...e, state: 'Stopped' })))
  await z(60)
  below('Quit HeldBy').click()
  ok('a stopped one would be lost, so the big window asks first', count('quit') === 1 && last('open_board').show === 'quit', last('open_board'))
  await R.show(eight)
  await z(60)
}

// A number.
await type('3000')
ok('3000 is chosen', chosen() === '3000' && sign() === 'held' && go().innerText.includes(said('Stop {name}', { name: 3000 })) && go().innerText.includes('412 MB'), [chosen(), sign(), go()?.innerText])
ok('and it says who holds it', $('.by b').innerText === 'shop-web', $('.hero').innerText)
ok('the number is written in ticks, over a field that can be read by a screen reader', $('.shown [role=img]').ariaLabel === '3000' && color(getComputedStyle(field).color)[3] === 0 && field.value === '3000')
field.setSelectionRange(0, 2)
await z(50)
ok('what is selected is the text itself', !$('.shown') && color(getComputedStyle(field).color)[3] === 1)
field.setSelectionRange(4, 4)
await z(50)
ok('until the caret is at the end again', !!$('.shown'))
look('3000')
await z(250)
await shot('3000')
await z(100)
ok('the window follows, nothing lies on what is below it', last('fit').height === Math.ceil($('main').getBoundingClientRect().height) && last('fit').height < 400, last('fit'))
await type('80')
tap('Enter')
ok('80 is not 8080', !chosen() && !go() && !count('stop') && lines().join() === '8080' && !sign(), [chosen(), bar(), lines(), sign()])
look('80')
await shot('80')
await type('3001')
ok('a free number', sign() === 'free' && $('.by').innerText.includes(said('Free')) && $('.list').innerText.includes('3001') && !go(), [sign(), $('.list').innerText])
look('free')
await z(250)
await shot('free')
await type('22')
ok('one that the system holds is not free', sign() === 'held' && $('.list').innerText.includes('22'), [sign(), $('.list').innerText])
look('22')
await type('70000')
ok('there is no such port', !sign() && $('.list').innerText.includes('65535'), $('.list').innerText)
look('70000')

// Only a number can be typed.
await type('shop-web')
ok('letters do not get in', field.value === '' && lines().length === 7 && !chosen(), [field.value, lines()])
await type('30x0')
ok('nor between digits', field.value === '300', field.value)
await type('http://localhost:3000/a')
ok('of an address the port is left', field.value === '3000' && chosen() === '3000', field.value)
await type('')
field.focus()
for (const [key, code] of [['-', 3], ['จ', 0], ['จ', 0], ['จ', 0]]) tap(key, { code: `Digit${code}` })
await z(30)
ok('a Thai keyboard types numbers too', field.value === '3000' && chosen() === '3000', field.value)
tap('#', { code: 'Digit3', shiftKey: true })
ok('but not with Shift', field.value === '3000', field.value)

// The beginning of some.
await type('41')
ok('two rows, none is chosen', lines().length === 2 && !chosen() && !go(), lines())
ok('what was typed is lit', $$('li:not([inert]) mark').map((m) => m.textContent).join() === '41,41', $$('li mark').map((m) => m.textContent))
look('41')
await z(250)
await shot('some')
tap('Enter')
ok('Enter without a choice does nothing', !count('stop'))
tap('ArrowDown')
tap('ArrowDown')
await z(20)
{
  const at = chosen(),
    first = lines()[0]
  ok('the arrows choose', !!at && +at === lines()[1] && go().innerText.includes(at), [at, bar()])
  tap('ArrowUp')
  await z(20)
  ok('and go back', +chosen() === first, chosen())
}

// A page that is not seen is not watched, so it has to tell its height by itself.
{
  await type('3000')
  await z(300)
  const small = last('fit').height
  R.emit('hidden')
  await z(0)
  ok('it is high again before it opens', last('fit').height > small + 200, [small, last('fit').height])
}

// Nothing is said to be free before the ports were read again.
await open()
ok('to close clears the field', field.value === '')
await type('9999')
ok('not known yet', !sign() && $('.list').innerText.includes(said('Checking {port}', { port: 9999 })), [sign(), $('.list').innerText])
look('checking')
await put(eight, Date.now() - 36e5)
ok('an old look does not count', !sign(), sign())
await put(eight)
ok('a new one does', sign() === 'free', sign())
await open()
await type('9999')
await put(eight, Date.now() - 36e5)
await put(eight, Date.now() - 35e5)
ok('the clock was set back: the second look counts', sign() === 'free', sign())
await put(eight, Date.now() + 36e5)
await open()
await type('9999')
ok('and one from the future does not', !sign(), sign())

// The first look after opening counts as typing, a later one does not.
const rest5 = eight.slice(1)
await put(rest5)
await open()
await type('3000')
ok('not there yet', !chosen())
await put(eight)
ok('the first look chooses', chosen() === '3000', chosen())
await put(rest5)
await open()
await type('3000')
tap('Enter')
await put(eight)
ok('but not after Enter', !chosen() && !count('stop'), chosen())
await open()
await put(rest5)
await type('3000')
await put(eight)
ok('a row that comes later has to be chosen by hand', !chosen() && !go())

// Stopping with Enter.
{
  await open()
  await put(eight)
  await type('3000')
  const it = slow()
  tap('Enter', { repeat: true })
  ok('Enter that is held does nothing', !count('stop'))
  tap('Enter')
  tap('Enter')
  await z(40)
  ok('Enter stops it, once', count('stop') === 1 && last('stop').id === web.id && last('stop').yes === 'no', R.calls.filter((c) => c[0] === 'stop'))
  ok('no button while it waits', !go() && bar() === said('Stopping {name}', { name: 3000 }) && key(3000).getAttribute('aria-checked') === 'false' && field.value === '3000', [bar(), field.value])
  look('stopping')
  await shot('stopping')
  const sounds = R.sounds
  await put(off([3000]))
  ok('not free before Rust says so', bar() === said('Stopping {name}', { name: 3000 }) && field.value === '3000', bar())
  it.end()
  await z(60)
  ok('then it is free', bar() === said('{port} is free, {size} back', { port: 3000, size: '412 MB' }) && field.value === '' && !chosen() && !go(), [bar(), field.value, chosen()])
  ok('it is heard', R.sounds > sounds)
  const fx = $('canvas.fx')
  ok('grains fly', fx.width > 1)
  ok('and are not stretched when the screen grows', Math.abs(fx.width / fx.clientWidth - fx.height / fx.clientHeight) < 0.02, [fx.width, fx.height, fx.clientWidth, fx.clientHeight])
  await z(240)
  await shot('flying')
  await z(300)
  await shot('flying-2')
  await z(600)
  ok('and are gone within 1.2 seconds', fx.width <= 1, fx.width)
  tap('Enter')
  ok('one more Enter hits nothing', count('stop') === 1)
  look('stopped')
  await shot('stopped')
  await z(2000)
  ok('the result is gone after 3 seconds', bar() === said('{n} ports in use', { n: 8 }), bar())
}

// What was away while something stood in the field is new under the pointer.
{
  await open()
  await put(eight)
  await type('3000')
  await z(1050)
  const it = slow()
  tap('Enter')
  await put(off([3000]))
  it.end()
  await z(40)
  click(old())
  click(app(52154))
  await z(10)
  ok('what comes back takes no click at once', !!old() && !count('stop_many') && app(52154).ariaPressed === 'false', [count('stop_many'), app(52154)?.outerHTML])
  answers.stop = null
}

// What is typed meanwhile stays.
{
  await put(eight)
  await type('3000')
  const it = slow()
  tap('Enter')
  await type('51')
  it.end()
  await put(off([3000]))
  ok('new text is not cleared', field.value === '51' && bar().startsWith('3000'), [field.value, bar()])
}

// A double click.
{
  await open()
  await put(eight)
  await type('3000')
  const it = slow(),
    n = count('stop')
  await z(1050)
  click(go(), 1)
  await z(5)
  click(go() ?? $('footer'), 2)
  await z(20)
  if (go()) click(go(), 2)
  ok('a double click stops one', count('stop') === n + 1 && !count('stop_many'), R.calls.slice(-3))
  it.end()
  await put(off([3000]))
  ok('and nothing takes the place of the button', !go() && field.value === '', bar())
}

// All the old ones.
{
  await open()
  await put(eight)
  await z(1050)
  answers.stop_many = null
  click(old())
  await z(10)
  ok('the switch is off, and stays where it is', old().ariaChecked === 'false' && old().ariaDisabled === 'true')
  await put(off([4173, 4175]))
  ok('both at once', last('stop_many')?.ids.join() === [eight[4].id, eight[5].id].join() && bar() === said('{n} stopped, {size} back', { n: 2, size: '276 MB' }), [last('stop_many'), bar()])
  await open()
  await put(eight)
  await z(1050)
  await put([...eight, entry(4300, 'docs', { ...of('wiki'), old: true })])
  const n = count('stop_many')
  ok('one more is another button', old().dataset.tip.includes(said('Stop all {n}', { n: 3 })), old().dataset.tip)
  click(old())
  ok('which takes no click at once', count('stop_many') === n)
  await put([...eight.slice(0, 4), eight[4]])
  ok('one alone is called by its number', old().dataset.tip.includes(4173), old().dataset.tip)
}

// So many that their numbers do not fit in the bar.
{
  await open()
  await put(R.many)
  await z(1050)
  const it = slow('stop_many')
  click(old())
  await z(40)
  ok('many at once are counted', bar() === said('Stopping {n} programs', { n: last('stop_many').ids.length }), bar())
  look('many at once')
  it.no(fail('denied'))
  await z(40)
  ok('and it says when some still run', bar() === said("Some didn't stop. Rows that are still here say why."), bar())
  answers.stop_many = null
}

// Another one holds the same number.
{
  const twin = entry(3000, 'my-blog', { ...of('blog'), id: 'twin' })
  answers.stop = null
  await put([...eight, twin])
  await type('3000')
  ok('two rows with one number, none is chosen', !chosen() && lines().length === 2, chosen())
  tap('ArrowDown')
  await z(20)
  tap('Enter')
  await z(20)
  await put(off([3000], [web]).concat(eight.slice(1), twin))
  ok('it says who still has it', bar() === said('{port} is still in use by {name}', { port: 3000, name: 'my-blog' }) && sign() !== 'free', bar())
  look('still held')
  await open()
  await put(eight)
  await type('3000')
  tap('Enter')
  await z(20)
  await put(off([3000]), undefined, [22, 3000])
  ok('or that somebody has', bar() === said('{port} is still in use by {name}', { port: 3000, name: said('another program') }), bar())
}

// Another program had the port just before the stop, so its row is gone.
{
  const why = __language === 'th' ? 'เลยยังไม่ได้ทำอะไร' : 'so nothing was done'
  await open()
  await put(eight)
  await type('3000')
  const it = slow()
  tap('Enter')
  await z(20)
  await put([entry(3000, 'newer', { id: '3000:new' }), ...eight.slice(1)])
  it.no(fail('changed'))
  await z(40)
  ok('without its row the bar says why it was not stopped', bar().includes(why) && !bar().includes(said("{port} isn't stopped. The reason is in its row.", { port: 3000 })), bar())
  const says = $('footer [role=status]')
  ok('all of it can be read', says.scrollHeight <= says.clientHeight + 1, [says.scrollHeight, says.clientHeight])
  look('changed')
  await shot('changed')
}

// It could not be stopped.
{
  await open()
  await put(eight)
  await type('3000')
  let it = slow()
  tap('Enter')
  await z(20)
  ok('the switch goes', key(3000).getAttribute('aria-checked') === 'false')
  it.no(fail('shared', { detail: 'turbo', ports: [8080], ask: 'warned' }))
  await z(40)
  ok('and comes back, with the reason', key(3000).getAttribute('aria-checked') === 'true' && /turbo/.test(row(3000).innerText) && field.value === '3000', row(3000).innerText)
  ok('the bar says so too', bar() === said("{port} isn't stopped. The reason is in its row.", { port: 3000 }), bar())
  look('refused')
  await shot('refused')
  const n = count('stop')
  tap('Enter')
  ok('Enter does not agree to it', count('stop') === n)
  it = slow()
  const anyway = $$('.note button', row(3000)).find((b) => b.innerText.includes(said('Stop anyway')))
  anyway.focus()
  anyway.click()
  await z(20)
  ok('the button does, and gives the field the keys', last('stop').yes === 'warned' && document.activeElement === field, [last('stop'), document.activeElement.outerHTML.slice(0, 80)])
  it.end()
  await put(off([3000]))
  ok('then it is stopped', bar().startsWith('3000') && bar().includes('412 MB'), bar())
}

// What happened while it was closed is not said later.
{
  await open()
  await put(eight)
  await type('3000')
  const it = slow()
  tap('Enter')
  await z(20)
  R.emit('hidden')
  it.no(fail('denied'))
  await z(40)
  await open()
  ok('no old news when it opens', bar() === said('{n} ports in use', { n: 9 }), bar())
}

// The chosen row goes away by itself.
{
  answers.stop = null
  await open()
  await put(eight)
  $('.pick', row(3000)).click()
  await z(20)
  ok('a click chooses', chosen() === '3000' && go().innerText.includes(3000))
  await put(rest5)
  ok('it closed by itself, and no other button comes', bar() === said('{port} closed by itself', { port: 3000 }) && !go(), bar())
  look('closed by itself')
  await type('5')
  await type('')
  ok('until something is typed', bar() === said('{n} ports in use', { n: 8 }), bar())
  await put(eight)
  $('.pick', row(3000)).click()
  await put([{ ...web, id: 'again' }, ...rest5])
  ok('or it is another program now', bar() === said('{port} just changed. Choose it again.', { port: 3000 }) && !go(), bar())
}

// New data never moves another target under the pointer. The list is as high as it gets, so the window stays as it is.
{
  const more = R.many.slice(20, 28)
  await open()
  await put([...eight, ...more])
  await z(1050)
  const n = count('stop')
  await put([entry(2999, 'admin', of('admin')), ...eight, ...more])
  click(key(3000))
  ok('a row that was pushed down takes no click', count('stop') === n)
  click($('.pick', row(2999)))
  await z(10)
  ok('and the one that came there is not chosen', !chosen(), chosen())
  $('.pick', row(2999)).click()
  await z(10)
  ok('but the keyboard chooses at once', chosen() === '2999', chosen())
  $('.pick', row(2999)).click()
  await z(1000)
  await put([entry(2999, 'admin', of('admin')), ...eight, ...more, entry(60000, 'wiki')])
  click(key(3000))
  ok('after a second it does, also when a row comes below it', count('stop') === n + 1)
  await put(eight)
}

// The rows that come back when the field is cleared are new under the pointer.
{
  await open()
  await put(eight)
  await z(1050)
  await type('3000')
  tap('Enter')
  await put(off([3000]))
  const n = count('stop')
  click(key(5432)) // it was folded in this very place
  ok('a row that unfolds by itself takes no click', field.value === '' && count('stop') === n, field.value)
}

// Folded rows.
{
  const claude = entry(52100, 'Claude Code', { id: 'claude', ports: Array.from({ length: 18 }, (_, i) => 52100 + i), locked: 'group', kind: 'App', face: { kind: 'App' }, mem: 1512e6, many: Array.from({ length: 18 }, (_, i) => entry(52100 + i, 'Claude Code', { kind: 'App', face: { kind: 'App' }, mem: 84e6 })) }),
    rows = [...eight.slice(0, 4), claude]
  await open()
  await put(rows)
  const n = count('stop')
  await type('521')
  ok('a folded row is not chosen', !chosen() && row(52100).innerText.includes('×18') && !row(52100).innerText.includes('+17') && lines().length === 1, [chosen(), row(52100).innerText])
  tap('Enter')
  tap('ArrowDown')
  await z(20)
  ok('the arrow goes there', chosen() === '52100' && !go(), bar())
  look('folded')
  await z(200)
  await shot('folded')
  tap('Enter')
  await z(40)
  ok('Enter opens it and stops nothing', lines().length === 19 && count('stop') === n, lines().length)
  look('unfolded')
  const pick = $('.pick', row(52100))
  await z(1050)
  click(pick, 1)
  click(pick, 2)
  await z(20)
  ok('a double click folds it once', lines().length === 1, lines().length)
  pick.click()
  await z(20)
  await z(200)
  await shot('unfolded')
  await type('52107')
  ok('the port of a member opens the row and chooses the member', chosen() === '52107' && lines().join() === '52100,52107' && go().innerText.includes(52107), [chosen(), lines()])
}

// What belongs to the system.
{
  const system = [entry(5000, 'ControlCenter', { kind: 'System', locked: 'airplay' }), nobody(88)]
  await open()
  await put([...eight.slice(0, 3), ...system])
  ok('the system is in the tray', lines().length === 3 && $$('.tray button').length === 2, $('.list').innerText)
  app(5000).click()
  await z(40)
  ok('chosen there it says why it cannot be stopped', /AirPlay/.test($('.acts').innerText) && !go() && $('.by').innerText.includes('ControlCenter') && lines().length === 3, $('.acts').innerText)
  look('the system')
  await z(250)
  await shot('system')
  await type('5000')
  ok('it is found all the same', lines().join() === '5000' && !go() && !$('.tray') && /AirPlay/.test(row(5000).innerText), $('.list').innerText)
}

// A port, and nobody can say whose it is.
{
  const who = __language === 'th' ? 'ไม่รู้เจ้าของ' : 'Unknown owner',
    old = /\d (DAYS|วัน)/i
  answers.stop = null
  await open()
  await put([...eight, nobody(22)])
  await type('22')
  ok('a row without an owner says so, and no age', row(22).innerText.includes(who) && !old.test($('.line', row(22)).innerText), row(22).innerText)
  ok('also above it', $('.by').innerText.includes(who), $('.by').innerText)
  look('nobody')
  await z(250)
  await shot('nobody')
  await type('3000')
  tap('Enter')
  await z(20)
  await put([...off([3000]), nobody(3000), entry(3000, 'my-blog', { ...of('blog'), id: 'twin' })])
  ok('and in the bar', bar() === said('{port} is still in use by {name}', { port: 3000, name: `${who}, my-blog` }), bar())
  await put([{ ...web, fail: fail('shared', { detail: 'turbo', ports: [22], ask: 'warned' }) }, nobody(22)])
  ok('and in a warning', row(3000).innerText.includes(`${who} 22`), row(3000).innerText)
}

// The window never gets higher than it has to be: what is below stays free to click.
{
  const system = Array.from({ length: 30 }, (_, i) => entry(700 + i, `daemon-${i}`, { kind: 'System', locked: 'system' }))
  await open()
  await put([web, entry(3001, 'admin'), ...system])
  await type('3000')
  await z(500)
  const from = R.calls.length
  await type('300')
  await z(700)
  const asked = R.calls.slice(from).flatMap(([cmd, args]) => (cmd === 'fit' ? args.height : []))
  ok('it ends as low as it can be, and has more on the way only for the button that closes', asked.length > 0 && Math.min(...asked) === asked.at(-1) && [0, 54].includes(Math.max(...asked) - asked.at(-1)), asked)
}

// The Enter and the arrows of an input method are not for the list.
{
  await open()
  await put(eight)
  await type('3000')
  const n = count('stop'),
    other = (key) => document.activeElement.dispatchEvent(Object.defineProperty(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }), 'keyCode', { value: 229 }))
  other('Enter')
  ok('its Enter stops nothing', count('stop') === n)
  const hides = count('hide')
  other('Escape')
  ok('its Escape closes nothing', count('hide') === hides)
  tap('Escape')
  ok('but a real one does', count('hide') === hides + 1)
  await type('41')
  other('ArrowDown')
  await z(20)
  ok('its arrows choose nothing', !chosen(), chosen())
}

// Without sound a stop is still a stop.
{
  R.silent = true
  await open()
  await put(eight)
  await type('3000')
  tap('Enter')
  await z(20)
  await put(off([3000]))
  ok('no sound is not a stop that failed', bar() === said('{port} is free, {size} back', { port: 3000, size: '412 MB' }) && !__err.length, [bar(), __err])
  R.silent = false
}

// A stop that ended just before it was closed.
{
  await open()
  await put(eight)
  await type('3000')
  tap('Enter')
  await z(20)
  await open()
  const sounds = R.sounds
  ok('is not told when it opens again', !bar().includes('3000'), bar())
  await put(off([3000]))
  ok('nor heard', R.sounds === sounds && !bar().includes('3000'), [bar(), R.sounds - sounds])
}

// Another program holds the number too. Rust looks after the end of the stop, and only then answers.
{
  const twin = entry(3000, 'my-blog', { ...of('blog'), id: 'twin' })
  await open()
  await put([...eight, twin])
  await type('3000')
  tap('ArrowDown')
  await z(20)
  const it = slow()
  tap('Enter')
  await z(20)
  await put([{ ...web, state: 'Stopping' }, ...eight.slice(1), twin])
  await put([...off([3000]), twin])
  it.end()
  await z(20)
  ok('it says at once who still has it', bar() === said('{port} is still in use by {name}', { port: 3000, name: 'my-blog' }), bar())
  await put([...eight, twin])
  await type('')
  $('.pick', row(3000)).click()
  await z(20)
  const more = slow()
  tap('Enter')
  await z(20)
  await put([{ ...web, state: 'Stopping' }, ...eight.slice(1), twin])
  more.end()
  await z(20)
  ok('but not from a look of before the end', bar() === said('Stopping {name}', { name: 3000 }), bar())
  await put([...off([3000]), twin])
  answers.stop = null
}

// Starting again.
{
  const gone = off([3000])
  await open()
  await put(gone)
  let it = slow('start')
  key(3000).click()
  await z(20)
  ok('it starts at once', key(3000).getAttribute('aria-checked') === 'true' && row(3000).innerText.toLowerCase().includes(said('starting')), row(3000).innerText)
  it.no(fail('exited', { detail: "Error: Cannot find module './config'" }))
  await z(40)
  ok('or says why not, with the command', key(3000).getAttribute('aria-checked') === 'false' && /Cannot find module/.test(row(3000).innerText) && $$('.note button', row(3000)).some((b) => b.innerText.includes(said('Copy command'))), row(3000).innerText)
  look('did not start')
  await shot('not-started')
  answers.start = null
  await z(1050)
  key(3000).click()
  await put(eight)
  const told = said("{name} runs again. Its log won't show in the old terminal.", { name: 'shop-web' })
  ok('the first time it tells about the log', bar() === told, bar())
  look('the log')
  await shot('log')
  await open()
  await put(gone)
  key(3000).click()
  await put(eight)
  ok('and only then', bar() !== told, bar())
  await open()
  await put(gone)
  $('.pick', row(3000)).click()
  await z(20)
  key(3000).click()
  await put([{ ...web, id: 'new' }, ...rest5])
  ok('its new process is no surprise', !bar().includes(said('{port} just changed. Choose it again.', { port: 3000 })), bar())
}

// A start right after a stop does not bring the button for the old ones back early.
{
  answers.stop = null
  await open()
  await put(off([5173]))
  await z(1050)
  click(key(3000))
  await put(off([3000, 5173]))
  key(5173).click()
  await z(20)
  ok('the result of a stop stays when another one starts', !go() && bar().startsWith('3000'), bar())
}

// Without the focus.
{
  R.asleep = true
  await open()
  field.blur()
  await z(500)
  ok('the field says where to click', field.placeholder === said('Click here to type'), field.placeholder)
  look('not focused')
  await shot('not-focused')
  R.asleep = false
  field.focus()
  field.dispatchEvent(new FocusEvent('focus'))
  await z(20)
  ok('and then what to type', field.placeholder === said('Type a port'), field.placeholder)
}

// Letters typed anywhere go to the field, and a click keeps the keys there.
{
  await put(eight)
  key(8080).focus()
  tap('4')
  ok('typing goes to the field', document.activeElement === field)
  field.blur()
  tap('4')
  ok('also after something was selected', document.activeElement === field, document.activeElement.tagName)
  const down = new MouseEvent('mousedown', { bubbles: true, cancelable: true })
  row(8080).dispatchEvent(down)
  ok('a click does not take the keys', down.defaultPrevented)
}

// Every digit is heard, and what the number finds.
{
  await open()
  await put(eight)
  const heard = async (text) => ((R.tones.length = 0), await type(text), R.tones.join())
  ok('a digit has its own height', (await heard('3')) === `${1250 + 330}` && (await heard('30')) === '1250', R.tones)
  ok('a number that is held', (await heard('3000')) === '1250,700', R.tones)
  ok('what is deleted is silent', (await heard('300')) === '', R.tones)
  ok('a free one', (await heard('3009')) === `${1250 + 990},2093,3136`, R.tones)
  ok('letters are silent', (await heard('3009x')) === '', R.tones)
  await type('')
}

// Less motion.
{
  R.still = true
  answers.stop = null
  await open()
  await put(eight)
  await type('3000')
  tap('Enter')
  await z(10)
  await put(off([3000]))
  ok('nothing flies, and the field is cleared all the same', $('canvas.fx').width <= 1 && field.value === '', [$('canvas.fx').width, field.value])
  await z(700)
  const n = R.frames()
  await z(300)
  ok('nothing moves in the bar', R.frames() - n < 3, R.frames() - n)
  R.still = false
}

// By hand: a row, and right after it the button that came with it.
{
  answers.stop = null
  await open()
  await put(eight.slice(0, 4))
  await z(1300)
  click($('.pick', row(3000)))
  await z(300)
  const n = count('stop')
  click(go(), 2)
  ok('the second click of a double click is not for the button', count('stop') === n)
  click(go())
  await z(20)
  ok('the button that came with a choice can be pressed at once', count('stop') === n + 1 && last('stop').id === web.id, count('stop') - n)
  await put(eight.slice(0, 4))
  await z(1300)
  click($('.pick', row(3000)))
  await z(300)
  click($('.pick', row(5432)))
  await z(20)
  ok('and so can another row, where the window hangs from the top', chosen() === '5432', chosen())
  await put(eight)
}

// A folded app of the tray, by hand.
{
  const many = [0, 1, 2].map((i) => entry(52100 + i, 'Claude Code', { id: `one-${i}`, kind: 'App', dev: false, mem: 84e6 })),
    group = { ...many[0], id: 'group', ports: many.map((e) => e.ports[0]), locked: 'group', mem: 252e6, many }
  await open()
  await put([web, group])
  await z(1050)
  click(app(52100))
  await z(1050)
  click($('.pick', row(52100)))
  await z(30)
  ok('a click on its row opens it', lines().length === 5 && app(52100)?.ariaPressed === 'true', lines())
  await z(1050)
  click($$('li').find((l) => l.dataset.id === 'one-1').querySelector('[role=switch]'))
  await z(30)
  ok('and it stays open while one of it stops', lines().length === 5 && last('stop').id === 'one-1', lines())
  await put([web, group])
  await z(1050)
  click($('.pick', row(52100)))
  await z(30)
  ok('another click closes it', lines().length === 2, lines())
}

// The apps in the tray.
{
  answers.stop = answers.start = null
  const apps = [[7265, 'Raycast'], [44950, 'Figma']].map(([port, name]) => entry(port, name, { kind: 'App', dev: false, mem: 300e6 })),
    rows = [...eight.slice(0, 7), ...apps],
    figma = (o) => rows.map((e) => (e === apps[1] ? { ...e, ...o } : e))
  await open()
  await put(rows)
  await z(1050)
  click(app(44950))
  await z(20)
  ok('a click chooses it, and it stays there', app(44950).ariaPressed === 'true' && lines().length === 7 && $('.by').innerText.includes('Figma') && go().innerText.includes(said('Stop {name}', { name: 44950 })), go()?.innerText)
  ok('the field keeps the keys', document.activeElement === field)
  await z(250)
  look('an app is chosen')
  await shot('app')
  tap('Enter')
  await z(20)
  ok('Enter stops it', last('stop').id === apps[1].id, last('stop'))
  await put(figma({ state: 'Stopped' }))
  ok('it stays there, grey', !!$('.dim', app(44950)) && lines().length === 7)
  await z(1050)
  click(app(44950))
  await z(1050)
  click($('.act:not([inert]) button'))
  await z(20)
  ok('and can be started again', last('start').id === apps[1].id, $('.act')?.innerText)
  await put(rows)
  await z(1050)
  app(44950).click()
  const it = slow()
  tap('Enter')
  await z(20)
  it.no(fail('shared', { detail: 'turbo', ask: 'warned' }))
  await z(60)
  const [a, b] = [row(44950), $('.list')].map((e) => e?.getBoundingClientRect())
  ok('one that asks is a row in sight', !!app(44950) && !!$('.note button', row(44950)) && a.bottom <= b.bottom + 1, [a, b])
  await z(250)
  look('an app that asks')
  await shot('app-asks')
  answers.stop = null
  await put(rows)
  await type('44950')
  ok('what was typed finds it as a row', lines().join() === '44950' && chosen() === '44950' && !$('.tray'), lines())
  await type('')
  tap('ArrowUp')
  await z(20)
  ok('the arrows go through the rows only', chosen() === '5173', chosen())
}

// Many, long names, none.
await open()
await put(R.many)
await z(300)
ok('as high as eleven rows, then it scrolls', $('.list').clientHeight === 342 && $('.list').scrollHeight > 2200 && $('main').getBoundingClientRect().height < innerHeight, [$('.list').clientHeight, $('.list').scrollHeight])
look('80 rows')
await shot('many')
{
  const name = $$('.name span', row(3103)).at(-1)
  ok('a long name is cut', name.scrollWidth > name.clientWidth && getComputedStyle(name).textOverflow === 'ellipsis')
  await type('3103')
  look('a long name')
  await z(250)
  await shot('long')
}
await type('')
{
  await put([...R.many, entry(44950, 'Figma', { kind: 'App', dev: false })])
  app(44950).click()
  await z(60)
  ok('a choice in the tray does not scroll the list', $('.list').scrollTop === 0, $('.list').scrollTop)
  await put(R.many)
}
for (let i = 0; i < 12; i++) tap('ArrowDown')
await z(60)
{
  const [a, b] = [$('li.selected').getBoundingClientRect(), $('.list').getBoundingClientRect()]
  ok('the arrows keep the row in sight', a.top >= b.top && a.bottom <= b.bottom, [a, b])
}
// A window above the taskbar goes up when it grows, and all in it with it. The page itself does not see that.
{
  const last = entry(60000, 'wiki', of('wiki'))
  answers.stop = answers.stop_many = null
  R.room = 1000
  await open()
  await put(eight.slice(0, 5))
  await z(1300)
  let n = count('stop')
  await put([...eight.slice(0, 5), last])
  click(key(5432))
  ok('a row takes no click when the window grew', count('stop') === n)
  click($('.pick', row(5432)))
  await z(10)
  ok('and is not chosen', !chosen(), chosen())
  await z(1050)
  click(key(5432))
  ok('a second later it does', count('stop') === n + 1)

  // The switch below the list goes down with the edge of the window, some frames after the look.
  await open()
  await put(eight.slice(3, 6))
  await z(1300)
  n = count('stop_many')
  await put([...eight.slice(3, 6), last])
  await z(60)
  click(old())
  ok('nor does the switch', count('stop_many') === n)
  await z(1050)
  click(old())
  ok('and it does a second later', count('stop_many') === n + 1)

  // Nothing moves when it opens, or when only the numbers are new.
  await open()
  await put(eight.slice(0, 5))
  await z(1300)
  await open()
  n = count('stop')
  await put(eight.slice(0, 5).map((e) => ({ ...e, mem: e.mem + 5e6 })))
  click(key(5432))
  ok('it takes a click at once when it opens as high as before', count('stop') === n + 1)
  // Three lines of Thai are 58.125 high where the WebView keeps the parts of a point.
  const note = { ...eight[1], locked: 'docker', id: 'docker:3' },
    parts = Object.assign(document.createElement('style'), { textContent: '.note p{height:58.125px}' })
  document.head.append(parts)
  await put([web, note, eight[4]])
  await z(1300)
  await open()
  await put([web, note, eight[4]])
  await z(300) // the second height comes 200 ms after the first
  n = count('stop')
  click(key(3000))
  const heights = R.calls.filter(([cmd]) => cmd === 'fit').slice(-2).map(([, { height }]) => height)
  ok('also with a note of three lines', count('stop') === n + 1 && heights[0] === heights[1], [count('stop') - n, heights])
  await z(1050)
  parts.textContent = '.note p{height:66px}'
  await z(300)
  n = count('stop')
  click(key(4173))
  ok('eight points more move nothing away from under the pointer', count('stop') === n + 1 && R.calls.findLast(([cmd]) => cmd === 'fit')[1].height > heights[1], count('stop') - n)
  parts.remove()
  await R.resize()
  await webkit.messageHandlers.size.postMessage(620)
  R.room = 0
}

$('.list').scrollTop = 200
await open()
ok('it opens at the top of the list', $('.list').scrollTop === 0, $('.list').scrollTop)

// A low screen, as of a cheap laptop: the list gives way, not what is below it.
{
  /** All of it: two edges, the screen, the list, those that are left on, the last line, and three gaps. */
  const HIGH = 20 + 140 + 342 + 28 + 28 + 24
  const whole = () => {
    const [box, bar, list, hero] = ['main', 'footer', '.list', '.hero'].map((s) => $(s).getBoundingClientRect())
    return box.height <= innerHeight && bar.bottom <= innerHeight && bar.height === 28 && hero.height === 140 && list.bottom <= bar.top && list.top >= hero.bottom
  }
  const all = () => ['main', 'footer', '.list', '.hero'].map((s) => $(s).getBoundingClientRect().toJSON()).concat(innerHeight)
  R.room = 560
  await open()
  await put(R.many)
  await z(400)
  ok('the bar is whole on a low screen', innerHeight === 544 && whole() && !!old(), all())
  ok('and the list scrolls', $('.list').clientHeight === 342 - (HIGH - 544) && $('.list').scrollHeight > 2200, $('.list').clientHeight)
  look('low screen')
  await shot('low')
  for (let i = 0; i < 12; i++) tap('ArrowDown')
  await z(60)
  const [a, b] = [$('li.selected').getBoundingClientRect(), $('.list').getBoundingClientRect()]
  ok('the chosen row is in sight there too', a.top >= b.top && a.bottom <= b.bottom && whole(), [a, b])
  await type('3101')
  await z(500)
  ok('it gets small', innerHeight < 320 && whole(), all())
  await type('')
  await z(500)
  ok('and as high as it can be again', innerHeight === 544 && whole(), all())

  // The next time it opens on another screen: Rust makes the window ready before it is seen.
  for (const [room, high] of [[1000, HIGH], [560, 544], [500, 484]]) {
    R.emit('hidden')
    await z(300)
    R.room = room
    await R.resize()
    await z(50)
    ok(`right from the start with ${room} free`, innerHeight === high && whole(), all())
    const n = count('fit')
    R.emit('shown', Date.now())
    await z(300)
    ok(`and still so when it is open with ${room} free`, innerHeight === high && whole(), all())
    ok('it asks once more, as only now its screen is sure', count('fit') > n)
  }
  R.room = 636
  await R.resize()
  await webkit.messageHandlers.size.postMessage(620)
  R.room = 0
}

await open()
await put([])
await z(300)
ok('no port is open', $('.list').innerText.includes(said('No port is open')) && !go(), $('.list').innerText)
look('none')
await shot('none')

// Nothing is drawn when it is closed.
R.emit('hidden')
await z(800)
{
  const n = R.frames()
  await z(300)
  ok('a closed screen draws nothing', R.frames() === n, R.frames() - n)
}
