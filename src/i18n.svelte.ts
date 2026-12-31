import { th } from './th.ts'

export type Language = 'en' | 'th'
export type Text = keyof typeof th

/** The language of the computer, until the settings say another. */
export const language = $state({ now: (navigator.language.startsWith('th') ? 'th' : 'en') as Language })
$effect.root(() => {
  $effect.pre(() => {
    document.documentElement.lang = language.now
  })
})

export const t = (text: Text, values: Record<string, string | number> = {}) =>
  (language.now === 'th' ? th[text] : text).replace(/\{(\w+)\}/g, (hole, name) => String(values[name] ?? hole))
