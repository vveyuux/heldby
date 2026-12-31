/** One icon of the set: slug, title, brand colour as hex without `#`, SVG body, and its view box. */
export type Icon = { s: string; t: string; h: string; b: string; v: number | [number, number] }
/** `image` is the data URL of an icon the system gave. */
export type Art = { icon: Icon } | { image: string } | { letter: string }

/** Width and height of the view box. */
export const box = ({ v }: Icon) => (typeof v === 'number' ? [v, v] : v)

/** One channel, 0 to 255, as linear light. */
export const linear = (v: number) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)

function oklch(hex: string) {
  const [r, g, b] = [0, 2, 4].map((i) => linear(parseInt(hex.slice(i, i + 2), 16)))
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  const x = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s
  const y = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
  return {
    light: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    chroma: Math.hypot(x, y),
    hue: (Math.atan2(y, x) * 180) / Math.PI,
    luminance: 0.2126 * r + 0.7152 * g + 0.0722 * b,
  }
}

/** One brand colour as the tones of clear plastic. No colour, or a black brand, is grey: black would vanish on the dark card. */
export function tones(hex: string) {
  const brand = oklch(hex || '2F312D')
  const dark = !hex || brand.light < 0.3
  const pale = !dark && brand.chroma < 0.05 && brand.light > 0.72
  const light = dark ? 0.43 : pale ? 0.88 : Math.max(0.56, Math.min(0.8, brand.light))
  const chroma = dark || pale ? 0.012 : Math.min(0.2, Math.max(0.1, brand.chroma))
  const hue = dark || pale ? 250 : brand.hue
  const tone = (l: number, c: number) =>
    `oklch(${Math.min(0.98, l).toFixed(3)} ${(chroma * c).toFixed(3)} ${hue.toFixed(1)})`
  const ink = pale || (!dark && brand.luminance > 0.5)
  return {
    hi: tone(light + 0.13, 0.8),
    base: tone(light, 1),
    deep: tone(light * 0.62, 0.95),
    dusk: tone(light * 0.36, 0.7),
    glow: tone(dark ? 0.8 : Math.max(0.72, light), dark ? 0.6 : 1),
    lamp: dark || pale ? '#f3f3ef' : tone(Math.max(0.76, light + 0.06), 1),
    on: ink ? '#14150f' : '#fff',
    ink,
  }
}

/** An `oklch()` colour from `tones` as linear red, green and blue, for the shader. */
export function rgb(color: string): [number, number, number] {
  const [light, chroma, hue] = color.match(/-?[\d.]+/g)!.map(Number)
  const x = chroma * Math.cos((hue * Math.PI) / 180)
  const y = chroma * Math.sin((hue * Math.PI) / 180)
  const l = (light + 0.3963377774 * x + 0.2158037573 * y) ** 3
  const m = (light - 0.1055613458 * x - 0.0638541728 * y) ** 3
  const s = (light - 0.0894841775 * x - 1.291485548 * y) ** 3
  const channel = (v: number) => Math.max(0, Math.min(1, v))
  return [
    channel(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    channel(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    channel(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
  ]
}
