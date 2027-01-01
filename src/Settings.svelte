<script lang="ts">
  import { onDestroy } from 'svelte'
  import { keys } from './api.ts'
  import { version } from '../package.json'
  import Appearance from './Appearance.svelte'
  import Changes from './Changes.svelte'
  import Choice from './Choice.svelte'
  import Credits from './Credits.svelte'
  import Dialog from './Dialog.svelte'
  import Help from './Help.svelte'
  import { language, t, type Language } from './i18n.svelte.ts'
  import { MAC, pressed, spoken } from './keys.ts'
  import { chosen, put, trouble } from './settings.svelte.ts'
  import { click, tap } from './sound.ts'
  import Why from './Why.svelte'

  let { copy, stopped, onclose, ongone }: { copy: (text: string) => Promise<{ copied: boolean }>; stopped: number; onclose: () => void; ongone: () => void } = $props()

  let looks = $state(false)
  let reads = $state<'help' | 'changes' | 'credits' | null>(null)
  /** It waits for other keys. */
  let hears = $state(false)
  let shortcut = $state.raw<Awaited<ReturnType<typeof keys>>>({ works: true, command: null })
  let copied = $state<boolean | null>(null)
  onDestroy(() => (trouble.now = null)) // it was seen

  const ask = () => keys().then((now) => (shortcut = now), () => {})
  void ask()

  function listens(e: MouseEvent & { currentTarget: HTMLElement }) {
    e.currentTarget.focus() // a screen reader can press it without
    hears = !hears
  }
  async function listen(e: KeyboardEvent) {
    if (!hears) return
    if (e.key === 'Tab') return // the focus goes on, and it hears no more
    e.preventDefault()
    e.stopPropagation()
    if (e.key === 'Escape') return void (hears = false)
    const next = pressed(e, MAC)
    if (!next) return
    hears = false
    await put('shortcut', next)
    await ask()
  }
  async function take(text: string) {
    copied = (await copy(text)).copied
    setTimeout(() => (copied = null), 2000)
  }
  const hold = MAC ? { main: '⌃/⌘', more: '⌥/⇧' } : { main: 'Ctrl/Win', more: 'Alt/Shift' }
  const languages: { value: Language; name: string; lang: string }[] = [
    { value: 'en', name: 'English', lang: 'en' },
    { value: 'th', name: 'ไทย', lang: 'th' },
  ]
</script>

{#snippet about(at: keyof typeof chosen | NonNullable<typeof reads>, title: string, text = '')}
  <div>
    <span id="set-{at}">{title}</span>
    {#if trouble.now?.at === at}<Why fail={trouble.now.fail} />{:else if text}<small aria-live="polite">{text}</small>{/if}
  </div>
{/snippet}

{#snippet turn(at: 'autostart' | 'sound')}
  <button
    class="switch"
    role="switch"
    aria-checked={chosen[at]}
    aria-labelledby="set-{at}"
    onclick={async () => {
      await put(at, !chosen[at])
      if (at === 'sound') click()
    }}
  ></button>
{/snippet}

<Dialog title={t('Settings')} wide={460} under={looks || !!reads} {onclose} {ongone}>
  <section class="card">
    <div class="row">
      {@render about('language', t('Language'))}
      <Choice label={t('Language')} options={languages} value={language.now} onpick={(now, from) => (tap(), put('language', now, from))} />
    </div>
    {#if shortcut.command}
      <div class="row">
        {@render about('shortcut', t('Shortcut'), t("Wayland doesn't give keys to apps. In the keyboard settings of your computer, add a shortcut that runs this command."))}
      </div>
      <div class="row command">
        <code>{shortcut.command}</code>
        <button class="gh" onclick={() => take(shortcut.command!)}>
          <span class={{ gone: copied !== null }}>{t('Copy command')}</span>
          <span class={{ gone: !copied }}>{t('Copied')}</span>
          <span class={{ gone: copied !== false }}>{t('Not copied')}</span>
        </button>
      </div>
    {:else}
      <div class="row">
        {@render about('shortcut', t('Shortcut'), hears ? t('Hold {main} with {more}, then press a key', hold) : shortcut.works ? t('Opens the small screen from any app') : t('Another app uses these keys. Choose others.'))}
        <button class="gh keys" aria-describedby="set-shortcut" onclick={listens} onkeydown={listen} onblur={() => (hears = false)}>
          {hears ? t('Press the keys') : spoken(chosen.shortcut, MAC)}
        </button>
      </div>
    {/if}
    <div class="row">
      {@render about('autostart', t('Open with the computer'), t('It starts without a window'))}
      {@render turn('autostart')}
    </div>
    <div class="row">
      {@render about('sound', t('Sound'), t('Small sounds when something stops, starts or is chosen'))}
      {@render turn('sound')}
    </div>
    <div class="row">
      {@render about('logo', t('Appearance'), t('App icon, color and theme'))}
      <button class="gh" aria-describedby="set-logo" onclick={() => (looks = true)}>{t('Change')}</button>
    </div>
    <div class="row">
      {@render about('help', t('How it works'), t('How it stops, what it keeps and what it sends'))}
      <button class="gh" aria-describedby="set-help" onclick={() => (reads = 'help')}>{t('Open')}</button>
    </div>
    <div class="row">
      {@render about('changes', t("What's new"), t('Version {version}', { version }))}
      <button class="gh" aria-describedby="set-changes" onclick={() => (reads = 'changes')}>{t('Open')}</button>
    </div>
    <div class="row">
      {@render about('credits', t('Credits'), t('Icons, fonts, packages and their licences'))}
      <button class="gh" aria-describedby="set-credits" onclick={() => (reads = 'credits')}>{t('Open')}</button>
    </div>
  </section>
</Dialog>

{#if looks}<Appearance onclose={() => (looks = false)} />{/if}
{#if reads === 'help'}<Help onclose={() => (reads = null)} />{/if}
{#if reads === 'changes'}<Changes {stopped} onclose={() => (reads = null)} />{/if}
{#if reads === 'credits'}<Credits onclose={() => (reads = null)} />{/if}

<style>
  section {
    padding: 6px 16px;
  }

  .row {
    --high: 36px;
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    min-height: 52px;
    padding: 6px 0;
  }

  .row + .row:not(.command) {
    border-top: 1px solid var(--line);
  }

  .command {
    min-height: 0;
    padding: 0 0 10px;
  }

  .row > div {
    min-width: 0;
  }

  small {
    display: block;
    font-size: 12px;
    color: var(--mid);
  }

  .switch {
    margin-right: -8px;
  }

  .gh {
    display: grid;
    flex: none;
    place-items: center;
  }

  .keys {
    min-width: 116px;
  }

  code {
    min-width: 0;
    padding: 5px 10px;
    border-radius: 6px;
    background: var(--well);
    font: 400 12px/1.5 'Geist Mono Variable', 'Anuphan', ui-monospace, monospace;
    overflow-wrap: anywhere;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }
</style>
