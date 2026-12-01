export type PreferencesSection = "appearance" | "editor" | "errors" | "run" | "updates";

class PreferencesWindow {
  open = $state(false);
  section = $state<PreferencesSection>("appearance");

  show(section: PreferencesSection = "appearance") {
    this.section = section;
    this.open = true;
  }

  close() {
    this.open = false;
  }
}

export const preferences = new PreferencesWindow();
