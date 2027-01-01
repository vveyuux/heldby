/** What the palette offers, and which of it Enter may do. */
import type { Entry } from './api.ts'
import { find, spot } from './find.ts'
import { NOBODY } from './format.ts'
import type { Text } from './i18n.svelte.ts'
import { aside, flat, holders, isPort, names, pick, stoppable, tucked } from './pick.ts'
import { th } from './th.ts'
import type { Art } from './tones.ts'

/** The windows that HeldBy opens from here, and the question before it quits. Each is offered once it is there, see Board.svelte. */
const PANES = {
  settings: ['Settings', 'preferences language ภาษา'],
  appearance: ['Appearance', 'color logo สี'],
  help: ['How it works', 'help ช่วย'],
  changes: ["What's new", 'version changelog เวอร์ชัน'],
  update: ['Check for updates', 'version upgrade อัปเดต'],
  home: ['Opening screen', 'home start first เปิด'],
  quit: ['Quit HeldBy', 'exit ออก'],
} as const
export type Pane = keyof typeof PANES

type Do = 'show' | 'stop' | 'start' | 'open' | 'copy' | 'stopAll' | 'theme' | 'rename' | Pane
/** `id` is that of a row, and for `stopAll` and `rename` the group of a project. `port` is the one that `label` names, of the `ports` of the row.
 * `section` is the heading it stands under, and `kind` what that does not say. */
export type Way = { label: string; also: string; section: string; kind: string; art?: Art; port?: number; ports?: number[]; act: { do: Do; id?: string } }

export const isPane = (what: Do): what is Pane => what in PANES

/** Can this still be done to the row? Asked when the list is made, and again right before doing it. */
export function may(what: Do, e: Entry): boolean {
  if (what === 'stop') return stoppable(e)
  if (what === 'start') return e.state === 'Stopped' && e.again === 'Switch' && !e.locked && !e.many.length
  if (what === 'open' || what === 'copy') return e.state === 'Running' && !e.many.length && !tucked(e)
  return true
}

/** What "Stop all" of a project stops. The apps are not one. */
export const stopAllOf = (entries: Entry[], group: string) => (group === 'apps' ? [] : entries.filter((e) => e.group === group && !tucked(e) && stoppable(e)))

const fill = (text: string, values: Record<string, string | number> = {}) => text.replace(/\{(\w+)\}/g, (hole, k) => String(values[k] ?? hole))

export function ways(entries: Entry[], text: (key: Text, values?: Record<string, string | number>) => string): Way[] {
  // As on the map: the projects, work without one, and what stands in the tray.
  const last = (e: Entry) => (tucked(e) ? 3 : aside(e) ? 2 : e.group === 'apps' ? 1 : 0)
  const rows = entries.toSorted((a, b) => last(a) - last(b)).flatMap((e) => [e, ...e.many])
  /** A command is found by its words in both languages, whatever language is on. */
  const way = (act: Way['act'], key: Text, values: Record<string, string | number>, section: string, kind: string, also: string): Way => ({
    act,
    section,
    kind,
    label: text(key, values),
    also: `${fill(key, values)} ${fill(th[key], values)} ${also}`,
  })
  const named = (e: Entry) => e.name || text(NOBODY)
  const about = (e: Entry) =>
    [e.ports, e.many.map((one) => one.ports), e.name, e.project === 'apps' ? '' : e.project, e.group.split(/[\\/:]/).at(-1)!, e.dir, e.cmd, e.face.kind === 'Set' ? e.face.is : '']
      .flat(2)
      .join(' ')
  const shows = rows.map((e): Way => ({ act: { do: 'show', id: e.id }, label: `${e.ports[0]} ${named(e)}`, section: last(e) ? text((['No project', 'Apps', 'Others'] as const)[last(e) - 1]) : e.project, kind: e.many.length ? `×${e.many.length}` : '', also: about(e) }))
  const commands = rows.flatMap((e) =>
    (
      [
        ['stop', 'Stop {name}'],
        ['start', 'Start {name} again'],
        ['open', 'Open {name}'],
        ['copy', 'Copy link to {name}'],
      ] as const
    )
      .filter(([what]) => may(what, e))
      .map(([what, key]) => ({ ...way({ do: what, id: e.id }, key, { name: e.ports[0] }, text('Commands'), named(e), `${ALSO[what] ?? ''} ${about(e)}`), port: e.ports[0], ports: e.ports })),
  )
  const projects = [...new Set(entries.filter((e) => !tucked(e) && e.group !== 'apps').map((e) => e.group))].flatMap((group) => {
    const its = entries.filter((e) => e.group === group && !tucked(e))
    const [{ id, project: name }] = its
    const folder = group.split(/[\\/:]/).at(-1)!
    const stop = stopAllOf(entries, group)
    return [
      { act: { do: 'show' as const, id }, label: name, section: text('Projects'), kind: '', also: folder },
      ...(stop.length > 1
        ? [way({ do: 'stopAll', id: group }, 'Stop all {n} of {name}', { n: stop.length, name }, text('Projects'), stop.map((e) => e.ports[0]).join(', '), `${ALSO.stopAll} ${folder}`)]
        : []),
      way({ do: 'rename', id: group }, 'Rename {name}', { name }, text('Projects'), '', folder),
    ]
  })
  return [
    ...shows,
    ...projects,
    ...commands,
    way({ do: 'theme' }, 'Switch light and dark', {}, 'HeldBy', '', 'theme ธีม สว่าง มืด'),
    ...Object.entries(PANES).map(([pane, [key, also]]) => way({ do: pane as Pane }, key, {}, 'HeldBy', '', also)),
  ]
}

/** The same ways under their headings. `from` is how many stand before them. The section of the best one comes first, so that one stays the first of all. */
export function sections<T extends Way>(found: T[]): { name: string; from: number; ways: T[] }[] {
  const all = new Map<string, T[]>()
  for (const way of found) all.set(way.section, [...(all.get(way.section) ?? []), way])
  let from = 0
  return [...all].map(([name, ways]) => ({ name, ways, from: (from += ways.length) - ways.length }))
}

/** Other words for a command. */
const ALSO: Partial<Record<Do, string>> = { stop: 'ปิด kill', stopAll: 'kill all ปิดทั้ง ปิด ทั้ง หยุดทั้งหมด ปิดทั้งหมด', start: 'เปิดใหม่', open: 'browser เบราว์เซอร์ บราวเซอร์' }

/** What has to be typed, in whole words, before a command that changes something is chosen. */
const WHOLE = {
  stop: [['stop'], ['หยุด'], ['ปิด'], ['kill']],
  stopAll: [
    ...['stop', 'kill', 'หยุด', 'ปิด'].map((verb) => [verb, 'all']),
    ...['หยุด', 'ปิด'].flatMap((verb) => [[`${verb}ทั้ง`], [verb, 'ทั้ง'], [`${verb}ทั้งหมด`], [verb, 'ทั้งหมด']]),
  ],
  start: [['start'], ['เปิดใหม่'], ['เปิด', 'ใหม่']],
}
const split = (q: string) => q.toLowerCase().split(/\s+/).filter(Boolean)
const asked = (what: keyof typeof WHOLE, words: string[]) => WHOLE[what].some((all) => all.every((word) => words.includes(word)))

const THAI_VERBS = ['หยุดทั้งหมด', 'ปิดทั้งหมด', 'หยุดทั้ง', 'ปิดทั้ง', 'เปิดใหม่', 'หยุด', 'ปิด', 'เปิด']

/** Thai is typed without spaces. A word that fits nothing and begins with a verb is the verb and the rest. */
export const spaced = (all: Way[], q: string) =>
  split(q)
    .map((word) => {
      const verb = THAI_VERBS.includes(word) ? undefined : THAI_VERBS.find((verb) => word.startsWith(verb))
      return verb && !find(all, word).length ? `${verb} ${word.slice(verb.length)}` : word
    })
    .join(' ')

/** What a question finds, in the order of the list. Without a whole command word a row stands before what can be done to it. */
export function search<T extends Way>(all: T[], entries: Entry[], q: string): T[] {
  const question = spaced(all, q)
  const words = split(question)
  const command = Object.keys(WHOLE).some((what) => asked(what as keyof typeof WHOLE, words))
  const found = find(all, question, command ? undefined : (way) => +(way.act.do !== 'show'))
  if (words.length !== 1 || !isPort(words[0])) return found.map((way) => naming(way, words))
  // A port alone: the row that holds it comes first, also before a project of that name.
  const held = new Set(holders(entries, +words[0]).map((e) => e.id))
  const holds = ({ act }: Way) => +(act.do === 'show' && held.has(act.id!))
  return found.sort((a, b) => holds(b) - holds(a)).map((way) => naming(way, words))
}

/** A command on a row names the number that was typed when its row holds it, not only the first one. */
function naming<T extends Way>(way: T, words: string[]): T {
  const typed = words.find((word) => way.ports?.some((port) => `${port}` === word))
  return typed ? { ...way, port: +typed, label: way.label.replace(`${way.port}`, typed) } : way
}

/** Every project, as a row that `pick` can weigh. */
const asRows = (entries: Entry[]): Entry[] =>
  [...new Map(entries.filter((e) => !tucked(e) && e.group !== 'apps').map((e) => [e.group, e])).values()].map((e) => ({
    ...e,
    id: e.group,
    name: e.project,
    ports: [],
    dir: '',
    cmd: '',
    face: { kind: 'App' },
    state: 'Running',
    locked: null,
    many: [],
  }))

/** Is this all of its name, of that of its project, or of the folder of that? */
const isName = ({ name, project, group }: Entry, typed: string) => [name, project, group.split(/[\\/:]/).at(-1)!].some((one) => one.toLowerCase() === typed)

/** Which way Enter does without a choice by hand: the first one, or -1 for none. A stop only when there is no doubt. */
export function sure(found: Way[], entries: Entry[], q: string): number {
  if (!found.length) return -1
  const { do: what, id } = found[0].act
  if (what !== 'stop' && what !== 'stopAll' && what !== 'start') return 0
  const question = spaced(found, q)
  const words = split(question)
  // "stop all" with no "Stop all" to be found is not a stop of one program that begins with "all".
  if (!asked(what, words) || (what === 'stop' && asked('stopAll', words))) return -1
  if (what === 'start') return 0
  const verbs = WHOLE[what].flat()
  const numbers = words.filter(isPort)
  const rest = words.filter((word) => !isPort(word) && !verbs.includes(word))
  if (!numbers.length) {
    // The rule of the small screen, among all there is, also what cannot be stopped now.
    const all = what === 'stop' ? flat(entries) : asRows(entries)
    if (pick(all, null, rest.join(' ')).pick !== id) return -1
    // A verb that had no space after it may be the start of a name that is gone, so only a whole name counts then.
    return question === split(q).join(' ') || isName(all.find((e) => e.id === id)!, rest.join(' ')) ? 0 : -1
  }
  const row = flat(entries).find((e) => e.id === id)
  const exact = numbers.every((n) => {
    const by = holders(entries, +n)
    return `${+n}` === n && by.length === 1 && by[0].id === id
  })
  return exact && rest.every((word) => spot(names(row!), word) < 2) ? 0 : -1
}
