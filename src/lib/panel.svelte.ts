export type PanelTab = "problems" | "output" | "buildLog";

class BottomPanel {
  activeTab = $state<PanelTab>("problems");

  show(tab: PanelTab) {
    this.activeTab = tab;
  }
}

export const bottomPanel = new BottomPanel();
