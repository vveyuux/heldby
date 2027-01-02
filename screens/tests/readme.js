// No check: `pnpm screens readme` takes the pictures of the README. They become docs/*.webp with ffmpeg, or with Pillow.
// The PNGs are in node_modules/.cache/screens. For the dark theme, and the same for the light one:
//   ffmpeg -i readme-board-dark-en-window.png -c:v libwebp -quality 90 window-dark.webp
//   the same for look, with -vf crop=1004:680, and for readme-popover-dark-en-small.png
//   ffmpeg -framerate 25 -i readme-popover-dark-en-stop-%03d.png -c:v libwebp_anim -quality 80 -loop 0 stop-dark.webp
//   With Pillow that one needs minimize_size=True, or it is four times as large.
const take = (name) => webkit.messageHandlers.shot.postMessage([name, []]),
  size = (width, height) => webkit.messageHandlers.size.postMessage([width, height])
calm.remove()
document.head.append(Object.assign(document.createElement('style'), { textContent: 'html,body{background:none!important}' }))
await z(2500)

if (screen === 'board') {
  const apps = [['googlechrome', 9222, 'Chrome'], ['github', 8765, 'GitHub'], ['', 44950, 'Figma'], ['', 7265, 'Raycast'], ['', 6463, 'Notes'], ['', 52190, 'Radio'], ['', 49200, 'Mail']]
  R.show([...R.eight, ...apps.map(([is, port, name]) => R.entry(port, name, { kind: 'App', dev: false, mem: 120e6 + port * 2e3, ...(is && { face: { kind: 'Set', is } }) }))])
  await z(1500)
  // The system rounds this window, and a Mac puts its three buttons there. Neither is in the page.
  $('main').style.borderRadius = '12px'
  $('header').classList.remove('lights')
  await z(500)
  await take('window')
  document.documentElement.dataset.hand = '' // no ring, as after a click
  R.emit('show', 'appearance')
  await z(800)
  // Only the window over it, with its line but without its shadow.
  document.head.append(Object.assign(document.createElement('style'), { textContent: 'main{visibility:hidden}::backdrop{background:none!important}dialog{box-shadow:0 0 0 1px light-dark(#00000024,#ffffff1c)!important}' }))
  await z(200)
  await take('look')
} else {
  const field = $('input'),
    high = $('main').offsetHeight,
    write = (text) => {
      field.value = text
      field.dispatchEvent(new Event('input', { bubbles: true }))
    }
  field.style.caretColor = 'transparent' // it blinks by the clock of the system
  write('3000')
  await z(900)
  await size(376, $('main').offsetHeight)
  await z(300)
  await take('small')
  write('')
  await size(376, high)
  await z(900)

  // From here time goes SLOW times slower, as a picture takes longer than a frame.
  const SLOW = 12,
    clock = performance.now.bind(performance),
    [day, begin] = [Date.now(), clock()],
    [later, frame] = [setTimeout, requestAnimationFrame],
    now = () => begin + (clock() - begin) / SLOW
  performance.now = now
  Date.now = () => Math.round(day + now() - begin)
  window.setTimeout = (f, ms = 0, ...all) => later(f, ms * SLOW, ...all)
  window.requestAnimationFrame = (f) => frame(() => f(now()))
  const drag = () => {
    for (const move of document.getAnimations()) if (move.playbackRate === 1) move.playbackRate = 1 / SLOW
    frame(drag)
  }
  drag()

  let end
  R.answers.stop = () => new Promise((done) => (end = done))
  const steps = [
    [900, () => write('3')],
    [1090, () => write('30')],
    [1260, () => write('300')],
    [1430, () => write('3000')],
    [3100, () => field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))],
    [3600, () => (R.show(R.eight.map((e, i) => (i ? e : { ...e, state: 'Stopped' }))), end())],
  ]
  const start = now()
  for (let n = 0; n < 160; n++) {
    while (now() - start < n * 40) await new Promise((done) => later(done, 2))
    while (steps[0]?.[0] <= n * 40) steps.shift()[1]()
    await take(`stop-${`${n}`.padStart(3, '0')}`)
  }
  ok('the last frame was in time', now() - start < 160 * 40 + 40, now() - start)
}
