import { flushSync } from 'svelte'

/** A row or a stop button. The id of a button that stops many has the ids of all of them in it. */
export type Spot = { id: string; y: number }

/** What came, or moved away from under the pointer. */
export function shifted(before: Spot[], after: Spot[]): string[] {
  const old = new Map(before.map(({ id, y }) => [id, y]))
  return after.filter(({ id, y }) => !(Math.abs(y - (old.get(id) ?? Infinity)) <= 12)).map(({ id }) => id)
}

const REST = 1000
const last = new Map<string, number>()

/** For a second these take no click. `now` is `performance.now()`, here and in `ok`. */
export function moved(ids: string[], now: number) {
  for (const [id, at] of last) if (now - at >= REST) last.delete(id)
  for (const id of ids) last.set(id, now)
}

/** Every stop button and switch asks this first. `detail` is that of the click: 0 is the keyboard, 2 the second click of a double click. */
export const ok = (id: string, detail: number, now: number) =>
  detail === 0 || (detail === 1 && now - (last.get(id) ?? -Infinity) >= REST)

/** For every button that stops something: what it does, unless the click was not meant for it or Enter is held down. */
export const press = (id: string, run: () => void) => ({
  onclick: (e: MouseEvent) => {
    if (ok(id, e.detail, performance.now())) run()
  },
  onkeydown: (e: KeyboardEvent) => {
    if (e.repeat && e.key === 'Enter') e.preventDefault()
  },
})

/** A cartridge in the tray, which can have a row too. */
export const inTray = (id: string) => `tray:${id}`
export const spot = (el: HTMLElement): Spot => {
  const { top, left } = el.getBoundingClientRect()
  // In the tray a neighbour comes from the side.
  return el.closest('.tray') ? { id: inTray(el.dataset.id!), y: top + left } : { id: el.dataset.id!, y: top }
}
const spots = () => [...document.querySelectorAll<HTMLElement>('[data-id]:not([inert])')].map(spot)

/** Every change that the person did not just ask for goes through here, so that no click lands on what it moved. */
export function steadily(change: () => void) {
  const before = spots()
  change()
  flushSync()
  moved(shifted(before, spots()), performance.now())
}
