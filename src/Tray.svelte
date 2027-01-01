<script lang="ts">
  import type { Entry } from './api.ts'
  import Cartridge from './Cartridge.svelte'
  import { art } from './faces.svelte.ts'
  import { called, sum, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { ok } from './steady.ts'

  /** The apps, and after a gap what belongs to the system or to nobody known. `stack`: the title is above, not beside. */
  type Props = { apps: Entry[]; rest: Entry[]; picked: string | null; stack?: boolean; onpick: (id: string) => void }
  let { apps, rest, picked, stack = false, onpick }: Props = $props()

  const all = $derived([...apps, ...rest])
  const said = (e: Entry) => `${e.ports[0]} ${called(e, language.now)}${e.state === 'Running' ? '' : ` (${t({ Stopped: 'stopped', Stopping: 'stopping', Starting: 'starting' }[e.state] as 'stopped')})`}`
</script>

{#if all.length}
  <section class={{ tray: true, stack }} aria-label={t('Apps')} tabindex="-1">
    <p>{t('Apps')} {all.length} <span>{weight(sum(all.filter((e) => e.state !== 'Stopped')))}</span></p>
    <div>
      {#each all as e (e.id)}
        <button class={{ first: e === rest[0] && apps.length > 0 }} data-id={e.id} data-tip={said(e)} aria-label={said(e)} aria-pressed={e.id === picked} onclick={(click) => ok(e.id, click.detail, performance.now()) && onpick(e.id)}>
          <Cartridge art={art(e)} size={stack ? 0.9 : 0.84} dim={e.state !== 'Running'} />
        </button>
      {/each}
    </div>
  </section>
{/if}

<style>
  section {
    display: flex;
    flex: none;
    gap: 14px;
    align-items: center;
    padding: 8px 10px 8px 16px;
    border-radius: 8px;
    background: var(--well);
  }

  section:focus-visible {
    outline-offset: -2px;
  }

  p {
    flex: none;
    margin: 0;
    white-space: nowrap;
  }

  p span {
    margin-left: 4px;
    font-size: 12px;
    color: var(--mid);
  }

  div {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    max-height: 52px; /* two rows, the others scroll */
    overflow-y: auto;
  }

  button {
    display: grid;
    place-items: center;
    width: 23px;
    height: 26px;
    border-radius: 6px;
  }

  button:hover {
    background: color-mix(in srgb, var(--pick) 55%, transparent);
  }

  button[aria-pressed='true'] {
    background: var(--pick);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .first {
    margin-left: 12px;
  }

  .stack {
    display: block;
    padding: 10px 12px;
  }

  .stack p {
    display: flex;
    justify-content: space-between;
    margin-bottom: 5px;
  }

  .stack div {
    max-height: 56px;
    margin: 0 -4px;
  }

  .stack button {
    width: 27.6px;
    height: 28px;
  }
</style>
