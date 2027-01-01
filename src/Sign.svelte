<script lang="ts">
  let { is }: { is: 'stop' | 'start' | 'open' | 'copy' | 'text' | 'done' | 'again' } = $props()
</script>
<svg class={is} viewBox="0 0 16 16" aria-hidden="true">
  {#if is === 'stop' || is === 'start'}<g><path class="cart" transform="translate(3.1 .2) scale(.467)" d="M4 0H17Q21 0 21 4V6.6L19 7.9V10.5L21 11.8V20Q21 21 20 21H18.6V24H14.6V21H12.5V24H8.5V21H6.4V24H2.4V21H1Q0 21 0 20V11.8L2 10.5V7.9L0 6.6V4Q0 0 4 0Z" /></g><path d="M1.6 11.9v2.7h12.8v-2.7" />
  {:else if is === 'open'}<path d="M7 3H2.8v10.2H13V9" /><g><path d="M9.6 2.5h3.9v3.9M13.2 2.8 7.8 8.2" /></g>
  {:else if is === 'copy'}<path d="M6.7 9.3 9.3 6.7" /><g><path d="M7.4 4.6 9 3a2.83 2.83 0 0 1 4 4l-1.6 1.6" /></g><path d="M8.6 11.4 7 13a2.83 2.83 0 0 1-4-4l1.6-1.6" />
  {:else if is === 'text'}<rect x="5.8" y="5.8" width="7.6" height="7.6" rx="1.6" /><path d="M10.4 3H4.6A1.6 1.6 0 0 0 3 4.6v5.8" />
  {:else if is === 'done'}<path d="M3 8.6l3.2 3.2L13 4.8" />
  {:else}<path d="M12.8 8a4.8 4.8 0 1 1-1.5-3.5M12.9 2.4v2.8h-2.8" />{/if}
</svg>
<style>
  .cart{fill:currentColor;stroke:none}
  svg{flex:none;width:16px;height:16px;fill:none;stroke:currentColor;stroke-width:1.4;stroke-linecap:round;stroke-linejoin:round;overflow:visible}
  .stop,.start{width:19px;height:19px}
  g{transition:translate .18s cubic-bezier(.3,1.4,.5,1)}
  .stop g{translate:0 .9px}:global(button:hover) .stop g,:global(button:focus-visible) .stop g{translate:0 -1.6px}
  .start g{translate:0 -1.4px}:global(button:hover) .start g,:global(button:focus-visible) .start g{translate:0 .9px}
  :global(button:hover) .open g{translate:1px -1px}
  :global(button:hover) .copy g{translate:.8px -.8px}
  @media (prefers-reduced-motion:reduce){g{transition:none}}
</style>
