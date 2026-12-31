export const LOGOS = ['Loose', 'Grip', 'Lift']
export const PLATES = ['night', 'paper', 'tone']

/** The accent of every look and what is written on it, as in app.css: a picture for the system sees no style sheet. */
export const COLOURS: Record<string, [string, string]> = {
  Ember: ['#ff6a2b', '#1c0b02'],
  Ocean: ['#5c9dff', '#03132e'],
  Forest: ['#3cc282', '#02170c'],
  Grape: ['#a98bff', '#12062e'],
  Rose: ['#ff7fb2', '#2d0617'],
  Mono: ['#a3a49e', '#f7f7f4'],
}

const bit = (x: number, y: number, w: number, h: number, round: number, fill: string, o = 1) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${round}" fill="${fill}" opacity="${o}"/>`

/** A port that slips out of the letter H, one that is held, and a cartridge that is lifted out of its row. */
const shapes: Record<string, (ink: string, dot: string) => string> = {
  Loose: (ink, dot) =>
    bit(27, 29, 12, 70, 6, ink) +
    bit(73, 29, 12, 22, 6, ink) +
    bit(73, 77, 12, 22, 6, ink) +
    [
      [46, 57, 12, 6.4],
      [46, 66, 9, 6.4],
      [62, 57, 9, 6.4],
      [59, 66, 13, 6.4],
      [75, 57, 11, 6.4],
      [76, 66, 7, 6.4],
      [90, 57, 7, 6.4, 0.85],
      [87, 66, 8, 6.4, 0.8],
      [101, 59, 4, 5, 0.55],
    ].map(([x, y, w, h, o]) => bit(x, y, w, h, 2.6, dot, o)).join(''),
  Grip: (ink, dot) => bit(33, 29, 12, 70, 6, ink) + bit(83, 29, 12, 70, 6, ink) + bit(52, 56, 24, 16, 6, dot),
  Lift: (ink, dot) =>
    [0, 1, 2, 3, 4].flatMap((x) => [0, 1, 2, 3].map((y) => bit(26 + x * 16, (x === 3 ? 18 : 36) + y * 19, 11, 14, 3.5, x === 3 ? dot : ink))).join(''),
}

/** On its plate, for the picker and the icon of the app. */
export function svg(logo: string, plate: string, tint: string) {
  const [color, on] = COLOURS[tint]
  const mix = (share: number, other: string) => `color-mix(in oklab, ${color} ${share}%, ${other})`
  const mono = tint === 'Mono'
  const [ink, dot, top, bottom, edge] = {
    night: ['#f3f3ef', color, '#2b2c29', '#0c0d0c', '#ffffff24'],
    paper: ['#1b1c1a', mono ? '#80817a' : color, '#fdfdfb', '#dcdcd6', '#0000001f'],
    tone: mono ? ['#1b1c1a', on, '#b9bab3', '#80817a', '#ffffff24'] : ['#fff', on, mix(88, '#fff'), mix(78, '#000'), '#ffffff24'],
  }[plate]!
  const id = `${plate}-${tint}`
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" aria-hidden="true">` +
    `<linearGradient id="${id}" x2="0" y2="1"><stop style="stop-color:${top}"/><stop offset="1" style="stop-color:${bottom}"/></linearGradient>` +
    `<rect width="128" height="128" rx="28.8" fill="url(#${id})"/>` +
    `<rect x=".5" y=".5" width="127" height="127" rx="28.3" fill="none" stroke="${edge}"/>` +
    `${shapes[logo](ink, dot)}</svg>`
  )
}

/** Only the shape, for the tray: there the system picks the colour. */
export const mark = (logo: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="18 18 92 92">${shapes[logo]('currentColor', 'currentColor')}</svg>`
