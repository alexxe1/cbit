<script lang="ts">
  import { exam } from "$lib/exam/exam.svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import LanguageChoice from "./settings/LanguageChoice.svelte";
  import ThemeChoice from "./settings/ThemeChoice.svelte";
  import FontChoice from "./settings/FontChoice.svelte";
  import ErrorDisplayChoice from "./settings/ErrorDisplayChoice.svelte";
  import RunChoice from "./settings/RunChoice.svelte";
  import CompilerChoice from "./settings/CompilerChoice.svelte";
  import { compilers } from "$lib/build/compilers.svelte";

  let dialog: HTMLDialogElement;
  let step = $state(1);

  // The compiler step only exists when there's something to choose from.
  const steps = $derived([
    "welcome",
    "code",
    "errors",
    ...(compilers.others.length ? ["compiler"] : []),
    ...(settings.flatpak ? [] : ["run"]),
  ]);
  const current = $derived(steps[step - 1]);

  const t = $derived(i18n.t.welcome);
  const p = $derived(i18n.t.preferences);

  // Shown once, after the saved settings load, until the user finishes or skips it.
  $effect(() => {
    if (settings.loaded && !settings.values.onboarded && !exam.info && !exam.error && !dialog.open) dialog.showModal();
  });

  /** Every choice already applies as it's made; finishing just remembers not to ask again. */
  function finish() {
    settings.set("onboarded", true);
    dialog.close();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="welcome-title" aria-describedby="welcome-intro" onclose={finish}>
  <header>
    <h2 id="welcome-title">
      {{ welcome: t.title, code: t.codeTitle, errors: t.errorsTitle, compiler: t.compilerTitle, run: t.runTitle }[current]}
    </h2>
    <span class="dots" role="img" aria-label={format(t.step, { current: step, total: steps.length })}>
      {#each steps as _, i}<span class:on={i + 1 === step}></span>{/each}
    </span>
  </header>

  {#if current === "welcome"}
    <p id="welcome-intro" class="intro">{t.intro}</p>
    <h3>{p.language}</h3>
    <LanguageChoice />
    <h3>{p.theme}</h3>
    <ThemeChoice />
  {:else if current === "code"}
    <p id="welcome-intro" class="intro">{t.codeIntro}</p>
    <FontChoice />
  {:else if current === "errors"}
    <p id="welcome-intro" class="intro">{p.errorDisplay}</p>
    <ErrorDisplayChoice />
  {:else if current === "compiler"}
    <p id="welcome-intro" class="intro">{t.compilerIntro}</p>
    <CompilerChoice />
  {:else if current === "run"}
    <p id="welcome-intro" class="intro">{t.runIntro}</p>
    <RunChoice />
  {/if}

  <footer>
    {#if step === 1}
      <button class="quiet" onclick={finish}>{t.skip}</button>
    {:else}
      <button class="secondary" onclick={() => step--}>{t.back}</button>
    {/if}
    {#if step < steps.length}
      <button class="primary" onclick={() => step++}>{t.next}</button>
    {:else}
      <button class="primary" onclick={finish}>{t.start}</button>
    {/if}
  </footer>
</dialog>

<style>
  dialog {
    width: min(580px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 22px;
    overflow-y: auto;
    overscroll-behavior: contain;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.5);
  }

  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 600;
  }

  h3 {
    margin: 18px 0 8px;
    font-size: inherit;
    font-weight: 600;
  }

  .intro {
    margin: 6px 0 16px;
    color: var(--text-muted);
  }

  .dots {
    display: flex;
    gap: 6px;
  }

  .dots span {
    width: 7px;
    height: 7px;
    background: var(--border);
    border-radius: 50%;
  }

  .dots span.on {
    background: var(--text);
  }

  footer {
    display: flex;
    justify-content: space-between;
    margin-top: 22px;
  }

  .quiet,
  .secondary,
  .primary {
    padding: 6px 16px;
    border-radius: var(--radius-control);
  }

  .quiet {
    color: var(--text-muted);
  }

  .quiet:hover {
    color: var(--text);
  }

  .secondary {
    border: 1px solid var(--border);
  }

  .secondary:hover {
    background: var(--hover);
  }

  .primary {
    font-weight: 600;
    color: var(--bg);
    background: var(--text);
  }
</style>
