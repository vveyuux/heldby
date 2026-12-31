/** The settings can turn it off. */
export const sound = { on: true }

let audio: AudioContext | undefined
let rest = 0

/** Grains, not beeps. */
function play(at: number, long: number, shape: (tone: OscillatorNode, loud: GainNode, from: number) => void) {
  if (!sound.on) return
  try {
    audio ??= new AudioContext()
    void audio.resume().catch(() => {})
    clearTimeout(rest)
    rest = setTimeout(() => void audio!.suspend().catch(() => {}), 2000) // an open one keeps the sound of the computer awake
    const [tone, loud, from] = [audio.createOscillator(), audio.createGain(), audio.currentTime + at]
    shape(tone, loud, from)
    tone.connect(loud).connect(audio.destination)
    tone.start(from)
    tone.stop(from + long)
  } catch {} // a computer without sound
}

const grain = (at: number, pitch: number, volume: number) =>
  play(at, 0.06, (tone, loud, from) => {
    tone.type = 'triangle'
    tone.frequency.setValueAtTime(pitch, from)
    loud.gain.setValueAtTime(0, from)
    loud.gain.linearRampToValueAtTime(volume, from + 0.002)
    loud.gain.exponentialRampToValueAtTime(0.0004, from + 0.05)
  })

/** Another look was chosen. */
export const tap = () => grain(0, 2200, 0.03)

/** Something stopped. All times are in seconds from now. */
export const thud = (at = 0) =>
  play(at, 0.21, (tone, loud, from) => {
    tone.frequency.setValueAtTime(150, from)
    tone.frequency.exponentialRampToValueAtTime(44, from + 0.16)
    loud.gain.setValueAtTime(0.32, from)
    loud.gain.exponentialRampToValueAtTime(0.0005, from + 0.2)
  })

/** Its memory comes back. */
export function pour(at = 0) {
  for (let i = 0; i < 20; i++) grain(at + (i / 20) ** 0.8 * 0.55, 900 + (i / 20) * 1500 + Math.random() * 500, 0.028)
}

/** Grains fill a place. */
export function fill() {
  for (let i = 0; i < 12; i++) grain(i * 0.026, 1900 - i * 70 + Math.random() * 200, 0.026)
}

/** A cartridge sits in its slot. */
export function click() {
  grain(0, 3200, 0.05)
  grain(0.018, 2100, 0.05)
  thud(0.004)
}
