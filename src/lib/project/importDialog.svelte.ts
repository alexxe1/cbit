/** Before the folder picker, explains that it asks where to save the project, not for the .zip again. */
class ImportDialogState {
  name = $state<string | null>(null);
  private answer: ((proceed: boolean) => void) | null = null;

  /** Resolves true if the user wants to choose the folder. */
  ask(name: string): Promise<boolean> {
    this.answer?.(false);
    this.name = name;
    return new Promise((resolve) => (this.answer = resolve));
  }

  close(proceed: boolean) {
    this.name = null;
    this.answer?.(proceed);
    this.answer = null;
  }
}

export const importDialog = new ImportDialogState();
