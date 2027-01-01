<script lang="ts">
  import Sign from './Sign.svelte'

  /** The mark of a button that copies. For a moment after that it is a tick, and the one glides into the other. */
  let { is, on }: { is: 'copy' | 'text'; on: boolean } = $props()
</script>

<span class={{ on }}><Sign {is} /><Sign is="done" /></span>

<style>
  span {
    display: grid;
    flex: none;
    place-items: center;
  }

  span > :global(svg) {
    grid-area: 1 / 1;
    transition:
      opacity 0.18s ease-out,
      scale 0.26s cubic-bezier(0.3, 1.3, 0.5, 1),
      color 0.18s;
  }

  span:not(.on) > :global(.done),
  .on > :global(:not(.done)) {
    opacity: 0;
    scale: 0.6;
  }

  /* The tick is drawn from its start. */
  span > :global(.done path) {
    stroke-dasharray: 16;
    stroke-dashoffset: 16;
    transition: stroke-dashoffset 0s 0.18s;
  }

  .on > :global(.done path) {
    stroke-dashoffset: 0;
    transition: stroke-dashoffset 0.28s 0.06s cubic-bezier(0.3, 0.7, 0.3, 1);
  }

  @media (prefers-reduced-motion: reduce) {
    span > :global(svg),
    span > :global(.done path),
    .on > :global(.done path) {
      transition: none;
    }
  }
</style>
