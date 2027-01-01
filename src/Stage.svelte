<script lang="ts">
  import { untrack } from 'svelte'
  import Cartridge from './Cartridge.svelte'
  import { look } from './look.svelte.ts'
  import { scene } from './scene.ts'
  import { click } from './sound.ts'
  import type { Art } from './tones.ts'

  /** A cartridge in its slot, at the left of a screen. `what` says which one it is: it falls in again only when that changes. */
  let { art, what, runs = true }: { art: Art | null; what: string | null; runs?: boolean } = $props()

  let stage = $state.raw<ReturnType<typeof scene>>(null)
  let slow = $state(false)
  function draw(host: HTMLElement) {
    const it = (stage = scene(host, { cx: 0.62, cy: 0.6, zoom: 0.86, onSeat: click, onSlow: () => (slow = true) }))
    return () => {
      stage = null
      it?.destroy()
    }
  }
  $effect(() => {
    void look.tint
    stage?.ground()
  })
  $effect(() => stage?.lit(runs))
  $effect(() => {
    const it = stage
    if (it && what && !what.endsWith('\n')) untrack(() => void it.show(art!)) // an empty letter is a picture on its way
  })
</script>

<div class="stage" aria-hidden="true">
  {#if !slow}<div {@attach draw}></div>{/if}
  {#if !stage && art}<Cartridge {art} size={5} dim={!runs} />{/if}
</div>

<style>
  .stage,
  .stage > div {
    position: absolute;
    inset: 0;
  }

  /* In the place of the scene. */
  .stage > :global(i) {
    position: absolute;
    top: 20px;
    left: 56px;
  }
</style>
