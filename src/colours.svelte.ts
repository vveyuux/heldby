import { hues } from './format.ts'

let known = $state.raw<Record<string, number>>({})

/** The colour of every project, from the first time it was seen. */
export const colours = () => known

/** Called with the groups of every look at the ports. Both windows get the same looks and keep it in the same place. */
export function see(groups: string[]) {
  let kept: Record<string, number> = {}
  try {
    kept = JSON.parse(localStorage.getItem('colours') ?? '{}')
  } catch {} // no colours to remember is no reason to show no rows
  known = hues(groups, kept)
  if (known !== kept) localStorage.setItem('colours', JSON.stringify(known))
}
