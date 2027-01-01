<script lang="ts">
  import { onDestroy } from 'svelte'
  import Choice from './Choice.svelte'
  import Dialog from './Dialog.svelte'
  import { t, type Text } from './i18n.svelte.ts'
  import { LOGOS, PLATES, svg } from './logo.ts'
  import { TINTS } from './look.svelte.ts'
  import { chosen, put, trouble } from './settings.svelte.ts'
  import { tap } from './sound.ts'
  import Why from './Why.svelte'

  let { onclose, ongone }: { onclose: () => void; ongone?: () => void } = $props()

  onDestroy(() => (trouble.now = null)) // it was seen

  const plates: Record<string, Text> = { night: 'black', paper: 'white', tone: 'in color' }
  const called = (one: string) => {
    const [logo, plate] = one.split(' ')
    return `${logo}, ${t(plates[plate])}`
  }
  const logos = PLATES.flatMap((plate) => LOGOS.map((logo) => `${logo} ${plate}`))
  type Theme = typeof chosen.theme
  const themes = $derived<{ value: Theme; name: string }[]>([
    { value: null, name: t('Match computer') },
    { value: 'light', name: t('Light') },
    { value: 'dark', name: t('Dark') },
  ])
</script>

<Dialog title={t('Appearance')} wide={500} {onclose} {ongone}>
  <section class="card">
    <h3>{t('App icon')} <span>{called(chosen.logo)}</span></h3>
    <Choice label={t('App icon')} options={logos.map((value) => ({ value, name: called(value) }))} value={chosen.logo} onpick={(logo) => (tap(), put('logo', logo))}>
      {#snippet picture(one)}
        <!-- Only from names in this app. -->
        <i class="logo">{@html svg(...(one.split(' ') as [string, string]), chosen.tint)}</i>
      {/snippet}
    </Choice>
    {#if trouble.now?.at === 'logo'}<Why fail={trouble.now.fail} />{/if}
  </section>
  <section class="card">
    <h3>{t('Color')} <span>{chosen.tint}</span></h3>
    <Choice label={t('Color')} options={TINTS.map((value) => ({ value, name: value }))} value={chosen.tint} onpick={(tint, from) => (tap(), put('tint', tint, from))}>
      {#snippet picture(tint)}<i class="tint" data-tint={tint}></i>{/snippet}
    </Choice>
    {#if trouble.now?.at === 'tint'}<Why fail={trouble.now.fail} />{/if}
  </section>
  <section class="card">
    <h3>{t('Theme')}</h3>
    <Choice label={t('Theme')} options={themes} value={chosen.theme} onpick={(theme, from) => (tap(), put('theme', theme, from))} />
    {#if trouble.now?.at === 'theme'}<Why fail={trouble.now.fail} />{/if}
  </section>
</Dialog>

<style>
  section {
    display: grid;
    gap: 12px;
    padding: 14px 16px 16px;
  }

  section + section {
    margin-top: 3px;
  }

  h3 {
    display: flex;
    justify-content: space-between;
    margin: 0;
    font-size: 13.5px;
    font-weight: 450;
    color: var(--mid);
  }

  h3 span {
    color: var(--ink);
  }

  .logo,
  .tint {
    display: block;
    width: 44px;
  }

  .logo {
    height: 44px;
    border-radius: 22.5%;
    box-shadow: 0 1px 2px #0003;
  }

  .logo :global(svg) {
    display: block;
  }

  /* What acts, and the card it stands on. */
  .tint {
    height: 30px;
    border-radius: 6px;
    background: linear-gradient(90deg, var(--go) 0 34%, var(--card) 34%);
    box-shadow: 0 0 0 1px var(--line) inset, 0 0 0 1px light-dark(#0000001a, #ffffff1a);
  }
</style>
