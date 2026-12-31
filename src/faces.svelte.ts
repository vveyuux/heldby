import { SvelteMap } from 'svelte/reactivity'
import { appIcon, icon, type Entry } from './api.ts'
import type { Art } from './tones.ts'

const known = new SvelteMap<string, Art>()
const asked = new Set<string>()

/** The picture of a row. Empty until Rust sends it, and the first letter when it has none. */
export function art({ id, name, face }: Entry): Art {
  if (face.kind === 'Letter') return { letter: face.is }
  const key = face.kind === 'Set' ? face.is : id
  if (!asked.has(key)) {
    asked.add(key)
    const found: Promise<Art | null> =
      face.kind === 'Set' ? icon(key).then((icon) => icon && { icon }) : appIcon(key).then((image) => (image ? { image } : null))
    void found.catch(() => null).then((art) => known.set(key, art ?? { letter: [...name][0] ?? '' }))
  }
  return known.get(key) ?? { letter: '' }
}
