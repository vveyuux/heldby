<script lang="ts">
  import { installUpdate, putOffUpdate } from './api.ts'
  import { t } from './i18n.svelte.ts'
  import { press, steadily } from './steady.ts'
  import { updates } from './update.svelte.ts'
  import Why from './Why.svelte'

  type Props = {
    /** How many stopped programs would be lost. */
    stopped: number
    /** Can its window be seen? A question does not wait for the next time. */
    open: boolean
    /** It can be put off, as it came by itself. */
    later?: boolean
  }
  let { stopped, open, later = false }: Props = $props()
  const id = $props.id()

  let asked = $state(false)
  const asks = $derived((asked || updates.more) && stopped > 0 && !updates.busy)
  /** Another number is another question, and so another button. */
  const go = $derived(`update:${id}:${asks ? stopped : ''}`)
  $effect(() => {
    if (!open) asked = false
  })

  async function install() {
    if (updates.busy) return
    if (stopped && !asks) return steadily(() => (asked = true))
    const lost = asks ? stopped : 0
    asked = false
    await installUpdate(lost).catch(() => {}) // `updates` says why
  }
</script>

<div role="group" aria-label={t('Update')}>
  <div class="text" role="status">
    {#if updates.busy && updates.installed === updates.ready}
      {t('{version} is installed. HeldBy opens again by itself.', { version: updates.ready })}
    {:else if updates.busy}
      {t('Installing {version}. HeldBy opens again by itself.', { version: updates.ready })}
    {:else if asks}
      {t("After this, HeldBy can't start the {n} you stopped again.", { n: stopped })}
    {:else if updates.fail}
      <Why fail={updates.fail} />
    {:else}
      {t('HeldBy {version} is ready', { version: updates.ready })}
    {/if}
  </div>
  {#if later}
    <button class="gh" data-id="later:{id}" aria-disabled={updates.busy} {...press(`later:${id}`, () => void (updates.busy || putOffUpdate().catch(() => {})))}>{t('Later')}</button>
  {/if}
  {#if updates.ready}
    <button class="go" data-id={go} aria-disabled={updates.busy} {...press(go, install)}>{t(asks ? 'Update anyway' : 'Update')}</button>
  {/if}
</div>

<style>
  div[role='group'] {
    display: flex;
    gap: 6px;
    align-items: center;
    min-height: 48px;
    padding: 8px 10px 8px 17px;
  }

  .text {
    flex: 1;
    min-width: 0;
    margin-right: 6px;
    overflow-wrap: anywhere;
    text-wrap: balance; /* or Thai leaves half a word on the last line */
  }

  .go,
  .gh {
    flex: none;
    height: 28px;
  }

  [aria-disabled='true'] {
    opacity: 0.5;
  }
</style>
