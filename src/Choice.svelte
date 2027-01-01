<script lang="ts" generics="T extends string | null">
  import type { Snippet } from 'svelte'

  type Props = {
    label: string
    options: { value: T; name: string; lang?: string }[]
    value: T
    /** With the control, as the new colours spread from there. */
    onpick: (value: T, from: Element) => void
    /** What stands for one of them. Without it they are words, side by side. */
    picture?: Snippet<[T]>
  }
  let { label, options, value, onpick, picture }: Props = $props()
  const name = $props.id()
</script>

<div class={picture ? 'pictures' : 'words'} role="radiogroup" aria-label={label}>
  {#each options as { value: one, name: says, lang } (one)}
    <label>
      <input type="radio" {name} aria-label={says} {lang} checked={one === value} onchange={(e) => onpick(one, e.currentTarget.parentElement!)} />
      {#if picture}{@render picture(one)}{:else}<span {lang}>{says}</span>{/if}
    </label>
  {/each}
</div>

<style>
  label {
    position: relative;
  }

  input {
    position: absolute;
    inset: 0;
    opacity: 0;
  }

  .words {
    display: flex;
    padding: 3px;
    border-radius: 6px;
    background: var(--well);
  }

  .words label {
    flex: 1;
    padding: 4px 14px;
    border-radius: 6px;
    text-align: center;
    white-space: nowrap;
    color: var(--mid);
  }

  .words label:hover {
    color: var(--ink);
  }

  .words label:has(:checked) {
    background: var(--key);
    color: var(--ink);
  }

  .words label:has(:focus-visible) {
    outline: 2px solid var(--ring);
    outline-offset: 1px;
  }

  .pictures {
    display: flex;
    flex-wrap: wrap;
    gap: 7px; /* nine icons in one line */
  }

  /* The ring grows where it is, and the old one goes faster. */
  .pictures label::after {
    content: '';
    position: absolute;
    inset: -4px;
    border-radius: 15px;
    box-shadow: 0 0 0 1.5px var(--focus);
    opacity: 0;
    scale: 0.9;
    pointer-events: none;
    transition: opacity 0.09s, scale 0.16s cubic-bezier(0.23, 1, 0.32, 1);
  }

  .pictures label:has(:checked)::after {
    opacity: 1;
    scale: 1;
  }

  .pictures label:has(:focus-visible)::after {
    box-shadow: 0 0 0 1.5px var(--focus), 0 0 0 3px var(--ring);
  }
</style>
