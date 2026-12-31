<script lang="ts">
  import { credits, type Credit } from './api.ts'
  import Dialog from './Dialog.svelte'
  import { t } from './i18n.svelte.ts'

  let { onclose }: { onclose: () => void } = $props()

  const texts = import.meta.glob<string>('./licences/*.txt', { query: '?raw', import: 'default', eager: true })
  const sets = [
    ['Simple Icons', 'CC0-1.0'],
    ['Lobe Icons', 'MIT'],
    ['Devicon', 'MIT'],
    ['SVG Logos', 'CC0-1.0'],
  ]
  let all = $state.raw<Credit[]>([])
  credits().then((now) => (all = now), () => {})
  // The other sets are credited as a whole, and so is Simple Icons where it is CC0.
  const own = $derived(all.filter((c) => c.source === 'si' && c.license !== 'CC0-1.0'))
  const licences = $derived([...new Set(all.map((c) => c.license))].sort())
</script>

<Dialog title={t('Credits')} wide={560} {onclose}>
  <section class="card">
    <p>{t('HeldBy shows icons from these sets.')}</p>
    <ul lang="en">
      {#each sets as [name, licence]}<li><span>{name}</span><small>{licence}</small></li>{/each}
    </ul>
    <p class="mid">{t('The names and logos belong to their owners. HeldBy is not part of them or backed by them.')}</p>
  </section>
  {#if all.length}
    <section class="card">
      <h3>{t('{n} icons with a licence of their own', { n: own.length })}</h3>
      <ul lang="en">
        {#each own as { title, license }}<li class="own"><span>{title}</span><small>{license}</small></li>{/each}
      </ul>
    </section>
    <section class="card">
      <h3>{t('Licences')}</h3>
      {#each licences as licence}
        <h4 lang="en">{licence}</h4>
        <pre lang="en">{texts[`./licences/${licence}.txt`]}</pre>
      {/each}
    </section>
  {/if}
</Dialog>

<style>
  section {
    padding: 14px 16px;
  }

  section + section {
    margin-top: 3px;
  }

  p,
  h3,
  h4 {
    margin: 0;
  }

  h3 {
    font-size: 13px;
    font-weight: 450;
    color: var(--mid);
  }

  h4 {
    margin-top: 14px;
    font-size: 13px;
    font-weight: 450;
  }

  ul {
    margin: 8px 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: 12px;
    justify-content: space-between;
  }

  li span {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  small,
  .mid {
    font-size: 12.5px;
    color: var(--mid);
  }

  small {
    flex: none;
  }

  pre {
    margin: 6px 0 0;
    font: 400 11px/1.5 'Geist Mono Variable', ui-monospace, monospace;
    white-space: break-spaces;
    overflow-wrap: anywhere;
    color: var(--mid);
    user-select: text;
    -webkit-user-select: text;
  }
</style>
