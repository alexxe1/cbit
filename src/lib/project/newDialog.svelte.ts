export type NewDialogStep = "choose" | "project";

class NewDialogState {
  open = $state(false);
  step = $state<NewDialogStep>("choose");

  show(step: NewDialogStep = "choose") {
    this.step = step;
    this.open = true;
  }

  close() {
    this.open = false;
  }
}

export const newDialog = new NewDialogState();
