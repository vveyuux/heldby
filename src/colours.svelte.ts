import { hues } from './format.ts'

let known = $state.raw<Record<string, number>>({})

/** The colour of every project and of Docker, from the first time it was seen. */
export const colours = () => known

/** What both windows keep. Anything can stand in the storage, and only a colour counts. */
function kept(): Record<string, number> {
  try {
    const all = Object.entries(JSON.parse(localStorage.getItem('colours') ?? '{}') as object)
    return Object.fromEntries(all.filter(([, n]) => [0, 1, 2, 3].includes(n)))
  } catch {
    return {}
  }
}

/** Called with the groups of every look at the ports. Both windows get the same looks. It never throws, or no rows would show. */
export function see(groups: string[]) {
  const before = { ...known, ...kept() }
  known = hues(groups, before)
  if (known === before) return
  try {
    localStorage.setItem('colours', JSON.stringify(known))
  } catch {} // full: this window still remembers them until it closes
}
