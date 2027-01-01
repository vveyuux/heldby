<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener'
  import type { ComponentProps } from 'svelte'
  import type { Entry } from './api.ts'
  import Cartridge from './Cartridge.svelte'
  import type { Desk } from './desk.svelte.ts'
  import Dialog from './Dialog.svelte'
  import { art } from './faces.svelte.ts'
  import { find, pieces } from './find.ts'
  import { language, t } from './i18n.svelte.ts'
  import { isDark } from './look.svelte.ts'
  import { digits } from './pick.ts'
  import type Row from './Row.svelte'
  import { put, trouble } from './settings.svelte.ts'
  import { isPane, may, search, sections, spaced, stopAllOf, sure, ways, type Pane, type Way } from './ways.ts'
  import { reasons, words as said } from './why.ts'

  type Props = {
    desk: Desk
    /** The windows there are, by the way that opens them. */
    panes: Partial<Record<Pane, () => void>>
    onshow: (id: string) => void
    onrename: (entry: Entry) => void
    copy: (id: string, text: string) => ReturnType<ComponentProps<typeof Row>['oncopy']>
    onclose: () => void
    ongone: () => void
  }
  let { desk, panes, onshow, onrename, copy, onclose, ongone }: Props = $props()

  // It stays as it was while it is open, or a row would move away under the next key.
  // svelte-ignore state_referenced_locally
  const rows = desk.all
  // svelte-ignore state_referenced_locally
  const made = ways(rows, t).filter(({ act }) => !isPane(act.do) || panes[act.do])
  const faces = new Map(rows.flatMap((e) => [e, ...e.many]).map((e) => [e.id, e]))
  const all = $derived(
    made.map((way) => {
      const e = faces.get(way.act.id!)
      return e ? { ...way, art: art(e), off: e.state === 'Stopped' } : { ...way, off: false }
    }),
  )

  const PAGE = 8
  let words = $state('')
  const parts = $derived(sections(search(all, rows, words)))
  const found = $derived(parts.flatMap((part) => part.ways))
  /** The words as they are lit, a Thai verb as a word of its own. */
  const lit = $derived(spaced(made, words))
  /** The one that Enter does, -1 for none. */
  let at = $state(sure(made, rows, ''))

  let field: HTMLInputElement
  let list: HTMLElement

  /** The one way out, so that what had the focus has it again, before anything else is done. */
  function close() {
    field.closest('dialog')!.close()
    onclose()
  }

  function type(next: string) {
    // A number typed while the keyboard writes Thai is still that number.
    words = next.split(' ').map((word) => digits(word, find(made, word).length > 0)).join(' ')
    at = sure(search(made, rows, words), rows, words)
    list.scrollTo(0, 0)
  }

  const option = (i: number) => list.querySelector(`#way-${i}`)!
  function move(to: number) {
    if (!found.length) return
    at = (to + found.length) % found.length
    option(at).scrollIntoView({ block: 'nearest' })
  }

  /** The list is old by now, so the row is looked up again. What cannot be done to it any more is not done. */
  function act({ act: { do: what, id }, port }: Way, from: Element) {
    if (what === 'theme') void theme(from) // while the list is there to spread from
    close()
    const now = desk.all.flatMap((e) => [e, ...e.many])
    const row = now.find((e) => e.id === id)
    /** It still holds the port that stood in the list. */
    const holds = (e: Entry) => e.ports.includes(port ?? faces.get(e.id)!.ports[0])
    if (isPane(what)) panes[what]!()
    else if (what === 'show') onshow(id!)
    else if (what === 'rename') {
      const its = desk.all.find((e) => e.group === id)
      if (its) onrename(its)
    } else if (what === 'stopAll') {
      const ids = new Set(stopAllOf(rows, id!).map((e) => e.id))
      const stop = now.filter((e) => ids.has(e.id) && may('stop', e) && holds(e))
      if (stop.length) void desk.halt(stop)
    } else if (!row || !may(what, row) || !holds(row)) return
    else if (what === 'open' || what === 'copy') void follow(what, row, port!)
    else {
      onshow(row.id) // what it says about a stop or a start stands in the row
      void (what === 'stop' ? desk.halt([row], { port }) : desk.run(row))
    }
  }

  /** Saved as in Appearance, and told when that did not work. */
  async function theme(from: Element) {
    await put('theme', isDark() ? 'light' : 'dark', from)
    const fail = trouble.now?.at === 'theme' ? trouble.now.fail : null
    if (fail) desk.say(() => reasons(fail).map((one) => said(one, 0, [], language.now)).join(' '))
  }

  async function follow(what: 'open' | 'copy', row: Entry, port: number) {
    const link = `http://localhost:${port}`
    if (what === 'open') await openUrl(link).catch(() => desk.say(() => t("The browser didn't open. Copy the link instead.")))
    else {
      const { copied } = await copy(row.id, link)
      desk.say(() => (copied ? t('Copied') : t("The link couldn't be copied: {link}", { link })))
    }
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.isComposing || event.keyCode === 229) return // of an input method, WebKit does not always say so
    if (event.key === 'ArrowDown') move(at + 1)
    else if (event.key === 'ArrowUp') move(at < 0 ? -1 : at - 1)
    else if (event.key === 'PageDown') move(Math.min(found.length - 1, at + PAGE))
    else if (event.key === 'PageUp') move(Math.max(0, at - PAGE))
    else if (event.key === 'Enter') {
      if (!event.repeat && found[at]) act(found[at], option(at))
    } else if (event.key !== 'Tab') return // the field is the only stop, so Tab stays
    event.preventDefault()
  }
</script>

<Dialog title={t('Find')} wide={560} bare onclose={close} {ongone}>
  <!-- A click beside the rows leaves the keys in the field. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="find" onclick={() => field.focus()}>
    <!-- svelte-ignore a11y_autofocus -->
    <input
      autofocus
      type="text"
      role="combobox"
      aria-expanded="true"
      aria-controls="ways"
      aria-activedescendant={found[at] ? `way-${at}` : undefined}
      aria-label={t('Find')}
      placeholder={t('Port, project or command')}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
      bind:this={field}
      bind:value={() => words, type}
      {onkeydown}
    />
    <!-- A press in the list leaves the keys in the field, which is why it needs no tabindex. -->
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class={{ card: true, ways: true }} id="ways" role="listbox" aria-label={t('Find')} bind:this={list} onmousedown={(e) => e.preventDefault()}>
      {#each parts as { name, from, ways }, p (name)}
        <div role="group" aria-labelledby="part-{p}">
          <h3 id="part-{p}">{name}</h3>
          {#each ways as way, n (way.act)}
            <!-- The field keeps the focus and has the keys. A double click on what opened this does nothing here. -->
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div id="way-{from + n}" class="way" role="option" tabindex="-1" aria-selected={from + n === at} onclick={(e) => e.detail < 2 && act(way, e.currentTarget)}>
              <span class="mark">
                {#if way.art}
                  <Cartridge art={way.art} dim={way.off} />
                {:else}
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 4l4 4-4 4" /></svg>
                {/if}
              </span>
              <span class="label">{#each pieces(way.label, lit) as { part, hit }, k (k)}{#if hit}<mark>{part}</mark>{:else}{part}{/if}{/each}</span>
              {#if way.kind}<small>{way.kind}</small>{/if}
            </div>
          {/each}
        </div>
      {:else}
        <p>{t('Nothing by that name.')}</p>
      {/each}
    </div>
    <footer class="m" aria-hidden="true">
      <span>↑↓ {t('Choose')}</span>
      <span>↵ {t('Do it')}</span>
      <span>esc {t('Cancel')}</span>
    </footer>
  </div>
</Dialog>

<style>
  .find {
    cursor: text;
    display: flex;
    flex-direction: column;
    gap: 3px;
    height: min(432px, calc(100vh - 32px));
  }

  input {
    flex: none;
    height: 44px;
    padding: 0 16px;
    border-radius: 6px;
    background: var(--card);
    font-size: 13.5px;
    caret-color: var(--go);
  }

  input::placeholder {
    color: var(--low);
  }

  .ways {
    flex: 1;
    min-height: 0;
    padding: 5px;
    overflow: hidden auto;
    scroll-padding-block: 5px;
  }

  h3 {
    margin: 0;
    padding: 10px 12px 5px 8px;
    overflow: hidden;
    font-size: 12px;
    font-weight: 400;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--low);
  }

  [role='group']:first-child h3 {
    padding-top: 4px;
  }

  /* With the first one its heading comes into sight. */
  h3 + .way {
    scroll-margin-top: 32px;
  }

  .way {
    display: flex;
    gap: 10px;
    align-items: center;
    height: 36px;
    padding: 0 12px 0 8px;
    border-radius: 6px;
  }

  .way:hover {
    background: var(--well);
  }

  .way[aria-selected='true'] {
    background: var(--pick);
  }

  .mark {
    display: grid;
    flex: none;
    place-items: center;
    width: 24px;
    color: var(--mid);
  }

  .mark svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  mark {
    background: none;
    color: var(--ink);
    font-weight: 600;
  }

  .label:has(mark),
  small {
    color: var(--mid);
  }

  small {
    flex: none;
    max-width: 40%;
    overflow: hidden;
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: 0;
    padding-top: 80px;
    text-align: center;
    color: var(--mid);
  }

  footer {
    display: flex;
    flex: none;
    gap: 16px;
    justify-content: flex-end;
    padding: 5px 12px 3px;
  }
</style>
