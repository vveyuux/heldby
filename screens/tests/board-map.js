await z(1300)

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
    return canvas.getContext('2d').getImageData((row(port).getBoundingClientRect().x - 24 - box.x) * d, (middle(row(port)) - box.y) * d, 1, 1).data[3]
  }
  ok('also the bars beside them', bright(4173) > 200 && [3000, 5432, 4175, 5173].every((p) => bright(p) < 90), [4173, 3000, 5432, 4175, 5173].map(bright))
  // On the way over the rows nothing blinks: not between two of them, and not when the pointer only comes by.
  {
    const dims = () => $$('.map .dim:not(i)').length,
      before = dims(),
      gap = row(4173).getBoundingClientRect().bottom + 4
    at($('.scroll'), place.x + 60, gap)
    await z(200)
    ok('between two rows the last one stays', dims() === before && !row(4173).matches('.dim'), [before, dims()])
    let blinks = 0
    const watch = new MutationObserver((all) => (blinks += all.length))
    watch.observe($('.map .slide'), { subtree: true, attributeFilter: ['class'] })
    for (const port of [3000, 5432, 6379, 8080]) at(pick(port), place.x + 60, middle(row(port))), await z(30)
    ok('nor does a row light up that the pointer only passes', !blinks, blinks)
    watch.disconnect()
    at(pick(4173), place.x + 60, middle(row(4173)))
    await z(300)
  }
  const [x, y] = [place.x - 60, middle(row(3000))]
  at($('.scroll'), x, y)
  await z(140)
  ok('and the pointer says that it can be pressed', getComputedStyle($('.slide')).cursor === 'pointer', getComputedStyle($('.slide')).cursor)
  ok('the band of a row is the row', !row(3000).matches('.dim') && row(4173).matches('.dim'))
  const full = ink(x - 8, y - 6, 16, 12)
  await z(500)
  ok('the ticks dodge the pointer', ink(x - 8, y - 6, 16, 12) < 0.05, [full, ink(x - 8, y - 6, 16, 12)])
  // A pointer that rests there still sees every picture: with half of them the ticks seem to stutter.
  {
    const pen = $('.map canvas').getContext('2d')
    const share = async () => {
      let [pictures, frames, on] = [0, 0, true]
      pen.clearRect = function (...a) { pictures++; return CanvasRenderingContext2D.prototype.clearRect.apply(this, a) }
      const beat = () => on && (frames++, requestAnimationFrame(beat))
      requestAnimationFrame(beat)
      await z(600)
      on = false
      delete pen.clearRect
      return pictures / frames
    }
    await z(300)
    const here = await share()
    ok('the map makes every picture while the pointer is on it', here > 0.9, here)
    at($('header'), 300, 10)
    await z(600)
    const away = await share()
    ok('and half of them when it is not', away < 0.7, away)
    at($('.scroll'), x, y)
    await z(140)
  }
  at($('.scroll'), 300, middle($('.map')))
  await z(140)
  ok('which does nothing when pressed, nor what is beside the bands', getComputedStyle($('.slide')).cursor === 'default', getComputedStyle($('.slide')).cursor)
  ok('that of a project is the project', $$('.map li:not(.dim)').length > 0 && new Set($$('.map li:not(.dim)').map((l) => R.eight.find((e) => e.id === l.dataset.id).group)).size === 1, $$('.map li:not(.dim)').length)
  const again = (detail) => $('.scroll').dispatchEvent(new MouseEvent('click', { bubbles: true, detail, clientX: x, clientY: y }))
  choose(4173)
  again(1)
  await z(20)
  ok('a click on a band chooses its row', row(3000).matches('.selected'))
  again(2)
  await z(20)
  ok('a double click does no more', row(3000).matches('.selected'))
  again(1)
  await z(20)
  ok('and another one lets go of it', !$('li.selected'), $('li.selected')?.innerText)
  at(pick(5173), place.x + 60, middle(row(5173)))
  await z(140)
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
  await z(1000)
  let n = R.frames()
  await z(300)
  ok('a moment later it still moves', R.frames() - n > 5, R.frames() - n)
  await z(5200)
  n = R.frames()
  await z(300)
  ok('it stands still without the focus', R.frames() === n, R.frames() - n)
  R.emit('exposed', true)
  await z(300)
  ok('but Mission Control sees it move, however long ago that was', R.frames() - n > 5, R.frames() - n)
  R.emit('exposed', false)
  await z(100)
  n = R.frames()
  await z(300)
  ok('and after it all stands still again', R.frames() === n, R.frames() - n)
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
  ok('a closed window draws nothing', R.frames() - n < 2 && !$('.map canvas[aria-hidden]') && !$('.stage canvas'), [R.frames() - n, $$('canvas').length])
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
  ok('it is all the way there at once', band(3000) < 0.02 && total() === '962 MB', [band(3000), total()])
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
  choose(3000)
  await z(60)
  const box = () => $('.stage > i', detail)?.getBoundingClientRect()
  ok('without WebGL2 there is the small one, big', box()?.width === 105 && !$('.stage canvas') && !!stopIt(3000), box())
  look('no scene')
  await shot('no-scene')
  HTMLCanvasElement.prototype.getContext = getContext
  R.pace = 150
  await open()
  await z(2600)
  ok('nor does a slow one crawl', !!box() && !$('.stage canvas'), detail.innerHTML.slice(0, 200))
  R.pace = 0
  await open()
  await z(100)
  ok('the next time it tries again', !box() && !!$('.stage canvas'))
}

// The floor of the scene is the screen, by day and by night: shot() compares them.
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
    await z(60)
    await shot(`scene-${theme}`)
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
  const lost = $('.stage canvas').getContext('webgl2').getExtension('WEBGL_lose_context')
  lost.loseContext()
  await z(60)
  delete page.dataset.tint
  R.night = false
  page.style.colorScheme = 'light'
  night.dispatchEvent(new Event('change'))
  await z(30)
  lost.restoreContext()
  await z(200)
  ok('the context is back', !$('.stage canvas').getContext('webgl2').isContextLost())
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
    choose(port)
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
  ok('no port is open', $('.map').innerText.includes(said('No port is open')) && total() === '0 MB' && !detail.innerText.includes('undefined'), $('main').innerText)
  look('none')
  await z(700)
  await shot('none')
  await put(R.many.slice(0, 60))
  await z(1000)
  const box = $('.scroll')
  ok('sixty rows scroll', lines().length === 60 && box.scrollHeight > 60 * 26 && row(3101).offsetHeight === 26 && document.documentElement.scrollHeight <= innerHeight, [lines().length, box.scrollHeight])
  const at = lines().map((p) => row(p).getBoundingClientRect())
  ok('and none lies on another', at.every(({ top }, i) => !i || top >= at[i - 1].bottom - 0.5), at.map((r) => r.top))
  look('sixty')
  await shot('sixty')
  {
    // The browser scrolls by itself, before the next picture is ready. So nothing of the map may be in what it moves.
    const [canvas, line] = [$('.map canvas'), row(3101)],
      [was, there] = [canvas, line].map((e) => e.getBoundingClientRect().top)
    box.scrollTop = 300
    await new Promise(requestAnimationFrame)
    await new Promise(requestAnimationFrame)
    ok('the canvas stays, and the rows go', canvas.getBoundingClientRect().top === was && Math.abs(there - 300 - line.getBoundingClientRect().top) < 1, [was, there, line.getBoundingClientRect().top])
    pick(3150).focus()
    await z(100)
    const [a, b] = [row(3150), box].map((e) => e.getBoundingClientRect())
    ok('the keyboard brings a row into sight', a.top >= b.top - 1 && a.bottom <= b.bottom + 1, [a, b])
  }
  // Many are stopped, and one far below says no.
  {
    box.scrollTop = 0
    await z(1100)
    const it = slow('stop_many'),
      asks = R.many[45]
    stopOld().click()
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
      all = () => stopOld().click()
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
  box.scrollTop = 400
  await z(150)
  // Its bar, as a thin band can have a gap anywhere.
  const drawn = (l) => ink(l.getBoundingClientRect().x - 26, middle(l) - 2, 4, 4) > 0.3,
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
  choose(3000)
  await z(700)
  look('a long name')
  await shot('long')
  const [name, folder, command] = [$('.name span', row(3000)), $('.info p .copy span', detail), $('dd .copy span', detail)]
  ok('what is cut off shows all of it at once', tip(name) === long && tip(command) === `npm run ${long}` && tip(folder) === rows[0].dir && !tip($('.name span', row(5173))), [name, command, folder].map(tip))
  tip($('header h1'))
  ok('their marks are in sight', $$('.copy svg', detail).every((e) => e.getBoundingClientRect().right < detail.getBoundingClientRect().right), $$('.copy svg', detail).map((e) => e.getBoundingClientRect().right))
  for (const [width, height] of [[880, 480], [1500, 940], [560, 360]]) {
    await size(width, height)
    await z(900)
    const parts = [$('.map'), detail, older, acts()].map((e) => e.getBoundingClientRect())
    ok(`the parts fit at ${width} by ${height}`, parts.every((r) => r.height > 50 && r.width > 200) && parts[0].height > 120 && parts[0].bottom <= parts[1].top && parts[1].right <= parts[2].left && parts[2].bottom <= parts[3].top && parts[3].bottom <= parts[1].bottom + 1 && $('.window').scrollWidth <= Math.max(width, 880), parts)
    if (width > 700) look(`${width} wide`)
    ok(`and the bands still end at the rows at ${width}`, band(3000) > 0.05, band(3000))
    await shot(`${width}`)
  }
  await size(1000, 655)
}

// Opened with a row that is stopped already, and no second look at the ports: the bands beside it are there.
{
  await put(off([5173]))
  await open()
  await z(1200)
  ok('the bands are there after one look', [3000, 5432, 8080].every((p) => band(p) > 0.05) && band(5173) < 0.02, [3000, 5432, 8080, 5173].map(band))
}
