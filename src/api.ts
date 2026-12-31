import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { Language } from './i18n.svelte.ts'
import type { Icon } from './tones.ts'

export type { Icon }
/** What the user has agreed to: nothing yet, a warning, or to force it. */
export type Yes = 'no' | 'warned' | 'force'
export type Fail = { code: string; detail: string; ports: number[]; also: string[]; ask: Yes; more: Fail[] }
/** What a stopped row took with it or left behind, and the command that opens all of it in `dir`. */
export type Rest = { gone: string[]; still: string[]; line: string; whole: boolean; dir: string }
export type Face = { kind: 'Set'; is: string } | { kind: 'App' } | { kind: 'Letter'; is: string }
export type Entry = {
  id: string
  ports: number[]
  name: string
  /** The path of the project, `compose:<project>` or `apps`. It never changes, `project` is the name to show. */
  group: string
  project: string
  kind: 'Project' | 'App' | 'System' | 'Unknown'
  face: Face
  cmd: string
  dir: string
  /** In seconds since 1970. */
  started: number
  /** In bytes. */
  mem: number | null
  old: boolean
  dev: boolean
  db: boolean
  locked: 'docker' | 'group' | 'system' | 'airplay' | 'other_user' | 'wsl' | 'windows' | null
  state: 'Running' | 'Starting' | 'Stopping' | 'Stopped'
  again: 'Switch' | 'Copy' | 'No'
  fail: Fail | null
  keeper: string | null
  rest: Rest | null
  cancel: boolean
  many: Entry[]
}
/** `at` is when the look at the ports began, on the clock of `onShown`. */
export type Snapshot = { entries: Entry[]; taken: number[]; docker: 'missing' | 'off' | 'slow' | 'ready'; restartable: number; at: number }
export type Credit = { title: string; license: string; source: string; url: string | null; notice: string | null }
/** Null is as on the computer. `logo` is the shape and its plate. `icon` is the logo and the tint that the icon of the app shows now. */
export type Settings = { language: Language | null; shortcut: string; autostart: boolean; sound: boolean; theme: 'light' | 'dark' | null; tint: string; logo: string; icon: string }

// What fails rejects with a `Fail`.
export const snapshot = () => invoke<Snapshot>('snapshot')
export const stop = (id: string, yes: Yes = 'no') => invoke<void>('stop', { id, yes })
export const stopMany = (ids: string[]) => invoke<void>('stop_many', { ids })
export const start = (id: string) => invoke<void>('start', { id })
export const cancel = (id: string, yes: Yes = 'no') => invoke<void>('cancel', { id, yes })
export const rename = (group: string, name: string | null) => invoke<void>('rename', { group, name })
export const stopKeeper = (id: string) => invoke<void>('stop_keeper', { id })
export const line = (id: string) => invoke<{ text: string; whole: boolean }>('line', { id })
export const icon = (slug: string) => invoke<Icon | null>('icon', { slug })
export const appIcon = (id: string) => invoke<string | null>('app_icon', { id })
export const credits = () => invoke<Credit[]>('credits')
export const settings = () => invoke<Settings>('settings')
/** Only what changes. All of it comes back. */
export const setSettings = (change: Partial<Settings>) => invoke<Settings>('set_settings', { change })
/** Do the keys open the small screen? `command` is what the system can run instead, where an app gets no keys. */
export const keys = () => invoke<{ works: boolean; command: string | null }>('keys')
/** The language that is on the screen, for the menus. */
export const speak = (language: Language) => invoke<void>('speak', { language })
/** Both are PNG files, 512 and 36 pixels wide and high. `shows` is the logo and the tint in them. */
export const setIcon = (app: number[], tray: number[], shows: string) => invoke<Settings>('set_icon', { app, tray, shows })
/** Makes the small window as high as what is in it. */
export const fit = (height: number) => invoke<void>('fit', { height })
export const hide = () => invoke<void>('hide')
export const openBoard = (show?: 'help' | 'changes' | 'settings' | 'quit') => invoke<void>('open_board', { show })
export const quit = () => invoke<void>('quit')
export const onPorts = (f: (s: Snapshot) => void) => getCurrentWindow().listen<Snapshot>('ports', (e) => f(e.payload))
export const onShown = (f: (at: number) => void) => getCurrentWindow().listen<number>('shown', (e) => f(e.payload))
export const onHidden = (f: () => void) => getCurrentWindow().listen('hidden', f)
export const onSettings = (f: (s: Settings) => void) => getCurrentWindow().listen<Settings>('settings', (e) => f(e.payload))
/** What the big window should show, from `openBoard`. */
export const onShow = (f: (what: 'help' | 'changes' | 'settings' | 'quit') => void) => getCurrentWindow().listen<Parameters<typeof f>[0]>('show', (e) => f(e.payload))
/** Only after the page listens. The first start then opens the small screen. */
export const ready = () => invoke<void>('ready')
