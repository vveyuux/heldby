/** The big window goes on moving this long after it lost the focus, in ms. */
const STAY = 6000

let left = -Infinity
let exposed = false
/** Mission Control shows this window, or not any more. Only Rust can see that. */
export function expose(now: boolean) {
  exposed = now
  dispatchEvent(new Event('rest'))
}
if (typeof window !== 'undefined')
  addEventListener('blur', () => {
    left = performance.now()
    setTimeout(() => dispatchEvent(new Event('rest')), STAY + 50)
  })

/** May things move? Not for ever without the focus, as that costs the CPU of a computer that is used for something else. Then `rest` comes, and also when that changes. */
export const awake = () => !document.hidden && (document.hasFocus() || exposed || performance.now() - left < STAY)

let [turn, at] = [0, 0]
/** May this picture be left out, when the last one was made at `last`? What only flows or glows looks the same with half as many, as long as the pointer is somewhere else.
 * All that is drawn leaves out the same ones, or the screen is put together for each. A display that is slow itself gets all of them. */
export function rests(now: number, last: number): boolean {
  if (now !== at) [turn, at] = [turn + 1, now]
  return turn % 2 === 1 && now - last < 25
}
