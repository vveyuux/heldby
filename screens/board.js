// What every check of the big window can use.
const { entry, nobody, fail, of, eight, answers } = R,
  [web, db, cache, api, blog, old, landing, claude] = eight,
  row = (port) => $$('li[data-id]').find((l) => parseInt($('b', l).textContent) === port),
  lines = () => $$('li[data-id]').map((l) => parseInt($('b', l).textContent)),
  key = (port) => $('[role=switch]', row(port)),
  pick = (port) => $('.pick', row(port)),
  /** One that is chosen already stays so, as a press would let go of it. */
  choose = (port) => row(port).matches('.selected') || pick(port).click(),
  project = (name) => $$('.project').find((p) => p.innerText.trim().startsWith(name)),
  /** The switch of a whole project, and what its label says. */
  whole = (name) => $('[role=switch]', project(name)),
  stops = (name) => whole(name)?.dataset.tip,
  /** The seven that are work. The app stands in the tray. */
  work = eight.slice(0, 7),
  app = (port) => $$('.tray button').find((b) => b.ariaLabel.startsWith(`${port} `)),
  /** What the label says while the pointer is on this. */
  tip = (e) => (e.dispatchEvent(new PointerEvent('pointerover', { bubbles: true })), $('.tip').matches(':popover-open') ? $('.tip').textContent : ''),
  note = (port, text) => $$('.note button', row(port)).find((b) => b.innerText.includes(text)),
  detail = $('.detail'),
  /** The buttons for the chosen one. */
  acts = () => $('.acts'),
  total = () => `${$('.total [role=img]').ariaLabel} ${$('.total div > :last-child').innerText}`,
  older = $('.older'),
  stopOld = () => $('[role=switch]', older),
  find = (box, text) => box && $$('button', box).find((b) => shown(b) && b.innerText.split('\n')[0].trim() === text),
  says = () => $('header [role=status]').innerText.trim(),
  stopIt = (port) => find(acts(), said('Stop {name}', { name: port })),
  put = async (rows, at) => {
    await z(5)
    R.show(rows, at)
    await z(40)
  },
  /** Closes the window and opens it again. */
  open = async () => {
    R.emit('hidden')
    await z(20)
    R.emit('shown', Date.now())
    await z(20)
  },
  off = (ports, rows = eight) => rows.map((e) => (ports.includes(e.ports[0]) ? { ...e, state: 'Stopped', old: false } : e)),
  size = (width, height) => webkit.messageHandlers.size.postMessage([width, height]),
  /** The next one ends when `end()` is called, and until then nothing answers. */
  slow = (cmd = 'stop') => {
    const it = {}
    answers[cmd] = () => new Promise((end, no) => Object.assign(it, { end, no }))
    return it
  },
  tap = (key, o = {}) => {
    const e = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...o })
    document.activeElement.dispatchEvent(e)
    return e
  },
  /** Where the middle of it is on the page. */
  spot = (e) => {
    const { left, right, top, bottom } = e.getBoundingClientRect()
    return [(left + right) / 2, (top + bottom) / 2]
  },
  /** A click on whatever is there now, as that of a hand. */
  hit = ([x, y], detail = 1) => document.elementFromPoint(x, y).dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail, clientX: x, clientY: y })),
  middle = (e) => {
    const { top, bottom } = e.getBoundingClientRect()
    return (top + bottom) / 2
  },
  /** How much is drawn in a part of the map, in points of the page: 0 is nothing. */
  ink = (left, top, width, height, least = 60) => {
    const land = $('.map canvas'),
      box = land.getBoundingClientRect(),
      d = land.width / box.width,
      data = land.getContext('2d').getImageData((left - box.x) * d, (top - box.y) * d, width * d, height * d).data
    return data.reduce((sum, v, i) => sum + (i % 4 === 3 && v > least ? 1 : 0), 0) / (width * height * d * d)
  },
  /** The band just before the bar of a row. */
  band = (port) => ink(row(port).getBoundingClientRect().x - 80, middle(row(port)) - 8, 50, 16)
