export type PanelTab = "problems" | "buildLog";

class BottomPanel {
  activeTab = $state<PanelTab>("problems");

  show(tab: PanelTab) {
    this.activeTab = tab;
  }
}

export const bottomPanel = new BottomPanel();
