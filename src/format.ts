import type { Entry } from './api.ts'
import type { Language } from './i18n.svelte.ts'
import { th } from './th.ts'

export function age(seconds: number, lang: Language): string {
  const say = (n: number, en: string, th: string) => (lang === 'th' ? `${n} ${th}` : `${n}${en}`)
  if (seconds < 60) return lang === 'th' ? 'เมื่อกี้' : 'now'
  if (seconds < 3600) return say(Math.floor(seconds / 60), 'm', 'นาที')
  if (seconds < 86400) return say(Math.floor(seconds / 3600), 'h', 'ชม.')
  const days = Math.floor(seconds / 86400)
  return say(days, days === 1 ? ' day' : ' days', 'วัน')
}

export function size(bytes: number): [string, 'MB' | 'GB'] {
  const mb = bytes && Math.max(1, Math.round(bytes / 1e6))
  return mb < 1000 ? [`${mb}`, 'MB'] : [(bytes / 1e9).toFixed(2), 'GB']
}

/** The same as one text. */
export const weight = (bytes: number) => size(bytes).join(' ')

export const sum = (entries: Entry[]) => entries.reduce((all, e) => all + (e.mem ?? 0), 0)

/** Rust sends no name when nobody can say whose it is. */
export const NOBODY = 'Unknown owner'
export const called = ({ name }: { name: string }, lang: Language) => name || (lang === 'th' ? th[NOBODY] : NOBODY)

export function list(names: string[], lang: Language): string {
  const last = lang === 'th' ? ' กับ ' : ' and '
  return names.length < 2 ? names.join() : names.slice(0, -1).join(', ') + last + names.at(-1)
}

const KEPT = 200

/** The group that a row is shown in. Containers without a project are one of their own. */
export const team = ({ id, group }: Entry) => (group === 'apps' && id.startsWith('docker:') ? 'docker' : group)

/** Gives every new group the colour that is used least, first of all by those on the screen. `known` stays as it is when nothing is new. */
export function hues(groups: string[], known: Record<string, number>): Record<string, number> {
  const here = new Set(groups.filter((g) => g !== 'apps'))
  if ([...here].every((g) => g in known)) return known
  const next = { ...known }
  const used = (n: number) => Object.entries(next).reduce((sum, [g, at]) => sum + (at !== n ? 0 : here.has(g) ? 1000 : 1), 0)
  for (const g of here) next[g] ??= [0, 1, 2, 3].reduce((best, n) => (used(n) < used(best) ? n : best))
  // The ones on the screen go last, and the first ones are forgotten.
  const all = Object.entries(next).sort(([a], [b]) => +here.has(a) - +here.has(b))
  return Object.fromEntries(all.slice(-Math.max(KEPT, here.size)))
}

/** Which of the four project colours, 0 to 3. Work without a project has none: -1. */
export const hue = (group: string, known: Record<string, number>) => (group === 'apps' ? -1 : (known[group] ?? 0))

/** The colour of a row, as CSS. The rows of one project get paler, one after the other. */
export function shade(entry: Entry, all: Entry[], known: Record<string, number>): string {
  const at = hue(team(entry), known)
  if (at < 0) return 'var(--apps)'
  const place = all.filter((e) => team(e) === team(entry)).findIndex((e) => e.id === entry.id)
  return `color-mix(in oklab, var(--card) ${Math.min(45, place * 15)}%, var(--p${at}))`
}
