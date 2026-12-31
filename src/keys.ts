export const MAC = typeof navigator !== 'undefined' && /Mac/.test(navigator.userAgent)

type Press = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>

const PLAIN = /^(?:Key([A-Z])|Digit(\d)|(F\d{1,2}|Arrow(?:Up|Down|Left|Right)|Space|Minus|Equal|Bracket(?:Left|Right)|Semicolon|Quote|Comma|Period|Slash|Backslash|Backquote|Home|End|PageUp|PageDown))$/

/** The keys that are held, as Rust writes them. Null as long as they are too few: other apps need those with one.
 * A Mac takes a key by its place, the others take a letter by its name. */
// shortcut: a Mac shows the letters of an English keyboard, so on a French one the key A reads Q. Ask the system for the letter when someone with such a keyboard asks
export function pressed({ key: letter, code, ctrlKey, altKey, shiftKey, metaKey }: Press, mac: boolean): string | null {
  const place = code.match(PLAIN)?.slice(1).find(Boolean)
  const key = !mac && place && /^[a-z]$/i.test(letter) ? letter.toUpperCase() : place
  const held = [ctrlKey && 'Ctrl', altKey && 'Alt', shiftKey && 'Shift', metaKey && 'Super'].filter(Boolean)
  return key && held.length > 1 && (ctrlKey || metaKey) ? [...held, key].join('+') : null
}

const SIGNS: Record<string, string> = { Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Super: '⌘' }
const NAMES: Record<string, string> = {
  ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→', Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']',
  Semicolon: ';', Quote: "'", Comma: ',', Period: '.', Slash: '/', Backslash: '\\', Backquote: '`',
}

/** How they stand on the keyboard. */
export const spoken = (keys: string, mac: boolean) =>
  keys.split('+').map((key) => (mac ? SIGNS[key] : key === 'Super' ? 'Win' : '') || NAMES[key] || key).join(mac ? '' : '+')
