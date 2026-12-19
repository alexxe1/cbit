/** The teacher's side of exam mode: preparing an exam and reviewing deliveries. */
class ExamTools {
  mode = $state<"prepare" | "review" | null>(null);

  show(mode: "prepare" | "review") {
    this.mode = mode;
  }

  close() {
    this.mode = null;
  }
}

export const examTools = new ExamTools();
