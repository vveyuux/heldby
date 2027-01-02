const { entry, fail, of, eight, answers, many } = R,
  [web, db, cache, api] = eight,
  row = (port) => $$('li[data-id]').find((l) => parseInt($('b', l).textContent) === port),
  dialog = () => $('dialog'),
  field = () => $('[role=combobox]'),
  options = () => $$('[role=option]'),
  labels = () => options().map((o) => $('.label', o).textContent),
  chosen = () => options().find((o) => o.ariaSelected === 'true'),
  picked = () => (chosen() ? $('.label', chosen()).textContent : null),
  put = async (rows) => {
    await z(5)
    R.show(rows)
    await z(40)
  },
  press = (key, o = {}) => {
    const e = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...o })
    ;(document.activeElement ?? document.body).dispatchEvent(e)
    return e
  },
  cmdk = async (o = {}) => {
    press('k', { code: 'KeyK', metaKey: true, ...o })
    await z(40)
  },
  shut = async () => {
    dialog()?.dispatchEvent(new Event('cancel', { cancelable: true }))
    await z(40)
  },
  type = async (text) => {
    field().value = text
    field().dispatchEvent(new Event('input', { bubbles: true }))
    await z(20)
  },
  enter = async (o) => {
    press('Enter', o)
    await z(40)
  },
  /** Opens a new list and types. */
  ask = async (text) => {
    await shut()
    await cmdk()
    await type(text)
  },
  did = () => ['stop', 'stop_many', 'start'].reduce((n, cmd) => n + count(cmd), 0),
  stop = (name) => said('Stop {name}', { name }),
  opener = () => $(`button[aria-label="${said('Find')}"]`)

if (screen === 'popover') {
  await z(400)
  await cmdk()
  ok('the small screen has no palette', !dialog())
} else {
  await z(1300)

  // The mock has seen another version before this one.
  const version = $('header .version')
  ok('a new version has a dot, also in words', $('i', version) && version.ariaLabel.includes(said("What's new")), version.outerHTML)

  ok('and opens the big window, once', count('open_board') === 1, count('open_board'))
  // else Rust would open it again
  const told = R.calls.map(([cmd]) => cmd).filter((cmd) => ['open_board', 'ready'].includes(cmd))
  ok('before it says that it is ready', told.join() === 'open_board,ready', told)

  // Ways in and out.
  ok('a button in the header', !!opener() && !opener().disabled)
  opener().focus()
  click(opener())
  await z(40)
  ok('it opens, and the field has the keys', !!dialog()?.open && document.activeElement === field(), document.activeElement.outerHTML.slice(0, 80))
  ok('the first row is chosen', picked() === '3000 shop-web', picked())
  ok('a press on a row leaves the keys in the field', !options()[2].dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true })) && document.activeElement === field())
  {
    const heads = $$('[role=listbox] h3').map((h) => h.textContent)
    ok('it is in sections', heads.join() === ['shop', 'blog', 'landing', ...['Apps', 'Projects', 'Commands'].map(said), 'HeldBy'].join(), heads)
  }
  look('open')
  await z(200) // the dialog fades in
  await shot('open')
  ok('every window is offered', ['Settings', 'Appearance', 'How it works', "What's new", 'Check for updates', 'Opening screen'].every((l) => labels().includes(said(l))), labels().slice(-6))
  click(options()[1], 2)
  ok('the second click of a double click does nothing', !!dialog() && !did())
  await shut()
  ok('Escape closes it and gives the focus back', !dialog() && document.activeElement === opener(), document.activeElement.outerHTML.slice(0, 80))
  await cmdk()
  await cmdk({ repeat: true })
  ok('Cmd+K that is held opens it once', !!dialog())
  await cmdk()
  ok('and again closes it', !dialog())
  await cmdk({ metaKey: false, ctrlKey: true, key: 'า' })
  ok('Ctrl+K works on a Thai keyboard too', !!dialog())
  await shut()
  await cmdk({ key: 't' })
  ok('another letter on that key is another letter', !dialog())

  // Moving.
  await cmdk()
  const n = options().length
  press('ArrowUp')
  await z(20)
  ok('up from the first is the last', options().indexOf(chosen()) === n - 1, [options().indexOf(chosen()), n])
  press('ArrowDown')
  await z(20)
  ok('and down again the first', options().indexOf(chosen()) === 0)
  ok('with its heading in sight', $('[role=listbox]').scrollTop < 2, $('[role=listbox]').scrollTop)
  press('PageDown')
  await z(20)
  ok('page down is eight', options().indexOf(chosen()) === 8)
  press('PageUp')
  await z(20)
  ok('page up back', options().indexOf(chosen()) === 0)
  options()[3].dispatchEvent(new PointerEvent('pointermove', { bubbles: true, screenX: 5, screenY: 5 }))
  options()[3].dispatchEvent(new PointerEvent('pointermove', { bubbles: true, screenX: 50, screenY: 50 }))
  await z(20)
  ok('the pointer chooses nothing', options().indexOf(chosen()) === 0)
  field().blur()
  click($('[role=listbox]'))
  ok('a click beside the rows leaves the keys in the field', document.activeElement === field(), document.activeElement.outerHTML.slice(0, 80))

  ok('Tab stays in the field', press('Tab').defaultPrevented && press('Tab', { shiftKey: true }).defaultPrevented)

  // A number goes there, the word stops.
  await ask('3000')
  ok('a number is the row', picked() === '3000 shop-web' && $('.label mark', chosen())?.textContent === '3000', picked())
  await enter()
  ok('Enter goes to it and stops nothing', !dialog() && !did() && row(3000).matches('.selected'), R.calls.slice(-3))
  await ask('-จจจ')
  ok('a number typed in Thai is the number', field().value === '3000' && picked() === '3000 shop-web', [field().value, picked()])
  await ask(stop(80))
  ok('a number that is not finished shows the stop', labels()[0] === stop(8080), labels())
  ok('and chooses nothing', !chosen() && !field().hasAttribute('aria-activedescendant'), picked())
  await enter()
  ok('so Enter does nothing', !!dialog() && !did())
  press('ArrowUp')
  await z(20)
  ok('up from nothing is the last', options().indexOf(chosen()) === options().length - 1)
  await type(stop(3000))
  ok('a whole number chooses the stop', picked() === stop(3000) && $('small', chosen()).textContent === 'shop-web', [picked(), chosen()?.textContent])
  look('stop')
  await z(200) // the dialog fades in
  await shot('stop')
  await enter({ isComposing: true })
  await enter({ keyCode: 229 })
  await enter({ repeat: true })
  ok('not the Enter of an input method, nor a held one', !!dialog() && !did())
  await enter()
  ok('Enter stops it', !dialog() && count('stop') === 1 && last('stop').id === web.id && last('stop').yes === 'no', R.calls.slice(-3))
  await put(eight)

  // The list stands still, and the row is looked up again.
  await ask(stop(3000))
  const before = labels()
  await put([entry(30000, 'newer', of('shop')), ...eight.slice().reverse()])
  ok('the list stands still while the data changes', String(labels()) === String(before) && picked() === stop(3000), [before, labels()])
  for (const [what, change] of [
    ['gone', null],
    ['locked', { locked: 'docker' }],
    ['starting', { state: 'Starting' }],
    ['stopped', { state: 'Stopped' }],
  ]) {
    await put(eight)
    await ask(stop(3000))
    await put(change ? [{ ...web, ...change }, ...eight.slice(1)] : eight.slice(1))
    const n = did()
    await enter()
    ok(`nothing happens to one that is ${what} by now`, !dialog() && did() === n, R.calls.slice(-3))
  }
  await put(eight)

  // The port in the label has to be its still.
  for (const [what, command, rows] of [
    ['stop', stop(3000), eight],
    ['open', said('Open {name}', { name: 3000 }), eight],
    ['copy', said('Copy link to {name}', { name: 3000 }), eight],
    ['start', said('Start {name} again', { name: 3000 }), [{ ...web, state: 'Stopped' }, ...eight.slice(1)]],
  ]) {
    await put(rows)
    await ask(command)
    await put([{ ...rows[0], ports: [3001] }, ...rows.slice(1)])
    const n = R.calls.length
    window.__copied = ''
    await enter()
    ok(`no ${what} once the row holds another port`, !dialog() && R.calls.length === n && !window.__copied, R.calls.slice(n))
  }
  await put(eight)
  await ask(__language === 'th' ? 'หยุด ทั้ง shop' : 'stop all shop')
  await put([{ ...web, ports: [3001] }, ...eight.slice(1)])
  await enter()
  ok('nor is it among those of Stop all', String(last('stop_many')?.ids) === String([db, cache, api].map((e) => e.id)), last('stop_many'))
  await put(eight)

  // The number that was typed is the one that is named.
  await ask(said('Open {name}', { name: 8443 }))
  ok('open names the second port', picked() === said('Open {name}', { name: 8443 }), picked())
  await enter()
  ok('and opens it', last('plugin:opener|open_url')?.url === 'http://localhost:8443', R.calls.slice(-3))
  await ask(stop(8443))
  ok('stop names it too', picked() === stop(8443) && $('small', chosen()).textContent === 'shop-api', picked())
  await enter()
  ok('and stops that row', last('stop')?.id === api.id, R.calls.slice(-3))
  await put(eight)

  // Stop all takes those of the moment it was opened.
  await ask(`${said('Stop all {n} of {name}', { n: 4, name: 'shop' })}`.replace(/\d /, ''))
  await type(__language === 'th' ? 'หยุด ทั้ง shop' : 'stop all shop')
  ok('Stop all is chosen by the name', picked() === said('Stop all {n} of {name}', { n: 4, name: 'shop' }), [picked(), labels()])
  ok('with the ports beside it', $('small', chosen()).textContent === '3000, 5432, 6379, 8080', chosen()?.textContent)
  await put([web, cache, api, ...eight.slice(4), entry(7000, 'newer', of('shop'))])
  await enter()
  ok('it stops those that were there and still are', String(last('stop_many')?.ids) === String([web, cache, api].map((e) => e.id)), last('stop_many'))
  await put(eight)

  // Start again, open, copy.
  const off = [{ ...web, state: 'Stopped' }, ...eight.slice(1)]
  await put(off)
  await ask(said('Start {name} again', { name: 3000 }))
  await enter()
  ok('it starts one again', last('start')?.id === web.id && row(3000).matches('.selected'), R.calls.slice(-3))
  await put(eight)
  await ask(said('Open {name}', { name: 8080 }))
  await enter()
  ok('it opens one in the browser', last('plugin:opener|open_url')?.url === 'http://localhost:8080', R.calls.slice(-3))
  await ask(said('Copy link to {name}', { name: 8080 }))
  await enter()
  ok('and copies the link', window.__copied === 'http://localhost:8080' && $('header [role=status]').innerText === said('Copied'), [window.__copied, $('header').innerText])
  answers.stop = () => Promise.reject(fail('shared', { detail: 'turbo', ports: [4972], also: ['worker'], ask: 'warned' }))
  await ask(stop(3000))
  await enter()
  await z(100)
  ok('a warning is told as everywhere', row(3000).innerText.includes(said('Stop anyway')), row(3000).innerText)
  answers.stop = null
  await put(eight)

  // Going to a row, wherever it is.
  const agents = [52154, 52155].map((port) => entry(port, 'Claude Code', { kind: 'App', dev: false }))
  const folded = entry(52154, 'Claude Code', { id: 'many:claude', kind: 'App', dev: false, many: agents, ports: [52154, 52155] })
  const hidden = entry(631, 'cupsd', { kind: 'System', locked: 'system', dev: false })
  const all = [...eight.slice(0, 7), folded, hidden]
  await put(all)
  ok('one is folded and one is hidden', !row(52155) && !row(631))
  await ask('52155')
  await enter()
  ok('a member of a folded row is opened and chosen', row(52155)?.matches('.selected'), row(52155)?.outerHTML.slice(0, 80))
  await ask('631')
  await enter()
  ok('one of the tray is chosen there', $('.tray [aria-pressed=true]')?.ariaLabel.startsWith('631 ') && !!row(631), $('.tray').innerText)
  await ask('5173')
  await enter()
  ok('and a normal one', row(5173).matches('.selected'))
  await ask('8080')
  await put(all.filter((e) => e !== api))
  await enter()
  ok('one that is gone changes nothing', !dialog() && row(5173).matches('.selected'), $('.detail').innerText)
  await put(eight)

  // A project: show it, or change its name.
  await ask('shop')
  ok('a name of a project is the project, not its stop', picked() === 'shop', labels().slice(0, 3))
  await ask(said('Rename {name}', { name: 'shop' }))
  await enter()
  await z(200)
  ok('Rename takes its place', $$('dialog').length === 1 && !field() && $('dialog input').value === 'shop', $$('dialog').length)
  await cmdk()
  ok('only one dialog at a time', !field())
  $('dialog').dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(300)

  // The question waits for Rename to be gone.
  await ask(said('Rename {name}', { name: 'shop' }))
  await enter()
  await z(200)
  R.emit('show', 'quit')
  await cmdk()
  ok('not while the question is on its way', !field())
  await z(400)
  ok('which then comes', !field() && !!$('.ask'))
  press('Escape')
  await z(200)

  // Light and dark.
  const dark = () => color(getComputedStyle($('.shell')).backgroundColor)[0] < 0.5
  const was = dark()
  await ask('dark')
  ok('dark is the theme', picked() === said('Switch light and dark'), labels().slice(0, 3))
  await enter()
  await z(400)
  ok('which changes', dark() !== was)
  ok('and is saved as in Appearance', last('set_settings')?.change.theme === (was ? 'light' : 'dark'), last('set_settings'))
  answers.set_settings = () => Promise.reject(fail('broken'))
  await ask('dark')
  await enter()
  await z(400)
  ok('when it is not saved it goes back, and that is told', dark() !== was && $('header [role=status]').innerText.length > 0, $('header').innerText)
  answers.set_settings = null
  R.emit('settings', { language: null, shortcut: 'Ctrl+Alt+P', autostart: false, sound: true, theme: null, tint: 'Ember', logo: 'Loose night' })
  await z(100)

  // The windows, by typing. One at a time.
  for (const name of ['Settings', 'Appearance', 'How it works', "What's new"]) {
    await ask(said(name))
    ok(`${name} is found`, picked() === said(name), labels().slice(0, 3))
    await enter()
    await z(300)
    ok(`and ${name} takes its place`, !field() && $$('dialog').length === 1 && $('dialog h2').innerText === said(name) && $('dialog').contains(document.activeElement), $$('dialog h2').map((h) => h.innerText))
    await cmdk()
    click(opener())
    await z(40)
    ok(`no list over ${name}`, !field())
    R.emit('show', 'quit')
    await z(500)
    ok(`the question closes ${name}`, !$('dialog') && !!$('.ask'), $$('dialog').length)
    press('Escape')
    await z(200)
    await ask(said(name))
    await enter()
    await z(300)
    R.emit('hidden')
    await z(300)
    ok(`${name} closes with the window`, !$('dialog'))
    R.emit('shown', Date.now())
    await z(40)
    ok(`after ${name} the dot is ${name === "What's new" ? 'gone' : 'there'}`, !$('i', version) === (name === "What's new"), version.outerHTML)
  }
  ok('it was looked at, also after the next start', localStorage.getItem('version') === version.innerText.trim(), localStorage.getItem('version'))
  for (const [what, name] of [['help', 'How it works'], ['changes', "What's new"]]) {
    await cmdk()
    R.emit('show', what)
    await z(300)
    ok(`another window can open ${name}, in the place of the list`, !field() && $$('dialog').length === 1 && $('dialog h2').innerText === said(name), $$('dialog').length)
    $('dialog').dispatchEvent(new Event('cancel', { cancelable: true }))
    await z(300)
  }
  await ask(said('Check for updates'))
  ok('Check for updates is found', picked() === said('Check for updates'), labels().slice(0, 3))
  await enter()
  await z(300)
  ok("it opens What's new, and looks", !field() && $('dialog h2').innerText === said("What's new") && count('find_update') === 1 && $('dialog').innerText.includes(said('This is the newest version.')), $('dialog').innerText.slice(-80))
  $('dialog').dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(300)
  R.update({ able: false })
  await cmdk()
  ok('without a key it is not offered', !labels().includes(said('Check for updates')) && labels().includes(said("What's new")), labels().slice(-6))
  await shut()
  R.update({ able: true })
  await cmdk()
  R.emit('show', 'settings')
  await z(300)
  ok('Settings from the small screen takes the place of the list', !field() && $$('dialog').length === 1 && $('dialog h2').innerText === said('Settings'), $$('dialog').length)
  $('dialog').dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(300)

  // Quit, and closing the window.
  await ask(said('Quit HeldBy'))
  await enter()
  await z(60)
  ok('Quit is found, and asks first', !dialog() && !!$('.ask') && $('.ask').contains(document.activeElement) && !count('quit'), document.activeElement.outerHTML.slice(0, 80))
  press('Escape')
  await z(200)
  await cmdk()
  R.emit('show', 'quit')
  await z(60)
  ok('the question comes instead of it', !dialog() && !!$('.ask') && $('.ask').contains(document.activeElement), document.activeElement.outerHTML.slice(0, 80))
  await cmdk()
  click(opener())
  await z(40)
  ok('and it does not open over the question', !dialog())
  click($(`header button[aria-label="${said('Settings')}"]`))
  click(version)
  R.emit('show', 'settings')
  R.emit('show', 'help')
  await z(200)
  ok('nor do the settings', !dialog() && !!$('.ask'), $$('dialog').length)
  press('Escape')
  await z(200)
  await cmdk()
  R.emit('hidden')
  await z(40)
  ok('it closes with the window', !dialog())
  R.emit('shown', Date.now())
  await z(40)

  // Nothing, and very much.
  await put([])
  await ask('')
  ok('with no port it still has the settings', !!chosen() && labels().includes(said('Switch light and dark')), labels())
  await type('zzzz')
  ok('and says when there is nothing', !options().length && dialog().innerText.includes(said('Nothing by that name.')), dialog().innerText)
  await enter()
  ok('Enter then does nothing', !!dialog())
  look('nothing')
  await z(200) // the dialog fades in
  await shot('nothing')
  await shut()
  await put([...many, ...Array.from({ length: 20 }, (_, i) => entry(9000 + i, `extra-${i}`, of('a-project-with-a-name-that-is-as-long-as-a-name-can-ever-be')))])
  await cmdk()
  look('100 rows')
  await type(__language === 'th' ? 'หยุด a-' : 'stop a-')
  look('long names')
  ok('nothing is wider than the list', $('.ways').scrollWidth <= $('.ways').clientWidth, [$('.ways').scrollWidth, $('.ways').clientWidth])
  await z(200) // the dialog fades in
  await shot('long')
}
