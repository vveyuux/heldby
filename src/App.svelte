<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'

  const { label } = getCurrentWindow()
</script>

<main data-window={label}>HeldBy</main>
