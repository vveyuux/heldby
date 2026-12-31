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
  /** The first line of the LICENSE of each package. `pnpm test` checks that no font is missing. */
  const fonts = [
    ['Geist', 'OFL-1.1', 'Copyright 2024 The Geist Project Authors (https://github.com/vercel/geist-font.git)'],
    ['Geist Mono', 'OFL-1.1', 'Copyright 2024 The Geist Project Authors (https://github.com/vercel/geist-font.git)'],
    ['Anuphan', 'OFL-1.1', 'Copyright 2019 The Anuphan Project Authors (https://github.com/cadsondemak/Anuphan)'],
  ]
  /** All the text of the packages is only read when someone looks. */
  type Packages = {
    sources: { name: string; licence: string; url: string }[]
    bare: { name: string; licence: string; by: string; url: string }[]
    /** `from` has the packages that came without this file, by the address where it is. */
    texts: { of: string[]; from?: Record<string, string[]>; text: string }[]
  }
  let packages = $state.raw<Packages | null>(null)
  import('./licences/packages.json').then((all) => (packages = all.default as unknown as Packages), () => {})
  const count = $derived(new Set(packages && [...packages.bare.map(({ name }) => name), ...packages.texts.flatMap((one) => one.of)]).size)
  let all = $state.raw<Credit[]>([])
  credits().then((now) => (all = now), () => {})
  // The other sets are credited as a whole, and so is Simple Icons where it is CC0.
  const own = $derived(all.filter((c) => c.source === 'si' && c.license !== 'CC0-1.0'))
  const licences = $derived([...new Set([...all.map((c) => c.license), ...fonts.map(([, licence]) => licence)])].sort())
</script>

<Dialog title={t('Credits')} wide={560} {onclose}>
  <!-- It has its height before the list is there, so the window opens in its place and the header stays. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
  <div class="card" tabindex="0" role="region" aria-label={t('Credits')} {@attach (el) => void el.toggleAttribute('autofocus', true)}>
    <section>
      <p>{t('HeldBy shows icons from these sets.')}</p>
      <ul lang="en">
        {#each sets as [name, licence]}<li><div class="name"><span>{name}</span><small>{licence}</small></div></li>{/each}
      </ul>
      <p class="mid">{t('The names and logos are trademarks of their owners. HeldBy is not affiliated with or endorsed by them.')}</p>
    </section>
    <section>
      <p>{t('HeldBy uses these fonts.')}</p>
      <ul lang="en">
        {#each fonts as [name, licence, notice]}
          <li class="font">
            <div class="name"><span>{name}</span><small>{licence}</small></div>
            <small class="from">{notice}</small>
          </li>
        {/each}
      </ul>
    </section>
    {#if all.length}
      <section>
        <h3>{t('{n} icons with a licence of their own', { n: own.length })}</h3>
        <ul lang="en">
          {#each own as { title, license, url, notice }}
            <li class="own">
              <div class="name"><span>{title}</span><small>{license}</small></div>
              {#if notice}<small class="from notice">{notice}</small>{/if}
              <small class="from">{url}</small>
            </li>
          {/each}
        </ul>
      </section>
      <section>
        <h3>{t('Licences')}</h3>
        {#each licences as licence}
          <h4 lang="en">{licence}</h4>
          <pre lang="en">{texts[`./licences/${licence}.txt`]}</pre>
        {/each}
      </section>
    {/if}
    {#if packages}
      <section class="packages">
        <h3>{t('{n} packages that HeldBy is made with', { n: count })}</h3>
        {#each packages.sources as { name, licence, url }}
          <p class="mid">{t('{name} has the licence {licence}. Its source is at {url}', { name, licence, url })}</p>
        {/each}
        {#if packages.bare.length}
          <p class="mid">{t('These came without a licence file. This is what they say about themselves.')}</p>
          <ul lang="en">
            {#each packages.bare as { name, licence, by, url }}
              <li class="own">
                <div class="name"><span>{name}</span><small>{licence}</small></div>
                <small class="from">{by ? `${by}, ` : ''}{url}</small>
              </li>
            {/each}
          </ul>
          <p class="mid">{t('All the others, with the text that came with them.')}</p>
        {/if}
        {#each packages.texts as { of, from, text }}
          <div class="text" lang="en" style:contain-intrinsic-height="auto {38 + 16.5 * text.split('\n').length}px">
            <h4>{of.join(', ')}</h4>
            {#each Object.entries(from ?? {}) as [url, names]}<small class="from">{names.join(', ')}: {url}</small>{/each}
            <pre>{text}</pre>
          </div>
        {/each}
      </section>
    {/if}
  </div>
</Dialog>

<style>
  .card {
    height: min(500px, calc(100vh - 76px));
    padding: 14px 16px;
    overflow-y: auto;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }

  .card:focus-visible {
    outline-offset: -2px;
  }

  section + section {
    margin-top: 16px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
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

  .name {
    display: flex;
    gap: 12px;
    justify-content: space-between;
  }

  .name span {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .own + .own,
  .font + .font {
    margin-top: 8px;
  }

  small,
  .mid {
    font-size: 12.5px;
    color: var(--mid);
  }

  small {
    flex: none;
  }

  .from {
    display: block;
    font-size: 11.5px;
    overflow-wrap: anywhere;
  }

  /* Out of sight it is not laid out, only as high as its lines: all of it is half a megabyte. */
  .text {
    content-visibility: auto;
  }

  .notice {
    white-space: pre-line;
  }

  pre {
    margin: 6px 0 0;
    font: 400 11px/1.5 'Geist Mono Variable', ui-monospace, monospace;
    white-space: break-spaces;
    overflow-wrap: anywhere;
    color: var(--mid);
  }
</style>
