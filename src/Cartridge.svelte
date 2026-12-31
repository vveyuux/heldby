<script lang="ts">
  import { box, tones, type Art } from './tones.ts'

  let { art, size = 1, dim = false }: { art: Art; size?: number; dim?: boolean } = $props()

  const tone = $derived(tones('icon' in art ? art.icon.h : ''))
</script>

<!-- The name is always beside it. -->
<i
  class={{ dim }}
  aria-hidden="true"
  style:--size={size}
  style:--hi={tone.hi}
  style:--base={tone.base}
  style:--deep={tone.deep}
  style:color={tone.on}
>
  {#if 'icon' in art}
    <svg viewBox="0 0 {box(art.icon).join(' ')}" fill="currentColor">{@html art.icon.b}</svg>
  {:else if 'image' in art}
    <img src={art.image} alt="" />
  {:else}
    {art.letter}
  {/if}
</i>

<style>
  i {
    --shape: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 21 23' preserveAspectRatio='none'%3E%3Cpath fill-rule='evenodd' d='M4 0H17Q21 0 21 4V6.6L19.7 7.5V9.9L21 10.8V20Q21 21 20 21H18.6V23H2.4V21H1Q0 21 0 20V10.8L1.3 9.9V7.5L0 6.6V4Q0 0 4 0ZM6 20.4V23H6.9V20.4ZM10.05 20.4V23H10.95V20.4ZM14.1 20.4V23H15V20.4Z'/%3E%3C/svg%3E");
    box-sizing: border-box;
    display: grid;
    flex: none;
    place-items: center;
    width: calc(21px * var(--size));
    height: calc(23px * var(--size));
    padding-bottom: calc(1.4px * var(--size));
    background:
      linear-gradient(#ffffff8c, #fff0) 0 0 / 100% 1px no-repeat,
      radial-gradient(90% 46% at 50% 100%, color-mix(in oklab, var(--hi) 85%, #fff), transparent),
      linear-gradient(var(--base), color-mix(in oklab, var(--base) 86%, var(--deep)) 55%, var(--base));
    mask: var(--shape) 0 0 / 100% 100%;
    font: 600 calc(12.5px * var(--size)) / 1 'Geist Variable', Tahoma, Thonburi, 'Noto Sans Thai Looped', Anuphan, sans-serif;
    transition: filter 0.2s, opacity 0.2s;
  }

  svg,
  img {
    width: calc(12.5px * var(--size));
    height: calc(12.5px * var(--size));
  }

  img {
    object-fit: contain;
  }

  .dim {
    filter: grayscale(1);
    opacity: 0.45;
  }

  @media (prefers-reduced-motion: reduce) {
    i {
      transition: none;
    }
  }
</style>
