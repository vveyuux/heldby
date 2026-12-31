<script lang="ts">
  import type { Entry, Yes } from './api.ts'
  import { tick } from 'svelte'
  import type { Attachment } from 'svelte/attachments'
  import Cartridge from './Cartridge.svelte'
  import { colours } from './colours.svelte.ts'
  import { pieces } from './find.ts'
  import { age, called, list, shade, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { isPort } from './pick.ts'
  import { moved, ok, press } from './steady.ts'
  import type { Art } from './tones.ts'
  import { others, reasons, why, words } from './why.ts'

  /** `whole` is whether the command is complete, `copied` whether the clipboard took it. */
  type Copy = { text: string; whole: boolean; copied: boolean }
  type Props = {
    entry: Entry
    /** Every row on the screen: for the colour, and for the names of those that a stop may close too. */
    all: Entry[]
    art: Art
    selected?: boolean
    /** It is one of those that were searched for. */
    hit?: boolean
    /** What was searched for lights up. */
    q?: string
    /** A folded row can be opened, and is it now? */
    open?: boolean
    /** On the map: the row is slim, and this puts it in its place. */
    place?: Attachment<HTMLLIElement>
    /** The pointer is on another one. */
    dim?: boolean
    onpick: () => void
    /** Stop it when it runs, else start it. */
    ontoggle: () => void
    /** For `stop`, or for `cancel` when the row is Starting. */
    onyes: (yes: Yes) => void
    onkeeper: () => void
    oncancel: () => void
    /** Copies the text, or without one what `line()` says. Rejects when there is no command to read. */
    oncopy: (text?: string) => Promise<Copy>
  }
  let { entry, all, art, selected = false, hit = true, q = '', open, place, dim = false, onpick, ontoggle, onyes, onkeeper, oncancel, oncopy }: Props = $props()

  const port = $derived(`${entry.ports[0]}`)
  const name = $derived(called(entry, language.now))
  const label = $derived(`${port} ${name}`)
  const running = $derived(entry.state === 'Running')
  const waits = $derived(entry.state === 'Starting' || entry.state === 'Stopping')
  const when = $derived.by(() => {
    if (entry.many.length) return '' // each of them has its own
    if (entry.state === 'Starting') return t('starting')
    if (entry.state === 'Stopping') return t('stopping')
    if (running && !entry.started) return '' // nobody can say
    return running ? age(Date.now() / 1000 - entry.started, language.now) : t('stopped')
  })
  /** A slim row has room for one of the two: its memory, as long as nothing else matters more. */
  const brief = $derived(!!place && running && !entry.old && entry.mem !== null)
  // A stop is on its way: what the row said before is over.
  const fail = $derived(entry.state === 'Stopping' ? null : entry.fail)
  const rest = $derived(entry.state === 'Stopped' ? entry.rest : null)
  const service = $derived(reasons(fail).find((reason) => reason.code === 'service'))
  const lines = $derived(reasons(fail).map((reason) => words(reason, entry.ports[0], others(reason, entry, all, language.now), language.now)))
  /** What the person reads before the buttons under it. */
  const asked = $derived(JSON.stringify([fail, entry.keeper, lines]))
  /** All that decides which buttons there are. */
  const stands = $derived(JSON.stringify([asked, entry.state, entry.cancel, entry.locked, entry.again]))

  let copy = $state.raw<Copy | 'unread' | null>(null)
  /** Which text says "Copied" now: '' is the command of the row itself. */
  let copied = $state<string | null>(null)
  let timer = 0
  async function take(text = '') {
    copied = null
    copy = await oncopy(text || undefined).catch(() => 'unread' as const)
    if (copy === 'unread' || !copy.copied) return
    copied = text
    clearTimeout(timer)
    timer = setTimeout(() => (copied = null), 2000)
  }

  let pick: HTMLButtonElement
  $effect.pre(() => {
    void stands
    const at = document.activeElement
    if (!pick?.closest('li')!.contains(at)) return
    // Its button is gone. A new one in the same place must not get the next Enter.
    void tick().then(() => at!.isConnected || pick.focus({ preventScroll: true }))
  })
  // A click that was on its way when a button came or changed is not meant for it.
  let stood = ''
  $effect(() => {
    if (stands === stood) return // every look at the ports brings a new entry, mostly with new numbers only
    stood = stands
    moved([entry.id], performance.now())
    copy = copied = null
  })
</script>

{#snippet copier(text?: string)}
  <button class="gh" onclick={() => take(text)}>
    <span class={{ gone: copied === (text ?? '') }}>{t('Copy command')}</span>
    <span class={{ gone: copied !== (text ?? '') }}>{t('Copied')}</span>
  </button>
{/snippet}

<li
  data-id={entry.id}
  class={{ selected, off: entry.state === 'Stopped', gone: !hit, slim: !!place, dim }}
  inert={!hit}
  {@attach place}
  style:--c={shade(entry, all, colours())}
>
  <div class="all">
    <div class="line">
      <button class={{ pick: true, folds: open !== undefined }} aria-current={selected} aria-expanded={open} bind:this={pick} onclick={(e) => ok(entry.id, e.detail, performance.now()) && onpick()}>
        <b>
          {#if isPort(q) && port.startsWith(q)}<mark>{q}</mark>{port.slice(q.length)}{:else}{port}{/if}
          {#if entry.ports.length > 1 && !entry.many.length}<small class="m">+{entry.ports.length - 1}</small>{/if}
        </b>
        <span class="name">
          <Cartridge {art} dim={entry.state === 'Stopped'} />
          <span>
            {#each pieces(name, isPort(q) ? '' : q) as { part, hit }, i (i)}{#if hit}<mark>{part}</mark>{:else}{part}{/if}{/each}
          </span>
          {#if entry.many.length}<small class="m">×{entry.many.length}</small>{/if}
        </span>
        {#if !brief}<span class={{ m: true, old: entry.old && running }}>{when}</span>{/if}
        {#if !entry.cancel && (!place || brief)}
          <span class="m mem">{running && entry.mem !== null ? weight(entry.mem) : ''}</span>
        {/if}
        {#if open !== undefined}<svg viewBox="0 0 16 16" aria-hidden="true"><path d={open ? 'M4 6.5l4 4 4-4' : 'M6.5 4l4 4-4 4'} /></svg>{/if}
      </button>
      {#if entry.cancel}
        <button class="gh cancel" aria-label="{t('Cancel')} {label}" {...press(entry.id, oncancel)}>{t('Cancel')}</button>
      {/if}
      {#if open !== undefined}
        <!-- the whole row opens it -->
      {:else if entry.locked}
        <i class="none"></i>
      {:else if entry.state !== 'Stopped' || entry.again === 'Switch'}
        <button
          class="switch"
          role="switch"
          aria-checked={running || entry.state === 'Starting'}
          aria-disabled={waits}
          aria-label={label}
          {...press(entry.id, () => waits || ontoggle())}
        ></button>
      {:else if entry.again === 'Copy'}
        <button class="copy" aria-label="{t(copied === '' ? 'Copied' : 'Copy command')} {label}" onclick={() => take()}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d={copied === '' ? 'M3 8.5l3.2 3.2L13 5' : 'M5.5 5.5h8v8h-8zM10.5 5.5v-3h-8v8h3'} />
          </svg>
        </button>
      {:else}
        <i class="none"></i>
      {/if}
    </div>

    {#key asked}
      {#if fail}
        <div class="note" role="alert">
          {#each reasons(fail) as reason, i (i)}
            <p class={{ warn: reason.code !== 'moved' }}>{lines[i]}</p>
            {#if reason.code === 'service'}<code>{reason.detail}</code>{/if}
          {/each}
          <div class="buttons">
            {#if service}{@render copier(service.detail)}{/if}
            {#if fail.ask === 'warned'}
              <button class="gh" aria-label="{t('Stop anyway')} {label}" {...press(entry.id, () => onyes(fail.ask))}>{t('Stop anyway')}</button>
            {:else if fail.ask === 'force'}
              <button class="gh" aria-label="{t('Force close')} {label}" {...press(entry.id, () => onyes(fail.ask))}>{t('Force close')}</button>
            {/if}
            {#if entry.keeper}
              <button class="gh" {...press(entry.id, onkeeper)}><span class="cut">{t('Stop {name}', { name: entry.keeper })}</span></button>
            {/if}
            {#if entry.state === 'Stopped' && entry.again === 'Switch'}{@render copier()}{/if}
          </div>
        </div>
      {/if}
    {/key}
    {#if entry.locked && (entry.locked !== 'group' || (selected && !open))}
      <div class="note"><p>{why[`locked_${entry.locked}`]?.[language.now]}</p></div>
    {/if}
    {#if rest?.gone.length || rest?.still.length}
      <div class="note">
        {#if rest.gone.length}
          <p>{t('This also closed {names}. Starting this row starts only this one.', { names: list(rest.gone, language.now) })}</p>
          {#if rest.line}
            <p>
              {t(
                rest.whole
                  ? 'To start all of it again, copy the command and run it in {dir}'
                  : 'To start all of it again, copy the command and run it in {dir}. It may not be complete.',
                { dir: rest.dir },
              )}
            </p>
            {@render copier(rest.line)}
          {/if}
        {/if}
        {#if rest.still.length}
          <p>{t('Still running, without a port: {names}', { names: list(rest.still, language.now) })}</p>
        {/if}
      </div>
    {/if}
    {#if copy === 'unread'}
      <div class="note" role="alert"><p>{t("The command couldn't be read. Try again in a moment.")}</p></div>
    {:else if copy && !(copy.copied && copy.whole)}
      <div class="note" role="alert">
        {#if !copy.copied}
          <p>{t("It couldn't be copied. Select the command here and copy it yourself.")}</p>
          <code>{copy.text}</code>
        {/if}
        {#if !copy.whole}<p>{t('This command may not be complete.')}</p>{/if}
      </div>
    {/if}
  </div>
</li>

<style>
  li {
    --high: 39px;
    display: grid;
    grid-template-rows: 1fr;
    border-radius: 13px;
    list-style: none;
    transition: grid-template-rows var(--fold, 0s) cubic-bezier(0.2, 0.8, 0.3, 1), opacity var(--fold, 0s);
  }

  li.gone {
    grid-template-rows: 0fr;
    opacity: 0;
  }

  /* Its band ends beside it, with the colour of the row. */
  .slim {
    --high: 30px;
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    border-radius: 10px;
    transition: opacity 0.2s;
  }

  .slim .all::before {
    content: none;
  }

  .slim .pick {
    grid-template-columns: 44px minmax(0, 1fr) auto;
    padding-left: 8px;
    border-radius: 10px;
  }

  .slim .pick.folds {
    grid-template-columns: 44px minmax(0, 1fr) auto 37px;
  }

  .slim .note {
    padding: 0 10px 8px 8px;
  }

  .dim {
    opacity: 0.32;
  }

  .selected {
    background: var(--pick);
    --low: var(--mid); /* faint is too faint on this ground */
  }

  .all {
    position: relative;
    min-height: 0;
    overflow: hidden;
  }

  /* One column of the memory bar. */
  .all::before {
    content: '';
    position: absolute;
    left: 8px;
    top: 9.5px;
    width: 2.1px;
    height: 20px;
    background: repeating-linear-gradient(var(--c) 0 5px, transparent 5px 7.4px);
    transition: opacity 0.2s;
  }

  .off .all::before {
    opacity: 0.25;
  }

  .line {
    display: flex;
    align-items: center;
    height: var(--high);
    padding-right: 3px;
  }

  .pick {
    flex: 1;
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto 58px;
    gap: 9px;
    align-items: center;
    min-width: 0;
    height: 100%;
    padding: 0 1px 0 19px;
    border-radius: 13px;
    text-align: left;
  }

  .pick:has(+ .cancel) {
    grid-template-columns: 44px minmax(0, 1fr) auto;
  }

  .pick.folds {
    grid-template-columns: 44px minmax(0, 1fr) auto 58px 37px;
  }

  .folds svg {
    justify-self: center;
    color: var(--mid);
  }

  .pick:focus-visible {
    outline-offset: -2px;
  }

  b {
    font-size: 13.5px;
    font-weight: 500;
    line-height: 1.2;
  }

  b small {
    display: block;
    line-height: 1;
  }

  mark {
    background: none;
    color: var(--ink);
  }

  /* Next to what was searched for, the rest is less bright. */
  :is(b, .name span):has(mark) {
    color: var(--mid);
  }

  .name {
    display: flex;
    gap: 9px;
    align-items: center;
    color: var(--name);
  }

  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mem {
    text-align: right;
  }

  .old {
    color: var(--warn);
  }

  .off :is(b, .name) {
    color: var(--low);
  }

  .cancel {
    flex: none;
    margin-left: 9px;
  }

  /* The place to press is as high as the row and 46px wide, the switch in it is 30 by 18. */
  .switch,
  .copy,
  .none {
    flex: none;
    position: relative;
    width: 46px;
    height: var(--high);
  }

  .switch::before {
    content: '';
    position: absolute;
    left: 8px;
    top: calc(var(--high) / 2 - 9px);
    width: 30px;
    height: 18px;
    border-radius: 99px;
    background: var(--on);
    transition: background 0.2s;
  }

  .switch::after {
    content: '';
    position: absolute;
    left: 22px;
    top: calc(var(--high) / 2 - 7px);
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--knob);
    transition: left 0.22s cubic-bezier(0.3, 1.5, 0.5, 1), background 0.2s;
  }

  .switch[aria-checked='false']::before {
    background: var(--offbg);
  }

  .switch[aria-checked='false']::after {
    left: 10px;
    background: var(--offknob);
  }

  .switch[aria-disabled='true'] {
    opacity: 0.5;
  }

  .switch:focus-visible {
    outline: none;
  }

  .switch:focus-visible::before {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .copy {
    display: grid;
    place-items: center;
    color: var(--mid);
  }

  .copy:hover {
    color: var(--ink);
  }

  .copy:focus-visible {
    border-radius: 13px;
    outline-offset: -4px;
  }

  /* It takes its place at once, so that a row below never slides under the pointer. Only the text fades in. */
  .note {
    display: grid;
    justify-items: start;
    gap: 6px;
    padding: 0 14px 11px 72px;
    font-size: 12.5px;
    color: var(--mid);
    overflow-wrap: anywhere;
  }

  .note:lang(th) {
    line-height: 1.55;
  }

  @media (prefers-reduced-motion: no-preference) {
    .note {
      transition: opacity 0.15s;

      @starting-style {
        opacity: 0;
      }
    }
  }

  p {
    margin: 0;
    white-space: pre-line;
  }

  .warn {
    color: var(--warn);
  }

  code {
    font: 400 11.5px/1.45 'Geist Mono Variable', 'Anuphan', ui-monospace, monospace;
    color: var(--ink);
    user-select: text;
    -webkit-user-select: text;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
    max-width: 100%;
  }

  .buttons:empty {
    display: none;
  }

  .note .gh {
    display: grid;
    align-content: center;
    max-width: 100%;
    color: var(--ink);
  }

  .cut {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
