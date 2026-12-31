/** What the palette offers, and which of it Enter may do. */
import type { Entry } from './api.ts'
import { spot } from './find.ts'
import type { Text } from './i18n.svelte.ts'
import { flat, holders, isPort, names, stoppable, tucked } from './pick.ts'
import { th } from './th.ts'
import type { Art } from './tones.ts'

/** The windows that HeldBy opens from here. Each is offered once it is there, see Board.svelte. */
const PANES = {
  settings: ['Settings', 'preferences language ภาษา'],
  appearance: ['Appearance', 'color logo สี'],
  help: ['How it works', 'help ช่วย'],
  changes: ["What's new", 'version changelog เวอร์ชัน'],
  update: ['Check for updates', 'version upgrade อัปเดต'],
} as const
export type Pane = keyof typeof PANES

type Do = 'show' | 'stop' | 'start' | 'open' | 'copy' | 'stopAll' | 'theme' | 'rename' | Pane
/** `id` is that of a row, and for `stopAll` and `rename` the group of a project. */
export type Way = { label: string; also: string; kind: string; art?: Art; act: { do: Do; id?: string } }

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
  const rows = entries.flatMap((e) => [e, ...e.many])
  /** A command is found by its words in both languages, whatever language is on. */
  const way = (act: Way['act'], key: Text, values: Record<string, string | number>, kind: string, also: string): Way => ({
    act,
    kind,
    label: text(key, values),
    also: `${fill(key, values)} ${fill(th[key], values)} ${also}`,
  })
  const named = (e: Entry) => e.name || text('Unknown owner')
  const about = (e: Entry) =>
    [e.ports, e.many.map((one) => one.ports), e.name, e.project === 'apps' ? '' : e.project, e.group.split(/[\\/:]/).at(-1)!, e.dir, e.cmd, e.face.kind === 'Set' ? e.face.is : '']
      .flat(2)
      .join(' ')
  const shows = rows.map((e): Way => ({ act: { do: 'show', id: e.id }, label: `${e.ports[0]} ${named(e)}`, kind: e.group === 'apps' ? text('Apps') : e.project, also: about(e) }))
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
      .map(([what, key]) => way({ do: what, id: e.id }, key, { name: e.ports[0] }, named(e), about(e))),
  )
  const projects = [...new Set(entries.filter((e) => !tucked(e) && e.group !== 'apps').map((e) => e.group))].flatMap((group) => {
    const its = entries.filter((e) => e.group === group && !tucked(e))
    const [{ id, project: name }] = its
    const folder = group.split(/[\\/:]/).at(-1)!
    const stop = stopAllOf(entries, group)
    return [
      { act: { do: 'show' as const, id }, label: name, kind: text('Project'), also: folder },
      ...(stop.length > 1
        ? [way({ do: 'stopAll', id: group }, 'Stop all {n} of {name}', { n: stop.length, name }, stop.map((e) => e.ports[0]).join(', '), folder)]
        : []),
      way({ do: 'rename', id: group }, 'Rename {name}', { name }, text('Project'), folder),
    ]
  })
  return [
    ...shows,
    ...projects,
    ...commands,
    way({ do: 'theme' }, 'Switch light and dark', {}, 'HeldBy', 'theme ธีม สว่าง มืด'),
    ...Object.entries(PANES).map(([pane, [key, also]]) => way({ do: pane as Pane }, key, {}, 'HeldBy', also)),
  ]
}

/** The words of a stop, which name nothing. */
const VERB = { stop: 'stop หยุด', stopAll: 'stop all หยุด ทั้ง หยุดทั้ง' }

/** Which way Enter does without a choice by hand: the first one, or -1 for none. A stop only when there is no doubt. */
export function sure(found: Way[], entries: Entry[], q: string): number {
  if (!found.length) return -1
  const { do: what, id } = found[0].act
  if (what !== 'stop' && what !== 'stopAll') return 0
  const words = q.toLowerCase().split(/\s+/).filter(Boolean)
  const numbers = words.filter(isPort)
  const rest = words.filter((word) => !isPort(word) && spot(VERB[what], word) > 1)
  if (!numbers.length && !rest.length) return -1
  const row = flat(entries).find((e) => (what === 'stop' ? e.id === id : e.group === id))
  if (!row || !rest.every((word) => spot(names(row), word) < 2)) return -1
  if (!numbers.length) return found.filter(({ act }) => act.do === 'stop' || act.do === 'stopAll').length === 1 ? 0 : -1
  const exact = numbers.every((n) => {
    const by = holders(entries, +n)
    return `${+n}` === n && by.length === 1 && by[0].id === id
  })
  return exact ? 0 : -1
}
