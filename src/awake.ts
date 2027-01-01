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
