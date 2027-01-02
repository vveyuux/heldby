await z(1300)

// What goes away by itself is not replaced under the pointer.
{
  await open()
  await put(eight)
  choose(5173)
  await z(20)
  await put(eight.filter((e) => e !== landing))
  ok('it closed by itself, and nothing else is chosen', detail.innerText.includes(said('{port} closed by itself', { port: 5173 })) && !acts() && !$('li.selected'), detail.innerText)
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

// Another program had the port just before the stop, so its row is gone.
{
  const why = __language === 'th' ? 'เลยยังไม่ได้ทำอะไร' : 'so nothing was done'
  await size(880, 480)
  await open()
  await put(eight)
  await z(1100)
  const it = slow()
  click(key(3000))
  await z(20)
  await put([entry(3000, 'newer', { id: '3000:new' }), ...eight.slice(1)])
  it.no(fail('changed'))
  await z(40)
  ok('without its row the header says why it was not stopped', says().includes(why), says())
  const text = $('header [role=status]')
  ok('all of it can be read in the smallest window', text.scrollWidth <= text.clientWidth && text.scrollHeight <= text.clientHeight + 1, [text.scrollWidth, text.clientWidth, text.scrollHeight, text.clientHeight])
  look('changed')
  await shot('changed')
  await z(1050)
  const still = slow()
  click(key(5432))
  await z(20)
  still.no(fail('changed'))
  await z(40)
  ok('with its row the reason stays there', says() === said("{port} isn't stopped. The reason is in its row.", { port: 5432 }) && row(5432).innerText.includes(why), [says(), row(5432).innerText])
  answers.stop = null
  await size(1000, 655)
  await put(eight)
}

// The second click lands where the first one did, whatever is there by then.
{
  const opens = () => count('plugin:opener|open_url')
  answers.stop = null
  for (const side of ['left', 'middle', 'right']) {
    await open()
    await put(eight)
    choose(8080)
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
    ok('the switch of a project does not open Rename', count('stop_many') === n + 1 && !$('dialog'), [count('stop_many') - n, !!$('dialog')])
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
  choose(3000)
  await z(20)
  ok('no way to stop it at first', !find(acts(), said('Cancel')) && !stopIt(3000), acts().innerText)
  look('starting')
  await put([{ ...web, state: 'Starting', mem: null, cancel: true }, ...eight.slice(1)])
  const n = count('cancel')
  click(find(acts(), said('Cancel')))
  ok('Cancel waits when it comes', count('cancel') === n)
  await z(1050)
  click(find(acts(), said('Cancel')))
  ok('and then cancels', count('cancel') === n + 1 && last('cancel').id === web.id)
  look('can be cancelled')
}

// Folded rows of one app.
{
  const many = Array.from({ length: 18 }, (_, i) => ({ ...claude, id: `one-${i}`, ports: [52100 + i], mem: 84e6 })),
    group = { ...claude, id: 'group:claude', ports: many.map((e) => e.ports[0]), locked: 'group', mem: 1512e6, many }
  await open()
  await put([...eight.slice(0, 7), group])
  ok('a folded row of apps is one cartridge', lines().length === 7 && $$('.tray button').length === 1 && !row(52100))
  const before = total()
  app(52100).click()
  await z(20)
  ok('chosen it is a row without a switch', lines().length === 8 && row(52100).innerText.includes('×18') && !key(52100), row(52100)?.innerText)
  ok('it stays in the tray, and is no part of the work', app(52100)?.ariaPressed === 'true' && total() === before && $$('.project').at(-1).innerText.startsWith(said('Apps')), [total(), before, $$('.project').at(-1).innerText])
  await z(1500) // it is brought into sight, and takes no click for a second after that
  click(pick(52100))
  await z(900)
  ok('a click opens it', lines().length === 25 + 1 && !!key(52117) && $('.scroll').scrollHeight > $('.scroll').clientHeight, lines().length)
  ok('and the card says what it is', detail.innerText.includes('×18') && !stopIt(52100), detail.innerText)
  {
    // From the tray at the bottom up to each of them, and the work has its own.
    const { right, bottom } = $('.map canvas').getBoundingClientRect()
    ok('their bands come from the tray', ink(right - 130, bottom - 90, 110, 88) > 0.01 && band(3000) > 0.05, [ink(right - 130, bottom - 90, 110, 88), band(3000)])
    $('.scroll').scrollTop = 1e4
    await z(900)
    ok('and through the name in the middle', ink(225, bottom - 60, 70, 58) > 0.01, ink(225, bottom - 60, 70, 58))
    await shot('unfolded-below')
    $('.scroll').scrollTop = 0
    await z(300)
  }
  look('unfolded')
  await shot('unfolded')
  click(pick(52100), 2)
  await z(20)
  ok('the second click of a double click does not close it', lines().length === 26)
  pick(52100).click()
  await z(20)
  ok('but another one does, and lets go of it', lines().length === 7 && app(52100).ariaPressed === 'false' && !$('li.selected'), lines().length)

  // The map gets shorter, and all of it moves on the screen.
  const box = $('.scroll'),
    wrong = []
  answers.stop = null
  for (const from of [0, 60, 150, 260, 1e4]) {
    if (!row(52100)) app(52100).click(), await z(1500)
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
    if (count('stop') !== n || lines().length !== 7 || $('li.selected')) wrong.push([from, count('stop') - n, $('li.selected')?.innerText])
    await put([...eight.slice(0, 7), group])
  }
  ok('no click lands on what the shorter map brought under the pointer', !wrong.length, wrong)

  // An update does the same, when the text below a row goes away.
  const warned = { ...landing, fail: fail('shared', { detail: 'turbo', also: Array.from({ length: 45 }, (_, i) => `worker-${i}`), ask: 'warned' }) }
  let others = 0
  const sees = box.getBoundingClientRect(),
    n = count('stop')
  for (const { ports: [port], id } of work) {
    await put([...work.slice(0, 6), warned])
    await z(300)
    box.scrollTop = 1e6
    await z(40)
    const [at, was] = [spot(key(port)), box.scrollTop]
    if (at[1] < sees.top + 10 || at[1] > sees.bottom - 10) continue
    await z(1100)
    await put(work)
    await z(100)
    const under = document.elementFromPoint(...at).closest('li')?.dataset.id
    if (under && under !== id && box.scrollTop < was - 12) others++
    hit(at)
  }
  ok('nor after an update', others > 0 && count('stop') === n, [others, count('stop') - n])

  // Of two sessions one is stopped, and there is no group any more.
  const two = { ...group, many: many.slice(0, 2), ports: [52100, 52101] }
  await put([...eight.slice(0, 7), two])
  if (app(52100).ariaPressed !== 'true') app(52100).click() // a chosen one would be let go
  await z(20)
  if (!$$('li[data-id]').some((l) => l.dataset.id === 'one-0')) pick(52100).click()
  await z(20)
  $$('[role=switch]', $('ul')).find((s) => s.closest('li').dataset.id === 'one-0').click()
  await put([...eight.slice(0, 7), { ...many[0], state: 'Stopped' }, many[1]])
  ok('the one that is left is chosen', $('.tray [aria-pressed=true]')?.dataset.id === 'one-1' && !detail.innerText.includes(said('{port} closed by itself', { port: 52100 })), detail.innerText)
}

// A container that goes away when it is stopped.
{
  await open()
  await put(eight)
  choose(6379)
  await z(20)
  const it = slow()
  key(6379).click()
  await put(eight.filter((e) => e !== cache))
  it.end()
  await z(30)
  ok('what was stopped here did not close by itself', !detail.innerText.includes(said('{port} closed by itself', { port: 6379 })) && !acts(), detail.innerText)
  answers.stop = null
}

// Stopped here, and started again in a terminal: the old row goes and another one has its port.
{
  await open()
  await put(eight)
  choose(8080)
  await z(20)
  stopIt(8080).click()
  await put(off([8080]))
  await put([...eight.filter((e) => e !== api), { ...api, id: '8080:terminal' }])
  const says = detail.innerText.toLowerCase()
  ok('one that was started again elsewhere is not called stopped', says.includes(said('{port} just changed. Choose it again.', { port: 8080 }).toLowerCase()) && !says.includes(said('stopped')) && !says.includes('0 mb') && !acts(), detail.innerText)
  look('started elsewhere')
}

// What is heard. Each sound is known by how high its deep part is: 150 falls, 104 did not stop.
{
  const heard = async (what, ms = 60) => {
    R.tones.length = 0
    await what()
    await z(ms)
    const [stops, no] = [150, 104].map((pitch) => R.tones.filter((tone) => tone === pitch).length)
    return [stops, no, R.tones.length].join()
  }
  await open()
  await put(eight)
  await z(1300)
  const stop = async (end) => {
    const it = slow()
    click(key(5432), 0)
    await z(20)
    await end(it)
    answers.stop = null
  }
  ok('a stop falls', (await heard(() => stop(async (it) => (await put(off([5432])), it.end())))).startsWith('1,0,'), R.tones)
  await put(eight)
  ok('one that is refused does not', (await heard(() => stop((it) => it.no(fail('denied'))))) === '0,1,5', R.tones)
  await put(eight)
  ok('nor one that came back', (await heard(() => stop((it) => it.no(fail('came_back', { detail: 'forever', ask: 'force' }))))) === '0,1,5', R.tones)
  await put(eight)
  ok('a question is silent', (await heard(() => stop((it) => it.no(fail('shared', { ask: 'warned' }))))) === '0,0,0', R.tones)
  await put(eight)
  const twin = entry(5432, 'twin', { ...of('blog'), id: 'twin' })
  ok('a port that is still held is no stop', (await heard(() => stop(async (it) => (await put([...off([5432]), twin]), it.end())))) === '0,1,5', R.tones)
  await put(eight)
  ok('two that stop fall one after the other', (await heard(async () => {
    const it = slow('stop_many')
    click(stopOld(), 0)
    await z(20)
    await put(off([4173, 4175]))
    it.end()
    await z(20)
    answers.stop_many = null
  })).startsWith('2,0,'), R.tones)
  ok('and start together', (await heard(async () => (click(whole('blog'), 0), await z(20)))) === '1,0,5', R.tones)
  await put(eight)
  choose(3000)
  await z(1200)
  ok('another row is soft, and the same one silent', (await heard(() => pick(8080).click(), 20)) === '0,0,1' && (await heard(() => pick(8080).click(), 20)) === '0,0,0', R.tones)
  choose(8080) // that press let go of it
  await z(1200)
  ok('a link that is copied is heard', (await heard(() => find(acts(), said('Copy link')).click())) === '0,0,3', R.tones)
  window.__nocopy = true
  ok('one that is not copied is silent', (await heard(() => find(acts(), said('Copied')).click())) === '0,0,0', R.tones)
  window.__nocopy = false
  ok('so is the pointer', (await heard(async () => (tip(row(3000)), pick(3000).dispatchEvent(new PointerEvent('pointermove', { bubbles: true })), await z(150)))) === '0,0,0', R.tones)
}

// The numbers, the folder and the command are copied with a press.
{
  await open()
  await put([api, web])
  choose(8080)
  await z(700)
  const copies = () => $$('button', detail)
  ok('what can be copied is a button', copies().length === 4, copies().map((b) => b.ariaLabel))
  for (const [b, what] of copies().map((b, i) => [b, ['8080', '8443', api.dir, api.cmd][i]])) {
    window.__copied = ''
    click(b)
    await z(60)
    ok(`a press copies ${what}`, window.__copied === what && $('header [role=status]').innerText === said('Copied'), [window.__copied, $('header').innerText])
  }
  look('copied')
  await shot('copied')
}
