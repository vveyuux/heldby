// A new version, in both screens. Rust has the state, so what is pressed in one also counts in the other.
const { eight, fail, answers } = R,
  small = screen === 'popover',
  LONG = '10.20.30-beta.12+build.20261231.a-name-that-is-long',
  bar = () => $('.new'),
  text = () => $('[role=status]', bar()).innerText.trim(),
  go = (at = bar()) => $('.go', at),
  later = () => $('.gh', bar()),
  row = (port) => $$('li[data-id]').find((l) => parseInt($('b', l).textContent) === port),
  key = (port) => $('[role=switch]', row(port)),
  off = (ports) => eight.map((e) => (ports.includes(e.ports[0]) ? { ...e, state: 'Stopped', old: false } : e)),
  put = async (rows) => {
    await z(5)
    R.show(rows)
    await z(40)
  },
  tell = async (change) => {
    R.update(change)
    await z(40)
  },
  /** What moved, or just came, takes no click for a second. */
  rest = () => z(1100),
  ready = (version) => said('HeldBy {version} is ready', { version }),
  lost = (n) => said("After this, HeldBy can't start the {n} you stopped again.", { n }),
  at = () => document.activeElement,
  is = () => at().outerHTML.slice(0, 90),
  inside = (name) => {
    const box = bar().getBoundingClientRect(),
      all = $$('button', bar()).map((b) => b.getBoundingClientRect())
    ok(`${name}: all of it is in the window`, box.left >= 0 && box.right <= innerWidth && box.bottom <= innerHeight + 0.5 && all.every((b) => b.left >= box.left && b.right <= box.right && b.top >= box.top && b.bottom <= box.bottom), [box.top, box.bottom, innerHeight, ...all.map((b) => b.right)])
    ok(`${name}: the buttons are whole`, $$('button', bar()).every((b) => b.scrollWidth <= b.clientWidth))
  },
  window_ = async (width, height) => {
    await webkit.messageHandlers.size.postMessage([width, height])
    await z(200)
  }
// The small one is as high as it wants to be, as in the app.
if (small) R.room = 900
await z(small ? 700 : 1300)

// Nothing to tell.
ok('no bar without a new version', !bar() && count('updates') === 1)

// It comes by itself, while someone aims at a switch.
const spot = () => key(3000).getBoundingClientRect(),
  before = spot(),
  aim = [(before.left + before.right) / 2, (before.top + before.bottom) / 2],
  hit = (detail = 1) => document.elementFromPoint(...aim).dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail, clientX: aim[0], clientY: aim[1] }))
if (small) {
  const field = $('input')
  field.focus()
  const foot = $('footer').getBoundingClientRect().top
  await tell({ ready: '0.2.0' })
  await z(400)
  ok('it is below all else, and no row moved', bar().getBoundingClientRect().top > $('footer').getBoundingClientRect().top && spot().top === before.top && $('footer').getBoundingClientRect().top === foot, [spot().top, before.top, $('footer').getBoundingClientRect().top, foot])
  ok('the window has got higher for it', last('fit').height === $('main').offsetHeight && innerHeight === last('fit').height, [last('fit'), $('main').offsetHeight, innerHeight])
  ok('the field keeps the keys', at() === field, is())
} else {
  await tell({ ready: '0.2.0' })
  ok('it moves the rows, so what is under the pointer takes no click', spot().top !== before.top && (hit(), !count('stop')), [spot().top, before.top])
}
ok('it says which version', text() === ready('0.2.0') && later().innerText === said('Later') && go().innerText === said('Update'), bar().innerText)
click(go())
click(later())
await z(20)
ok('a button that has just come does nothing', !count('install_update') && !count('put_off_update') && !!bar())
look('ready')
inside('ready')
await z(300)
await shot('ready')
await rest()

// Later, in this window and in the other one.
later().focus()
later().click()
await z(60)
ok('later puts it away', !bar() && count('put_off_update') === 1)
ok('and something has the focus', small ? at() === $('input') : at() === $('.scroll'), is())
if (small) {
  await z(400)
  ok('the window is as high as before', innerHeight === $('main').offsetHeight && last('fit').height === innerHeight, [innerHeight, $('main').offsetHeight])
}
await tell({ later: false, ready: '0.3.0' })
ok('the next one is told again', text() === ready('0.3.0'))
await tell({ later: true })
ok('later in the other window counts here too', !bar())
await tell({ later: false })
await rest()

// Nothing would be lost.
answers.install_update = () => new Promise(() => {})
click(go())
await z(20)
ok('one press installs', count('install_update') === 1 && last('install_update').lost === 0, last('install_update'))
await tell({ busy: true })
ok('it says that it is on its way', text() === said('Installing {version}. HeldBy opens again by itself.', { version: '0.3.0' }), text())
look('busy')
await z(300)
await shot('busy')
await tell({ installed: '0.3.0' })
ok('it does not say that it installs what is there already', text() === said('{version} is installed. HeldBy opens again by itself.', { version: '0.3.0' }), text())
look('installed')
await shot('installed')
await tell({ installed: '0.2.9' })
ok('a later one is installed as ever', text() === said('Installing {version}. HeldBy opens again by itself.', { version: '0.3.0' }), text())
await tell({ installed: '' })
await rest()
click(go())
click(later())
go().click()
await z(20)
ok('and takes no other press', count('install_update') === 1 && count('put_off_update') === 1 && go().ariaDisabled === 'true')

// Rust stops nothing while it installs. That is about no row, so none says it.
{
  const why = __language === 'th' ? 'เลยยังไม่ได้หยุดอะไร' : 'so nothing was stopped',
    says = () => $(small ? 'footer [role=status]' : 'header [role=status]')
  answers.stop = answers.stop_many = () => Promise.reject(fail('updating'))
  click(key(3000))
  await z(60)
  ok('a stop that has to wait for the new version says so', count('stop') === 1 && says().innerText.includes(why) && !$('[role=alert]', row(3000)) && key(3000).ariaChecked === 'true', [says().innerText, row(3000).innerText])
  ok('all of it can be read', says().scrollWidth <= says().clientWidth && says().scrollHeight <= says().clientHeight + 1, [says().scrollWidth, says().clientWidth, says().scrollHeight, says().clientHeight])
  look('stop refused')
  await shot('stop-refused')
  if (!small) {
    await rest()
    click($('[data-id^="old:"]'))
    await z(60)
    ok('also when several were to stop', count('stop_many') === 1 && says().innerText.includes(why), says().innerText)
  }
  answers.stop = answers.stop_many = null
}

// It did not work.
for (const code of ['update_net', 'update_look', 'update_key', 'update_place', 'update_denied', 'update_gone', 'update_moved', 'update_wait', 'update']) {
  await tell({ busy: false, fail: fail(code, { detail: '/private/var/folders/zz/T/tauri_current_app.HeldBy.app/a-folder-with-a-long-name' }) })
  ok(`${code}: it says why`, $('[role=alert]', bar()) && text().length > 25 && !text().includes('{') && !text().startsWith('update'), text())
  look(code)
  await z(small ? 300 : 50)
  inside(code)
}
await shot('failed')
await rest()
click(go())
await z(20)
ok('it can be pressed again', count('install_update') === 2)
await tell({ fail: null })

// Stopped rows would be lost.
await put(off([3000, 8080]))
await rest()
click(go())
await z(20)
ok('it asks first, with the number', count('install_update') === 2 && text() === lost(2) && go().innerText === said('Update anyway'), [count('install_update'), text()])
click(go(), 2)
click(go())
await z(20)
ok('a double click does not jump over that', count('install_update') === 2)
look('question')
inside('question')
await z(300)
await shot('question')
await rest()
await put(off([3000, 5173, 8080]))
ok('another number is another question', text() === lost(3) && (click(go()), count('install_update') === 2), text())
await rest()
click(go())
await z(20)
ok('the second press says how many', count('install_update') === 3 && last('install_update').lost === 3, last('install_update'))
await put(eight)
ok('nothing is asked when nothing would be lost', text() === ready('0.3.0'), text())

// Rust counts again before it installs and before it opens the new one, as more can be stopped meanwhile.
answers.install_update = () => (R.show(off([3000])), R.update({ more: true }), Promise.reject(fail('update', { ask: 'warned' })))
await rest()
click(go())
await z(60)
ok('what was stopped meanwhile is asked too', text() === lost(1), text())
answers.install_update = null
R.emit('hidden')
await z(20)
R.emit('shown', Date.now())
await z(40)
ok('it waits for whoever opens a window next, as the one who pressed may have closed it', text() === lost(1) && go().innerText === said('Update anyway'), text())
await tell({ more: false })
await rest()
click(go())
await z(20)
R.emit('hidden')
await z(20)
R.emit('shown', Date.now())
await z(40)
ok('a question that nobody answered is not there the next time', text() === ready('0.3.0'), text())
await tell({ later: true, more: true })
ok('it is also asked when this version was put off, as someone pressed for it', text() === lost(1), text())
await tell({ later: false, more: false })

// The version was taken back.
go().focus()
await tell({ ready: '', fail: fail('update_none') })
ok('there is nothing to install any more', !go() && later() && $('[role=alert]', bar()) && text().length > 25, bar()?.innerText)
ok('and the focus is not lost', at() !== document.body, is())
look('taken back')
inside('taken back')
await tell({ ready: '0.3.0', fail: null })

// The keyboard.
await put(off([3000]))
go().focus()
await type(36, '\r')
ok('Enter asks too, and the button keeps the focus', text() === lost(1) && at() === go(), [text(), is()])
const held = new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true, cancelable: true })
go().dispatchEvent(held)
ok('a held Enter does not go on', held.defaultPrevented)
const n = count('install_update')
await type(36, '\r')
ok('another Enter does', count('install_update') === n + 1 && last('install_update').lost === 1, last('install_update'))
await put(eight)

// A long number.
await tell({ ready: LONG })
await z(300)
ok('a long number is all there', text() === ready(LONG), text())
look('long')
inside('long')
await shot('long')

if (small) {
  // Enter in the field is about ports.
  const field = $('input'),
    n = count('install_update'),
    stops = count('stop')
  field.focus()
  field.value = '3000'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  await z(40)
  ok('the button of a port is there with it', $('footer .go').innerText.includes('3000') && !!bar(), $('footer').innerText)
  await z(300)
  await shot('both')
  await type(36, '\r')
  ok('Enter in the field stops the port, and installs nothing', count('stop') === stops + 1 && count('install_update') === n)

  // A low screen.
  await put(eight)
  R.emit('hidden')
  R.room = 440
  await tell({ ready: '0.3.0' })
  R.emit('shown', Date.now())
  await z(500)
  ok('on a low screen the list gives way', innerHeight <= 424 && $('.list').scrollHeight > $('.list').clientHeight, [innerHeight, $('.list').clientHeight])
  inside('low')
  await shot('low')
} else {
  // The smallest window.
  await window_(880, 480)
  look('smallest')
  inside('smallest')
  await tell({ fail: fail('update_place') })
  await put(off([3000, 8080]))
  look('smallest, failed')
  inside('smallest, failed')
  await shot('small')
  await tell({ fail: null, ready: '0.3.0' })

  // Quitting takes its place.
  const top = $('.map').getBoundingClientRect().top
  R.emit('show', 'quit')
  await z(60)
  ok('the question before quitting is there instead', !bar() && !!$('.ask') && $('.map').getBoundingClientRect().top === top, [top, $('.map').getBoundingClientRect().top])
  await type(53, '\u001b')
  await z(60)
  ok('and after it the bar is back', !!bar() && !$('.ask'))
  await tell({ ready: '' })
  await put(eight)

  // What's new.
  const box = () => $('dialog'),
    check = () => $('.check .gh', box()),
    answer = () => $('.check [role=status]', box()).innerText.trim(),
    card = () => $('[role=region]', box()),
    fits = (name) => {
      const { top, bottom } = box().getBoundingClientRect(),
        low = $$('button', box()).at(-1).getBoundingClientRect()
      ok(`${name}: all of What's new is in the window`, top >= 0 && bottom <= innerHeight && low.bottom <= bottom && box().scrollHeight <= box().clientHeight, [top, bottom, low.bottom, box().scrollHeight, box().clientHeight])
    }
  let end
  answers.find_update = () => new Promise((yes, no) => (end = { yes, no }))
  await hand($('header .version'))
  await z(300)
  ok("What's new can look, and does not by itself", check()?.innerText === said('Check for updates') && !count('find_update') && answer() === '', box().innerText.slice(-80))
  fits('nothing')
  check().focus()
  await type(36, '\r')
  await type(36, '\r')
  ok('it looks once', count('find_update') === 1 && answer() === said('Checking'), [count('find_update'), answer()])
  end.yes(null)
  await z(60)
  ok('this is the newest', answer() === said('This is the newest version.') && at() === check(), [answer(), is()])
  look('newest')
  await shot('newest')
  await type(36, '\r')
  end.no(fail('update_net'))
  await z(60)
  ok('it says when it could not look', $('.check [role=alert]', box()) && answer().includes('GitHub'), answer())
  look('not reached')
  fits('not reached')
  await type(36, '\r')
  R.update({ ready: '0.3.0' })
  end.yes('0.3.0')
  await z(60)
  ok('there is one', go(box())?.innerText === said('Update') && box().innerText.includes(ready('0.3.0')) && !$('.gh', box()), box().innerText.slice(-80))
  ok('and the next Enter does not install it', at() === card(), is())
  await put(off([3000, 8080]))
  const n = count('install_update')
  go(box()).focus()
  await type(36, '\r')
  ok('it asks here too', count('install_update') === n && box().innerText.includes(lost(2)), box().innerText.slice(-80))
  look('new in the window')
  fits('question')
  await shot('news')
  await type(36, '\r')
  ok('and installs', count('install_update') === n + 1 && last('install_update').lost === 2, last('install_update'))
  await tell({ fail: fail('update_place') })
  fits('failed')
  look('failed in the window')
  await shot('news-failed')
  await tell({ ready: '', fail: fail('update_none') })
  ok('taken back: it can look again', !go(box()) && !!check() && answer().length > 25 && at() === card(), [answer(), is()])
  fits('taken back')
  await tell({ ready: '0.3.0', fail: null })
  await type(53, '\u001b')
  await z(300)
  ok('Escape closes it', !box())

  // From the menu of the tray.
  const looks = count('find_update')
  R.emit('show', 'update')
  await z(300)
  ok('the menu opens it, and does not look for what is known', $('h2', box()).innerText === said("What's new") && count('find_update') === looks && !!go(box()), count('find_update'))
  await type(53, '\u001b')
  await z(300)
  await tell({ ready: '', fail: null })
  R.emit('show', 'update')
  await z(300)
  ok('else it looks at once', count('find_update') === looks + 1 && answer() === said('Checking'), count('find_update'))
  end.yes(null)
  await type(53, '\u001b')
  await z(300)

  // A HeldBy without a key.
  await tell({ able: false })
  R.emit('show', 'changes')
  await z(300)
  ok('without a key there is no button that cannot help', !$('.check', box()) && !go(box()), box().innerText.slice(-80))
  R.emit('show', 'update')
  await type(53, '\u001b')
  await z(300)
  R.emit('show', 'update')
  await z(300)
  ok('and nobody is asked', count('find_update') === looks + 1)
  await type(53, '\u001b')
  await z(300)
}
