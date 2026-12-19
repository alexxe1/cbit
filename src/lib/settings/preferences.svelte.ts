export type PreferencesSection = "appearance" | "editor" | "errors" | "compiler" | "run" | "exams" | "about";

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
