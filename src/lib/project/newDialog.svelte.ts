import { project } from "$lib/project/project.svelte";
import { settings } from "$lib/settings/settings.svelte";

export type NewDialogStep = "choose" | "project";

class NewDialogState {
  open = $state(false);
  step = $state<NewDialogStep>("choose");

  show(step: NewDialogStep = "choose") {
    // During an exam, new files only go in the project, named in the tree.
    if (settings.examLocked) {
      project.startCreating("file");
      return;
    }
    this.step = step;
    this.open = true;
  }

  close() {
    this.open = false;
  }
}

export const newDialog = new NewDialogState();
