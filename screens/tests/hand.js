// A real hand, as WebKit gives no focus to a button that is clicked.
if (screen === 'board') {
  await z(1300)
  const gear = $('header .ic:last-child'),
    box = () => $$('dialog').at(-1),
    at = () => document.activeElement,
    ring = () => at().matches(':focus-visible') && color(getComputedStyle(at()).outlineColor)[3] > 0.5,
    is = () => at().outerHTML.slice(0, 90),
    keys = () => $('.keys', box())
  ok('the page has the focus', document.hasFocus() && $('.scroll').matches(':not(:focus-visible)'))

  ok('there is no dot when nothing can be remembered', !!$('header .version') && !$('header .version i'))

  await hand(gear)
  await z(300)
  ok('a click on the header opens the settings', !!box(), is())
  ok('and none of it has a ring', !ring(), is())
  await shot('clicked')
  await hand(keys())
  ok('a click makes it hear keys', keys().innerText === said('Press the keys') && at() === keys(), is())
  ok('without a ring, as it was the mouse', !ring())
  await type(40, 'k', true)
  ok('and it hears them', last('set_settings') && JSON.stringify(last('set_settings')).includes('Ctrl+Alt+K') && keys().innerText.endsWith('K'), [last('set_settings'), keys().innerText])
  await hand(keys())
  await type(53, '\u001b')
  await z(200)
  ok('Escape ends only that', !!box() && keys().innerText !== said('Press the keys'), box()?.innerText)
  await hand(keys())
  await hand(keys())
  ok('a second click ends it too', keys().innerText !== said('Press the keys'), keys().innerText)
  await hand(keys())
  await hand($$('[role=switch]', box())[0])
  ok('so does a click on something else', keys().innerText !== said('Press the keys') && at() === $$('[role=switch]', box())[0], is())
  const radio = $$('input[type=radio]', box()).find((i) => i.checked)
  await hand(radio.parentElement)
  ok('a choice that is clicked has the arrow keys', at() === radio, is())

  const more = $('[aria-describedby=set-logo]', box())
  await hand(more)
  await z(300)
  await hand($('header .ic', box()))
  await z(300)
  ok('after the looks the focus is on what opened them', $$('dialog').length === 1 && at() === more, is())
  ok('also without a ring', !ring())
  await type(53, '\u001b')
  await z(300)
  ok('and after the settings too', !box() && at() === gear, is())
  ok('there Enter opens them again', (await type(36, '\r'), await z(300), !!box()), is())
  await type(53, '\u001b')
  await z(300)
  ok('and the keyboard has a ring', at() === gear && ring(), is())

  const glass = $(`header [aria-label="${said('Find')}"]`)
  await hand(glass)
  await z(300)
  ok('a click on the glass opens the list, with the keys in its field', box() && at() === $('input', box()), is())
  await hand($('footer', box()))
  ok('and a click beside the rows leaves them there', at() === $('input', box()), is())
  await type(53, '\u001b')
  await z(300)
  ok('Escape gives the focus back to the glass', !box() && at() === glass, is())

  const name = $('button.name')
  // The keys of a picture of the screen, or of another app.
  const held = async () => {
    for (const o of [{ key: 'Meta', metaKey: true }, { key: 'Shift', metaKey: true, shiftKey: true }, { key: 'Control', ctrlKey: true }, { key: '$', metaKey: true, shiftKey: true }]) at().dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...o }))
    await z(30)
  }
  await hand($('.total'))
  ok('a click on the map has the keys there', at() === $('.scroll'), is())
  await held()
  ok('and keys that only hold, or are for the system, put no ring around all of it', !ring(), is())

  await hand(name)
  await z(300)
  ok('the name of a project', box() && at() === $('input', box()) && ring(), is())
  await type(53, '\u001b')
  await z(300)
  ok('gives it back', !box() && at() === name, is())
  const pick = $$('.pick')[2]
  await hand(pick)
  ok('a row that is clicked has it', at() === pick, is())
  {
    const long = 'a-service-with-a-name-that-is-as-long-as-a-name-can-ever-be',
      api = { ...R.eight[3], name: long }
    await R.show([R.eight[0], api, ...R.eight.slice(4)])
    await z(1100)
    await type(48, '\t')
    $$('.pick')[1].focus()
    await z(50)
    const text = $('.tip').textContent
    ok('a row that the keyboard is on says all of its name, and its other ports', $('.tip').matches(':popover-open') && text.includes(long) && text.includes('8443'), text)
    await R.show(R.eight)
    await z(1100)
  }
  const one = $('.tray button')
  await hand(one)
  ok('so has one of the tray', at() === one && one.ariaPressed === 'true', is())
  await z(1100) // its row moved the others
  await hand($$('.pick')[2]) // the one before went away with its row
  ok('and a row takes the choice from it', one.ariaPressed === 'false', is())
  await type(48, '\t')
  one.focus()
  ok('the keyboard shows what it is at once', $('.tip').matches(':popover-open') && $('.tip').textContent === one.dataset.tip, $('.tip').outerHTML)
  await type(49, ' ')
  ok('until a key is pressed', !$('.tip').matches(':popover-open'))
  await z(100)
  ok('which hears the keyboard', one.ariaPressed === 'true', is())
} else {
  await z(700)
  const field = $('input')
  await hand($$('.pick')[1])
  ok('on the small screen the field keeps the keys', document.activeElement === field, document.activeElement.outerHTML.slice(0, 90))
}
