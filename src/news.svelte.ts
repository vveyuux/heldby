import { version } from '../package.json'

function kept(next?: string, name = 'version') {
  try {
    if (next) localStorage.setItem(name, next)
    return localStorage.getItem(name)
  } catch {
    return version // nobody can say, so there is no dot that never goes away
  }
}

/** Was the version changed since What's new was last open? On a first installation nothing changed. */
export const versions = $state({ unread: (kept() ?? kept(version)) !== version })

/** Is this the first start of another version? Only the big window asks, and only once. */
export function changed() {
  const before = kept(undefined, 'started') ?? kept()
  kept(version, 'started')
  return before !== version
}

/** The opening screen comes with every version, until somebody pressed its button. Up to 0.1.0 it came only once, and `yes` was kept. */
export const met = () => kept(undefined, 'met') === version
export const meet = () => void kept(version, 'met')

export function read() {
  versions.unread = false
  kept(version)
}
