export type ConfirmRequest = { title: string; message: string; ok: string; cancel: string };

/** A question in cbit's own dialog, for when the system one looks out of place. */
class ConfirmState {
  request = $state.raw<ConfirmRequest | null>(null);
  private answer: ((ok: boolean) => void) | null = null;

  ask(request: ConfirmRequest): Promise<boolean> {
    this.answer?.(false);
    this.request = request;
    return new Promise((resolve) => (this.answer = resolve));
  }

  close(ok: boolean) {
    this.request = null;
    this.answer?.(ok);
    this.answer = null;
  }
}

export const confirm = new ConfirmState();
