declare global {
  interface Window {
    NanfengSkinHaptics?: { tick: () => void };
  }
}

/** One light Android system tick when a selection changes. */
export function selectionTick() {
  window.NanfengSkinHaptics?.tick();
}
