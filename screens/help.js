// What every check can use. The page is there when this runs.
const z = (ms) => new Promise((r) => setTimeout(r, ms)),
  out = [],
  ok = (n, v, x = '') => out.push((v ? 'ok ' : 'FAIL ') + n + ' ' + (v ? '' : JSON.stringify(x))),
  $ = (s, at = document) => at.querySelector(s),
  $$ = (s, at = document) => [...at.querySelectorAll(s)],
  R = __rust,
  TINTS = ['Ember', 'Ocean', 'Forest', 'Grape', 'Rose', 'Mono'],
  screen = new URLSearchParams(location.search).get('screen'),
  /** Until it is so, two seconds at most: a busy computer is late. */
  soon = async (so) => {
    for (let i = 0; i < 40 && !so(); i++) await z(50)
    return so()
  },
  /** Takes a picture. In every one of them the floor of the scene has the colour of the other screen. */
  shot = async (name) => {
    const [scene, map] = ['.detail', '.glass'].map((s) => $(s)?.getBoundingClientRect()),
      points = scene ? [[scene.left + 6, scene.top + 24], [map.left + 8, map.top + 60]] : [],
      [floor, card] = await webkit.messageHandlers.shot.postMessage([name, points.filter(([x, y]) => x < innerWidth && y < innerHeight)])
    if (card) ok(`${name}: the floor is the card`, floor.every((v, i) => Math.abs(v - card[i]) < 4), [floor, card])
  },
  last = (cmd) => R.calls.filter((c) => c[0] === cmd).at(-1)?.[1],
  count = (cmd) => R.calls.filter((c) => c[0] === cmd).length
/** A click of the mouse, the nth in a row. `e.click()` is one of the keyboard. */
const click = (e, detail = 1) => e.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail }))
/** Real ones, which also move the focus. */
const hand = async (e) => {
    const { left, right, top, bottom } = e.getBoundingClientRect()
    await webkit.messageHandlers.press.postMessage([(left + right) / 2, (top + bottom) / 2])
    await z(60)
  },
  type = async (number, letter, held = false) => {
    await webkit.messageHandlers.press.postMessage([number, letter, held])
    await z(60)
  }
const said = (en, values = {}) => (__language === 'th' ? __th[en] : en).replace(/\{(\w+)\}/g, (_, k) => values[k])
const shown = (e) => e.checkVisibility({ visibilityProperty: true, opacityProperty: true, contentVisibilityAuto: true }) && !e.closest('[inert]')

// Colours have to be read after their transition, so there is none.
const calm = Object.assign(document.createElement('style'), { textContent: '*,::before,::after{transition:none!important}' })
document.head.append(calm)

const pen = Object.assign(document.createElement('canvas'), { width: 1, height: 1 }).getContext('2d', { willReadFrequently: true })
const rgba = {}
/** Any CSS colour as red, green, blue and alpha, 0 to 1. */
const color = (css) =>
  (rgba[css] ??= (() => {
    pen.clearRect(0, 0, 1, 1)
    pen.fillStyle = css
    pen.fillRect(0, 0, 1, 1)
    return [...pen.getImageData(0, 0, 1, 1).data].map((v) => v / 255)
  })())
const over = ([r, g, b, a], under) => [r, g, b].map((v, i) => v * a + under[i] * (1 - a))
const light = (c) => {
  const [r, g, b] = c.map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}
const contrast = (a, b) => {
  const [x, y] = [light(a), light(b)].sort((p, q) => q - p)
  return (x + 0.05) / (y + 0.05)
}
/** What is painted behind an element. */
const ground = (e) => {
  const all = []
  for (let at = e; at; at = at.parentElement) {
    const c = color(getComputedStyle(at).backgroundColor)
    if (c[3]) all.push(c)
    if (c[3] === 1) break
  }
  return all.reduceRight((under, c) => over(c, under), [1, 1, 1])
}

/** Every visible text of the page, with the element it is in. What is drawn for the eye only does not count. */
const texts = () => {
  const all = [],
    walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
  while (walk.nextNode()) {
    const node = walk.currentNode,
      e = node.parentElement
    if (node.data.trim() && !e.closest('[aria-hidden=true],style,script') && shown(e)) all.push([node, e])
  }
  return all
}

/** Nothing runs over, every small text is 4.5:1 on its ground in all six tints, and nothing is left in the other language. */
const look = (name) => {
  const wide = [],
    faint = [],
    foreign = []
  for (const [node, e] of texts()) {
    let box = e
    while (getComputedStyle(box).display === 'inline') box = box.parentElement
    const cut = getComputedStyle(box).textOverflow === 'ellipsis',
      lines = getComputedStyle(box).webkitLineClamp !== 'none',
      range = document.createRange()
    range.selectNodeContents(node)
    const [a, b] = [range.getBoundingClientRect(), box.getBoundingClientRect()]
    if ((!cut && (a.left < b.left - 1 || a.right > b.right + 1)) || a.top < b.top - 2 || (!lines && a.bottom > b.bottom + 2) || b.right > innerWidth + 1 || b.left < -1)
      wide.push([node.data.trim().slice(0, 40), a.left, a.right, b.left, b.right, a.top, a.bottom, b.top, b.bottom].map((v) => (v.toFixed ? Math.round(v) : v)))
    const text = node.data.trim()
    if (e.closest('[lang]').lang !== __language) continue // the name of a language is in that language
    if (__language === 'th' ? __th[text] && __th[text] !== text : /[ก-๙]/.test(text)) foreign.push(text)
  }
  ok(`${name}: nothing runs over`, !wide.length && document.documentElement.scrollWidth <= innerWidth, wide)
  const off = $$('button,[type=radio],[role=option]')
    .filter((e) => (e.type === 'radio' ? shown(e.parentElement) : shown(e)))
    .map((e) => [e, getComputedStyle(e).cursor, e.disabled ? 'not-allowed' : e.ariaDisabled === 'true' ? 'progress' : 'pointer'])
    .concat(texts().filter(([, e]) => !e.closest('button,label,[role=option]') && getComputedStyle(e).webkitUserSelect === 'text').map(([, e]) => [e, getComputedStyle(e).cursor, 'text']))
    .filter(([, is, should]) => is !== should)
  ok(`${name}: the pointer says what can be pressed`, !off.length, off.map(([e, ...both]) => [e.outerHTML.slice(0, 60), ...both]))
  ok(`${name}: one language`, !foreign.length, foreign)
  const { tint } = document.documentElement.dataset
  for (const next of TINTS) {
    document.documentElement.dataset.tint = next
    for (const [node, e] of texts()) {
      const s = getComputedStyle(e),
        under = ground(e),
        got = contrast(over(color(s.color), under), under)
      if (got < (parseFloat(s.fontSize) >= 24 ? 3 : 4.5)) faint.push([next, node.data.trim().slice(0, 30), +got.toFixed(2)])
    }
  }
  document.documentElement.dataset.tint = tint
  ok(`${name}: every text can be read`, !faint.length, faint.slice(0, 12))
}
