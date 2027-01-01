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

/** Something falls. All times are in seconds from now. */
const thud = (at = 0, volume = 0.32, pitch = 150) =>
  play(at, 0.21, (tone, loud, from) => {
    tone.frequency.setValueAtTime(pitch, from)
    tone.frequency.exponentialRampToValueAtTime(pitch * 0.29, from + 0.16)
    loud.gain.setValueAtTime(volume, from)
    loud.gain.exponentialRampToValueAtTime(0.0005, from + 0.2)
  })

/** Memory comes back. More of it is a longer sound. */
export function pour(at = 0, mb = 250) {
  const many = Math.round(Math.min(34, 6 + mb / 18))
  for (let i = 0; i < many; i++) grain(at + (i / many) ** 0.8 * many * 0.0275, 900 + (i / many) * 1500 + Math.random() * 500, 0.028)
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

/** A cartridge leaves its slot: the contacts let go, then it falls and its memory comes back. */
export function eject(mb: number, at = 0) {
  grain(at, 2400, 0.05)
  grain(at + 0.016, 3400, 0.04)
  thud(at + 0.03)
  pour(at + 0.11, mb)
}

/** More than these are not told apart. */
const MOST = 12
const NEXT = 0.085

/** One after the other, each a bit softer. */
export function ejectAll(mbs: number[], at = 0) {
  const many = Math.min(MOST, mbs.length)
  for (let i = 0; i < many; i++) {
    grain(at + i * NEXT, 2400 + i * 160, 0.045)
    thud(at + 0.02 + i * NEXT, 0.26 * 0.82 ** i)
  }
  pour(at + 0.1 + many * NEXT, mbs.reduce((sum, mb) => sum + mb, 0))
}

export function clickAll(many: number) {
  many = Math.min(MOST, many)
  for (let i = 0; i < many; i++) {
    grain(i * NEXT, 3200 - i * 120, 0.045)
    grain(i * NEXT + 0.018, 2100, 0.04)
  }
  thud(many * NEXT, 0.24)
}

/** It jumps out and is pushed back in: it did not stop, or something holds the port again. Lower than all the others. */
export function bounce() {
  grain(0, 2400, 0.05)
  grain(0.016, 3400, 0.04)
  grain(0.15, 2100, 0.05)
  grain(0.168, 1400, 0.05)
  thud(0.16, 0.3, 104)
}

/** Another row. The softest, as it is heard the most. */
export const pick = () => grain(0, 1500, 0.014)

/** Two the same, as there are two of it now. */
export function copied() {
  grain(0, 1900, 0.035)
  grain(0.07, 1900, 0.035)
  grain(0.14, 2850, 0.022)
}

/** Away to the browser. */
export function leave() {
  for (let i = 0; i < 7; i++) grain(i * 0.022, 1100 + i * 330, 0.03 - i * 0.003)
}

/** Each digit has its own height. */
export const key = (digit: number) => grain(0, 1250 + digit * 110, 0.026)

/** A program holds the number that was typed. */
export const held = () => grain(0.05, 700, 0.05)

/** Or nobody does. */
export function free() {
  grain(0.05, 2093, 0.03)
  grain(0.12, 3136, 0.03)
}
