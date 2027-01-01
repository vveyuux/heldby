await z(1300)

// What happened while the window was closed is not news. Rust sends nothing to it then.
{
  await open()
  await put(eight)
  pick(5173).click()
  await z(20)
  R.emit('hidden')
  await z(300)
  const at = Date.now()
  R.emit('shown', at)
  R.show(eight, at - 60000) // the last one it had
  await z(20)
  await put(eight.filter((e) => e !== landing))
  ok('and the first look chooses again', !!$('li.selected') && detail.innerText.includes('shop-web'), detail.innerText)
}

// The system, and what nobody knows.
{
  const system = [entry(5000, 'ControlCenter', { kind: 'System', locked: 'airplay', mem: 31e6 }), nobody(88), entry(135, 'svchost', { ...nobody(135), id: 'port:135', name: 'svchost' })],
    unknown = __language === 'th' ? 'ไม่รู้เจ้าของ' : 'Unknown owner'
  await open()
  await put([...eight, ...system])
  ok('the system is at the end of the tray', lines().length === 7 && $$('.tray button').map((b) => parseInt(b.ariaLabel)).join() === '52154,5000,88,135', $('.tray').innerText)
  ok('after a gap', app(5000).getBoundingClientRect().left - app(52154).getBoundingClientRect().right > 8 && app(88).getBoundingClientRect().left === app(5000).getBoundingClientRect().right)
  await z(700)
  ok('and is not counted as work', total() === '1.37 GB', total())
  app(5000).click()
  await z(20)
  ok('it says why it cannot be stopped', /AirPlay/.test(acts().innerText) && !stopIt(5000) && !row(5000), acts().innerText)
  look('the system')
  app(88).click()
  await z(20)
  ok('what is not known is not made up', detail.innerText.includes(unknown) && detail.innerText.split(said('not known')).length > 2 && !$$('button', acts()).some(shown), detail.innerText)
  look('nobody')
  await shot('nobody')
}

// Left on for more than a day.
{
  await open()
  await put(off([4173]))
  await put(eight)
  const n = count('stop_many')
  ok('they are listed', /4173[^]*2 (DAYS|วัน)[^]*4175/i.test(older.innerText) && stopOld().dataset.tip === `${said('Stop all {n}', { n: 2 })} · ${said('{size} back', { size: '276 MB' })}`, [older.innerText, stopOld().outerHTML])
  click(stopOld())
  ok('the switch has just come', count('stop_many') === n)
  await z(1050)
  const it = slow('stop_many')
  stopOld().focus()
  click(stopOld())
  click(stopOld(), 0)
  await z(20)
  ok('it stops both', String(last('stop_many').ids) === String([blog.id, old.id]) && count('stop_many') === n + 1 && stopOld().ariaDisabled === 'true' && stopOld().ariaChecked === 'false' && document.activeElement === stopOld(), [last('stop_many'), document.activeElement.className])
  await put(off([4173, 4175]))
  it.end()
  await z(30)
  ok('nothing is left on', older.innerText.includes(said('Nothing has been left on.')) && !stopOld() && document.activeElement === older && says() === said('{n} stopped, {size} back', { n: 2, size: '276 MB' }), [older.innerText, says()])
  look('all clear')
  await shot('clear')
  answers.stop_many = null
  await z(8200)
  ok('the result does not stay until it is wrong', says() === '', says())
  await put(eight.filter((e) => e !== old))
  ok('one alone is listed too', $$('li', older).length === 1 && !!stopOld(), older.innerText)
  await put([...eight, ...Array.from({ length: 9 }, (_, i) => entry(4300 + i, `wiki-${i}`, { ...of('wiki'), old: true, started: blog.started }))])
  ok('many of them scroll, and the map stays', $('.map').offsetHeight === 388 && older.getBoundingClientRect().bottom <= detail.getBoundingClientRect().bottom && $('ul', older).scrollHeight > $('ul', older).clientHeight, $('ul', older)?.scrollHeight)
  look('many old')
}

// Quitting.
{
  const bar = () => $('[role=alertdialog]')
  await open()
  await put([...off([3000, 8080], eight.slice(0, 7))])
  pick(5173).focus()
  R.emit('show', 'quit')
  await z(40)
  ok('it asks, with the number', bar()?.innerText.includes(said("After this, HeldBy can't start the {n} you stopped again.", { n: 2 })), bar()?.innerText)
  ok('the safe button has the focus', document.activeElement === find(bar(), said('Not yet')))
  look('quit')
  await z(700)
  await shot('quit')
  R.emit('show', 'quit')
  await z(20)
  click(find(bar(), said('Not yet')))
  await z(20)
  ok('not yet', !bar() && !count('quit') && document.activeElement === pick(5173), document.activeElement.outerHTML.slice(0, 80))
  R.emit('show', 'quit')
  await z(20)
  click(find(bar(), said('Quit HeldBy')))
  ok('a button that has just come does not quit', !count('quit'))
  tap('Escape')
  await z(20)
  ok('Escape is not yet', !bar())
  R.emit('show', 'quit')
  await z(20)
  find(bar(), said('Quit HeldBy')).click()
  ok('and then it quits', count('quit') === 1)
  await open()
  ok('an old question is not there the next time', !bar())

  // Over the window with the name of a project.
  await put(off([3000]))
  $('.name', project('blog')).focus()
  $('.name', project('blog')).click()
  await z(250)
  R.emit('show', 'quit')
  await z(400)
  ok('it closes what is over it, and has the focus', !$('dialog') && document.activeElement === find(bar(), said('Not yet')), document.activeElement.outerHTML.slice(0, 80))
  tap('Escape')
  await z(30)
  ok('and gives it back', !bar() && document.activeElement === $('.name', project('blog')), document.activeElement.outerHTML.slice(0, 80))
}

// The name of a project.
{
  const box = () => $('dialog'),
    names = () => $$('.project .name').map((n) => n.innerText),
    begin = async (name) => {
      $('.name', project(name)).focus()
      $('.name', project(name)).click()
      await z(200)
    },
    /** What the field takes, where Rust keeps 60 characters. */
    most = async (text) => (await write(text), $('dialog input').maxLength),
    write = async (text) => {
      $('input', box()).value = text
      $('input', box()).dispatchEvent(new Event('input', { bubbles: true }))
      await z(20)
    }
  await open()
  await put(eight)
  await begin('shop')
  ok('it opens with the name and the folder', $('input', box()).value === 'shop' && document.activeElement === $('input', box()) && box().innerText.includes('/Users/ann/code/shop'), box()?.innerText)
  look('rename')
  await shot('rename')
  const limits = [await most('shop'), await most('shop 😀')]
  ok('no longer than Rust keeps, which counts an emoji as one', limits.join() === '60,61', limits)
  box().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(250)
  ok('Escape closes it, and nothing is changed', !box() && !count('rename') && document.activeElement === $('.name', project('shop')), document.activeElement.outerHTML.slice(0, 90))
  // Enter that is held down.
  const held = (e) => {
      const down = new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true, cancelable: true })
      e.dispatchEvent(down)
      return down.defaultPrevented
    }
  ok('a held Enter opens it once', held($('.name', project('shop'))))
  await begin('shop')
  ok('and does not save', held($('input', box())))
  $('form', box()).requestSubmit()
  await z(250)
  ok('the same name only closes', !box() && !count('rename'))
  await begin('shop')
  await write('  ')
  ok('it needs a name', find(box(), said('Save')).disabled)
  await write(' The store ')
  answers.rename = () => Promise.reject(fail('not_saved', { detail: 'disk is full' }))
  $('form', box()).requestSubmit()
  await z(40)
  ok('it says when it was not saved', /disk is full/.test($('[role=alert]', box())?.innerText), box().innerText)
  const amber = Object.assign(document.createElement('i'), { style: 'color:var(--warn)' })
  box().append(amber)
  ok('in the colour of a warning', getComputedStyle($('[role=alert]', box())).color === getComputedStyle(amber).color, getComputedStyle($('[role=alert]', box())).color)
  amber.remove()
  look('not saved')
  answers.rename = null
  $('form', box()).requestSubmit()
  await z(250)
  ok('it is saved', !box() && last('rename').group === '/Users/ann/code/shop' && last('rename').name === 'The store', last('rename'))
  const long = 'a-project-with-a-name-that-is-as-long-as-a-name-can-ever-be'
  await put(eight.map((e) => (e.project === 'shop' ? { ...e, project: long } : e.project === 'blog' ? { ...e, project: 'ร้านขายของชำข้างบ้านที่เปิดทุกวันไม่มีวันหยุดเลย' } : e)))
  ok('a long name is cut, and the switch beside it is whole', $('.name', project('a-pro')).scrollWidth > $('.name', project('a-pro')).clientWidth && whole('a-pro').offsetWidth === 46, names())
  await z(300)
  await shot('names')
  await begin('a-pro')
  find(box(), said('Use the folder name')).click()
  await z(250)
  ok('back to the name of the folder', last('rename').name === null, last('rename'))
  await put([entry(1, 'one', { group: 'compose:mail', project: 'mail' }), entry(2, 'two', { group: 'compose:mail', project: 'mail' })])
  await begin('mail')
  ok('one of compose has no folder', !!find(box(), said('Use the Compose name')) && !box().innerText.includes('compose:'), box().innerText)
  look('rename compose')
  box().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(250)
}
