// The ports cannot be read: at the start, and later. The mock begins with a look that failed, see `check=unread` there.
await z(1300)
const why = () => (__language === 'th' ? 'เมื่อกี้อ่าน port ไม่ได้ HeldBy จะลองใหม่ทุก 2 วินาที' : "HeldBy couldn't read the ports just now. It tries again every 2 seconds.") + ' netstat did not answer',
  text = () => document.body.innerText.replace(/\s+/g, ' '),
  rows = () => $$('li[data-id]:not([inert])').length
ok('it says why there is nothing', text().includes(why()) && !text().includes(said('Looking at the ports')) && !text().includes(said('No port is open')), text().slice(0, 400))
look('nothing was read')
await shot('nothing')

R.show(R.eight)
await z(700)
ok('a look that works puts the rows there', rows() === 8 && !text().includes(why()), text().slice(0, 400))

R.unread = R.fail('scan', { detail: 'netstat did not answer' })
R.show(R.eight)
await z(700)
ok('an old list says that it is old', rows() === 8 && text().includes(why()) && !!$('.stale [role=alert]'), text().slice(-400))
look('an old list')
await shot('old')

R.unread = null
R.show(R.eight)
await z(700)
ok('until the next look', rows() === 8 && !text().includes(why()) && !$('.stale'), text().slice(-400))
