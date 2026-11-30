class ProjectSettingsWindow {
  open = $state(false);

  show() {
    this.open = true;
  }

  close() {
    this.open = false;
  }
}

export const projectSettings = new ProjectSettingsWindow();
