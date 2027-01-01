<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { findUpdate, type Fail } from './api.ts'
  import { changes } from './changes.ts'
  import Dialog from './Dialog.svelte'
  import { language, t } from './i18n.svelte.ts'
  import { read } from './news.svelte.ts'
  import Update from './Update.svelte'
  import { updates } from './update.svelte.ts'
  import Why from './Why.svelte'

  type Props = {
    /** How many stopped programs an update would lose. */
    stopped: number
    /** It looks for a new version at once. */
    look?: boolean
    onclose: () => void
    ongone?: () => void
  }
  let { stopped, look = false, onclose, ongone }: Props = $props()
  read()

  let looking = $state(false)
  let found = $state<'nothing' | Fail | null>(null)
  let card = $state<HTMLElement>()!
  async function check() {
    if (looking) return
    looking = true
    found = null
    try {
      if (!(await findUpdate())) found = 'nothing'
    } catch (fail) {
      found = fail as Fail
    }
    looking = false
  }
  // One button comes for the other then, and Enter must not land on it.
  $effect.pre(() => {
    void updates.ready
    if (card?.closest('dialog')!.contains(document.activeElement)) void tick().then(() => document.activeElement === document.body && card.focus())
  })
  onMount(() => void (look && updates.able && !updates.ready && check()))

  const kinds = [
    ['new', 'New'],
    ['better', 'Better'],
    ['fixed', 'Fixed'],
  ] as const
  const date = (day: string) => new Date(`${day}T12:00`).toLocaleDateString(language.now, { day: 'numeric', month: 'long', year: 'numeric' })
</script>

<Dialog title={t("What's new")} wide={560} {onclose} {ongone}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
  <div class={{ card: true, list: true, short: updates.able }} bind:this={card} tabindex="0" role="region" aria-label={t("What's new")} {@attach (el) => void el.toggleAttribute('autofocus', true)}>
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
  {#if updates.busy || updates.ready}
    <div class="card low"><Update {stopped} open /></div>
  {:else if updates.able}
    <div class="card low check">
      <div role="status">
        {#if looking}{t('Checking')}{:else if found === 'nothing'}{t('This is the newest version.')}{:else if found || updates.fail}<Why fail={(found || updates.fail)!} />{/if}
      </div>
      <button class="gh" aria-disabled={looking} onclick={check}>{t('Check for updates')}</button>
    </div>
  {/if}
</Dialog>

<style>
  .low {
    margin-top: 3px;
  }

  .list {
    max-height: min(500px, calc(100vh - 76px));
    padding: 18px 24px 24px;
    overflow-y: auto;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }

  /* What is below it has its place, also for a reason in three lines. */
  .short {
    max-height: min(500px, calc(100vh - 150px));
  }

  .check {
    display: flex;
    gap: 12px;
    align-items: center;
    min-height: 48px;
    padding: 8px 10px 8px 17px;
  }

  .check > div {
    flex: 1;
    min-width: 0;
  }

  .check button {
    flex: none;
  }

  [aria-disabled='true'] {
    opacity: 0.5;
  }

  .list:focus-visible {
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
    font-size: 13.5px;
    font-weight: 400;
    letter-spacing: 0;
    color: var(--mid);
  }

  p {
    margin: 0;
    font-size: 13.5px;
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
    font-size: 13.5px;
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
