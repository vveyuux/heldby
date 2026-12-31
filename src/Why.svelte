<script lang="ts">
  import type { Fail } from './api.ts'
  import { language } from './i18n.svelte.ts'
  import { reasons, words } from './why.ts'

  /** Why something in a window did not work. */
  let { fail }: { fail: Fail } = $props()
</script>

<p role="alert">{reasons(fail).map((one) => words(one, 0, [], language.now)).join('\n')}</p>

<style>
  p {
    margin: 0;
    white-space: pre-line;
    overflow-wrap: anywhere;
    color: var(--warn);
    cursor: text;
    user-select: text;
    -webkit-user-select: text;
  }
</style>
