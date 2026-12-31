import { getCurrentWindow } from '@tauri-apps/api/window'
import { onSettings, setIcon, setSettings, settings, speak, type Fail, type Settings } from './api.ts'
import { language, own } from './i18n.svelte.ts'
import { MAC, spoken } from './keys.ts'
import { mark, svg } from './logo.ts'
import { look, spread } from './look.svelte.ts'
import { sound } from './sound.ts'

/** As it is on the screen: a change shows at once, and goes back when Rust says no. */
export const chosen = $state<Settings>({ language: null, shortcut: '', autostart: false, sound: true, theme: null, tint: look.tint, logo: 'Loose night', icon: '' })
/** What could not be changed, and why. */
export const trouble = $state({ now: null as { at: keyof Settings; fail: Fail } | null })

/** What Rust has. */
let saved: Settings = { ...chosen }
/** Changes that Rust did not answer yet. They go one after another. */
let waiting = 0
let last: Promise<unknown> = Promise.resolve()

/** The frame of the window, and what the system draws in it. */
const frame = (theme: Settings['theme']) => getCurrentWindow().setTheme(theme).catch(() => {})

function show(next: Partial<Settings>) {
  const before = chosen.theme
  Object.assign(chosen, next)
  look.theme = chosen.theme
  look.tint = chosen.tint
  language.now = chosen.language ?? own
  sound.on = chosen.sound
  if (chosen.theme !== before) void frame(chosen.theme)
}

/** One change. The new colours spread from the control that was pressed. */
export async function put<K extends keyof Settings>(key: K, value: Settings[K], from?: Element) {
  trouble.now = null
  waiting++
  // First the frame, as only that knows how the computer is. The page still has its own theme then.
  if (key === 'theme' && !value) await frame(null)
  const change = () => show({ [key]: value })
  if (from) await spread(change, from)
  else change()
  const sent = last.then(() => setSettings({ [key]: value }))
  last = sent.catch(() => {})
  try {
    saved = await sent
    if (key === 'logo' || key === 'tint') paint()
  } catch (fail) {
    trouble.now = { at: key, fail: said(fail) }
  }
  if (!--waiting) show(saved)
}

/** What went wrong, also when it never got to Rust. */
function said(fail: unknown, other = 'broken'): Fail {
  const { code = other, detail = '', more = [] } = fail as Partial<Fail>
  return { ...(fail as Fail), code, detail: code === 'shortcut_taken' ? spoken(detail, MAC) : detail, more }
}

let timer: ReturnType<typeof setTimeout> | undefined
/** The Dock takes a moment for a new icon and all else waits for it, so it gets only the last one. */
function paint() {
  clearTimeout(timer)
  timer = setTimeout(async () => {
    const [logo, plate] = chosen.logo.split(' ')
    const shows = face()
    try {
      // Grey, to be seen on a light and on a dark taskbar. A Mac picks its own colour.
      const small = mark(logo).replace('<svg', '<svg color="#808080"')
      // As much room around it as other icons have.
      saved = await setIcon(await png(svg(logo, plate, chosen.tint), 512, 50), await png(small, 36), shows)
    } catch (fail) {
      const old = saved.icon.split(' ').slice(0, 2).join(' ')
      if (old && chosen.logo !== old) await put('logo', old)
      trouble.now = { at: 'logo', fail: said(fail, 'icon') }
    }
  }, 500)
}

const face = () => `${chosen.logo} ${chosen.tint}`

/** HeldBy can quit before a chosen logo is in the Dock. One window does this at the start. */
export function mend() {
  if (saved.icon !== face()) paint()
}

async function png(picture: string, size: number, room = 0) {
  const image = new Image()
  image.src = `data:image/svg+xml,${encodeURIComponent(picture)}`
  await image.decode()
  const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size })
  canvas.getContext('2d')!.drawImage(image, room, room, size - 2 * room, size - 2 * room)
  const file = await new Promise<Blob | null>((done) => canvas.toBlob(done))
  return [...new Uint8Array(await file!.arrayBuffer())]
}

/** Before anything is on the screen, so that nothing changes its look while it opens. */
export async function begin() {
  await onSettings((next) => {
    saved = next
    if (!waiting) show(next)
  })
  show((saved = await settings()))
  $effect.root(() => {
    $effect(() => void speak(language.now).catch(() => {}))
  })
}
