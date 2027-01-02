// How it works and What's new: every word can be read, in the smallest window and with the keyboard.
if (screen === 'board') {
  await z(1300)
  const version = () => $('header .version'),
    gear = $('header .ic:last-child'),
    box = () => $$('dialog').at(-1),
    at = () => document.activeElement,
    is = () => at().outerHTML.slice(0, 90),
    title = () => box() && $('h2', box()).innerText,
    topics = () => $$('nav button', box()),
    again = () => $('.film button', box()),
    page = () => $('[tabindex="0"]:not(nav *)', box()),
    esc = async () => (await type(53, '\u001b'), await z(300)),
    size = async (width, height) => (await webkit.messageHandlers.size.postMessage([width, height]), await z(200)),
    /** Nothing sticks out sideways, and the last line comes into sight. */
    reads = (name) => {
      const el = page(),
        { top, bottom, right } = box().getBoundingClientRect()
      ok(`${name}: it is inside the window`, top >= 0 && bottom <= innerHeight && right <= innerWidth && box().scrollHeight <= box().clientHeight, [top, bottom, innerHeight, box().scrollHeight, box().clientHeight])
      ok(`${name}: no line is too long`, el.scrollWidth <= el.clientWidth && [...el.querySelectorAll('code,b,time')].every((e) => e.getBoundingClientRect().right <= el.getBoundingClientRect().right - 12), [el.scrollWidth, el.clientWidth])
      el.scrollTop = 1e6
      const end = $$('p,li', el).at(-1).getBoundingClientRect().bottom
      ok(`${name}: the last line can be reached`, end < el.getBoundingClientRect().bottom - 8, [end, el.getBoundingClientRect().bottom])
      el.scrollTop = 0
    }

  // The dot. This computer had no HeldBy before.
  ok('a first installation has no dot', !$('i', version()) && localStorage.getItem('version') === version().innerText.trim(), [version().outerHTML, localStorage.getItem('version')])
  ok('nor does it open the big window', !count('open_board'))
  ok('the version can be pressed', !version().disabled && version().ariaLabel === said('Version {version}', { version: version().innerText.trim() }), version().outerHTML)

  await hand(version())
  await z(300)
  ok("the version opens What's new", title() === said("What's new") && $('h3 [role=img]', box()).ariaLabel === __version, title())
  ok('the keys scroll it at once', at() === page() && page().contains($('h3', box())), is())
  look('changes')
  reads('changes')
  await shot('changes')
  await esc()
  ok('Escape closes it, and the focus is back', !box() && at() === version(), is())

  // How it works, from the settings.
  await hand(gear)
  await z(300)
  const opener = (id) => $(`[aria-describedby=set-${id}]`, box())
  const from = opener('help')
  await hand(from)
  await z(300)
  ok('the settings open How it works', title() === said('How it works') && $$('dialog').filter((d) => getComputedStyle(d).opacity === '1').length === 1, title())
  ok('the first topic has the keys', at() === topics()[0] && at().ariaCurrent === 'true', is())
  await shot('help')
  await type(125, '\uf701')
  ok('an arrow goes to the next one', at() === topics()[1] && at().ariaCurrent === 'true' && $('section h3', box()).innerText === topics()[1].innerText, is())
  await type(48, '\t')
  ok('Tab goes to the text', at() === page(), is())
  ok('and Play again comes after it', page().compareDocumentPosition(again()) === Node.DOCUMENT_POSITION_FOLLOWING) // on a Mac, Tab only goes to buttons when its settings say so
  await esc()
  ok('and Escape back to the settings', title() === said('Settings') && at() === from, is())
  const other = opener('changes')
  await hand(other)
  await z(300)
  ok("so does What's new", title() === said("What's new"), title())
  await esc()
  ok('which has the focus again', title() === said('Settings') && at() === other, is())
  R.emit('show', 'quit')
  await z(400)
  ok('quitting closes them', !box() && !!$('.ask'))
  await esc()

  // Every topic, in the window as it opens and in the smallest one.
  for (const [width, height] of [[1000, 655], [880, 480]]) {
    await size(width, height)
    R.emit('show', 'help')
    await z(300)
    const tall = box().offsetHeight,
      n = topics().length
    ok(`${height}: there are topics`, n > 12, n)
    for (let i = 0; i < n; i++) {
      if (i) await type(125, '\uf701')
      const name = `${height} ${topics()[i].innerText}`,
        nav = $('nav', box()).getBoundingClientRect(),
        its = topics()[i].getBoundingClientRect()
      ok(`${name}: the keyboard gets there, and it is in sight`, at() === topics()[i] && its.top >= nav.top && its.bottom <= nav.bottom, [is(), its.top, its.bottom, nav.top, nav.bottom])
      ok(`${name}: the window stays as it is`, box().offsetHeight === tall, [box().offsetHeight, tall])
      ok(`${name}: no hole and no sign is left`, !/[`{}[\]]/.test(page().innerText), page().innerText)
      reads(name)
      // It takes its time, and the other windows wait for the computer: colours are the same in both sizes.
      if (height === 480) look(name)
    }
    await type(125, '\uf701')
    ok(`${height}: after the last one there is none`, at() === topics()[n - 1], is())
    await type(115, '\uf729')
    if (height === 480) await shot('small')
    ok(`${height}: Home is the first`, at() === topics()[0], is())
    await esc()
    R.emit('show', 'changes')
    await z(300)
    look(`${height} changes`)
    reads(`${height} changes`)
    await type(119, '\uf72b')
    await z(300)
    ok(`${height}: the keyboard scrolls it to the end`, page().scrollTop + page().clientHeight >= page().scrollHeight - 2, [page().scrollTop, page().scrollHeight])
    if (height === 480) await shot('small-changes')
    await esc()
  }
  await size(1000, 655)

  // The pictures, on a clock that goes ten times as fast. What is behind them rests, so every frame is theirs.
  {
    const [now, frame] = [performance.now.bind(performance), requestAnimationFrame]
    performance.now = () => now() * 10
    window.requestAnimationFrame = (f) => frame((time) => f(time * 10))
    R.asleep = true
    dispatchEvent(new Event('blur'))
    await z(900)
    const drawn = () => $('.film canvas', box()).toDataURL(),
      rests = async () => {
        for (let i = 0, n = -1; i < 100 && n !== R.frames(); i++) (n = R.frames()), await z(80)
        return R.frames()
      },
      full = () => {
        const { width, height } = $('.film canvas', box())
        const copy = Object.assign(document.createElement('canvas'), { width, height }).getContext('2d')
        copy.drawImage($('.film canvas', box()), 0, 0)
        return copy.getImageData(0, 0, width, height).data.filter((v, i) => i % 4 === 3 && v > 60).length / width / height
      },
      ends = []
    R.emit('show', 'help')
    await z(300)
    for (const [i, topic] of topics().entries()) {
      if (i) await type(125, '\uf701')
      const from = drawn(),
        n = await rests()
      ends.push(drawn())
      ok(`${topic.innerText}: the picture moves, and there is one at the end`, from !== ends[i] && full() > 0.02, full())
      await z(200)
      ok(`${topic.innerText}: then it asks for no frame`, R.frames() === n && drawn() === ends[i], R.frames() - n)
      await shot(String(i + 1).padStart(2, '0'))
    }
    await hand(again())
    ok('Play again starts it again', drawn() !== ends.at(-1))
    await rests()
    ok('to the same end', drawn() === ends.at(-1))

    // Nobody sees it.
    let hidden = false
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => hidden })
    const hide = (so) => ((hidden = so), document.dispatchEvent(new Event('visibilitychange')))
    await hand(again())
    hide(true)
    await z(60)
    const n = R.frames()
    await z(200)
    ok('a hidden window draws nothing', R.frames() === n && drawn() !== ends.at(-1), R.frames() - n)
    hide(false)
    await rests()
    ok('and then it goes on to the end', drawn() === ends.at(-1))
    delete document.hidden

    const wide = $('.film canvas', box()).width
    await size(880, 480)
    await z(100)
    ok('another size draws the end again', $('.film canvas', box()).width < wide && full() > 0.02, full())
    await size(1000, 655)
    await z(100)
    ok('and back', drawn() === ends.at(-1))
    R.emit('settings', { ...R.answers.settings(), tint: 'Rose' })
    await z(100)
    ok('so does another color', drawn() !== ends.at(-1) && full() > 0.02, full())
    R.emit('settings', R.answers.settings())
    await esc()

    R.still = true
    R.emit('show', 'help')
    await z(300)
    const late = []
    for (const i of topics().keys()) {
      if (i) await type(125, '\uf701')
      if (drawn() !== ends[i]) late.push(topics()[i].innerText)
    }
    ok('with less motion the last picture is there at once', !late.length, late)
    await esc()
    R.still = R.asleep = false
    performance.now = now
    window.requestAnimationFrame = frame
    dispatchEvent(new Event('focus'))
  }

  R.emit('show', 'help')
  await z(300)
  R.emit('hidden')
  await z(300)
  ok('it closes with the window', !box())
  R.emit('shown', Date.now())
  await z(50)
}
