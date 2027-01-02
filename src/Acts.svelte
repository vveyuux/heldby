<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener'
  import type { Entry } from './api.ts'
  import { weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { stoppable } from './pick.ts'
  import Sign from './Sign.svelte'
  import Took from './Took.svelte'
  import { leave } from './sound.ts'
  import { press } from './steady.ts'
  import { why } from './why.ts'

  /** What can be done with the chosen one. */
  type Props = {
    entry: Entry
    /** The number that was typed, when it is another one of its. */
    port?: number
    /** Only the one button, and the key that does the same. */
    brief?: boolean
    /** It has a row, which says why it cannot be stopped. */
    told: boolean
    copy: (id: string, text: string) => Promise<{ copied: boolean }>
    say: (text: () => string) => void
    onstop: (entry: Entry) => void
    onstart: (entry: Entry) => void
    oncancel: (entry: Entry) => void
  }
  let { entry, port = entry.ports[0], brief = false, told, copy, say, onstop, onstart, oncancel }: Props = $props()

  const stopping = $derived(entry.state === 'Stopping')
  const runs = $derived(entry.state === 'Running' || stopping)
  const stops = $derived(stoppable(entry) || stopping)
  /** For the two above Stop: they are other buttons for another row. */
  const beside = $derived(`${entry.id}:${stops}`)
  const link = $derived(`http://localhost:${port}`)

  let copied = $state(false)
  let timer = 0
  $effect(() => {
    void link
    copied = false
  })
  async function take() {
    const text = link
    if (!(await copy(entry.id, text)).copied) return say(() => t("The link couldn't be copied: {link}", { link: text }))
    copied = true
    clearTimeout(timer)
    timer = setTimeout(() => (copied = false), 2000)
  }
</script>

<section class={{ acts: true, brief }} tabindex="-1">
  {#if entry.locked && !told}<p>{why[`locked_${entry.locked}`]?.[language.now]}</p>{/if}
  {#if !brief && runs && !entry.many.length && entry.kind !== 'System' && entry.kind !== 'Unknown'}
    <button class="gh" data-id="open:{beside}" {...press(`open:${beside}`, () => openUrl(link).then(leave, () => say(() => t("The browser didn't open. Copy the link instead."))))}><Sign is="open" />{t('Open')}</button>
    <button class="gh" data-id="copy:{beside}" {...press(`copy:${beside}`, take)}>
      <Took is="copy" on={copied} />
      <span class="both"><span class={{ gone: copied }}>{t('Copy link')}</span><span class={{ gone: !copied }}>{t('Copied')}</span></span>
    </button>
  {/if}
  {#if stops}
    {#key entry.id}
      <!-- It keeps its place while it stops, or something else would be under the second click. -->
      <button class="go big" aria-disabled={stopping} data-id="stop:{entry.id}" {...press(`stop:${entry.id}`, () => stopping || onstop(entry))}>
        <Sign is="stop" /><b>{t('Stop {name}', { name: port })}</b>{#if entry.mem}<small>{t('{size} back', { size: weight(entry.mem) })}</small>{/if}{#if brief}<kbd aria-hidden="true">Enter</kbd>{/if}
      </button>
    {/key}
  {:else if entry.cancel}
    <button class="gh big" data-id="cancel:{entry.id}" {...press(`cancel:${entry.id}`, () => oncancel(entry))}><b>{t('Cancel')}</b></button>
  {:else if entry.state === 'Stopped' && entry.again === 'Switch'}
    <button class="gh big" data-id="start:{entry.id}" {...press(`start:${entry.id}`, () => onstart(entry))}><Sign is="start" /><b>{t('Start {name} again', { name: port })}</b></button>
  {/if}
</section>

<style>
  section {
    display: grid;
    flex: none;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
  }

  section:focus-visible {
    border-radius: 6px;
  }

  /* It comes up where it stays. Another row only changes what it says. */
  @media (prefers-reduced-motion: no-preference) {
    section {
      transition: opacity 0.16s, transform 0.24s cubic-bezier(0.2, 0.9, 0.3, 1);

      @starting-style {
        opacity: 0;
        transform: translateY(10px) scale(0.97);
      }

      /* There the body opens for it, see Popover. */
      &.brief {
        transform: none;
      }
    }
  }

  p {
    grid-column: 1 / -1;
    margin: 0;
    padding: 0 8px;
    font-size: 12px;
    color: var(--mid);
  }

  button {
    display: flex;
    gap: 7px;
    align-items: center;
    justify-content: center;
    height: 34px;
    padding: 0 6px;
  }

  .big {
    grid-column: 1 / -1;
    justify-content: flex-start;
    height: 46px;
    padding: 0 16px;
  }

  .big[aria-disabled='true'] {
    opacity: 0.5;
  }

  b {
    overflow: hidden;
    font-size: 17px;
    font-weight: 500;
    text-overflow: ellipsis;
  }

  small,
  kbd {
    margin-left: auto;
    font: inherit;
    font-size: 12px;
  }

  .brief small {
    margin-left: 2px;
  }

  .brief .big > :global(*) {
    opacity: var(--said, 1);
  }

  .both {
    display: grid;
  }
</style>
