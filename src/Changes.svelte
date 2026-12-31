<script lang="ts">
  import { changes } from './changes.ts'
  import Dialog from './Dialog.svelte'
  import { language, t } from './i18n.svelte.ts'
  import { read } from './news.svelte.ts'

  let { onclose, ongone }: { onclose: () => void; ongone?: () => void } = $props()
  read()

  const kinds = [
    ['new', 'New'],
    ['better', 'Better'],
    ['fixed', 'Fixed'],
  ] as const
  const date = (day: string) => new Date(`${day}T12:00`).toLocaleDateString(language.now, { day: 'numeric', month: 'long', year: 'numeric' })
</script>

<Dialog title={t("What's new")} wide={560} {onclose} {ongone}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
  <div class="card" tabindex="0" role="region" aria-label={t("What's new")} {@attach (el) => void el.toggleAttribute('autofocus', true)}>
    {#each changes as change (change.version)}
      <section>
        <h3>{change.version} <time datetime={change.day}>{date(change.day)}</time></h3>
        {#if change.brief}<p>{change.brief[language.now]}</p>{/if}
        {#each kinds.filter(([kind]) => change[kind]) as [kind, name] (kind)}
          <div class="kind">
            <h4>{t(name)}</h4>
            <ul>
              {#each change[kind] as line (line.en)}<li>{line[language.now]}</li>{/each}
            </ul>
          </div>
        {/each}
      </section>
    {/each}
  </div>
</Dialog>

<style>
  .card {
    max-height: min(500px, calc(100vh - 76px));
    padding: 18px 24px 24px;
    overflow-y: auto;
    user-select: text;
    -webkit-user-select: text;
  }

  .card:focus-visible {
    outline-offset: -2px;
  }

  section + section {
    margin-top: 28px;
    padding-top: 22px;
    border-top: 1px solid var(--line);
  }

  h3 {
    display: flex;
    gap: 12px;
    align-items: baseline;
    margin: 0 0 6px;
    font-size: 33px;
    font-weight: 500;
    letter-spacing: -0.04em;
    line-height: 1.3;
  }

  time {
    font-size: 13px;
    font-weight: 400;
    letter-spacing: 0;
    color: var(--mid);
  }

  p {
    margin: 0;
    font-size: 14.5px;
    line-height: 1.6;
    text-wrap: pretty;
  }

  .kind {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr);
    margin-top: 18px;
    line-height: 1.55;
  }

  h4 {
    margin: 0;
    font-size: 13px;
    font-weight: 400;
    color: var(--low);
  }

  ul {
    display: grid;
    gap: 9px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    font-size: 13.5px;
    color: var(--mid);
    text-wrap: pretty;
  }

  p:lang(th),
  .kind:lang(th) {
    line-height: 1.7;
  }
</style>
