import { version } from '../package.json'

function kept(next?: string) {
  try {
    if (next) localStorage.setItem('version', next)
    return localStorage.getItem('version')
  } catch {
    return version // nobody can say, so there is no dot that never goes away
  }
}

/** Was the version changed since What's new was last open? On a first installation nothing changed. */
export const versions = $state({ unread: (kept() ?? kept(version)) !== version })

export function read() {
  versions.unread = false
  kept(version)
}
