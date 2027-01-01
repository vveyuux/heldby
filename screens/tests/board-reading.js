// Docker tells the memory of its containers a second or two after all else. Until then the map is not empty, and says no number that is wrong.
const two = [1025, 5434].map((port, i) => entry(port, `box-${i}`, { kind: 'App', dev: false, id: `docker:${port}`, mem: null, cmd: 'box:1' })),
  known = two.map((e, i) => ({ ...e, mem: [110e6, 26e6][i] })),
  /** How much is drawn in the left half of the bands. */
  drawn = () => ink(220, middle($('.map')) - 60, 180, 120)
await z(1300)
R.reading = true
await put(two)
await z(1100)
click(pick(1025))
await z(700)
ok('no number is no zero', total() === `–– ${said('reading')}`, total())
ok('nor is it "not known"', detail.innerText.includes(said('reading')) && !detail.innerText.includes(said('not known')), detail.innerText)
ok('bands flow already', drawn() > 0.005, drawn())
look('reading')
await shot('reading')
await put([...two, web])
await z(900)
ok('what is known is told', total() === '412 MB', total())
await shot('some')
R.reading = false
await put(known)
await z(1500)
ok('then it is there', total() === '136 MB' && drawn() > 0.01 && detail.innerText.includes('110 MB'), [total(), detail.innerText])
await shot('read')
await put(two)
ok('one that Docker never tells is not known', total() === '0 MB' && detail.innerText.includes(said('not known')), [total(), detail.innerText])
R.reading = true
await put([])
ok('and nobody says that there is no port before Docker was heard', $('.none').innerText === said('Looking at the ports'), $('.none')?.innerText)
