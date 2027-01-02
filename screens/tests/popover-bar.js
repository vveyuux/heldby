// The button for the chosen row comes softly, in a window that really grows, and nothing above it moves.
const { eight } = R,
  row = (port) => $$('li[data-id]').find((l) => parseInt($('b', l).textContent) === port && !l.inert),
  go = () => $('.act:not([inert]) .go'),
  open = async () => {
    R.emit('hidden')
    await z(20)
    R.emit('shown', Date.now())
    await z(20)
  },
  put = async (rows) => {
    R.show(rows)
    await z(40)
  }
R.room = 1000
await open()
await put(eight)
await z(500)
const main = $('main'),
  edge = () => main.getBoundingClientRect().bottom - (parseFloat(main.style.clipPath.split(' ')[2]) || 0),
  still = () => [$('.list').getBoundingClientRect().height, $('footer').getBoundingClientRect().top].join(),
  /** What the eye sees in every frame until nothing changes. */
  watch = async (ms) => {
    const all = []
    for (const end = performance.now() + ms; performance.now() < end; all.push([edge(), still()])) {
      await new Promise(requestAnimationFrame)
      await z(0) // the page is painted only after what watches its sizes has run
    }
    return all
  },
  [low, was] = [edge(), still()]
$('.pick', row(3000)).click()
const came = await watch(500),
  high = edge()
ok('the body opens for the button', Math.abs(high - low - 54) < 1 && innerHeight === Math.ceil(high) && !main.style.clipPath && !main.style.maxHeight, [low, high, innerHeight, main.style.cssText])
ok('little by little', new Set(came.map(([y]) => Math.round(y))).size > 5 && came.every(([y], i) => !i || y >= came[i - 1][0] - 0.1), came.map(([y]) => Math.round(y)))
ok('and nothing above it moves', came.every(([, now]) => now === was), [was, ...new Set(came.map(([, now]) => now))])
$('.pick', row(6379)).click()
ok('for another row it only says something else', (await watch(300)).every(([y, now]) => y === high && now === was) && go().innerText.includes(6379))
$('.pick', row(6379)).click()
const went = await watch(300)
ok('it closes as softly', !$('.act') && new Set(went.map(([y]) => Math.round(y))).size > 4 && went.every(([y, now], i) => now === was && (!i || y <= went[i - 1][0] + 0.1)) && edge() === low, went)
await z(250)
ok('and then the window is as low as before', innerHeight === Math.ceil(low), [innerHeight, low])
// The other way in the middle of it.
$('.pick', row(3000)).click()
await z(110)
const half = edge()
$('.pick', row(3000)).click()
const back = await watch(400)
ok('a press in the middle turns it round from where it is', half > low && half < high && Math.abs(back[0][0] - half) < 12 && edge() === low && !$('.act'), [low, half, high, back.map(([y]) => Math.round(y))])
$('.pick', row(3000)).click()
await z(300)
R.emit('hidden')
await z(20)
ok('nobody waits for it when the screen closes', !$('.act') && !main.style.clipPath)
R.still = true
await open()
$('.pick', row(3000)).click()
await z(30)
ok('or when nothing may move', !!go() && !main.style.clipPath && getComputedStyle($('.acts')).opacity === '1', getComputedStyle($('.acts')).opacity)
R.still = false
