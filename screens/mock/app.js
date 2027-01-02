// What Rust would answer. The hash is how many rows: #0, #8 or #80. Every name in here is made up.
;(() => {
  const icons = {
    redis: { s: 'redis', t: 'Redis', h: 'FF4438', b: '<path d="M22.71 13.145c-1.66 2.092-3.452 4.483-7.038 4.483-3.203 0-4.397-2.825-4.48-5.12.701 1.484 2.073 2.685 4.214 2.63 4.117-.133 6.94-3.852 6.94-7.239 0-4.05-3.022-6.972-8.268-6.972-3.752 0-8.4 1.428-11.455 3.685C2.59 6.937 3.885 9.958 4.35 9.626c2.648-1.904 4.748-3.13 6.784-3.744C8.12 9.244.886 17.05 0 18.425c.1 1.261 1.66 4.648 2.424 4.648.232 0 .431-.133.664-.365a100.49 100.49 0 0 0 5.54-6.765c.222 3.104 1.748 6.898 6.014 6.898 3.819 0 7.604-2.756 9.33-8.965.2-.764-.73-1.361-1.261-.73zm-4.349-5.013c0 1.959-1.926 2.922-3.685 2.922-.941 0-1.664-.247-2.235-.568 1.051-1.592 2.092-3.225 3.21-4.973 1.972.334 2.71 1.43 2.71 2.619z"/>', v: 24 },
    nextdotjs: { s: 'nextdotjs', t: 'Next.js', h: '000000', b: '<path d="M18.665 21.978C16.758 23.255 14.465 24 12 24 5.377 24 0 18.623 0 12S5.377 0 12 0s12 5.377 12 12c0 3.583-1.574 6.801-4.067 9.001L9.219 7.2H7.2v9.596h1.615V9.251l9.85 12.727Zm-3.332-8.533 1.6 2.061V7.2h-1.6v6.245Z"/>', v: 24 },
    react: { s: 'react', t: 'React', h: '61DAFB', b: '<path d="M14.23 12.004a2.236 2.236 0 0 1-2.235 2.236 2.236 2.236 0 0 1-2.236-2.236 2.236 2.236 0 0 1 2.235-2.236 2.236 2.236 0 0 1 2.236 2.236zm2.648-10.69c-1.346 0-3.107.96-4.888 2.622-1.78-1.653-3.542-2.602-4.887-2.602-.41 0-.783.093-1.106.278-1.375.793-1.683 3.264-.973 6.365C1.98 8.917 0 10.42 0 12.004c0 1.59 1.99 3.097 5.043 4.03-.704 3.113-.39 5.588.988 6.38.32.187.69.275 1.102.275 1.345 0 3.107-.96 4.888-2.624 1.78 1.654 3.542 2.603 4.887 2.603.41 0 .783-.09 1.106-.275 1.374-.792 1.683-3.263.973-6.365C22.02 15.096 24 13.59 24 12.004c0-1.59-1.99-3.097-5.043-4.032.704-3.11.39-5.587-.988-6.38-.318-.184-.688-.277-1.092-.278zm-.005 1.09v.006c.225 0 .406.044.558.127.666.382.955 1.835.73 3.704-.054.46-.142.945-.25 1.44-.96-.236-2.006-.417-3.107-.534-.66-.905-1.345-1.727-2.035-2.447 1.592-1.48 3.087-2.292 4.105-2.295zm-9.77.02c1.012 0 2.514.808 4.11 2.28-.686.72-1.37 1.537-2.02 2.442-1.107.117-2.154.298-3.113.538-.112-.49-.195-.964-.254-1.42-.23-1.868.054-3.32.714-3.707.19-.09.4-.127.563-.132zm4.882 3.05c.455.468.91.992 1.36 1.564-.44-.02-.89-.034-1.345-.034-.46 0-.915.01-1.36.034.44-.572.895-1.096 1.345-1.565zM12 8.1c.74 0 1.477.034 2.202.093.406.582.802 1.203 1.183 1.86.372.64.71 1.29 1.018 1.946-.308.655-.646 1.31-1.013 1.95-.38.66-.773 1.288-1.18 1.87-.728.063-1.466.098-2.21.098-.74 0-1.477-.035-2.202-.093-.406-.582-.802-1.204-1.183-1.86-.372-.64-.71-1.29-1.018-1.946.303-.657.646-1.313 1.013-1.954.38-.66.773-1.286 1.18-1.868.728-.064 1.466-.098 2.21-.098zm-3.635.254c-.24.377-.48.763-.704 1.16-.225.39-.435.782-.635 1.174-.265-.656-.49-1.31-.676-1.947.64-.15 1.315-.283 2.015-.386zm7.26 0c.695.103 1.365.23 2.006.387-.18.632-.405 1.282-.66 1.933-.2-.39-.41-.783-.64-1.174-.225-.392-.465-.774-.705-1.146zm3.063.675c.484.15.944.317 1.375.498 1.732.74 2.852 1.708 2.852 2.476-.005.768-1.125 1.74-2.857 2.475-.42.18-.88.342-1.355.493-.28-.958-.646-1.956-1.1-2.98.45-1.017.81-2.01 1.085-2.964zm-13.395.004c.278.96.645 1.957 1.1 2.98-.45 1.017-.812 2.01-1.086 2.964-.484-.15-.944-.318-1.37-.5-1.732-.737-2.852-1.706-2.852-2.474 0-.768 1.12-1.742 2.852-2.476.42-.18.88-.342 1.356-.494zm11.678 4.28c.265.657.49 1.312.676 1.948-.64.157-1.316.29-2.016.39.24-.375.48-.762.705-1.158.225-.39.435-.788.636-1.18zm-9.945.02c.2.392.41.783.64 1.175.23.39.465.772.705 1.143-.695-.102-1.365-.23-2.006-.386.18-.63.406-1.282.66-1.933zM17.92 16.32c.112.493.2.968.254 1.423.23 1.868-.054 3.32-.714 3.708-.147.09-.338.128-.563.128-1.012 0-2.514-.807-4.11-2.28.686-.72 1.37-1.536 2.02-2.44 1.107-.118 2.154-.3 3.113-.54zm-11.83.01c.96.234 2.006.415 3.107.532.66.905 1.345 1.727 2.035 2.446-1.595 1.483-3.092 2.295-4.11 2.295-.22-.005-.406-.05-.553-.132-.666-.38-.955-1.834-.73-3.703.054-.46.142-.944.25-1.438zm4.56.64c.44.02.89.034 1.345.034.46 0 .915-.01 1.36-.034-.44.572-.895 1.095-1.345 1.565-.455-.47-.91-.993-1.36-1.565z"/>', v: 24 },
    vuejs: { s: 'vuejs', t: 'Vue.js', h: '41B883', b: '<path d="m0 0l128 220.8L256 0h-51.2L128 132.48L50.56 0z"/><path opacity=".45" d="M50.56 0L128 133.12L204.8 0h-47.36L128 51.2L97.92 0z"/>', v: [256, 221] },
  }
  const picture = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128"><rect x="8" y="8" width="112" height="112" rx="26" fill="#2b6ff3"/><circle cx="64" cy="64" r="30" fill="#ffd23c"/><path d="M64 34a30 30 0 0 1 0 60z" fill="#f2553d"/></svg>')}`

  const now = Math.floor(Date.now() / 1000)
  const minute = 60
  const hour = 3600
  const day = 86400
  /** One row, as `Entry` in src/api.ts. */
  const entry = (port, name, o = {}) => ({
    id: `${port}:${now}`,
    ports: [port],
    name,
    group: 'apps',
    project: 'apps',
    kind: 'Project',
    face: { kind: 'Letter', is: name[0].toUpperCase() },
    cmd: 'node server.js',
    dir: `/Users/ann/code/${o.project && o.project !== name ? `${o.project}/` : ''}${name}`,
    started: now - 18 * minute,
    mem: 96e6,
    old: false,
    dev: true,
    db: false,
    locked: null,
    state: 'Running',
    again: 'Switch',
    fail: null,
    keeper: null,
    rest: null,
    cancel: false,
    many: [],
    ...o,
  })
  /** What Rust sends for a port when it cannot read whose it is. */
  const nobody = (port) =>
    entry(port, '?', { id: `port:${port}`, name: '', kind: 'Unknown', cmd: '', dir: '', started: 0, mem: null, dev: false, locked: 'other_user', again: 'No' })
  const fail = (code, o = {}) => ({ code, detail: '', ports: [], also: [], ask: 'no', more: [], ...o })
  const of = (project) => ({ group: `/Users/ann/code/${project}`, project })
  const set = (is) => ({ face: { kind: 'Set', is } })

  const eight = [
    entry(3000, 'shop-web', { ...of('shop'), ...set('nextdotjs'), cmd: 'next dev', mem: 412e6 }),
    entry(5432, 'shop-db', { ...of('shop'), id: 'docker:db', cmd: 'postgres:17', db: true, dev: false, started: now - 5 * hour, mem: 190e6 }),
    entry(6379, 'shop-cache', { ...of('shop'), ...set('redis'), id: 'docker:cache', cmd: 'redis:8', db: true, dev: false, started: now - 5 * hour, mem: 38e6 }),
    entry(8080, 'shop-api', { ...of('shop'), ports: [8080, 8443], cmd: 'dotnet run', started: now - 3 * hour, mem: 290e6 }),
    entry(4173, 'my-blog', { ...of('blog'), started: now - 2 * day, mem: 180e6, old: true }),
    entry(4175, 'my-blog', { ...of('blog'), started: now - day, mem: 96e6, old: true }),
    entry(5173, 'landing', { ...of('landing'), ...set('vuejs'), cmd: 'vite', started: now - 4 * minute, mem: 168e6 }),
    entry(52154, 'Claude Code', { kind: 'App', face: { kind: 'App' }, cmd: 'claude', dev: false, started: now - 3 * hour, mem: 84e6 }),
  ]
  const words = ['admin', 'billing', 'checkout', 'docs', 'email', 'feature-flags', 'gateway', 'images']
  const many = Array.from({ length: 80 }, (_, i) => {
    const name = i === 3 ? 'a-service-with-a-name-that-is-as-long-as-a-name-can-ever-be-1' : `${words[i % 8]}-${1 + Math.floor(i / 8)}`
    return entry(i % 9 ? 3100 + i : 61000 + i, name, {
      ...(i < 70 ? of(['shop', 'blog', 'landing', 'mail', 'wiki', 'radio'][Math.floor(i / 12)]) : { kind: 'App' }),
      ...(i % 5 ? {} : set('react')),
      ports: i % 9 ? [3100 + i] : [61000 + i, 62000 + i],
      started: now - (1 + i * i) * 97,
      mem: i % 11 ? (4 + i) * 3.3e6 : i ? null : 14.44e9,
      old: (1 + i * i) * 97 > day,
      state: i % 7 === 6 ? 'Stopped' : 'Running',
    })
  })

  /** How high the page wants its window. As in Rust, it gets that or as much as is free, with a gap of 8 above and below. */
  let wish = 0
  const resize = async () => {
    if (__rust.room) await webkit.messageHandlers.size.postMessage(Math.min(wish, __rust.room - 16))
  }
  const calls = []
  const heard = {}
  const functions = {}
  let count = 0
  let entries = { 0: [], 8: eight, 80: many }[location.hash.slice(1)] ?? eight
  /** Ports that no row holds, as those of the system. */
  let others = [22]
  const held = () => entries.flatMap((e) => (e.many.length ? e.many : e)).filter((e) => e.state !== 'Stopped')
  const snapshot = (at = Date.now()) => ({ entries, taken: [...others, ...held().flatMap((e) => e.ports)], docker: 'ready', restartable: entries.filter((e) => e.state === 'Stopped').length, at, fail: __rust.unread, reading: __rust.reading ?? false })
  let settings = { language: null, shortcut: 'Ctrl+Alt+P', autostart: false, sound: true, theme: null, tint: 'Ember', logo: 'Loose night', icon: location.search.includes('check=settings') ? 'Lift night Rose' : 'Loose night Ember' }
  // For that check it is a first start, or in Thai the first one after 0.1.0.
  if (!location.search.includes('check=board-opening')) localStorage.setItem('met', __version)
  else if (__language === 'th') localStorage.setItem('met', 'yes')
  if (location.search.includes('check=palette')) localStorage.setItem('version', '0.0.9')
  if (location.search.includes('check=hand')) Storage.prototype.getItem = () => { throw Error('not allowed') }
  let update = { able: true, ready: '', installed: '', later: false, busy: false, fail: null, more: false }
  // On the small screen an event comes first, and then an answer that was read before it.
  const late = location.search.includes('popover')
  /** The first look at the ports failed. */
  const unread = location.search.includes('check=unread')
  const answers = {
    'plugin:event|listen': ({ event, handler }) => {
      ;(heard[event] ??= []).push(functions[handler])
      if (late && !unread && event === 'ports') setTimeout(() => emit('ports', structuredClone(snapshot())))
      // The last one that the small screen listens to. Then it opens.
      if (late && event === 'hidden') setTimeout(() => emit('shown', Date.now()))
    },
    snapshot: () => (unread ? Promise.reject(fail('scan', { detail: 'netstat did not answer' })) : late ? new Promise((done) => setTimeout(done, 300, { ...snapshot(), entries: [entry(9999, 'late')] })) : snapshot()),
    settings: () => settings,
    set_settings: ({ change }) => ((settings = { ...settings, ...change }), emit('settings', structuredClone(settings)), settings),
    set_icon: ({ shows }) => answers.set_settings({ change: { icon: shows } }),
    keys: () => ({ works: true, command: null }),
    fit: ({ height }) => ((wish = height), resize()),
    icon: ({ slug }) => icons[slug] ?? __icons[slug] ?? null,
    app_icon: () => picture,
    credits: () => window.__credits,
    updates: () => update,
    find_update: () => null,
    put_off_update: () => __rust.update({ later: true, fail: null, more: false }),
    line: ({ id }) => ({ text: 'npm run dev', whole: !entries.find((e) => e.id === id)?.cmd.includes('cut') }),
  }
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} }
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'popover' }, currentWebview: { label: 'popover' } },
    transformCallback: (f) => ((functions[++count] = f), count),
    invoke: async (cmd, args) => {
      calls.push([cmd, args])
      return structuredClone((await answers[cmd]?.(args)) ?? null)
    },
  }
  const emit = (event, payload) => heard[event]?.forEach((f) => f({ event, payload }))
  window.__rust = {
    calls,
    /** A check can put its own answer here, also a promise. */
    answers,
    entry,
    nobody,
    fail,
    of,
    eight,
    many,
    emit,
    /** Why the last looks failed. */
    unread: null,
    sounds: 0,
    /** How high every one of them began, in Hz. */
    tones: [],
    asleep: false,
    still: false,
    /** Is it dark, whatever the computer says? */
    night: undefined,
    /** How much of the screen is free. Without it the window stays as it is. */
    room: 0,
    resize,
    /** How many ms later than they should the frames come. */
    pace: 0,
    /** The computer has no sound. */
    silent: false,
    frames: () => frames,
    /** What Rust tells both screens about a new version. */
    update(change) {
      update = { ...update, ...change }
      emit('update', structuredClone(update))
    },
    /** The next look at the ports finds these. */
    show(next, at, taken = [22]) {
      entries = next
      others = taken
      emit('ports', structuredClone(snapshot(at)))
    },
  }

  // What stands on the screen before the first answer.
  new MutationObserver((_, watch) => {
    const main = document.querySelector('main')
    if (!main) return
    __rust.first = main.innerText
    watch.disconnect()
  }).observe(document, { childList: true, subtree: true })

  // Nothing is heard, only counted.
  const part = () => {
    if (__rust.silent) throw Error('no sound')
    return { connect: (to) => to, start: () => __rust.sounds++, stop() {}, frequency: { ...ramp, setValueAtTime: (pitch) => __rust.tones.push(pitch) }, gain: ramp }
  }
  const ramp = { setValueAtTime() {}, linearRampToValueAtTime() {}, exponentialRampToValueAtTime() {} }
  window.AudioContext = class {
    currentTime = 0
    createOscillator = part
    createGain = part
    resume = async () => {}
    suspend = async () => {}
  }
  // This window never has the focus, and the computer may move or not.
  document.hasFocus = () => !__rust.asleep
  const match = window.matchMedia.bind(window)
  const said = (get) => Object.defineProperty(new EventTarget(), 'matches', { get })
  const still = said(() => __rust.still)
  const night = said(() => __rust.night ?? match('(prefers-color-scheme: dark)').matches)
  window.matchMedia = (query) => (query.includes('reduced-motion') ? still : query.includes('color-scheme') ? night : match(query))
  let frames = 0
  const frame = window.requestAnimationFrame.bind(window)
  window.requestAnimationFrame = (f) => (frames++, __rust.pace ? setTimeout(() => frame(f), __rust.pace) : frame(f))
  Object.defineProperty(navigator, 'language', { value: __language })
  Object.defineProperty(navigator, 'clipboard', {
    value: {
      async write([item]) {
        if (window.__nocopy) throw Error('not allowed')
        window.__copied = await (await item.getType('text/plain')).text()
      },
    },
  })
})()
