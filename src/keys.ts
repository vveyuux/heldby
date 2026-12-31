export const MAC = typeof navigator !== 'undefined' && /Mac/.test(navigator.userAgent)

type Press = Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>

const PLAIN = /^(?:Key([A-Z])|Digit(\d)|(F\d{1,2}|Arrow(?:Up|Down|Left|Right)|Space|Minus|Equal|Bracket(?:Left|Right)|Semicolon|Quote|Comma|Period|Slash|Backslash|Backquote|Home|End|PageUp|PageDown))$/

/** The keys that are held, as Rust writes them. Null as long as they are too few: other apps need those with one. By the place of the key, as its letter depends on the language of the keyboard. */
export function pressed({ code, ctrlKey, altKey, shiftKey, metaKey }: Press): string | null {
  const key = code.match(PLAIN)?.slice(1).find(Boolean)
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
