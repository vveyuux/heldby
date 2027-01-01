<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { Entry } from './api.ts'
  import { art } from './faces.svelte.ts'
  import { age, called, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import Num from './Num.svelte'
  import Stage from './Stage.svelte'
  import Took from './Took.svelte'

  type Props = {
    entry: Entry | null
    /** It is not on the map any more, and what happened to it, if that is news. */
    gone: boolean
    news: string
    /** Docker has not told the memory of its containers yet. */
    reading: boolean
    /** The window is open. */
    open: boolean
    copy: (id: string, text: string) => Promise<{ copied: boolean }>
    say: (text: () => string) => void
  }
  let { entry, gone, news, reading, open, copy, say }: Props = $props()

  const face = $derived(entry && art(entry))
  const runs = $derived(!!entry && !gone && (entry.state === 'Running' || entry.state === 'Stopping'))
  const port = $derived(entry?.ports[0] ?? 0)
  const also = $derived(entry && entry.ports.length > 1 && !entry.many.length ? t('Also on {ports}', { ports: '\n' }).split('\n') : null)
  const about = $derived(entry?.id.startsWith('docker:') ? t('Docker container') : '')
  const facts = $derived.by((): [string, string][] => {
    if (!entry) return []
    const command: [string, string][] = entry.cmd && !entry.many.length ? [[t('Started with'), entry.cmd]] : []
    if (gone) return command // nobody knows how it is now
    const time = entry.started ? age(Date.now() / 1000 - entry.started, language.now) : t('not known')
    const state = { Running: time, Stopping: t('stopping'), Starting: t('starting'), Stopped: t('stopped') }[entry.state]
    return [
      ...(entry.many.length ? [] : [[t('Running for'), state] as [string, string]]),
      [t('Memory'), !runs ? '0 MB' : entry.mem === null ? t(reading ? 'reading' : 'not known') : weight(entry.mem)],
      ...command,
    ]
  })

  /** What was copied last, for as long as its mark says so. */
  let took = $state('')
  let timer = 0
  async function take(text: string) {
    if (!(await copy(entry!.id, text)).copied) return say(() => t("It couldn't be copied."))
    say(() => t('Copied'))
    took = text
    clearTimeout(timer)
    timer = setTimeout(() => (took = ''), 2000)
  }

  /** Which cartridge it is. Every look brings a new entry, and a started program a new id, but it falls into its slot only once. */
  const what = $derived(face && entry && [port, entry.name, 'icon' in face ? face.icon.s : 'image' in face ? face.image : face.letter].join('\n'))
</script>

{#snippet number()}
  <Num text={`${port}`} step={3.4} off={!runs} still={!open} />
{/snippet}

<!-- A press copies all of it, also what is cut off. -->
{#snippet text(what: string, drawn?: Snippet)}
  <button class="copy" aria-label={t('Copy {name}', { name: what })} onclick={(e) => e.detail < 2 && take(what)}>
    {#if drawn}{@render drawn()}{:else}<span>{what}</span>{/if}
    <Took is="text" on={took === what} />
  </button>
{/snippet}

<section class="screen detail" tabindex="-1">
  {#if entry && open}
    <Stage art={face} {what} {runs} />
  {/if}
  {#if entry}
    <div class="info">
      <div class="top">
        {@render text(`${port}`, number)}
        <h2>
          {called(entry, language.now)}
          {#if entry.many.length}<span class="m">×{entry.many.length}</span>{/if}
          {#if also}<span class="m also">{also[0]}{#each entry.ports.slice(1) as one, i (one)}{i ? ', ' : ''}<button aria-label={t('Copy {name}', { name: one })} data-tip={t('Copy {name}', { name: one })} onclick={(e) => e.detail < 2 && take(`${one}`)}>{one}</button>{/each}{also[1]}</span>{/if}
        </h2>
      </div>
      <p class={{ news }}>{#if news || !entry.dir}{news || about}{:else}{@render text(entry.dir)}{/if}</p>
      <dl>
        {#each facts as [name, value] (name)}
          <div>
            <dt class="m">{name}</dt>
            <dd>{#if value === entry.cmd}{@render text(value)}{:else}{value}{/if}</dd>
          </div>
        {/each}
      </dl>
    </div>
  {:else}
    <p class="none">{t('What you choose is shown here.')}</p>
  {/if}
</section>

<style>
  section {
    position: relative;
    height: 155px;
    overflow: hidden;
  }

  section:focus-visible {
    outline-offset: -2px;
  }

  .info {
    position: absolute;
    inset: 12px 14px 12px 206px;
    display: flex;
    flex-direction: column;
  }

  .top {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  /* Ticks on their way to a shorter number go behind it. */
  h2 {
    position: relative;
    min-width: 0;
    background: var(--screen);
    overflow: hidden;
    margin: 0;
    font-size: 17px;
    font-weight: 500;
    line-height: 1.35;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h2 .m {
    font-weight: 400;
  }

  .also {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  p,
  dd {
    overflow: hidden;
    margin: 0;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .copy {
    display: flex;
    gap: 6px;
    align-items: center;
    max-width: 100%;
    color: inherit;
    transition:
      color 0.18s,
      scale 0.16s ease-out;
  }

  /* It gives way from the side it begins at, so the text keeps its place. */
  .copy:active {
    transform-origin: left;
    scale: 0.98;
  }

  .top .copy {
    flex: none;
  }

  .copy > span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .copy :global(svg) {
    width: 13px;
    height: 13px;
    color: var(--low);
  }

  .copy:hover,
  .also button:hover,
  .copy:hover :global(svg) {
    color: var(--ink);
  }

  .copy:focus-visible {
    outline-offset: -1px;
  }

  .also button {
    color: inherit;
    transition: color 0.18s;
  }

  @media (prefers-reduced-motion: reduce) {
    .copy:active {
      scale: none;
    }
  }

  p {
    margin-top: 4px;
    font-size: 12px;
    color: var(--low);
  }

  p.news {
    font-size: 13.5px;
    color: var(--mid);
    white-space: normal;
  }

  p.none {
    padding: 16px 17px;
    font-size: 13.5px;
    color: var(--mid);
  }

  dl {
    display: flex;
    gap: 24px;
    margin: auto 0 0;
  }

  dl div {
    flex: none;
    min-width: 0;
  }

  dl div:last-child {
    flex: 0 1 auto;
  }

  dt {
    color: var(--low);
  }
</style>
