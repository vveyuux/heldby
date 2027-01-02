// What is no work stands in a tray, as cartridges. All of it can still be found, chosen and stopped.
const some = [
    web,
    entry(1025, 'mailpit', { kind: 'App', dev: false, id: 'docker:mail', mem: 20e6 }),
    entry(5434, 'postgres', { kind: 'App', dev: false, db: true, mem: 30e6 }),
    ...[[7265, 'Raycast'], [44950, 'Figma'], [52154, 'Claude Code']].map(([port, name]) => entry(port, name, { kind: 'App', dev: false, mem: 300e6 })),
  ],
  figma = some[4],
  tray = () => $('.tray'),
  as = (o, rows = some) => rows.map((e) => (e.id === figma.id ? { ...e, ...o } : e)),
  inside = (e, box) => {
    const [a, b] = [e, box].map((one) => one.getBoundingClientRect())
    return a.top >= b.top - 1 && a.bottom <= b.bottom + 1
  }
await z(1300)
await put(some)
await z(1200)
ok('a container and a database are work, apps are not', lines().join() === '3000,1025,5434' && $$('button', tray()).length === 3, lines())
ok('the tray says how many, and how much they take', $('p', tray()).innerText.replace(/\s+/g, ' ').trim() === `${said('Apps')} 3 900 MB` && total() === '462 MB', [tray().innerText, total()])
{
  const names = $$('.project').map((p) => p.innerText.trim().split('\n')[0]),
    { left, top, height } = $('.map canvas').getBoundingClientRect(),
    at = middle(row(1025)),
    colour = (x, y) => {
      const c = $('.map canvas'), d = c.width / c.getBoundingClientRect().width,
        data = c.getContext('2d').getImageData((x - left) * d, (y - top) * d, 60 * d, 14 * d).data
      let [grey, all] = [0, 0]
      for (let i = 0; i < data.length; i += 4) if (data[i + 3] > 60) all++, (grey += Math.max(data[i], data[i + 1], data[i + 2]) - Math.min(data[i], data[i + 1], data[i + 2]) < 25)
      return [all, grey]
    },
    [box, pg] = [at, middle(row(5434))].map((y) => colour(row(1025).getBoundingClientRect().x - 90, y - 7))
  ok('a container without a project is under Docker, other work is not', names[1] === 'Docker' && names[2] === said('No project') && names.length === 3, names)
  ok('and its band has a colour, as that of a project', box[0] > 0 && box[1] < box[0] / 2 && pg[0] > 0 && pg[1] === pg[0], [box, pg, height])
}
look('a tray')

// Chosen, stopped and started from there.
await hand(app(44950))
ok('a click chooses it, and it stays there', app(44950).ariaPressed === 'true' && row(44950)?.matches('.selected') && detail.innerText.includes('Figma') && !!stopIt(44950) && document.activeElement === app(44950), detail.innerText)
$('.map').dispatchEvent(new PointerEvent('pointerleave')) // or the others are dim
await z(1100)
{
  const { left, bottom } = $('.map canvas').getBoundingClientRect(),
    up = () => ink(left + 200, bottom - 40, 220, 38)
  ok('its band comes up from the tray, and is no part of the work', (await soon(() => up() > 0.01)) && total() === '462 MB', [up(), total()])
  await shot('chosen')
  await hand(app(44950))
  await z(700)
  ok('the same press again lets go of it', app(44950).ariaPressed === 'false' && !row(44950) && !$('li.selected') && up() === 0 && detail.innerText.trim() === said('What you choose is shown here.'), [up(), detail.innerText])
  look('nothing is chosen')
  await shot('none-chosen')
  await put(some)
  ok('and nothing else is chosen instead', !$('li.selected') && !$('[aria-pressed=true]'), $('li.selected')?.innerText)
  await z(1100)
  await hand(app(44950))
  await z(1100)
}
{
  const it = slow()
  click(stopIt(44950))
  await z(20)
  ok('it stops', last('stop').id === figma.id && app(44950).ariaLabel.includes(said('stopping')), app(44950).ariaLabel)
  await put(as({ state: 'Stopped' }))
  it.end()
  await z(40)
  ok('stopped, it is grey and stays', !!$('.dim', app(44950)) && tip(app(44950)) === `44950 Figma (${said('stopped')})` && $$('.tray .dim').length === 1, app(44950).outerHTML)
  ok('and can be started again', !!find(acts(), said('Start {name} again', { name: 44950 })), acts().innerText)
  look('a stopped app')
  await shot('stopped')
  answers.stop = null
}

// One that has something to say gets a row in sight, and stays in the tray.
for (const [name, code, o] of [
  ['asks', 'shared', { detail: 'turbo', ask: 'warned' }],
  ['did not stop', 'slow', { ask: 'force' }],
  ['is refused', 'denied', {}],
]) {
  const long = [...R.many.slice(0, 40).map((e) => ({ ...e, old: false })), ...some.slice(1)]
  await put(long)
  $('.scroll').scrollTop = 0
  if (app(44950).ariaPressed !== 'true') app(44950).click() // the same press would let go of it
  await z(1100)
  const it = slow()
  click(stopIt(44950))
  await z(20)
  it.no(fail(code, o))
  await z(900)
  ok(`one that ${name} is a row in sight`, !!app(44950) && !!row(44950) && inside(row(44950), $('.scroll')) && !!$('[role=alert]', row(44950)), [!!app(44950), row(44950)?.getBoundingClientRect().top])
  await put(as({ fail: fail(code, o) }, long))
  ok('and stays one while it says so', !!$('[role=alert]', row(44950)))
  if (name === 'asks') look('an app that asks'), await shot('asks')
  await put(long)
  ok('until there is nothing to say', !$('[role=alert]', row(44950)) && !!app(44950))
  answers.stop = null
}
await put(as({ state: 'Stopped', again: 'Copy' }))
ok('one with only a command to copy is a row', !!app(44950) && !!$('.copy', row(44950)), lines())
await put(as({ state: 'Stopped', rest: { gone: [], still: ['helper'], line: '', whole: true, dir: '' } }))
ok('and so is one that left something behind', !!app(44950) && row(44950).innerText.includes('helper'), lines())

// Cmd+K finds all of them.
await put(some)
await open()
tap('k', { metaKey: true })
await z(200)
{
  const field = $('dialog input')
  field.value = '7265'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  await z(150)
  ok('Cmd+K finds one', !!$('dialog [role=option]') && $('dialog').innerText.includes('Raycast'), $('dialog').innerText.slice(0, 80))
  field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
  await z(900)
  ok('and chooses it', !$('dialog') && app(7265).ariaPressed === 'true' && detail.innerText.includes('Raycast'), detail.innerText)
}

// Forty apps, in the smallest window too.
{
  const forty = [...work, ...Array.from({ length: 60 }, (_, i) => entry(45000 + i, `App ${i}`, { kind: 'App', dev: false, mem: 20e6 }))]
  await put(forty)
  for (const [width, height] of [[1000, 655], [880, 480]]) {
    await size(width, height)
    await z(900)
    const list = $('div', tray()),
      parts = [$('.map'), tray(), detail].map((e) => e.getBoundingClientRect())
    ok(`two rows of them, and the others scroll, at ${width}`, list.clientHeight === 52 && list.scrollHeight > 60, [list.clientHeight, list.scrollHeight])
    ok('nothing lies on another', parts[0].height > 120 && parts.every((r, i) => !i || r.top >= parts[i - 1].bottom) && parts[2].bottom <= height, parts)
    look(`sixty apps at ${width}`)
    await shot(`sixty-${width}`)
  }
  await size(1000, 655)
  tap('k', { metaKey: true })
  await z(200)
  const field = $('dialog input')
  field.value = '45059'
  field.dispatchEvent(new Event('input', { bubbles: true }))
  await z(150)
  field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
  await z(900)
  ok('the chosen one comes into sight in the tray', inside(app(45059), $('div', tray())), app(45059).getBoundingClientRect())
}
await put([web])
ok('no apps, no tray', !tray() && lines().length === 1)
look('no tray')
await shot('none')
