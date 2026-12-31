import type { Entry } from './api.ts'
import type { Language } from './i18n.svelte.ts'

export function age(seconds: number, lang: Language): string {
  const say = (n: number, en: string, th: string) => (lang === 'th' ? `${n} ${th}` : `${n}${en}`)
  if (seconds < 60) return lang === 'th' ? 'เมื่อกี้' : 'now'
  if (seconds < 3600) return say(Math.floor(seconds / 60), 'm', 'นาที')
  if (seconds < 86400) return say(Math.floor(seconds / 3600), 'h', 'ชม.')
  const days = Math.floor(seconds / 86400)
  return say(days, days === 1 ? ' day' : ' days', 'วัน')
}

export function size(bytes: number): [string, 'MB' | 'GB'] {
  const mb = Math.max(1, Math.round(bytes / 1e6))
  return mb < 1000 ? [`${mb}`, 'MB'] : [(bytes / 1e9).toFixed(2), 'GB']
}

export function list(names: string[], lang: Language): string {
  const last = lang === 'th' ? ' กับ ' : ' and '
  return names.length < 2 ? names.join() : names.slice(0, -1).join(', ') + last + names.at(-1)
}

/** Which of the four project colours, 0 to 3. The apps have none: -1. */
export const hue = (group: string, all: string[]) =>
  group === 'apps' ? -1 : [...new Set(all)].filter((g) => g !== 'apps').sort().indexOf(group) % 4

/** The colour of a row, as CSS. The rows of one project get paler, one after the other. */
export function shade(entry: Entry, all: Entry[]): string {
  const at = hue(entry.group, all.map((e) => e.group))
  if (at < 0) return 'var(--apps)'
  const place = all.filter((e) => e.group === entry.group).findIndex((e) => e.id === entry.id)
  return `color-mix(in oklab, var(--card) ${Math.min(45, place * 15)}%, var(--p${at}))`
}
