<script lang="ts">
  import type { Entry } from './api.ts'
  import { age, sum, weight } from './format.ts'
  import { language, t } from './i18n.svelte.ts'
  import { press } from './steady.ts'

  /** `entries` are the ones that one press stops, and null before anything was read. */
  let { entries, onstop }: { entries: Entry[] | null; onstop: (entries: Entry[]) => void } = $props()

  const button = $derived(`old:${entries?.map((e) => e.id).join()}`)
</script>

<section class="card older" tabindex="-1">
  <div class="top">
    <h2>{t('Older than a day')}</h2>
    {#if !entries}
      <!-- Nobody knows yet. -->
    {:else if entries.length}
      {#key button}
        <button class="go" data-id={button} {...press(button, () => onstop(entries))}>
          {entries.length === 1 ? t('Stop {name}', { name: entries[0].ports[0] }) : entries.length === 2 ? t('Stop both') : t('Stop all {n}', { n: entries.length })}
        </button>
      {/key}
    {:else}
      <span class="pill free">{t('All clear')}</span>
    {/if}
  </div>
  {#if entries?.length}
    <ul>
      {#each entries as entry (entry.id)}
        <li>
          <b>{entry.ports[0]}</b>
          <span>{entry.name}</span>
          <span class="m old">{age(Date.now() / 1000 - entry.started, language.now)}</span>
          <span class="m">{entry.mem === null ? '' : weight(entry.mem)}</span>
        </li>
      {/each}
    </ul>
    <p class="m">{t('Frees {size}', { size: weight(sum(entries)) })}</p>
  {:else if entries}
    <p>{t('Nothing has been left on.')}</p>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    height: 196px;
    padding: 15px 16px 14px;
  }

  section:focus-visible {
    outline-offset: -2px;
  }

  .top {
    display: flex;
    gap: 9px;
    align-items: center;
    justify-content: space-between;
    height: 28px;
  }

  h2 {
    margin: 0;
    font-size: 13.5px;
    font-weight: 450;
  }

  .go {
    height: 28px;
  }

  ul {
    flex: 1;
    min-height: 0;
    margin: 8px -12px 6px 0;
    padding: 0 7px 0 0;
    overflow-y: scroll; /* as in every list, so a longer one is not narrower */
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 48px 1fr auto 64px;
    gap: 8px;
    align-items: center;
    height: 28px;
  }

  b {
    font-weight: 500;
  }

  li span:nth-child(2) {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--mid);
  }

  li .m:last-child {
    text-align: right;
  }

  .old {
    color: var(--warn);
  }

  p {
    margin: 0;
  }

  p:not(.m) {
    margin-top: 8px;
    color: var(--mid);
  }
</style>
