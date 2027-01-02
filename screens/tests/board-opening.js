// The first time a version of HeldBy opens.
const guide = () => $('section h1')?.closest('section'),
  drawn = () => {
    const c = $('canvas', guide()),
      { data } = c.getContext('2d').getImageData(0, 0, c.width, c.height)
    return data.reduce((n, v, i) => n + (i % 4 === 3 && v > 120 ? 1 : 0), 0) / (c.width * c.height)
  }
await soon(() => count('ready'))
ok('it opens the big window by itself', count('open_board') === 1, count('open_board'))
await open()
await soon(() => guide())
await z(200)
await shot('gathers')
await z(1500)
ok('the ticks are there', drawn() > 0.02, drawn())
ok('all else waits', $('main').inert && !$('.map canvas[aria-hidden]') && !$('.stage canvas'))
ok('the button has the keys', document.activeElement === $('.go', guide()) && guide().innerText.includes('⌃⌥P'), guide().innerText)
look('opening')
await shot('opening')
{
  // The ports are read every 2 seconds, and that must not hold up the next name.
  const seen = new Set()
  for (let i = 0; i < 6; i++) {
    await put(eight)
    const c = $('canvas', guide()),
      { data } = c.getContext('2d').getImageData(0, c.height * 0.35, c.width, c.height * 0.2)
    seen.add(data.reduce((n, v, i) => n + (i % 4 === 3 && v > 120 ? 1 : 0), 0) >> 6)
    await z(1000)
  }
  ok('one name comes after the other', seen.size > 1, [...seen])
}
await shot('next')
for (const [width, height] of [[880, 480], [1500, 940]]) {
  await size(width, height)
  await z(900)
  const [a, b] = [$('.go', guide()).getBoundingClientRect(), $('h1', guide()).getBoundingClientRect()]
  ok(`it fits at ${width} by ${height}`, a.bottom < height - 12 && b.top > 60, [a.bottom, b.top])
  await shot(`opening-${width}`)
}
await size(1000, 655)
tap('k', { metaKey: true })
await z(50)
ok('Cmd+K waits too', !$('dialog'))
await open()
ok('closed before, it is there again', !!guide())
$('.go', guide()).click()
await z(120)
await webkit.messageHandlers.shot.postMessage(['leaves', []]) // a falling tick can lie where the colour of the floor is read
await z(900)
ok('then the ports are there', !guide() && !$('main').inert && !!$('.map canvas[aria-hidden]') && lines().length === 7 && document.activeElement !== document.body, document.activeElement.outerHTML.slice(0, 80))
tap('Meta', { metaKey: true })
await z(30)
ok('a picture of the screen shows no ring around the whole map', document.activeElement === $('.scroll') && color(getComputedStyle($('.scroll')).outlineColor)[3] < 0.5, getComputedStyle($('.scroll')).outlineColor)
await open()
ok('and it does not come again', !guide() && localStorage.getItem('met') === __version)
await shot('after')

// The button in the header brings it back, and Escape goes on from there.
{
  const back = $(`header [aria-label="${said('Opening screen')}"]`)
  await hand(back)
  await z(1500)
  ok('the button brings it back', !!guide() && $('main').inert && drawn() > 0.02 && document.activeElement === $('.go', guide()), document.activeElement.outerHTML.slice(0, 80))
  await shot('again')
  await type(53, '\u001b')
  await z(900)
  ok('Escape shows the ports again', !guide() && !$('main').inert && !!$('.map canvas[aria-hidden]') && lines().length === 7)
  await hand(back)
  await hand($('.go', guide()))
  await hand(back)
  await z(900)
  ok('quick presses leave the ports there', !guide() && !$('main').inert)
}

// Closing a window that lies over another one: what is behind them gets neither darker nor bright at once.
{
  const boxes = () => $$('dialog'),
    dark = (box) => color(getComputedStyle(box, '::backdrop').backgroundColor)[3]
  $('header .ic:last-child').click()
  await z(300)
  const one = dark(boxes()[0])
  $('[aria-describedby=set-logo]').click()
  await z(300)
  ok('two windows are as dark as one', one > 0.1 && dark(boxes()[0]) === one && dark(boxes()[1]) === 0, boxes().map(dark))
  $('header button', boxes()[1]).click()
  await z(50)
  ok('also while the upper one goes away', boxes().length === 2 && dark(boxes()[0]) === one && dark(boxes()[1]) === 0, boxes().map(dark))
  await z(300)
  $('header button', boxes()[0]).click()
  await z(70)
  const half = boxes()[0] && dark(boxes()[0])
  ok('the light comes back little by little', half > 0 && half < one, [half, one])
  await z(300)
  ok('and then all of it', !boxes().length)
}
