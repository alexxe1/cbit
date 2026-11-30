<script lang="ts">
  import "@fontsource/atkinson-hyperlegible-next/400.css";
  import "@fontsource/atkinson-hyperlegible-next/600.css";
  import "@fontsource/atkinson-hyperlegible-mono/400.css";
  import "@fontsource/atkinson-hyperlegible-mono/400-italic.css";
  import "@fontsource/jetbrains-mono/400.css";
  import "@fontsource/jetbrains-mono/400-italic.css";
  import "../app.css";
  // Imported here so the theme is applied before the first render.
  import "$lib/themes/themes.svelte";

  let { children } = $props();
</script>

{@render children()}
