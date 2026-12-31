import { flushSync } from 'svelte'
import { MediaQuery } from 'svelte/reactivity'
import { prefersReducedMotion } from 'svelte/motion'

export const TINTS = ['Ember', 'Ocean', 'Forest', 'Grape', 'Rose', 'Mono']

/** A null theme follows the computer. */
export const look = $state({ theme: null as 'light' | 'dark' | null, tint: TINTS[0] })

const night = new MediaQuery('(prefers-color-scheme: dark)')
export const isDark = () => (look.theme ? look.theme === 'dark' : night.current)

$effect.root(() => {
  $effect.pre(() => {
    const page = document.documentElement.dataset
    if (look.theme) page.theme = look.theme
    else delete page.theme
    page.tint = look.tint
  })
})

let turning: ViewTransition | undefined // the last one, a quick second press ends the one before

/** The new colors spread over the app from the control that was pressed, as far as the corner that is farthest away. It is over when the change is made, which is after the picture of the old ones was taken. */
export async function spread(change: () => void, from: Element) {
  if (!document.startViewTransition || prefersReducedMotion.current) return change()
  const box = from.getBoundingClientRect()
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2]
  const page = document.documentElement
  page.style.setProperty('--x', `${x}px`)
  page.style.setProperty('--y', `${y}px`)
  page.style.setProperty('--far', `${Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y))}px`)
  page.dataset.still = ''
  const turn = (turning = document.startViewTransition(() => flushSync(change)))
  // Only after the last picture, as it makes the browser look at every element again.
  turn.finished.finally(() => turn === turning && delete page.dataset.still)
  await turn.updateCallbackDone
}
