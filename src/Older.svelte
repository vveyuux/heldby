<script lang="ts">
  import type { Entry } from './api.ts'
  import { age, called, sum, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { press } from './steady.ts'

  /** `entries` are the ones that one press stops, and null before anything was read. */
  let { entries, busy, onpick, onstop }: { entries: Entry[] | null; /** They are being stopped. */ busy: boolean; onpick: (id: string) => void; onstop: (entries: Entry[]) => void } = $props()

  const button = $derived(`old:${entries?.map((e) => e.id).join()}`)
  const says = $derived(entries?.length ? `${entries.length > 1 ? t('Stop all {n}', { n: entries.length }) : t('Stop {name}', { name: entries[0].ports[0] })} · ${t('{size} back', { size: weight(sum(entries)) })}` : undefined)
</script>

<section class="older" tabindex="-1">
  <header>
    <h2>{t('Older than a day')}</h2>
    {#if entries?.length || busy}
      <button class="switch" role="switch" aria-checked={!busy} aria-disabled={busy} aria-label={[t('Older than a day'), says].filter(Boolean).join(', ')} data-id={button} data-tip={says} {...press(button, () => busy || onstop(entries!))}></button>
    {/if}
  </header>
  {#if entries?.length}
    <ul>
      {#each entries as entry (entry.id)}
        <li>
          <button onclick={() => onpick(entry.id)}>
            <b>{entry.ports[0]}</b>
            <span class="name">{called(entry, language.now)}</span>
            <span class="m old">{age(Date.now() / 1000 - entry.started, language.now)}</span>
            <span class="m mem">{entry.mem === null ? '' : weight(entry.mem)}</span>
          </button>
        </li>
      {/each}
    </ul>
  {:else if entries && !busy}
    <p>{t('Nothing has been left on.')}</p>
  {/if}
</section>

<style>
  section {
    --high: 28px;
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding-left: 8px;
  }

  section:focus-visible {
    border-radius: 6px;
  }

  header {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    height: 28px;
    padding-right: 3px;
  }

  h2 {
    margin: 0;
    font-size: 13.5px;
    font-weight: 450;
  }

  ul {
    min-height: 0;
    margin: 0 -7px 0 0;
    padding: 0;
    overflow-y: scroll; /* as in every list, so a longer one is not narrower */
    list-style: none;
  }

  li button {
    display: flex;
    gap: 8px;
    align-items: center;
    width: 100%;
    height: 23px;
    padding-right: 10px;
    text-align: left;
  }

  li button:focus-visible {
    border-radius: 6px;
    outline-offset: -2px;
  }

  b {
    flex: none;
    width: 42px;
    font-weight: 500;
  }

  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--name);
  }

  li button:hover .name {
    color: var(--ink);
  }

  .mem {
    min-width: 50px;
    text-align: right;
  }

  .old {
    color: var(--warn);
  }

  p {
    margin: 0;
    color: var(--mid);
  }
</style>
