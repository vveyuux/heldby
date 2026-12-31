<script lang="ts">
  import { untrack } from 'svelte'
  import { openUrl } from '@tauri-apps/plugin-opener'
  import type { Entry } from './api.ts'
  import Cartridge from './Cartridge.svelte'
  import { art } from './faces.svelte.ts'
  import { age, called, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { isDark, look } from './look.svelte.ts'
  import { stoppable } from './pick.ts'
  import { scene } from './scene.ts'
  import { click } from './sound.ts'
  import { press } from './steady.ts'

  type Props = {
    entry: Entry | null
    /** It is not on the map any more, and what happened to it, if that is news. */
    gone: boolean
    news: string
    /** The window is open. */
    open: boolean
    copy: (id: string, text: string) => Promise<{ copied: boolean }>
    say: (text: () => string) => void
    onstop: (entry: Entry) => void
    onstart: (entry: Entry) => void
    oncancel: (entry: Entry) => void
  }
  let { entry, gone, news, open, copy, say, onstop, onstart, oncancel }: Props = $props()

  const face = $derived(entry && art(entry))
  const runs = $derived(!!entry && !gone && (entry.state === 'Running' || entry.state === 'Stopping'))
  const port = $derived(entry?.ports[0] ?? 0)
  const stopping = $derived(entry?.state === 'Stopping')
  const stops = $derived(!!entry && (stoppable(entry) || stopping))
  /** For the two beside Stop: they are other buttons when they slide. */
  const beside = $derived(`${entry?.id}:${stops}`)
  /** Its other ports come first, as a long folder is cut off. */
  const about = $derived(
    !entry
      ? ''
      : [
          entry.ports.length > 1 && !entry.many.length && t('Also on {ports}', { ports: entry.ports.slice(1).join(', ') }),
          entry.dir || (entry.id.startsWith('docker:') && t('Docker container')),
        ]
          .filter(Boolean)
          .join(' · '),
  )
  const link = $derived(`http://localhost:${port}`)
  const facts = $derived.by((): [string, string][] => {
    if (!entry) return []
    const command: [string, string][] = entry.cmd && !entry.many.length ? [[t('Started with'), entry.cmd]] : []
    if (gone) return command // nobody knows how it is now
    const time = entry.started ? age(Date.now() / 1000 - entry.started, language.now) : t('not known')
    const state = { Running: time, Stopping: t('stopping'), Starting: t('starting'), Stopped: t('stopped') }[entry.state]
    return [
      ...(entry.many.length ? [] : [[t('Running for'), state] as [string, string]]),
      [t('Memory'), !runs ? '0 MB' : entry.mem === null ? t('not known') : weight(entry.mem)],
      ...command,
    ]
  })

  let copied = $state(false)
  let timer = 0
  $effect(() => {
    void link
    copied = false
  })
  async function take() {
    const text = link
    if (!(await copy(entry!.id, text)).copied) return say(() => t("The link couldn't be copied: {link}", { link: text }))
    copied = true
    clearTimeout(timer)
    timer = setTimeout(() => (copied = false), 2000)
  }

  let stage = $state.raw<ReturnType<typeof scene>>(null)
  let slow = $state(false)
  $effect.pre(() => {
    if (!open) slow = false // the computer may only have been busy
  })
  function draw(host: HTMLElement) {
    const it = (stage = scene(host, { cx: 0.573, cy: 0.6, zoom: 0.9, onSeat: click, onSlow: () => (slow = true) }))
    return () => {
      stage = null
      it?.destroy()
    }
  }
  $effect(() => {
    void [look.tint, isDark()]
    stage?.ground()
  })
  $effect(() => stage?.lit(runs))
  /** Which cartridge it is. Every look brings a new entry, and a started program a new id, but it falls into its slot only once. */
  const what = $derived(face && entry && [port, entry.name, 'icon' in face ? face.icon.s : 'image' in face ? face.image : face.letter].join('\n'))
  $effect(() => {
    const it = stage
    if (it && what && !what.endsWith('\n')) untrack(() => void it.show(face!)) // an empty letter is a picture on its way
  })
</script>

<section class="card detail" tabindex="-1">
  {#if entry && open}
    <div class="stage" aria-hidden="true">
      {#if !slow}<div {@attach draw}></div>{/if}
      {#if !stage && face}<Cartridge art={face} size={5} dim={!runs} />{/if}
    </div>
  {/if}
  {#if entry}
    <div class="info">
      <div class="top">
        <h2>
          {port} <span>{called(entry, language.now)}</span>
          {#if entry.many.length}<small class="m">×{entry.many.length}</small>{/if}
        </h2>
        {#if gone}
          <!-- Nothing to press until another row is chosen. -->
        {:else if runs && !entry.many.length && entry.kind !== 'System' && entry.kind !== 'Unknown'}
          <button class="gh" data-id="open:{beside}" {...press(`open:${beside}`, () => openUrl(link).catch(() => say(() => t("The browser didn't open. Copy the link instead."))))}>{t('Open')}</button>
          <button class="gh both" data-id="copy:{beside}" {...press(`copy:${beside}`, take)}>
            <span class={{ gone: copied }}>{t('Copy link')}</span>
            <span class={{ gone: !copied }}>{t('Copied')}</span>
          </button>
          {#if stops}
            {#key entry.id}
              <!-- It keeps its place while it stops, or the others would slide under the second click. -->
              <button class="go" aria-disabled={stopping} data-id="stop:{entry.id}" {...press(`stop:${entry.id}`, () => stopping || onstop(entry))}>{t('Stop {name}', { name: port })}</button>
            {/key}
          {/if}
        {:else if entry.cancel}
          <button class="gh" data-id="cancel:{entry.id}" {...press(`cancel:${entry.id}`, () => oncancel(entry))}>{t('Cancel')}</button>
        {:else if entry.state === 'Stopped' && entry.again === 'Switch'}
          <button class="gh" data-id="start:{entry.id}" {...press(`start:${entry.id}`, () => onstart(entry))}>{t('Start again')}</button>
        {/if}
      </div>
      <p class={{ news }}>{news || about}</p>
      <dl style:grid-template-columns={facts.length === 3 ? 'minmax(max-content, 1fr) minmax(max-content, 1fr) minmax(0, 1.9fr)' : null}>
        {#each facts as [name, value] (name)}
          <div>
            <dt class="m">{name}</dt>
            <dd>{value}</dd>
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
    height: 196px;
    overflow: hidden;
  }

  section:focus-visible {
    outline-offset: -2px;
  }

  .stage,
  .stage > div {
    position: absolute;
    inset: 0;
  }

  /* In the place of the scene. */
  .stage > :global(i) {
    position: absolute;
    top: 40px;
    left: 60px;
  }

  .info {
    position: absolute;
    inset: 15px 16px 14px 236px;
    display: flex;
    flex-direction: column;
  }

  .top {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    min-height: 28px;
  }

  h2 {
    flex: 1 1 130px;
    overflow: hidden;
    margin: 0;
    font-size: 14.5px;
    font-weight: 450;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h2 span {
    margin-left: 5px;
    color: var(--mid);
  }

  .both {
    display: grid;
    align-content: center;
  }

  .go {
    height: 28px;
  }

  .go[aria-disabled='true'] {
    opacity: 0.5;
  }

  /* Two lines, and all of it can be selected. */
  p,
  dd {
    display: -webkit-box;
    overflow: hidden;
    margin: 0;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }

  p {
    font: 400 11.5px/1.5 'Geist Mono Variable', 'Anuphan', ui-monospace, monospace;
    color: var(--mid);
  }

  p.news,
  p.none {
    font: inherit;
  }

  .none {
    padding: 16px 17px;
  }

  dl {
    display: grid;
    grid-auto-columns: 1fr;
    grid-auto-flow: column;
    gap: 4px;
    margin: auto 0 0;
  }

  dl div {
    min-width: 0;
    padding: 9px 12px 10px;
    border-radius: 12px;
    background: light-dark(#ffffffb8, #0d0e0db3); /* the light of the scene is seen through it */
    box-shadow: 0 0 0 1px light-dark(#0000000d, #0000) inset;
  }

  dt {
    overflow: hidden;
    text-overflow: ellipsis;
    color: light-dark(#4a4b45, #a9aaa3);
  }

  dd {
    margin-top: 2px;
    font-size: 15px;
    font-weight: 450;
    line-height: 1.25;
  }
</style>
