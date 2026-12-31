/** A small square of colour on the page, `size` wide. `turn` is when it leaves, from 0 for the first to 1 for the last. */
export type Dot = { x: number; y: number; color: string; size: number; turn: number }
type Grain = Dot & { to: { x: number; y: number }; last: string; from: number; long: number; bow: number; sway: number }
/** Times in milliseconds: how long one flies, and how much later the last one leaves. `last` is the colour it arrives in. */
type Flight = { long: number; spread: number; bow: number; lift?: number; last?: string }

/** The same number every time, from 0 to 1. */
export const chance = (n: number) => {
  const wild = Math.sin(n * 127.1) * 43758.5453
  return wild - Math.floor(wild)
}

/** A canvas knows no variables, so its own style works them out. */
export function solve(canvas: HTMLCanvasElement, css: string) {
  canvas.style.color = css
  return getComputedStyle(canvas).color
}

/** The text of the field as dots. */
export function letters(input: HTMLInputElement): Dot[] {
  const box = input.getBoundingClientRect()
  const style = getComputedStyle(input)
  const [width, height] = [Math.ceil(box.width), Math.ceil(box.height)]
  const pen = Object.assign(document.createElement('canvas'), { width, height }).getContext('2d', { willReadFrequently: true })!
  pen.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`
  pen.letterSpacing = style.letterSpacing
  pen.textBaseline = 'middle'
  pen.fillText(input.value, 0, height / 2)
  const { data } = pen.getImageData(0, 0, width, height)
  const dots: Dot[] = []
  for (let y = 0; y < height; y += 1.6)
    for (let x = 0; x < width; x += 1.6)
      if (data[((y | 0) * width + (x | 0)) * 4 + 3] > 120) dots.push({ x: box.x + x, y: box.y + y, color: style.color, size: 1.4, turn: x / width })
  return dots
}

/** Grains fly over a canvas that covers the page. It has no size while nothing flies. */
export function grains(canvas: HTMLCanvasElement) {
  const pen = canvas.getContext('2d')!
  let flying: Grain[] = []
  let frame = 0

  function draw() {
    const now = performance.now()
    flying = flying.filter((grain) => now < grain.from + grain.long)
    if (!flying.length) {
      canvas.width = canvas.height = frame = 0
      return
    }
    pen.clearRect(0, 0, canvas.width, canvas.height)
    for (const { x, y, to, color, last, size, from, long, bow, sway } of flying) {
      const part = Math.max(0, (now - from) / long)
      const way = part < 0.5 ? 2 * part * part : 1 - (2 - 2 * part) ** 2 / 2
      const middle = Math.sin(way * Math.PI)
      pen.globalAlpha = Math.min(1, (1 - part) / 0.14)
      pen.fillStyle = part > 0.5 ? last : color
      pen.fillRect(x + (to.x - x) * way + Math.sin(sway + part * 9) * 4 * middle, y + (to.y - y) * way + bow * middle, size * (1 + middle * 0.6), size)
    }
    frame = requestAnimationFrame(draw)
  }

  return {
    fly(dots: Dot[], to: (i: number) => { x: number; y: number }, { long, spread, bow, lift = 0, last }: Flight) {
      const now = performance.now()
      flying.push(
        ...dots.map((dot, i) => ({
          ...dot,
          to: to(i),
          last: last ?? dot.color,
          from: now + dot.turn * spread,
          long: long * (0.75 + Math.random() * 0.5),
          bow: (Math.random() - 0.5) * bow - lift,
          sway: Math.random() * 6,
        })),
      )
      if (frame || !flying.length) return
      const sharp = Math.min(3, devicePixelRatio)
      canvas.width = canvas.clientWidth * sharp
      canvas.height = canvas.clientHeight * sharp
      pen.scale(sharp, sharp)
      draw()
    },
    destroy: () => cancelAnimationFrame(frame),
  }
}
