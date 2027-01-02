import { awake, rests } from './awake.ts'
import { context, grid, isEmoji, letterPicture, letterTicks, load, ticks, type Tick } from './ticks.ts'
import { linear, rgb, tones, type Art } from './tones.ts'

const VERTEX = `#version 300 es
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(p * 2. - 1., 0., 1.);
}`

/*
 * The cartridge, its slot and the floor as distance fields, walked by one ray per pixel.
 * Names at the start: p is a point in the room, q the same point as the cartridge sees it, rd the ray, l and s the distance to
 * the edge of the screen and of the slot. A card with a light colour is drawn by day.
 */
const FRAGMENT = `#version 300 es
precision highp float;
uniform vec2 origin;
uniform float zoom, time, lift, turn, power, flash, wave, day, picture;
uniform vec3 body, glow, dusk, card;
uniform sampler2D label; // red: a tick of the logo, green: a place for a tick, blue: when it lights. Or a whole picture
out vec4 color;

float hash(float n) { return fract(sin(n * 127.1) * 43758.5453); }
float box(vec2 p, vec2 b, float r) { vec2 q = abs(p) - b + r; return min(max(q.x, q.y), 0.) + length(max(q, 0.)) - r; }

// ---- shapes ----
float outline(vec2 p) {
  float d = p.y > 0. ? box(p, vec2(.92, 1.06), .17) : box(p, vec2(.92, 1.06), .05);
  float notch = box(vec2(abs(p.x) - .95, p.y - .46), vec2(.085, .13), .05);
  return max(d, -notch);
}
float screen(vec2 p) { return box(p - vec2(0., .03), vec2(.74, .54), .09); }
float slot(vec2 p) { return box(p, vec2(1., .24), .06); }
vec2 spin(vec2 p) { return mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * p; }
vec3 local(vec3 p) { p.y -= .72 + lift; p.xz = spin(p.xz); return p; }
float cartridge(vec3 q) {
  vec2 w = vec2(outline(q.xy), abs(q.z) - .18);
  float d = min(max(w.x + .055, w.y + .055), 0.) + length(max(w + .055, 0.)) - .055;
  if (q.z > 0.) {
    d = max(d, -max(screen(q.xy), .145 - q.z));
    float grip = max(abs(q.y - .8) - .115, abs(q.x) - .62);
    if (grip < .02) d += .012 * (.5 + .5 * cos((q.y - .8) * 82.)) * smoothstep(.02, -.02, grip);
  }
  return d;
}
float deck(vec3 p) {
  float s = box(p.xz, vec2(1.03, .27), .07);
  float lip = length(max(vec2(abs(s - .035) - .02, p.y - .012), 0.)) - .014;
  return min(max(p.y, -max(s, -p.y - .6)), lip);
}
vec3 normalAt(vec3 q) {
  vec2 e = vec2(.0016, 0.);
  return normalize(vec3(
    cartridge(q + e.xyy) - cartridge(q - e.xyy),
    cartridge(q + e.yxy) - cartridge(q - e.yxy),
    cartridge(q + e.yyx) - cartridge(q - e.yyx)));
}

// ---- the lamps of the room, seen in the plastic ----
vec3 room(vec3 d) {
  vec3 c = mix(vec3(.012, .013, .015), vec3(.05, .053, .058), smoothstep(-.3, .9, d.y));
  c += vec3(2.6, 2.55, 2.4) * smoothstep(.50, .62, d.y) * smoothstep(.96, .86, d.y) * smoothstep(.75, .45, abs(d.x - .08));
  c += vec3(1.5, 1.6, 1.8) * smoothstep(.10, .03, abs(d.x + .74)) * smoothstep(-.35, .1, d.y);
  c += vec3(1.1, 1., .9) * smoothstep(.07, .02, abs(d.x - .80)) * smoothstep(-.3, .15, d.y);
  c += vec3(.30) * smoothstep(.16, .0, abs(d.x * .8 + d.y * .6 - .10)) * smoothstep(-.1, .3, d.z);
  return day > .5 ? c * .22 + mix(vec3(.60), vec3(1.), smoothstep(-.4, .7, d.y)) : c;
}

// ---- what is inside the clear shell ----
float traces(vec2 p) {
  return smoothstep(.012, .004, abs(fract(p.x * 9. + .35 * step(.62, p.y) * p.y) - .5) / 9.) * step(.3, hash(floor(p.x * 9.) + 3.));
}
float chips(vec2 p) { return box(vec2(abs(p.x) - .40, p.y - .78), vec2(.20, .075), .012); }
float contacts(vec2 p) {
  return (1. - smoothstep(.30, .36, abs(fract((p.x + .82) * 7.32) - .5))) * step(p.y, -.74) * step(-1.03, p.y);
}
vec3 circuitNight(vec2 p) {
  if (abs(p.x) > .82 || p.y > .94) return body * .10;
  vec3 c = dusk * .55 + body * traces(p) * (.10 + .45 * power);
  float chip = chips(p);
  c = mix(c, vec3(.006), smoothstep(.006, -.006, chip));
  c += vec3(.35) * smoothstep(.02, .0, abs(chip - .018)) * step(.5, fract(p.x * 22.)) * .35;
  return mix(c, vec3(1., .66, .22) * (.55 + .45 * smoothstep(-1.05, -.66, p.y)), contacts(p));
}
vec3 hue() { return body / max(max(body.r, body.g), max(body.b, .001)); }
vec3 circuitDay(vec2 p, float a) {
  vec3 h = hue();
  if (abs(p.x) > .82 || p.y > .94) return card * mix(vec3(.93), h, .45 * a);
  vec3 c = mix(card * .70, mix(body, card * h, .12), a);
  c = mix(c, vec3(1.), traces(p) * .16);
  c = mix(c, mix(card * .42, dusk * .9, a), smoothstep(.006, -.006, chips(p)));
  return mix(c, mix(card * .62, vec3(.93, .60, .20), .35 + .65 * a), contacts(p));
}

// ---- the cartridge ----
vec2 labelAt(vec3 q) { vec2 uv = (q.xy - vec2(0., .03)) / vec2(1.48, 1.08) + .5; uv.y = 1. - uv.y; return uv; }
// At the edge of the screen the graphics card would take the smallest copy of a picture, which is one colour, and draw a line of it.
vec4 labelHere(vec2 uv) { return picture > .5 ? textureLod(label, uv, max(0., log2(1090. / zoom))) : texture(label, uv); }
float lights(vec4 t) { return smoothstep(t.b - .06, t.b + .06, power * 1.12); }
vec3 grey(vec3 c, float keep) { return mix(vec3(dot(c, vec3(.3, .5, .2))), c, keep); }
// A picture keeps its colours: this undoes the curve at the end of main.
vec3 beforeTone(vec3 c) { vec3 a = 2.51 - 2.43 * c, b = .59 * c - .03; return (b + sqrt(b * b + .56 * a * c)) / (2. * a); }
vec3 shadeNight(vec3 q, vec3 rd) {
  float l = screen(q.xy), edge = outline(q.xy);
  vec3 n = normalAt(q);
  vec3 bent = normalize(n + vec3(q.x * .13, (q.y - .1) * .11, 0.));
  float fresnel = .045 + .95 * pow(1. - max(dot(-rd, n), 0.), 5.);
  vec3 shine = min(room(reflect(rd, bent)), vec3(1.4)) * smoothstep(.0, .035, abs(l) + step(q.z, .02));
  float up = q.y + 1.06;
  float inner = power * (1.5 * exp(-up * 1.1) + .30 + .14 * exp(-abs(l) * 7.)) + flash * 1.6 * exp(-up * .7);
  if (q.z > .10 && l < -.004 && n.z > .6) {
    vec2 uv = labelAt(q);
    vec4 t = labelHere(uv);
    vec3 c = dusk * (.10 + .22 * power) + body * power * .5 * smoothstep(-.09, 0., l);
    if (picture > .5) {
      c = c * (1. - t.a) + grey(beforeTone(t.rgb * .9), power) * (.05 + power * .95 + flash * .6);
    } else {
      float core = t.r * mix(.55, 1., lights(t) * step(.02, power));
      c += t.g * (dusk * .5 * power + vec3(.006));
      c += glow * power * (textureLod(label, uv, 3.).r * .75 + textureLod(label, uv, 4.6).r * 1.05 + textureLod(label, uv, 6.).r * .8);
      c += core * (mix(vec3(.9), vec3(1.) + glow * .35, power) * (.05 + power * 1.9) + flash * 1.4);
    }
    return c + shine * (fresnel * .8 + .018);
  }
  vec3 rr = refract(rd, n, .69);
  float t = clamp(q.z / max(-rr.z, .2), .0, .7);
  vec2 inside = q.xy + rr.xy * t;
  vec3 absorb = exp(-(1.12 - min(body * 1.25, vec3(1.))) * (1.1 + t * 2.2));
  vec3 plastic = grey(body, .45 + .55 * power);
  vec3 c = mix(absorb, vec3(.55), step(inside.y, -.74) * step(-1.03, inside.y)) * circuitNight(inside) * (.26 + inner * 1.6);
  c += plastic * (.05 + inner * .62) * (.55 + .45 * smoothstep(-.5, .2, -abs(q.x) * .4 + .1));
  c += mix(plastic, glow, .35 * power) * (.07 + inner * 1.15) * exp(edge * 19.);
  c += mix(body, glow, .4) * inner * .55 * exp(-abs(l) * 22.) * step(0., q.z);
  c += body * .05 * max(n.y, 0.);
  return c + shine * (fresnel + .03) * mix(vec3(1.), body + .35, .35);
}
// By day light cannot add to a pale floor, so the same light stains it.
float boom() { return 1. - exp(-flash * 4.5); }
vec3 shadeDay(vec3 q, vec3 rd) {
  float w = clamp(power, 0., 1.), a = .76 + .24 * w, l = screen(q.xy), edge = outline(q.xy);
  vec3 n = normalAt(q);
  vec3 bent = normalize(n + vec3(q.x * .13, (q.y - .1) * .11, 0.));
  float fresnel = .04 + .80 * pow(1. - max(dot(-rd, n), 0.), 5.);
  vec3 shine = min(room(reflect(rd, bent)), vec3(1.2)) * smoothstep(.0, .035, abs(l) + step(q.z, .02));
  float up = q.y + 1.06;
  if (q.z > .10 && l < -.004 && n.z > .6) {
    vec2 uv = labelAt(q);
    vec4 own = labelHere(uv), t = own * (1. - picture);
    vec3 halo = glow * (1. - picture) * (textureLod(label, uv, 3.).r * .30 + textureLod(label, uv, 4.6).r * .42 + textureLod(label, uv, 6.).r * .34);
    vec3 run = mix(dusk, body, .22) * (.75 + t.g * .35) + halo * .55 + body * .22 * smoothstep(-.09, 0., l);
    vec3 off = mix(mix(dusk, body, .42), card * .66, .07) * (1. - .07 * t.g);
    vec3 c = mix(off, run, w);
    if (picture > .5) c = mix(c, c * (1. - own.a) + grey(own.rgb, w), mix(.34, 1., w));
    else c = mix(c, vec3(1.), t.r * mix(.34, 1., lights(t) * step(.02, power)));
    c += body * boom() * .16 * (1. - t.r);
    return c + t.r * flash * .4 + shine * fresnel * .35;
  }
  vec3 rr = refract(rd, n, .69);
  float t = clamp(q.z / max(-rr.z, .2), .0, .7);
  vec3 c = circuitDay(q.xy + rr.xy * t, a);
  c *= exp(-(1.04 - hue()) * (.25 + t * 1.1) * a);
  c *= .80 + .26 * max(dot(n, normalize(vec3(-.35, .8, .55))), 0.);
  c += body * w * .34 * exp(-up * 1.3);
  c = mix(c, mix(body, glow, .25) * 1.08, boom() * .62 * exp(-up * .45));
  c *= 1. - (.34 - .10 * a) * exp(edge * 30.);
  c *= 1. - .22 * exp(-abs(l) * 30.) * step(0., q.z);
  return c + shine * (fresnel + .035);
}
vec3 shade(vec3 q, vec3 rd) { return day > .5 ? shadeDay(q, rd) : shadeNight(q, rd); }

// ---- the floor: engraved ticks carry the light away from the slot ----
float engraved(vec3 p, float far, float s, out vec2 id) {
  vec2 g = vec2(p.x * 7.2, p.z * 13.);
  id = floor(g);
  vec2 f = fract(g) - .5;
  float shift = hash(id.y * 7.3 + 1.);
  f.x = fract(g.x + shift) - .5;
  id.x = floor(g.x + shift);
  float soft = .03 + far * .012;
  return smoothstep(.30 + soft, .30 - soft, abs(f.x)) * smoothstep(.13 + soft * 2., .13 - soft * 2., abs(f.y)) * step(.03, s);
}
float ripple(float d, vec2 id) { return pow(.5 + .5 * sin(d * 5.2 - time * 2.4 + hash(id.x + id.y * 31.) * 2.2), 3.); }
vec3 floorNight(vec3 p, float far) {
  float s = slot(p.xz), d = max(s, 0.);
  if (p.y < -.004 || s < -.02) return glow * (power * 1.7 + flash * 2.5) * (.25 + exp(min(s, 0.) * 7.)) * step(-.55, p.y) + vec3(.001);
  vec3 c = card * .86;
  c += glow * (power * (.34 * exp(-d * 4.2) + .085 * exp(-d * 1.15)) + flash * .9 * exp(-d * 2.2));
  vec2 pool = (p.xz - vec2(0., 1.05)) * vec2(.9, 1.25);
  c += glow * power * .11 * exp(-dot(pool, pool));
  vec2 id;
  float tick = engraved(p, far, s, id);
  float flow = power * (.10 + .9 * ripple(d, id)) * exp(-d * .62) + flash * 1.6 * exp(-pow((d - wave) * 2.6, 2.));
  return c + tick * (glow * flow * .62 + vec3(.0035));
}
vec3 floorDay(vec3 p, float far) {
  float s = slot(p.xz), d = max(s, 0.), a = clamp(power, 0., 1.);
  if (p.y < -.004 || s < -.02) return mix(card * .34, mix(body, glow, .5) * (.55 + .6 * exp(min(s, 0.) * 7.)), a) + glow * flash * .6;
  vec3 c = card * mix(vec3(1.), mix(hue(), body, .45), clamp(a * (.72 * exp(-d * 3.2) + .34 * exp(-d * .95)) + boom() * .95 * exp(-d * .75), 0., .96));
  vec2 id;
  float tick = engraved(p, far, s, id);
  float flow = power * (.16 + .84 * ripple(d, id)) * exp(-d * .55) + boom() * 2.2 * exp(-pow((d - wave) * 1.7, 2.));
  return mix(c, mix(card * .80, body * .92, clamp(flow * 2.0, 0., 1.)), tick * clamp(.35 + flow * 1.4, 0., 1.));
}

vec3 turned(vec3 rd) { rd.xz = spin(rd.xz); return rd; }

void main() {
  // ---- the camera, which shakes once when the cartridge lands ----
  vec2 u = (gl_FragCoord.xy - origin) / zoom;
  float yaw = -.16, pitch = .235;
  vec3 back = vec3(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch));
  vec3 eye = vec3(0., .60, 0.) + back * 6.4, ahead = -back;
  vec3 right = normalize(cross(ahead, vec3(0., 1., 0.))), above = cross(right, ahead);
  eye.y += .016 * flash * sin(time * 70.);
  vec3 rd = normalize(u.x * right + u.y * above + 2.35 * ahead);

  // ---- walk; hit is 1 for the cartridge and 2 for the floor, near is how many pixels the ray missed the cartridge by ----
  float t = 3.2, halo = 0., near = 9., nearAt = 0., pixel = 1. / (2.35 * zoom);
  int hit = 0;
  for (int i = 0; i < 88; i++) {
    vec3 p = eye + rd * t;
    float a = cartridge(local(p)), b = deck(p);
    halo += exp(-max(a, 0.) * 4.6) * min(a, .2);
    float d = min(a, b * .92);
    float miss = a / (t * pixel);
    if (miss < near) { near = miss; nearAt = t; }
    if (d < .0012 * t * .4) { hit = a < b ? 1 : 2; break; }
    t += d * .92;
    if (t > 15.) break;
  }

  vec3 c = card, p = eye + rd * t;
  if (hit == 1) c = shade(local(p), turned(rd));
  else if (hit == 2) {
    c = day > .5 ? floorDay(p, t) : floorNight(p, t);
    if (p.y > -.004) {
      float s = slot(p.xz);
      bool lip = s < .075 && s > -.0;
      if (lip) c = vec3(.02) + glow * power * .9 * exp(-abs(s) * 22.) + day * (card * .80 - vec3(.02)) + room(reflect(rd, normalize(vec3(p.x * .1, 1., .5)))) * .10;
      // The cartridge in the polished floor.
      vec3 rf = reflect(rd, vec3(0., 1., 0.)), q;
      float far = .02;
      bool seen = false;
      for (int i = 0; i < 40; i++) {
        q = local(p + rf * far);
        float d = cartridge(q);
        if (d < .004) { seen = true; break; }
        far += d;
        if (far > 3.4) break;
      }
      float fresnel = .05 + .6 * pow(1. - max(-rd.y, 0.), 4.);
      if (seen && !lip) {
        if (day > .5) c = mix(c, shadeDay(q, rf), min(fresnel * 2.2, .5) * exp(-far * 1.5));
        else c += min(shadeNight(q, rf), vec3(1.6)) * fresnel * exp(-far * .95) * .9;
      }
      float shadow = smoothstep(.0, .55, slot(p.xz - vec2(.10, -.10)));
      c *= mix(day > .5 ? .74 + .10 * power : .55 + .45 * power, 1., shadow);
      c = mix(c, card, smoothstep(2.6, 7.5, length(p.xz) * .85 + max(-p.z, 0.) * .9));
    }
  }
  if (day > .5) { if (hit != 1) c *= mix(vec3(1.), hue(), clamp((power * .10 + boom() * .34) * halo, 0., .8)); }
  else c += glow * (power * .052 + flash * .12) * halo * (hit == 1 ? .25 : 1.);
  // A smooth edge without drawing twice.
  if (hit != 1 && near < 1. && nearAt < t + .05) c = mix(c, shade(local(eye + rd * nearAt), turned(rd)), 1. - smoothstep(0., 1., near));

  // ---- dust in the light ----
  if (power > .01) for (int i = 0; i < 22; i++) {
    float k = float(i), a = fract(hash(k) + time * (.035 + .05 * hash(k + 9.)));
    vec3 v = vec3((hash(k + 2.) - .5) * 2.6 + .16 * sin(time * .7 + k), a * 2.3, (hash(k + 5.) - .35) * 1.5) - eye;
    float z = dot(v, ahead);
    if (z > t) continue;
    vec2 away = u - vec2(dot(v, right), dot(v, above)) / z * 2.35;
    float e = power * exp(-dot(away, away) * 52000. * (.5 + hash(k + 7.))) * sin(a * 3.14159) * (.5 + .5 * sin(time * 1.7 + k * 3.));
    if (day > .5) c = mix(c, body, e * .95);
    else c += glow * .55 * e;
  }

  // ---- to the screen: the card keeps its exact colour, and noise hides the bands ----
  c = max(c, 0.);
  vec3 low = c;
  c = (c * (2.51 * c + .03)) / (c * (2.43 * c + .59) + .14);
  c = day > .5 ? min(low, vec3(1.)) : mix(low, c, smoothstep(.012, .09, max(low.r, max(low.g, low.b))));
  c = mix(12.92 * c, 1.055 * pow(max(c, 1e-5), vec3(1. / 2.4)) - .055, step(.0031308, c));
  c += (hash(dot(gl_FragCoord.xy, vec2(.0131, .0717)) + time * .01) - .5) / 255. * 1.5;
  color = vec4(c, 1.);
}`

const FLOATS = ['zoom', 'time', 'lift', 'turn', 'power', 'flash', 'wave', 'day', 'picture'] as const
const COLORS = ['body', 'glow', 'dusk', 'card'] as const
const NAMES = ['origin', ...FLOATS, ...COLORS] as const

/** The screen of the cartridge, and its size in pixels. */
const GRID = grid({ width: 148, height: 108, stepX: 2.75, stepY: 4.7, tickWidth: 1.7, tickHeight: 3.6, pad: 7, logoWidth: 104, logoHeight: 80 })
const FINE = 4
const WIDE = GRID.width * FINE
const HIGH = GRID.height * FINE

/** How far a stopped cartridge stands out of its slot, and how far it is turned. */
const OUT = 0.42
const TURNED = 0.13

/** The logo for the shader: red the ticks, green all places, blue the moment a tick lights, from the middle out. */
function logo(found: Tick[]): ImageData {
  const image = new ImageData(WIDE, HIGH)
  const { data } = image
  const fill = (x: number, y: number, height: number, set: (at: number) => void) => {
    for (let row = Math.round(y * FINE); row < Math.round((y + height) * FINE); row++)
      for (let column = Math.round(x * FINE); column < Math.round((x + GRID.tickWidth) * FINE); column++)
        set((row * WIDE + column) * 4)
  }
  for (let i = 3; i < data.length; i += 4) data[i] = 255
  for (let r = 0; r < GRID.rows; r++)
    for (let c = 0; c < GRID.columns; c++)
      fill(GRID.left + c * GRID.stepX, GRID.top + r * GRID.stepY, GRID.tickHeight, (at) => (data[at + 1] = 255))
  for (const { c, r, a, b } of found) {
    const far = Math.hypot((c - GRID.columns / 2) * GRID.stepX, (r - GRID.rows / 2) * GRID.stepY)
    const delay = Math.min(1, far / 62) * 170 + Math.random() * 50
    fill(GRID.left + c * GRID.stepX, GRID.top + r * GRID.stepY + a, b - a, (at) => {
      data[at] = 255
      data[at + 2] = delay
    })
  }
  return image
}

/** The whole picture in the middle of the screen. */
function whole(image: HTMLImageElement | HTMLCanvasElement): ImageData {
  const scale = Math.min((GRID.logoWidth * FINE) / image.width, (GRID.logoHeight * FINE) / image.height)
  const [width, height] = [image.width * scale, image.height * scale]
  const to = context(WIDE, HIGH)
  to.imageSmoothingQuality = 'high'
  to.drawImage(image, (WIDE - width) / 2, (HIGH - height) / 2, width, height)
  return to.getImageData(0, 0, WIDE, HIGH)
}

/** The first solid colour behind an element, as CSS. */
function behind(element: HTMLElement) {
  for (let at: HTMLElement | null = element; at; at = at.parentElement) {
    const color = getComputedStyle(at).backgroundColor
    if (!/, 0\)$|transparent/.test(color)) return color
  }
  return 'Canvas'
}

/** Any CSS colour as linear light. */
function light(color: string) {
  const one = context(1, 1)
  one.fillStyle = color
  one.fillRect(0, 0, 1, 1)
  return [...one.getImageData(0, 0, 1, 1).data].slice(0, 3).map(linear)
}

/**
 * A cartridge in its port, on the whole of `host`. `cx`, `cy` and `zoom` are parts of the height, so a wider card leaves it where it is.
 * Null when this computer cannot draw it, and `onSlow` when it turns out to be too slow for it: then the scene has stopped, and is there to destroy.
 * It moves only while the window has the focus and the program runs.
 */
export function scene(
  host: HTMLElement,
  { cx, cy, zoom, onSeat, onSlow }: { cx: number; cy: number; zoom: number; onSeat?(): void; onSlow?(): void },
) {
  const canvas = document.createElement('canvas')
  canvas.style.cssText = 'display: block; width: 100%; height: 100%'
  canvas.setAttribute('aria-hidden', 'true')
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power', failIfMajorPerformanceCaveat: true })
  if (!gl) return null

  let program: WebGLProgram | null = null
  let texture: WebGLTexture | null = null
  const at = {} as Record<(typeof NAMES)[number], WebGLUniformLocation | null>

  /** Again after a lost context, which takes everything with it. */
  const build = () => {
    program = gl.createProgram()
    if (!program) return false
    for (const [type, source] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]] as const) {
      const shader = gl.createShader(type)
      if (!shader) return false
      gl.shaderSource(shader, source)
      gl.compileShader(shader)
      gl.attachShader(program, shader)
      gl.deleteShader(shader)
    }
    gl.linkProgram(program)
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      console.warn(gl.getProgramInfoLog(program))
      return false
    }
    gl.useProgram(program)
    for (const name of NAMES) at[name] = gl.getUniformLocation(program, name)
    texture = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, texture)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
    return true
  }
  const free = () => {
    gl.deleteTexture(texture)
    gl.deleteProgram(program)
    gl.getExtension('WEBGL_lose_context')?.loseContext()
  }
  if (!build()) {
    free()
    return null
  }
  host.append(canvas)

  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  /** The floor has the colour of the card. Every picture looks it up, so it cannot be an old one. */
  let [ground, card] = ['', [0, 0, 0]]
  /** What is on the screen; nothing is drawn before the first `show` or after `destroy`. */
  let shown: { pixels: ImageData; picture: boolean; body: number[]; glow: number[]; dusk: number[] } | null = null
  let asked = 0
  let gone = false

  let on = true
  let seated = false
  let lift = 0
  let speed = 0
  let turn = 0
  let power = 0
  let flash = 0
  let wave = 9
  let time = 0
  /** Seconds since the last change. */
  let since = 0

  let request = 0
  let last = 0
  /** The picture before this one was left out, so this one is not late. */
  let rested = false
  /** Late frames, how long they took, and how many of them in a row took so long that nothing seems to move. */
  let [slow, spent, stuck] = [0, 0, 0]
  /** 0 is a display that is slow itself, as one of 30 Hz: fewer pixels do not help it. */
  let scale = 1

  function size() {
    const density = Math.min(2, Math.max(1.5, devicePixelRatio || 1)) * (scale || 1)
    canvas.width = Math.round(host.clientWidth * density)
    canvas.height = Math.round(host.clientHeight * density)
  }

  const upload = () => {
    if (!shown) return
    const { pixels, picture } = shown
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, picture)
    gl.texImage2D(gl.TEXTURE_2D, 0, picture ? gl.SRGB8_ALPHA8 : gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, pixels)
    gl.generateMipmap(gl.TEXTURE_2D)
  }

  const draw = () => {
    if (!shown) return
    const now = behind(host)
    if (now !== ground) card = light((ground = now))
    const { width, height } = canvas
    const { body, glow, dusk } = shown
    const floats = { zoom: height * zoom, time, lift, turn, power, flash, wave, day: card[1] > 0.4 ? 1 : 0, picture: shown.picture ? 1 : 0 }
    const colors = { body, glow, dusk, card }
    gl.viewport(0, 0, width, height)
    gl.uniform2f(at.origin, height * cx, height * (1 - cy))
    for (const name of FLOATS) gl.uniform1f(at[name], floats[name])
    for (const name of COLORS) gl.uniform3fv(at[name], colors[name])
    gl.drawArrays(gl.TRIANGLES, 0, 3)
  }

  /** Gives a slow computer fewer pixels. False when that was not enough. */
  function keepsUp(late: number) {
    stuck = late > 0.08 ? stuck + 1 : 0
    if (stuck > 7) return false
    ;[slow, spent] = late > 0.026 ? [slow + 1, spent + late] : slow > 2 ? [slow - 2, spent * (1 - 2 / slow)] : [0, 0]
    if (slow <= 40 || !scale) return true
    if (scale === 0.5 && spent / slow > 0.045) return false
    scale = scale > 0.5 ? scale - 0.25 : 0
    slow = spent = 0
    size()
    return true
  }

  function frame(now: number) {
    request = 0
    // in its slot, and only its light goes up and down
    if (on && seated && since > 3 && rests(now, last)) {
      rested = true
      return go()
    }
    const late = (now - last) / 1000 || 0.016
    if (!keepsUp(rested ? 0.016 : late)) return onSlow?.()
    rested = false
    const dt = Math.min(0.034, late)
    last = now
    time += dt
    since += dt
    const near = (to: number, rate: number) => (power += (to - power) * (1 - Math.exp(-dt * rate)))
    if (!on) {
      speed += ((OUT - lift) * 170 - speed * 13) * dt
      lift += speed * dt
      turn += (TURNED - turn) * dt * 5
      near(since < 0.24 ? (Math.sin(since * 120) > 0 ? 0.5 : 0.05) : 0, 26)
    } else if (!seated) {
      speed -= 26 * dt
      lift += speed * dt
      turn = Math.max(0, lift) * 0.16
      if (lift <= -0.06) {
        lift = -0.06
        speed = 2.2
        seated = true
        flash = 1
        wave = 0
        since = 0
        onSeat?.()
      }
    } else {
      speed += (-lift * 420 - speed * 26) * dt
      lift += speed * dt
      turn *= 0.8
      if (since < 0.34) near(Math.sin(since * 95) > -0.2 ? 0.75 : 0.18, 40)
      else near(1, 7)
    }
    flash *= Math.exp(-dt * 4.6)
    wave += dt * 4.2
    draw()
    if (on || since < 1.6) go()
  }

  function go() {
    if (!request && shown && !reduced.matches && awake()) request = requestAnimationFrame(frame)
  }
  /** Moves to the new state, or jumps there when nothing may move. */
  function change() {
    last = performance.now()
    if (!reduced.matches && awake()) return go()
    cancelAnimationFrame(request)
    request = 0
    seated = on
    lift = on ? 0 : OUT
    turn = on ? 0 : TURNED
    power = on ? 1 : 0
    speed = flash = 0
    // Past the flicker, or it would play when the focus comes back.
    since = 2
    draw()
  }

  const watching = new AbortController()
  const { signal } = watching
  document.addEventListener('visibilitychange', change, { signal })
  addEventListener('focus', change, { signal })
  addEventListener('rest', change, { signal })
  reduced.addEventListener('change', change, { signal })
  // Without this the browser never gives the context back.
  canvas.addEventListener('webglcontextlost', (e) => e.preventDefault(), { signal })
  canvas.addEventListener('webglcontextrestored', () => {
    if (!build()) return
    upload()
    draw()
  }, { signal })
  const sized = new ResizeObserver(() => {
    size()
    draw()
  })
  sized.observe(host)
  size()

  return {
    /** Puts another program in the port. */
    async show(art: Art) {
      if (gone) return
      const mine = ++asked
      const found =
        'icon' in art ? await ticks(art.icon, GRID)
        : 'letter' in art ? (isEmoji(art.letter) ? letterPicture(art.letter) : await letterTicks(art.letter, GRID))
        : await load(art.image)
      if (mine !== asked) return
      const picture = !!found && !Array.isArray(found)
      const { base, glow, dusk } = tones('icon' in art ? art.icon.h : '')
      shown = { pixels: picture ? whole(found) : logo(found ?? []), picture, body: rgb(base), glow: rgb(glow), dusk: rgb(dusk) }
      upload()
      seated = false
      lift = on ? 2 : OUT
      if (on) speed = 0
      power = since = 0
      change()
    },
    /** Does the program run? */
    lit(now: boolean) {
      if (now === on) return
      on = now
      since = 0
      seated = false
      if (on) lift = Math.max(lift, OUT)
      speed = on ? 3.4 : 4.6
      change()
    },
    /** After another theme or colour, for a scene that stands still. */
    ground: draw,
    destroy() {
      gone = true
      asked++
      shown = null
      cancelAnimationFrame(request)
      watching.abort()
      sized.disconnect()
      free()
      canvas.remove()
    },
  }
}
