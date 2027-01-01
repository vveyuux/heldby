<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { findUpdate, type Fail } from './api.ts'
  import { changes } from './changes.ts'
  import Dialog from './Dialog.svelte'
  import { language, t } from './i18n.svelte.ts'
  import { svg } from './logo.ts'
  import { read } from './news.svelte.ts'
  import Num from './Num.svelte'
  import { chosen } from './settings.svelte.ts'
  import Stage from './Stage.svelte'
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
  /** Its cartridge has the icon that was chosen for the app. */
  const own = $derived(`data:image/svg+xml,${encodeURIComponent(svg(...(chosen.logo.split(' ') as [string, string]), chosen.tint))}`)
  const date = (day: string) => new Date(`${day}T12:00`).toLocaleDateString(language.now, { day: 'numeric', month: 'long', year: 'numeric' })
</script>

<Dialog title={t("What's new")} wide={760} {onclose} {ongone}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
  <div class={{ list: true, short: updates.able }} bind:this={card} tabindex="0" role="region" aria-label={t("What's new")} {@attach (el) => void el.toggleAttribute('autofocus', true)}>
    {#each changes as change, i (change.version)}
      <section>
        {#if i}
          <h3>{change.version} <time datetime={change.day}>{date(change.day)}</time></h3>
          {#if change.brief}<p>{change.brief[language.now]}</p>{/if}
        {:else}
          <!-- The newest one is a cartridge that has just been put in. -->
          <div class="screen first">
            <Stage art={{ image: own }} what={change.version} />
            <div>
              <h3><Num text={change.version} step={4.4} /><time datetime={change.day}>{date(change.day)}</time></h3>
              {#if change.brief}<p>{change.brief[language.now]}</p>{/if}
            </div>
          </div>
        {/if}
        {#each kinds.filter(([kind]) => change[kind]) as [kind, name] (kind)}
          {#if change.better || change.fixed}<h4>{t(name)}</h4>{/if}
          <ul>
            {#each change[kind] as line (line.en)}<li>{#if line.name}<b>{line.name[language.now]}</b>{/if}{line[language.now]}</li>{/each}
          </ul>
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
    margin-top: 8px;
  }

  .list {
    max-height: min(540px, calc(100vh - 76px));
    border-radius: 8px;
    overflow-y: auto;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }

  /* What is below it has its place, also for a reason in three lines. */
  .short {
    max-height: min(540px, calc(100vh - 150px));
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

  /* It has the keys from the start, and a ring around all of it says nothing. */
  .list:focus-visible {
    outline: none;
  }

  section + section {
    margin-top: 16px;
    padding-top: 20px;
    border-top: 1px solid var(--line);
  }

  .first {
    position: relative;
    display: flex;
    align-items: center;
    height: 155px;
    overflow: hidden;
  }

  .first > div:last-child {
    position: relative;
    padding: 0 20px 0 216px;
  }

  h3 {
    display: flex;
    gap: 14px;
    align-items: end;
    margin: 0;
    font-size: 17px;
    font-weight: 500;
  }

  section > :is(h3, p, h4) {
    padding: 0 14px;
  }

  time {
    font-size: 12px;
    font-weight: 400;
    line-height: 2;
    color: var(--mid);
  }

  p {
    margin: 0;
    line-height: 1.6;
    text-wrap: pretty;
  }

  .first p {
    margin-top: 10px;
  }

  h4 {
    margin: 18px 0 0;
    font-size: 12px;
    font-weight: 400;
    color: var(--low);
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 20px 22px;
    margin: 0;
    padding: 18px 14px 14px;
    list-style: none;
  }

  li {
    font-size: 12px;
    line-height: 1.55;
    color: var(--mid);
    text-wrap: pretty;
  }

  b {
    display: block;
    margin-bottom: 3px;
    font-size: 13.5px;
    font-weight: 500;
    color: var(--ink);
  }

  :is(p, li):lang(th) {
    line-height: 1.7;
  }
</style>
