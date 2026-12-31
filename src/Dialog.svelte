<script lang="ts">
  import { tick, type Snippet } from 'svelte'
  import { fade } from 'svelte/transition'
  import { prefersReducedMotion } from 'svelte/motion'
  import { t } from './i18n.svelte.ts'

  type Props = {
    title: string
    wide: number
    /** No head: the title is only said, and it is gone at once when closed, so that it can open again. */
    bare?: boolean
    /** Its content has a way out of its own. */
    ends?: boolean
    /** Another one lies over it, and this one comes back after that. */
    under?: boolean
    onclose: () => void
    /** All of it is gone and the focus is back. */
    ongone?: () => void
    children: Snippet
  }
  let { title, wide, bare = false, ends = false, under = false, onclose, ongone, children }: Props = $props()
  const id = $props.id()

  /** The top edge stays where it was at first, so nothing moves when a text gets longer. */
  function place(el: HTMLElement) {
    el.style.removeProperty('--top')
    el.style.setProperty('--top', `${el.getBoundingClientRect().top}px`)
  }

  let box: HTMLDialogElement
  function open(el: HTMLDialogElement) {
    const from = document.activeElement as HTMLElement | null
    box = el
    el.showModal()
    el.querySelector<HTMLInputElement>('input:not([type])')?.select()
    place(el)
    return () =>
      void tick().then(() => {
        from?.focus()
        ongone?.()
      })
  }
  const quick = $derived({ duration: prefersReducedMotion.current ? 0 : 130 })
</script>

<svelte:window onresize={() => place(box)} />

<dialog
  class={{ shell: true, under }}
  style:--wide="{wide}px"
  aria-label={bare ? title : undefined}
  aria-labelledby={bare ? undefined : id}
  in:fade|global={quick}
  out:fade|global={bare ? { duration: 0 } : quick}
  {@attach open}
  oncancel={(e) => {
    e.preventDefault()
    onclose()
  }}
  onclick={(e) => e.target === e.currentTarget && onclose()}
  onkeydown={(e) => e.repeat && e.key === 'Enter' && e.preventDefault()}
>
  {#if !bare}
    <header>
      <h2 {id}>{title}</h2>
      {#if !ends}
        <button class="ic" aria-label={t('Close')} onclick={onclose}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
        </button>
      {/if}
    </header>
  {/if}
  {@render children()}
</dialog>

<style>
  dialog {
    width: var(--wide);
    max-width: calc(100vw - 24px);
    max-height: calc(100vh - 12px - var(--top, 12px));
    margin-top: var(--top, auto);
    border: 0;
    color: var(--ink);
    box-shadow: 0 0 0 1px light-dark(#00000024, #ffffff1c), 0 40px 80px -20px light-dark(#0006, #000e);
    transition: opacity 0.13s;
  }

  dialog::backdrop {
    background: light-dark(#0000001f, #00000059);
  }

  .under {
    opacity: 0;
  }

  /* One is dark enough. */
  .under ~ :global(dialog)::backdrop {
    background: none;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 8px 6px 13px;
  }

  h2 {
    margin: 0;
    font-size: 14.5px;
    font-weight: 450;
    line-height: 26px;
  }
</style>
