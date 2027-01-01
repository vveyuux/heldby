const { answers, fail } = R,
  page = document.documentElement,
  sent = () => last('set_settings')?.change,
  first = { language: null, shortcut: 'Ctrl+Alt+P', autostart: false, sound: true, theme: null, tint: 'Ember', logo: 'Loose night', icon: 'Loose night Ember' },
  tell = async (change) => {
    R.emit('settings', { ...first, ...change })
    await z(60)
  }
let turns = 0
if (document.startViewTransition) {
  const turn = document.startViewTransition.bind(document)
  document.startViewTransition = (f) => (turns++, turn(f))
}

// The files show another logo than the one that was chosen: HeldBy quit too early.
{
  await z(1400)
  ok('only the big window draws it again, once', count('set_icon') === (screen === 'board' ? 1 : 0) && (screen !== 'board' || last('set_icon').shows === 'Loose night Ember'), R.calls.filter(([c]) => c === 'set_icon').map(([, { shows }]) => shows))
}

// Both windows follow what was chosen in one of them.
{
  await z(600)
  const other = __language === 'th' ? 'en' : 'th'
  ok('the menus get the language of the screen', last('speak')?.language === __language, last('speak'))
  await tell({ language: other, tint: 'Grape', theme: 'light', sound: false })
  ok('another window changed all of it', page.lang === other && page.dataset.tint === 'Grape' && page.dataset.theme === 'light' && last('plugin:window|set_theme')?.value === 'light', [page.lang, { ...page.dataset }, last('plugin:window|set_theme')])
  ok('also what is written', $(screen === 'board' ? 'h1' : 'footer span').innerText === (other === 'th' ? __th['{n} ports in use'] : '{n} ports in use').replace('{n}', 9) && last('speak').language === other, $('main').innerText.slice(0, 200))
  if (screen === 'popover') {
    const { height } = last('fit')
    R.emit('hidden')
    await z(300)
    R.emit('shown', Date.now())
    await z(300)
    ok('the small screen is as high in both languages', last('fit').height === height, [height, last('fit').height])
  }
  await tell({ theme: 'dark' })
  ok('and back to that of the computer', page.lang === __language && page.dataset.tint === 'Ember' && page.dataset.theme === 'dark' && last('speak').language === __language, [page.lang, { ...page.dataset }])
  await tell({})
  ok('nor a theme of its own', !('theme' in page.dataset) && last('plugin:window|set_theme').value === null, { ...page.dataset })
}

if (screen === 'board') {
  const gear = $('header .ic:last-child'),
    boxes = () => $$('dialog').filter((d) => getComputedStyle(d).opacity === '1'),
    box = () => boxes().at(-1),
    row = (name) => $$('.row', box()).find((r) => r.innerText.startsWith(said(name))),
    toggle = (name) => $('[role=switch]', row(name)),
    radio = (name) => $$('input[type=radio]', box()).find((i) => i.ariaLabel === name),
    alert = () => $('[role=alert]', box())?.innerText ?? '',
    tap = (key, o = {}) => {
      const e = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...o })
      document.activeElement.dispatchEvent(e)
      return e
    },
    escape = async () => {
      box().dispatchEvent(new Event('cancel', { cancelable: true }))
      await z(300)
    },
    open = async () => {
      gear.focus()
      gear.click()
      await z(300)
    },
    fits = (name) => {
      const { top, bottom, left, right } = box().getBoundingClientRect()
      ok(`${name}: it is inside the window`, top >= 0 && left >= 0 && bottom <= innerHeight && right <= innerWidth, [top, bottom, innerHeight])
    }

  await open()
  ok('it opens, with the focus in it', !!box() && box().contains(document.activeElement), document.activeElement.outerHTML.slice(0, 80))
  look('settings')
  fits('settings')
  await shot('settings')
  await escape()
  ok('Escape closes it and gives the focus back', !$('dialog') && document.activeElement === gear)
  R.emit('show', 'settings')
  await z(300)
  ok('another screen can open it', !!box())

  // A switch.
  toggle('Open with the computer').click()
  await z(40)
  ok('only what was changed is sent', JSON.stringify(sent()) === '{"autostart":true}' && toggle('Open with the computer').ariaChecked === 'true', sent())
  toggle('Sound').click()
  await z(40)
  const quiet = R.sounds
  radio(__language === 'th' ? 'ไทย' : 'English').click()
  toggle('Open with the computer').click()
  await z(60)
  ok('without sound it is quiet', toggle('Sound').ariaChecked === 'false' && R.sounds === quiet, [sent(), R.sounds - quiet])
  toggle('Sound').click()
  await z(60)
  ok('and one is heard when it is back', sent().sound === true && R.sounds > quiet)

  // One that cannot be saved.
  const { top } = box().getBoundingClientRect(),
    at = toggle('Sound').getBoundingClientRect().top,
    works = answers.set_settings
  answers.set_settings = async () => {
    await z(30)
    throw fail('not_saved', { detail: 'disk is full' })
  }
  toggle('Sound').click()
  await z(10)
  ok('it turns at once', toggle('Sound').ariaChecked === 'false')
  await z(80)
  ok('and goes back when it was not saved, with the reason beside it', toggle('Sound').ariaChecked === 'true' && /disk is full/.test($('[role=alert]', row('Sound'))?.innerText), row('Sound').innerText)
  ok('and nothing above it moves', box().getBoundingClientRect().top === top && Math.abs(toggle('Sound').getBoundingClientRect().top - at) < 30, [top, box().getBoundingClientRect().top])
  look('not saved')
  fits('not saved')
  await shot('not-saved')
  // Of two that are pressed one after another only the first fails.
  let n = 0
  answers.set_settings = async (args) => {
    await z(30)
    if (!n++) throw fail('not_saved', { detail: 'disk is full' })
    return works(args)
  }
  toggle('Sound').click()
  toggle('Open with the computer').click()
  await z(150)
  ok('one that fails does not take the next one with it', toggle('Sound').ariaChecked === 'true' && toggle('Open with the computer').ariaChecked === 'true' && sent().autostart, sent())
  answers.set_settings = works

  // The language, of all that is there.
  const [own, other] = __language === 'th' ? ['ไทย', 'English'] : ['English', 'ไทย']
  radio(other).focus()
  radio(other).click()
  await z(400)
  ok('another language is there at once', page.lang !== __language && $('h2', box()).innerText === (page.lang === 'th' ? __th.Settings : 'Settings') && last('speak').language === page.lang && radio(other).checked, box().innerText)
  ok('and the focus stays', document.activeElement === radio(other), document.activeElement.outerHTML.slice(0, 80))
  radio(own).click()
  await z(400)
  ok('and back', page.lang === __language && radio(own).checked && sent().language === __language)

  // Other keys.
  const mac = /Mac/.test(navigator.userAgent),
    keys = () => $('.keys', box()),
    press = async (code, ...held) => {
      const e = tap(code, { code, ...Object.fromEntries(held.map((k) => [`${k}Key`, true])) })
      await z(40)
      return e
    }
  ok('the keys are those of this keyboard', keys().innerText === (mac ? '⌃⌥P' : 'Ctrl+Alt+P'), keys().innerText)
  keys().focus()
  keys().click()
  await z(30)
  ok('it asks for others, and says which', keys().innerText === said('Press the keys') && row('Shortcut').innerText.includes(mac ? '⌃/⌘' : 'Ctrl/Win'), row('Shortcut').innerText)
  look('press the keys')
  await shot('keys')
  const before = count('set_settings')
  await press('ControlLeft', 'ctrl')
  await press('KeyC', 'ctrl')
  await press('KeyC')
  ok('it waits until they are enough', keys().innerText === said('Press the keys') && count('set_settings') === before)
  ok('Escape only ends that', (await press('Escape')).defaultPrevented && !!box() && keys().innerText === (mac ? '⌃⌥P' : 'Ctrl+Alt+P'), keys().innerText)
  answers.set_settings = async () => {
    throw fail('shortcut_taken', { detail: 'Ctrl+Alt+T' })
  }
  keys().click()
  await z(20)
  await press('KeyT', 'ctrl', 'alt')
  ok('those of another app leave the old ones', alert().includes(mac ? '⌃⌥T' : 'Ctrl+Alt+T') && keys().innerText === (mac ? '⌃⌥P' : 'Ctrl+Alt+P'), row('Shortcut').innerText)
  look('taken')
  await shot('taken')
  answers.set_settings = works
  keys().click()
  await z(20)
  await press('KeyK', 'ctrl', 'shift')
  ok('others are saved', sent().shortcut === 'Ctrl+Shift+K' && keys().innerText === (mac ? '⌃⇧K' : 'Ctrl+Shift+K') && !alert(), [sent(), keys().innerText])
  keys().click()
  await z(20)
  keys().blur()
  await z(20)
  ok('without the focus it hears nothing', keys().innerText !== said('Press the keys'))
  await escape()

  const had = answers.keys
  answers.keys = () => ({ works: false, command: null })
  await open()
  ok('it says when another app had them first', row('Shortcut').innerText.includes(said('Another app uses these keys. Choose others.')), row('Shortcut').innerText)
  await escape()
  answers.keys = () => ({ works: false, command: "'/home/ann/My apps/HeldBy.AppImage'" })
  await open()
  const copier = () => $('.command button', box())
  ok('Wayland gets a command for its own settings', !keys() && /Wayland/.test(box().innerText) && $('code', box()).innerText.includes('My apps'), box().innerText)
  look('wayland')
  fits('wayland')
  await shot('wayland')
  const { width } = copier().getBoundingClientRect()
  copier().click()
  await z(60)
  ok('that can be copied', window.__copied === "'/home/ann/My apps/HeldBy.AppImage'" && copier().innerText.includes(said('Copied')) && copier().getBoundingClientRect().width === width, copier().innerText)
  await z(2000)
  window.__nocopy = true
  copier().click()
  await z(60)
  ok('or not', shown($$('span', copier())[2]) && !shown($$('span', copier())[1]), copier().innerHTML)
  window.__nocopy = false
  answers.keys = had
  await escape()

  // The looks.
  await open()
  const more = $('.gh:not(.keys)', row('Appearance'))
  more.focus()
  more.click()
  await z(300)
  ok('one window is seen at a time', boxes().length === 1 && $$('dialog').length === 2 && $('h2', box()).innerText === said('Appearance'), boxes().length)
  look('looks')
  ok('the nine icons stand in one line', new Set($$('.pictures').map((box) => box.children).flatMap((all) => (all.length === 9 ? [...all].map((e) => e.getBoundingClientRect().top) : []))).size === 1, $$('.pictures').map((box) => box.children.length))
  fits('looks')
  await shot('looks')
  const logo = (name) => $$('input[type=radio]', box()).find((i) => i.ariaLabel.startsWith(name))
  ok('nine logos, six colours, three themes', $$('.logo svg', box()).length === 9 && $$('.tint', box()).length === 6 && radio(said('Match computer')).checked && logo(`Loose, ${said('black')}`).checked && radio('Ember').checked)
  const drawn = count('set_icon')
  for (const name of ['Grip', 'Lift']) logo(`${name}, ${said('white')}`).click()
  await z(100)
  ok('a logo is there at once', sent().logo === 'Lift paper' && box().innerText.includes(`Lift, ${said('white')}`), sent())
  ok('the Dock waits', count('set_icon') === drawn)
  await z(900)
  const size = (png) => [1, 2, 3].every((i) => png[i] === 'xPNG'.charCodeAt(i)) && [16, 20].map((i) => (png[i + 2] << 8) + png[i + 3]).join()
  const icon = last('set_icon')
  ok('and gets the last one, once', count('set_icon') === drawn + 1 && size(icon.app) === '512,512' && size(icon.tray) === '36,36', [count('set_icon') - drawn, size(icon.app)])
  // What is in them.
  const look2 = async (png) => {
    const image = await createImageBitmap(new Blob([new Uint8Array(png)])),
      canvas = Object.assign(document.createElement('canvas'), { width: image.width, height: image.height }),
      at = canvas.getContext('2d')
    at.drawImage(image, 0, 0)
    return (x, y) => [...at.getImageData(x, y, 1, 1).data]
  }
  const [app, tray] = [await look2(icon.app), await look2(icon.tray)]
  ok('the icon has room around it, and its plate', app(20, 20)[3] === 0 && app(256, 70)[3] === 255 && app(256, 70)[0] > 240, [app(20, 20), app(256, 70)])
  const inks = []
  for (let x = 0; x < 36; x++) for (let y = 0; y < 36; y++) if (tray(x, y)[3] > 200) inks.push(tray(x, y))
  ok('that of the tray is one grey', inks.length > 100 && inks.every(([r, g, b]) => Math.max(r, g, b) - Math.min(r, g, b) < 6 && Math.abs(r - 128) < 12), [inks.length, inks[0]])

  // The colours and the themes, from the control that was pressed.
  for (const tint of TINTS.slice(1)) {
    radio(tint).click()
    await z(420)
    ok(`${tint} is on the page and saved`, page.dataset.tint === tint && sent().tint === tint && box().innerText.includes(tint), [page.dataset.tint, sent()])
    await shot(`looks-${tint}`)
  }
  await z(500)
  // Once, or once more for each colour that a slow picture made it wait for.
  const tinted = () => last('set_icon').shows.includes(TINTS.at(-1))
  ok('the icon has the colour too', (await soon(tinted)) && count('set_icon') - drawn <= TINTS.length, [count('set_icon') - drawn, last('set_icon').shows])
  radio('Ember').click()
  await z(400)
  for (const [name, theme] of [['Light', 'light'], ['Dark', 'dark'], ['Match computer', null]]) {
    const frames = count('plugin:window|set_theme')
    radio(said(name)).click()
    await z(400)
    ok(`${name}: the page and the frame of the window`, (page.dataset.theme ?? null) === theme && sent().theme === theme && last('plugin:window|set_theme').value === theme && count('plugin:window|set_theme') > frames, [page.dataset.theme, last('plugin:window|set_theme')])
  }
  ok('they spread', !document.startViewTransition || turns >= 10, turns)
  const n2 = turns
  R.still = true
  await tell({ tint: 'Ember', logo: 'Lift paper' })
  radio('Rose').click()
  await z(40)
  ok('and not for who wants less motion', turns === n2 && page.dataset.tint === 'Rose', [turns - n2, page.dataset.tint])
  R.still = false
  await z(700)

  // A colour that is not saved goes back, also when the answer is quick.
  answers.set_settings = async () => {
    throw fail('not_saved', { detail: 'disk is full' })
  }
  for (const [name, back] of [['Mono', 'Rose'], [said('Dark'), said('Match computer')], [`Grip, ${said('in color')}`, `Lift, ${said('white')}`]]) {
    radio(name).click()
    await z(400)
    ok(`${name} goes back`, radio(back).checked && !radio(name).checked && /disk is full/.test(alert()), alert())
  }
  ok('all of it', page.dataset.tint === 'Rose' && !('theme' in page.dataset), { ...page.dataset })
  look('a look that is not saved')
  answers.set_settings = works
  const m = count('set_icon')
  const draws = answers.set_icon
  answers.set_icon = async () => {
    throw fail('icon', { detail: 'read only' })
  }
  radio(`Grip, ${said('in color')}`).click()
  await z(1600)
  ok('an icon that does not change is told, and the old one is chosen', radio(`Lift, ${said('white')}`).checked && radio(`Lift, ${said('white')}`).checked && /read only/.test(alert()), [alert(), sent()])
  await z(1200)
  ok('and it does not try for ever', count('set_icon') - m <= 2, count('set_icon') - m)
  look('no icon')
  fits('no icon')
  await shot('no-icon')
  answers.set_icon = draws
  await escape()
  ok('back to the settings, with the focus', await soon(() => boxes().length === 1 && $('h2', box()).innerText === said('Settings') && document.activeElement === $('.gh:not(.keys)', row('Appearance'))), document.activeElement.outerHTML.slice(0, 80))

  // In the smallest window.
  await webkit.messageHandlers.size.postMessage([880, 480])
  await z(200)
  fits('small')
  $('.gh:not(.keys)', row('Appearance')).click()
  await z(300)
  fits('small looks')
  ok('what went wrong before is not told again', !alert(), alert())
  look('small looks')
  await shot('small')
  // It gets too long after it was put in its place, and all of it can still be reached.
  await escape()
  await escape()
  answers.keys = () => ({ works: false, command: `'/home/ann/${'a folder in a folder/'.repeat(9)}HeldBy.AppImage'` })
  await open()
  fits('small and long')
  const end_ = $$('.row', box()).at(-1)
  box().scrollTop = 1e6
  ok('its end can be reached', end_.getBoundingClientRect().bottom < innerHeight - 12, [end_.getBoundingClientRect().bottom, innerHeight])
  await shot('small-long')
  answers.keys = had
  await escape()

  // An icon that fails when nobody looks any more is told the next time, once.
  await open()
  $('.gh:not(.keys)', row('Appearance')).click()
  await z(300)
  answers.set_icon = async () => {
    throw fail('icon', { detail: 'read only' })
  }
  radio(`Grip, ${said('white')}`).click()
  await z(60)
  await escape()
  await escape()
  await z(1500)
  answers.set_icon = draws
  await open()
  ok('a failure waits until someone looks', /read only/.test($('[role=alert]', row('Appearance'))?.innerText), row('Appearance').innerText)
  await escape()
  await open()
  ok('and then it was seen', !alert(), alert())
  await webkit.messageHandlers.size.postMessage([1000, 655])
  await z(100)

  // Quitting and closing.
  R.emit('show', 'quit')
  await z(400)
  ok('the question has nothing over it, and the focus', !$('dialog') && $('[role=alertdialog]')?.contains(document.activeElement), [$$('dialog').length, document.activeElement.outerHTML.slice(0, 80)])
  tap('Escape')
  await z(40)
  ok('the focus is back at the button', !$('[role=alertdialog]') && document.activeElement === gear, document.activeElement.outerHTML.slice(0, 80))
  await open()
  R.emit('hidden')
  await z(300)
  R.emit('shown', Date.now())
  await z(50)
  ok('a window that was closed opens without them', !$('dialog'))
}
