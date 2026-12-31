/** The big window goes on moving this long after it lost the focus, in ms: Mission Control takes that too, and there it would stand still in plain sight. */
const STAY = 6000

let left = -Infinity
if (typeof window !== 'undefined')
  addEventListener('blur', () => {
    left = performance.now()
    setTimeout(() => dispatchEvent(new Event('rest')), STAY + 50)
  })

/** May things move? Not for ever without the focus, as that costs the CPU of a computer that is used for something else. Then `rest` comes. */
export const awake = () => !document.hidden && (document.hasFocus() || performance.now() - left < STAY)
