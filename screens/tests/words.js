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
    page = () => $('[tabindex="0"]:not(nav *)', box()),
    esc = async () => (await type(53, '\u001b'), await z(300)),
    size = async (width, height) => (await webkit.messageHandlers.size.postMessage([width, height]), await z(200)),
    /** Nothing sticks out sideways, and the last line comes into sight. */
    reads = (name) => {
      const el = page(),
        { top, bottom, right } = box().getBoundingClientRect()
      ok(`${name}: it is inside the window`, top >= 0 && bottom <= innerHeight && right <= innerWidth && box().scrollHeight <= box().clientHeight, [top, bottom, innerHeight, box().scrollHeight, box().clientHeight])
      ok(`${name}: no line is too long`, el.scrollWidth <= el.clientWidth && [...el.querySelectorAll('code,b,h3')].every((e) => e.getBoundingClientRect().right <= el.getBoundingClientRect().right - 12), [el.scrollWidth, el.clientWidth])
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
  ok("the version opens What's new", title() === said("What's new") && box().innerText.includes('0.1.0'), title())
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
      // Both take their time, and the other windows wait for the computer: colours are the same in both sizes.
      if (height === 480) look(name)
      else await shot(String(i + 1).padStart(2, '0'))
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

  R.emit('show', 'help')
  await z(300)
  R.emit('hidden')
  await z(300)
  ok('it closes with the window', !box())
  R.emit('shown', Date.now())
  await z(50)
}
