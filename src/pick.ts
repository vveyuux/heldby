import type { Entry } from './api.ts'
import { find, spot } from './find.ts'
import { team } from './format.ts'

/** Only digits: then it is a port and nothing else. */
export const isPort = (q: string) => /^\d+$/.test(q)

/** The programs themselves, those of a folded row instead of the row. */
export const flat = (entries: Entry[]) => entries.flatMap((e) => (e.many.length ? e.many : e))

/** Can one press stop this row? */
export const stoppable = (e: Entry) => e.state === 'Running' && !e.locked && !e.many.length

/** What belongs to the system, or to nobody known, is at the end of the tray. */
export const tucked = (e: Entry) => e.kind === 'System' || e.kind === 'Unknown'

/** An app that only happens to hold a port. Containers, databases and dev servers outside of a project are work, so they are none. */
export const aside = (e: Entry) => e.kind === 'App' && !e.id.startsWith('docker:') && !e.dev && !e.db

/** Where it stands, in both windows and in a search: the projects, containers without one, other work without one, and the two parts of the tray. */
export const rank = (e: Entry) => (tucked(e) ? 4 : aside(e) ? 3 : team(e) === 'docker' ? 1 : e.group === 'apps' ? 2 : 0)

/** What has a row of its own, and what is only a cartridge in the tray: apps, and after them what nobody has to stop.
 * One that has something to read or to press gets a row as well, after the work. It stays in the tray, where somebody saw it last. `picked` is the chosen one, as a folded row can be opened then, and it stays until it is closed: `opened` says which are open. With `each` the chosen one always gets a row. */
export function shelve(entries: Entry[], picked: string | null, opened: Record<string, boolean> = {}, each = false): { rows: Entry[]; apps: Entry[]; rest: Entry[] } {
  const tells = (e: Entry): boolean =>
    (each && e.id === picked) || !!e.fail || !!e.rest?.gone.length || !!e.rest?.still.length || (e.state === 'Stopped' && e.again !== 'Switch') || e.many.some((one) => one.id === picked || tells(one)) || (e.many.length > 0 && (e.id === picked || !!opened[e.id]))
  const out = entries.filter((e) => !(aside(e) || tucked(e)) || tells(e))
  return { rows: out.toSorted((a, b) => rank(a) - rank(b)), apps: entries.filter(aside), rest: entries.filter(tucked) }
}

/** How many ports these hold, each one counted once. */
export const held = (entries: Entry[]) => new Set(flat(entries).flatMap((e) => (e.state === 'Stopped' ? [] : e.ports))).size

/** Every row that holds this port now. */
export const holders = (entries: Entry[], port: number) => flat(entries).filter((e) => e.state !== 'Stopped' && e.ports.includes(port))

/** What a row is called: its name, its project, and the folder of that. */
export const names = ({ name, project, group }: Entry) => (group === 'apps' ? name : `${name} ${project} ${group.split(/[\\/:]/).at(-1)}`).toLowerCase()

/** What the question finds, which port is free, and which row Enter may stop: only when there is no doubt. `taken` is null until it is known. */
export function pick(entries: Entry[], taken: number[] | null, q: string): { hits: Entry[]; free: number | null; pick: string | null } {
  if (!q) return { hits: entries, free: null, pick: null }
  const sure = (rows: Entry[]) => (rows.length === 1 && stoppable(rows[0]) ? rows[0].id : null)
  if (isPort(q)) {
    const port = +q
    const exact = holders(entries, port)
    const ports = (e: Entry) => [e, ...e.many].flatMap((one) => one.ports)
    const hits = entries
      .filter((e) => ports(e).some((p) => `${p}`.startsWith(q)))
      .sort((a, b) => +ports(b).includes(port) - +ports(a).includes(port))
    const real = `${port}` === q && port > 0 && port < 65536
    // A short number that others begin with is most likely not finished.
    const free = real && taken && !taken.includes(port) && !exact.length && (q.length > 3 || !hits.length)
    return { hits, free: free ? port : null, pick: real ? sure(exact) : null }
  }
  const all = entries.map((e) => ({
    e,
    label: e.name,
    also: [e.ports, e.many.map((one) => one.ports), e.project, e.group, e.dir, e.cmd, e.face.kind === 'Set' ? e.face.is : ''].flat(2).join(' '),
  }))
  const hits = find(all, q).map(({ e }) => e)
  const words = q.toLowerCase().split(/\s+/).filter(Boolean)
  return { hits, free: null, pick: hits.length && words.every((word) => spot(names(hits[0]), word) < 2) ? sure(hits) : null }
}

/** The row that is chosen after a change. Only typing chooses one by itself. */
export function next(q: string, before: string | null, entries: Entry[], typed: boolean): string | null {
  if (typed) return pick(entries, null, q).pick
  return entries.some((e) => e.id === before || e.many.some((one) => one.id === before)) ? before : null
}

/** The keys of 1 to 9 and 0 when the keyboard is Thai. */
const THAI = '0ๅ/-ภถุึคต'

/** What was meant by a number typed on a Thai keyboard. `known`: a row was found with the text as it is. */
export function digits(q: string, known: boolean): string {
  const all = [...q.replaceAll('จ', '0')].map((c) => (/\d/.test(c) ? c : THAI.indexOf(c)))
  return known || all.includes(-1) ? q : all.join('')
}

/** The port in what was typed or pasted, and nothing else of it. That of an address comes after the last colon.
 * Thai letters are the digits of their keys. Not `-` and `/`, as other keyboards have those too. */
export function number(text: string): string {
  const port = text.match(/:(\d+)(?!.*:\d)/)?.[1] ?? text
  return [...port].map((c) => ('ๅภถุึคตจ'.includes(c) ? digits(c, false) : /\d/.test(c) ? c : '')).join('').slice(0, 5)
}

/** Did the look at the ports that began `at` begin after `since`? `later` is how many came after that moment.
 * When the clock was set back, a look seems to come from the future, or all of them seem old: then the second one is new. */
export const fresh = (at: number, since: number, later: number, now: number) => later > 1 || (at >= since && at <= now)

/** One column of the memory bar, 8 ticks high. */
export const COLUMN = 3.62
export const columns = (mem: number, mb: number) => Math.max(1, Math.round(mem / mb / 8))

/** How many MB one tick is, so that all rows fit, and the gap between two rows. Rows for which there is no column left are not drawn. */
export function scale(mems: number[], width: number): { mb: number; gap: number } {
  const gap = mems.length > 12 ? 0 : 5
  const shown = mems.slice(0, Math.floor(width / COLUMN))
  const wide = (mb: number) => shown.reduce((sum, mem) => sum + columns(mem, mb) * COLUMN + gap, -gap)
  let steps = 40
  while (shown.length && wide(steps / 20) > width) steps++
  return { mb: steps / 20, gap }
}
