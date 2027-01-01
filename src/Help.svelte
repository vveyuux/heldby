<script lang="ts">
  import Dialog from './Dialog.svelte'
  import Film from './Film.svelte'
  import { help } from './help.ts'
  import { language, t } from './i18n.svelte.ts'
  import { MAC } from './keys.ts'
  import Sign from './Sign.svelte'

  let { onclose, ongone }: { onclose: () => void; ongone?: () => void } = $props()

  let at = $state(0)
  let played = $state(0)
  const topics = $derived(help[language.now])
  const topic = $derived(topics[at])

  const windows = /Windows/.test(navigator.userAgent)
  /** `pages` is where Tauri lets the web view keep its data. */
  const [config, logs, pages] = MAC
    ? ['~/Library/Application Support/', '~/Library/Caches/', '~/Library/WebKit/']
    : windows
      ? ['%APPDATA%\\', '%LOCALAPPDATA%\\', '%LOCALAPPDATA%\\']
      : ['~/.config/', '~/.cache/', '~/.local/share/']
  const own = 'app.heldby.desktop'
  const pieces = (line: string) =>
    line
      .replace('{config}', config + own)
      .replace('{pages}', pages + own)
      .replace('{logs}', logs + own + (windows ? '\\' : '/'))
      .split(/(`[^`]+`|\[[^\]]+\])/)

  function onkeydown(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    const last = topics.length - 1
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: last }[e.key]
    if (to === undefined) return
    e.preventDefault()
    at = Math.max(0, Math.min(last, to))
    e.currentTarget.querySelectorAll('button')[at].focus()
  }
</script>

<Dialog title={t('How it works')} wide={860} {onclose} {ongone}>
  <div class="both">
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <nav aria-label={t('Topics')} {onkeydown}>
      {#each topics as { id, group, name }, i (id)}
        {#if group}<h3>{group}</h3>{/if}
        <!-- The dialog gives the focus to the first one, so the arrow keys work at once. -->
        <button aria-current={i === at} tabindex={i === at ? 0 : -1} onclick={() => (at = i)} {@attach (el) => void el.toggleAttribute('autofocus', !i)}>{name}</button>
      {/each}
    </nav>
    <div class="page">
      {#key topic.id}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
        <section tabindex="0" aria-labelledby="topic">
          <h3 id="topic">{topic.name}</h3>
          {#each topic.text as line, i (i)}
            <p>
              {#each pieces(line) as part, n (n)}{#if part[0] === '`'}<code class={{ long: part.length > 40 }}>{part.slice(1, -1)}</code>{:else if part[0] === '['}<b>{part.slice(1, -1)}</b>{:else}{part}{/if}{/each}
            </p>
          {/each}
        </section>
      {/key}
      <!-- After the text, as the keyboard goes there first. -->
      <div class="film screen">
        {#key `${topic.id} ${played}`}<Film id={topic.id} />{/key}
        <button onclick={() => played++}><Sign is="again" />{t('Play again')}</button>
      </div>
    </div>
  </div>
</Dialog>

<style>
  .both {
    display: grid;
    grid-template-columns: 236px minmax(0, 1fr);
    gap: 8px;
    height: min(560px, calc(100vh - 78px)); /* the same for every topic, so nothing moves */
  }

  nav {
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 8px;
    min-height: 0;
  }

  .film {
    order: -1;
    position: relative;
    height: 212px;
  }

  @media (max-height: 560px) {
    .film {
      height: 180px;
    }
  }

  /* No film draws in this corner. */
  .film button {
    display: flex;
    gap: 6px;
    align-items: center;
    position: absolute;
    top: 5px;
    right: 6px;
    padding: 4px 6px;
    border-radius: 6px;
    font-size: 12px;
    color: var(--low);
  }

  .film button:hover {
    color: var(--ink);
  }

  nav h3 {
    flex: none;
    margin: 14px 0 4px;
    padding: 0 10px;
    font-size: 12px;
    font-weight: 400;
    color: var(--low);
  }

  nav h3:first-child {
    margin-top: 0;
  }

  nav button {
    flex: none;
    scroll-margin: 32px 0 12px; /* with the heading above it */
    padding: 5px 10px;
    border-radius: 6px;
    text-align: left;
    color: var(--mid);
  }

  nav button:hover,
  nav [aria-current='true'] {
    color: var(--ink);
  }

  nav [aria-current='true'] {
    background: var(--pick);
  }

  nav button:focus-visible,
  section:focus-visible {
    outline-offset: -2px;
  }

  section {
    padding: 10px 14px 14px;
    border-radius: 8px;
    overflow-y: auto;
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }

  @media (prefers-reduced-motion: no-preference) {
    section {
      transition: opacity 0.15s;

      @starting-style {
        opacity: 0;
      }
    }
  }

  section h3 {
    margin: 0 0 12px;
    font-size: 17px;
    font-weight: 500;
    letter-spacing: -0.01em;
    line-height: 1.35;
  }

  p {
    max-width: 60ch;
    margin: 0;
    font-size: 13.5px;
    line-height: 1.6;
    color: var(--mid);
    text-wrap: pretty;
  }

  p:lang(th) {
    line-height: 1.75;
  }

  /* The answer. */
  h3 + p {
    font-size: 13.5px;
    color: var(--ink);
  }

  p + p {
    margin-top: 12px;
  }

  b {
    font-weight: 500;
    color: var(--ink);
  }

  code {
    padding: 2px 6px;
    border-radius: 6px;
    background: var(--well);
    font: 400 0.88em/1.5 'Geist Mono Variable', 'Anuphan', ui-monospace, monospace;
    color: var(--ink);
    white-space: nowrap;
    -webkit-box-decoration-break: clone;
    box-decoration-break: clone;
  }

  .long {
    white-space: normal;
    overflow-wrap: anywhere;
  }
</style>
