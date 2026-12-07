/** How long a notice stays before it goes away on its own. */
const DURATION_MS = 8000;

export type NoticeAction = { label: string; run: () => void };

/** A short message in the corner that doesn't interrupt (e.g. "tp1.zip is ready"). */
class Notice {
  text = $state<string | null>(null);
  action = $state.raw<NoticeAction | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;

  show(text: string, action: NoticeAction | null = null) {
    this.text = text;
    this.action = action;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.dismiss(), DURATION_MS);
  }

  dismiss() {
    clearTimeout(this.timer);
    this.text = null;
    this.action = null;
  }
}

export const notice = new Notice();
