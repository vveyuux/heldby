<script lang="ts">
  import { untrack } from 'svelte'
  import type { Entry } from './api.ts'
  import Cartridge from './Cartridge.svelte'
  import { art } from './faces.svelte.ts'
  import { age, called, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { look } from './look.svelte.ts'
  import Num from './Num.svelte'
  import { scene } from './scene.ts'
  import { click } from './sound.ts'

  type Props = {
    entry: Entry | null
    /** It is not on the map any more, and what happened to it, if that is news. */
    gone: boolean
    news: string
    /** The window is open. */
    open: boolean
  }
  let { entry, gone, news, open }: Props = $props()

  const face = $derived(entry && art(entry))
  const runs = $derived(!!entry && !gone && (entry.state === 'Running' || entry.state === 'Stopping'))
  const port = $derived(entry?.ports[0] ?? 0)
  const also = $derived(entry && entry.ports.length > 1 && !entry.many.length ? t('Also on {ports}', { ports: entry.ports.slice(1).join(', ') }) : '')
  const about = $derived(entry ? entry.dir || (entry.id.startsWith('docker:') ? t('Docker container') : '') : '')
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

  let stage = $state.raw<ReturnType<typeof scene>>(null)
  let slow = $state(false)
  $effect.pre(() => {
    if (!open) slow = false // the computer may only have been busy
  })
  function draw(host: HTMLElement) {
    const it = (stage = scene(host, { cx: 0.62, cy: 0.6, zoom: 0.86, onSeat: click, onSlow: () => (slow = true) }))
    return () => {
      stage = null
      it?.destroy()
    }
  }
  $effect(() => {
    void look.tint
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

<section class="screen detail" tabindex="-1">
  {#if entry && open}
    <div class="stage" aria-hidden="true">
      {#if !slow}<div {@attach draw}></div>{/if}
      {#if !stage && face}<Cartridge art={face} size={5} dim={!runs} />{/if}
    </div>
  {/if}
  {#if entry}
    <div class="info">
      <div class="top">
        <Num text={`${port}`} step={3.4} off={!runs} still={!open} />
        <h2>
          {called(entry, language.now)}
          {#if entry.many.length}<span class="m">×{entry.many.length}</span>{/if}
          {#if also}<span class="m also">{also}</span>{/if}
        </h2>
      </div>
      <p class={{ news }}>{news || about}</p>
      <dl>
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
    height: 155px;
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
    top: 20px;
    left: 56px;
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

  /* All of it can be selected. */
  p,
  dd {
    overflow: hidden;
    margin: 0;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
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
