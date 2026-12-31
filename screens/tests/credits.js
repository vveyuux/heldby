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
    scroller = () => $('.card', box()),
    rect = () => box().getBoundingClientRect(),
    /** The cross stays where it is while the list is scrolled. */
    crossStays = () => {
      const cross = $('header button', box()).getBoundingClientRect()
      ok('the header stays', cross.top >= rect().top && cross.bottom <= scroller()?.getBoundingClientRect().top + 1, [cross.top, rect().top])
    },
    /** The last licence text can be scrolled into sight. */
    reaches = async (name) => {
      const end = $$('pre', box()).at(-1)
      for (let i = 0; i < 3; i++) {
        scroller().scrollTop = 1e6 // what comes into sight can be a little higher than it was said to be
        await z(60)
      }
      const { bottom } = end.getBoundingClientRect()
      ok(`${name}: the end can be reached`, scroller().scrollHeight > scroller().clientHeight && bottom <= rect().bottom + 1 && bottom <= innerHeight, [bottom, innerHeight])
      crossStays()
    },
    open = async () => {
      button().focus()
      button().click()
      await z(300)
    }

  ok('the text of the packages is not read at the start', !performance.getEntriesByType('resource').some(({ name }) => name.includes('packages-')))
  $('header .ic:last-child').click()
  await z(300)
  ok('the row is the last one of the settings', row().innerText.startsWith(said('Credits')), row().innerText)
  // The list comes late: the window is at its size and place before that.
  const answer = R.answers.credits
  R.answers.credits = async () => {
    await z(600)
    return answer()
  }
  await open()
  const first = rect()
  await z(600)
  const { top: high, bottom: low, height } = rect()
  ok('nothing moves when the list arrives', first.top === high && first.height === height, [first.top, high, first.height, height])
  ok('it is in the middle', Math.abs(high - (innerHeight - low)) <= 2, [high, innerHeight - low])
  R.answers.credits = answer
  ok('its window lies over the settings', boxes().length === 1 && $$('dialog').length === 2 && head() === said('Credits'), [boxes().length, head()])
  ok('with the focus in it', box().contains(document.activeElement), document.activeElement.outerHTML.slice(0, 80))
  const text = box().innerText
  ok('the four sets', ['Simple Icons', 'Lobe Icons', 'Devicon', 'SVG Logos'].every((n) => text.includes(n)), text.slice(0, 300))
  ok('the trademarks belong to their owners', text.includes(said('The names and logos are trademarks of their owners. HeldBy is not affiliated with or endorsed by them.')), text.slice(0, 300))
  const fonts = $$('li.font', box()).map((li) => li.innerText)
  ok('the fonts, with who made them', ['Geist', 'Geist Mono', 'Anuphan'].every((n, i) => fonts[i]?.startsWith(n) && /OFL-1\.1\s+Copyright 20\d\d The \w+ Project Authors/.test(fonts[i])) && fonts.length === 3, fonts)
  const items = $$('li.own:not(.packages *)', box())
  ok('every icon of Simple Icons with a licence of its own, and only those', items.length === 115, items.length)
  ok('each with its source as text', items.every((li) => /https?:\/\//.test(li.innerText)) && !$('a', box()), items.find((li) => !/https?:\/\//.test(li.innerText))?.innerText)
  const silent = items.filter((li) => /\b(MIT|BSD-3-Clause)\b/.test($('small', li).innerText) && !/Copyright|open sourced by Sun/.test(li.innerText)).map((li) => $('span', li).innerText)
  ok('and the notice of those whose licence asks for it', silent.join() === 'Setuptools', silent)
  const kinds = [...new Set([...__credits.map((c) => c.license), 'OFL-1.1'])].sort()
  const texts = $$('pre:not(.packages *)', box())
  ok('the full text of every licence', JSON.stringify($$('h4:not(.packages *)', box()).map((h) => h.innerText).sort()) === JSON.stringify(kinds) && texts.length === kinds.length && texts.every((p) => p.innerText.length > 600), [kinds, texts.map((p) => p.innerText.length)])
  ok('in English', texts.every((p) => p.closest('[lang]').lang === 'en'))
  // The packages come last, and are not even asked for before.
  await soon(() => $('.packages', box()))
  const packages = $('.packages', box()),
    whole = $$('.text', packages).map((e) => e.textContent)
  ok('every package has its text', whole.length > 150 && whole.every((text) => text.length > 100) && [/svelte \d[^]*Svelte Contributors/, /Rust standard library \d[^]*The Rust Standard Library is dual-licensed/].every((one) => whole.some((text) => one.test(text))), whole.length)
  ok('and what came without one says where it is from', whole.some((text) => /objc2 \d[^]*github\.com\/madsmtm\/objc2\/blob\//.test(text)))
  ok('no package is left without a text', !packages.innerText.includes(said('These came without a licence file. This is what they say about themselves.')))
  ok('and the source of the one that asks for it', packages.textContent.includes('https://crates.io/crates/option-ext/'), packages.textContent.slice(0, 300))
  scroller().scrollTop = 0
  look('credits')
  await shot('credits')

  // Keys alone reach the end: the focus is inside what scrolls.
  const at = scroller().scrollTop
  await type(119, '\uF72B') // End
  await z(600)
  ok('the keyboard scrolls it', scroller().scrollTop > at, [at, scroller().scrollTop, document.activeElement.outerHTML.slice(0, 80)])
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
