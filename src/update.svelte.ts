import { onUpdate, updates as ask, type Updates } from './api.ts'
import { steadily } from './steady.ts'

/** As Rust has it, so that both screens show the same. `later` is for the version that is `ready`. */
export const updates = $state<Updates>({ able: false, ready: '', installed: '', later: false, busy: false, fail: null, more: false })

/** Is there something to tell? */
export const told = () => updates.busy || !!updates.fail || updates.more || (!!updates.ready && !updates.later)

export async function follow() {
  let heard = false
  const take = (next: Updates) => steadily(() => Object.assign(updates, next))
  await onUpdate((next) => {
    heard = true
    take(next)
  })
  const first = await ask()
  if (!heard) take(first) // or it is older than what was heard
}
