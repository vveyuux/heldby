<script lang="ts">
  import type { Entry, Yes } from './api.ts'
  import Cartridge from './Cartridge.svelte'
  import { age, list, shade, size } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { moved, ok } from './steady.ts'
  import type { Art } from './tones.ts'
  import { others, reasons, why, words } from './why.ts'

  type Props = {
    entry: Entry
    /** Every row on the screen: for the colour, and for the names of those that a stop may close too. */
    all: Entry[]
    art: Art
    selected?: boolean
    /** It is one of those that were searched for. */
    hit?: boolean
    onpick: () => void
    /** Stop it when it runs, else start it. */
    ontoggle: () => void
    /** For `stop`, or for `cancel` when the row is Starting. */
    onyes: (yes: Yes) => void
    onkeeper: () => void
    oncancel: () => void
    /** Copies the text, or without one what `line()` says. Tells if that is the whole command. */
    oncopy: (text?: string) => Promise<boolean>
  }
  let { entry, all, art, selected = false, hit = true, onpick, ontoggle, onyes, onkeeper, oncancel, oncopy }: Props = $props()

  const label = $derived(`${entry.ports[0]} ${entry.name}`)
  const running = $derived(entry.state === 'Running')
  const waits = $derived(entry.state === 'Starting' || entry.state === 'Stopping')
  const when = $derived.by(() => {
    if (entry.state === 'Starting') return t('starting')
    if (entry.state === 'Stopping') return t('stopping')
    return running ? age(Date.now() / 1000 - entry.started, language.now) : t('stopped')
  })
  // A stop is on its way: what the row said before is over.
  const fail = $derived(entry.state === 'Stopping' ? null : entry.fail)
  const rest = $derived(entry.state === 'Stopped' ? entry.rest : null)
  const service = $derived(reasons(fail).find((reason) => reason.code === 'service'))
  const failed = $derived(JSON.stringify(entry.fail))

  let copied = $state<string | null>(null)
  let part = $state(false)
  async function copy(text = '') {
    const whole = await oncopy(text || undefined).catch(() => null)
    if (whole === null) return
    part = !whole
    copied = text
    setTimeout(() => (copied = null), 2000)
  }

  // Another reason stands where the last one was, so a click on its way is not meant for it.
  let before = 'null'
  $effect(() => {
    if (failed !== before) moved([entry.id], performance.now())
    before = failed
  })

  /** For every button that stops something. */
  const press = (run: () => void) => ({
    onclick: (e: MouseEvent) => {
      if (ok(entry.id, e.detail, performance.now())) run()
    },
    onkeydown: (e: KeyboardEvent) => {
      if (e.repeat && e.key === 'Enter') e.preventDefault()
    },
  })
</script>

{#snippet copier(text?: string)}
  <button class="gh" onclick={() => copy(text)}>
    <span class={{ gone: copied === (text ?? '') }}>{t('Copy command')}</span>
    <span class={{ gone: copied !== (text ?? '') }}>{t('Copied')}</span>
  </button>
{/snippet}

<li
  data-id={entry.id}
  class={{ selected, off: entry.state === 'Stopped', gone: !hit }}
  inert={!hit}
  style:--c={shade(entry, all)}
>
  <div class="all">
    <div class="line">
      <button class="pick" aria-current={selected} title={entry.name} onclick={onpick}>
        <b>
          {entry.ports[0]}
          {#if entry.ports.length > 1}<small class="m" title={entry.ports.join(', ')}>+{entry.ports.length - 1}</small>{/if}
        </b>
        <span class="name"><Cartridge {art} dim={entry.state === 'Stopped'} /><span>{entry.name}</span></span>
        <span class={{ m: true, old: entry.old && running }}>{when}</span>
        {#if !entry.cancel}
          <span class="m mem">{running && entry.mem !== null ? size(entry.mem).join(' ') : ''}</span>
        {/if}
      </button>
      {#if entry.cancel}
        <button class="gh cancel" aria-label="{t('Cancel')} {label}" {...press(oncancel)}>{t('Cancel')}</button>
      {/if}
      {#if entry.locked}
        <i class="none"></i>
      {:else if entry.state !== 'Stopped' || entry.again === 'Switch'}
        <button
          class="switch"
          role="switch"
          aria-checked={running || entry.state === 'Starting'}
          aria-disabled={waits}
          aria-label={label}
          {...press(() => waits || ontoggle())}
        ></button>
      {:else if entry.again === 'Copy'}
        <button class="copy" aria-label="{t(copied === '' ? 'Copied' : 'Copy command')} {label}" title={t('Copy command')} onclick={() => copy()}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d={copied === '' ? 'M3 8.5l3.2 3.2L13 5' : 'M5.5 5.5h8v8h-8zM10.5 5.5v-3h-8v8h3'} />
          </svg>
        </button>
      {:else}
        <i class="none"></i>
      {/if}
    </div>

    {#key failed}
      {#if fail}
        <div class="note" role="alert">
          {#each reasons(fail) as reason, i (i)}
            <p class={{ warn: reason.code !== 'moved' }}>{words(reason, entry.ports[0], others(reason, entry, all, language.now), language.now)}</p>
            {#if reason.code === 'service'}<code>{reason.detail}</code>{/if}
          {/each}
          <div class="buttons">
            {#if service}{@render copier(service.detail)}{/if}
            {#if fail.ask === 'warned'}
              <button class="gh" aria-label="{t('Stop anyway')} {label}" {...press(() => onyes(fail.ask))}>{t('Stop anyway')}</button>
            {:else if fail.ask === 'force'}
              <button class="gh" aria-label="{t('Force close')} {label}" {...press(() => onyes(fail.ask))}>{t('Force close')}</button>
            {/if}
            {#if entry.keeper}
              <button class="gh" {...press(onkeeper)}><span class="cut">{t('Stop {name}', { name: entry.keeper })}</span></button>
            {/if}
            {#if entry.state === 'Stopped' && entry.again === 'Switch'}{@render copier()}{/if}
          </div>
        </div>
      {/if}
    {/key}
    {#if entry.locked && (entry.locked !== 'group' || selected)}
      <div class="note"><p>{why[`locked_${entry.locked}`]?.[language.now]}</p></div>
    {/if}
    {#if rest?.gone.length || rest?.still.length}
      <div class="note">
        {#if rest.gone.length}
          <p>{t("This also closed {names}. Starting this row won't bring it back.", { names: list(rest.gone, language.now) })}</p>
          {#if rest.line}
            <p>{t(rest.whole ? 'Run it in {dir}' : 'This command may not be complete. Run it in {dir}', { dir: rest.dir })}</p>
            {@render copier(rest.line)}
          {/if}
        {/if}
        {#if rest.still.length}
          <p>{t('Still running, without a port: {names}', { names: list(rest.still, language.now) })}</p>
        {/if}
      </div>
    {/if}
    {#if part && !rest?.line && entry.state === 'Stopped'}
      <div class="note" role="status"><p>{t('This command may not be complete.')}</p></div>
    {/if}
  </div>
</li>

<style>
  li {
    display: grid;
    grid-template-rows: 1fr;
    border-radius: 13px;
    list-style: none;
    transition: grid-template-rows 0.18s cubic-bezier(0.2, 0.8, 0.3, 1), opacity 0.15s;
  }

  li.gone {
    grid-template-rows: 0fr;
    opacity: 0;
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
    height: 39px;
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

  .pick:focus-visible {
    outline-offset: -2px;
  }

  b {
    font-size: 13.5px;
    font-weight: 500;
    line-height: 1.2;
  }

  small {
    display: block;
    line-height: 1;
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
    height: 39px;
  }

  .switch::before {
    content: '';
    position: absolute;
    left: 8px;
    top: 10.5px;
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
    top: 12.5px;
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

  svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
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

  /* Both texts of a button are always there, so it never changes its width. */
  .gh span {
    grid-area: 1 / 1;
  }

  .gh .gone {
    visibility: hidden;
  }

  .cut {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
