if (screen === 'board') {
  const boxes = () => $$('dialog').filter((d) => getComputedStyle(d).opacity === '1'),
    box = () => boxes().at(-1),
    row = () => $$('.row', box()).at(-1),
    button = () => $('button', row()),
    head = () => $('h2', box()).innerText,
    escape = async () => {
      box().dispatchEvent(new Event('cancel', { cancelable: true }))
      await z(300)
    },
    /** The last licence text can be scrolled into sight. */
    reaches = async (name) => {
      const end = $$('pre', box()).at(-1)
      box().scrollTop = 1e6
      await z(60)
      const { bottom } = end.getBoundingClientRect()
      ok(`${name}: the end can be reached`, box().scrollHeight > box().clientHeight && bottom <= box().getBoundingClientRect().bottom + 1 && bottom <= innerHeight, [bottom, innerHeight])
    },
    open = async () => {
      button().focus()
      button().click()
      await z(300)
    }

  $('header .ic:last-child').click()
  await z(300)
  ok('the row is the last one of the settings', row().innerText.startsWith(said('Credits')), row().innerText)
  await open()
  ok('its window lies over the settings', boxes().length === 1 && $$('dialog').length === 2 && head() === said('Credits'), [boxes().length, head()])
  ok('with the focus in it', box().contains(document.activeElement), document.activeElement.outerHTML.slice(0, 80))
  const text = box().innerText
  ok('the four sets', ['Simple Icons', 'Lobe Icons', 'Devicon', 'SVG Logos'].every((n) => text.includes(n)), text.slice(0, 300))
  ok('the trademarks belong to their owners', text.includes(said('The names and logos belong to their owners. HeldBy is not part of them or backed by them.')), text.slice(0, 300))
  const items = $$('li.own', box())
  ok('every icon of Simple Icons with a licence of its own, and only those', items.length === 115, items.length)
  const kinds = [...new Set(__credits.map((c) => c.license))].sort()
  const texts = $$('pre', box())
  ok('the full text of every licence', JSON.stringify($$('h4', box()).map((h) => h.innerText).sort()) === JSON.stringify(kinds) && texts.length === kinds.length && texts.every((p) => p.innerText.length > 600), [kinds, texts.map((p) => p.innerText.length)])
  ok('in English', texts.every((p) => p.closest('[lang]').lang === 'en'))
  box().scrollTop = 0
  look('credits')
  await shot('credits')

  // Keys alone reach the end: the focus is inside what scrolls.
  const at = box().scrollTop
  await type(119, '\uF72B') // End
  await z(600)
  ok('the keyboard scrolls it', box().scrollTop > at, [at, box().scrollTop, document.activeElement.outerHTML.slice(0, 80)])
  await reaches('credits')
  await shot('credits-end')
  await escape()
  ok('Escape goes back to the settings, at the button', boxes().length === 1 && head() === said('Settings') && document.activeElement === button(), document.activeElement.outerHTML.slice(0, 80))

  await webkit.messageHandlers.size.postMessage([880, 480])
  await z(200)
  await open()
  const { top, bottom, left, right } = box().getBoundingClientRect()
  ok('it is inside the smallest window', top >= 0 && left >= 0 && bottom <= innerHeight && right <= innerWidth, [top, bottom, innerHeight])
  look('small credits')
  await shot('credits-small')
  await reaches('small')
  await shot('credits-small-end')
  await webkit.messageHandlers.size.postMessage([1000, 655])
}
