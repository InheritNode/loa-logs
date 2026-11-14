<script lang="ts">
  import { setWindowClickthrough } from "#lib/api.ts";
  import { settings } from "#lib/stores.svelte.ts";
  import { setup } from "#lib/utils/setup.ts";
  import { onMount } from "svelte";

  let { children }: { children?: import("svelte").Snippet } = $props();

  onMount(() => {
    setup();
  });

  $effect(() => {
    setWindowClickthrough(!settings.app.general.miniEdit);
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  oncontextmenu={(e) => e.preventDefault()}
  class="flex h-screen w-full flex-col gap-2 overflow-hidden select-none {settings.app.general.miniEdit
    ? 'rounded border-2 border-red-500 '
    : ''}"
>
  {@render children?.()}
</div>
