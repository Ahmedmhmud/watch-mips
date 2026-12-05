/**
 * Minimal tab controller for the app views.
 *
 * Markup contract:
 *
 *   [role="tablist"]
 *     <button role="tab" data-view="registers" aria-controls="view-registers">
 *   <section role="tabpanel" id="view-registers">
 *
 * The URL hash mirrors the active view (#registers, #program, #datapath), so a
 * refresh or a shared link opens the same panel. Panels are hidden, never
 * removed, so their state survives switching.
 */

export interface TabsOptions {
  /** View used when the URL has no known hash. */
  defaultView?: string;
}

export function setupTabs(root: ParentNode, options: TabsOptions = {}): void {
  const tabs = Array.from(root.querySelectorAll<HTMLButtonElement>('[role="tab"]'));
  const panels = Array.from(root.querySelectorAll<HTMLElement>('[role="tabpanel"]'));

  if (tabs.length === 0) {
    return;
  }

  const viewOf = (tab: HTMLButtonElement): string => tab.dataset.view ?? "";

  const tabFor = (view: string): HTMLButtonElement | undefined =>
    tabs.find((tab) => viewOf(tab) === view);

  function activate(view: string, focus = false): void {
    const selected = tabFor(view) ?? tabs[0];
    const selectedView = viewOf(selected);

    for (const tab of tabs) {
      const isSelected = tab === selected;
      tab.setAttribute("aria-selected", String(isSelected));
      tab.tabIndex = isSelected ? 0 : -1;
    }

    for (const panel of panels) {
      panel.hidden = panel.id !== `view-${selectedView}`;
    }

    if (focus) {
      selected.focus();
    }
  }

  function viewFromHash(): string | null {
    const view = location.hash.slice(1);
    return tabFor(view) ? view : null;
  }

  function go(view: string): void {
    activate(view);
    if (location.hash !== `#${view}`) {
      location.hash = view;
    }
  }

  function nextIndex(key: string, index: number): number | null {
    switch (key) {
      case "ArrowRight":
        return (index + 1) % tabs.length;
      case "ArrowLeft":
        return (index - 1 + tabs.length) % tabs.length;
      case "Home":
        return 0;
      case "End":
        return tabs.length - 1;
      default:
        return null;
    }
  }

  tabs.forEach((tab, index) => {
    tab.addEventListener("click", () => go(viewOf(tab)));

    tab.addEventListener("keydown", (event) => {
      const target = nextIndex(event.key, index);
      if (target === null) {
        return;
      }
      event.preventDefault();
      const nextTab = tabs[target];
      go(viewOf(nextTab));
      nextTab.focus();
    });
  });

  window.addEventListener("hashchange", () => {
    const view = viewFromHash();
    if (view) {
      activate(view);
    }
  });

  const initial = viewFromHash() ?? options.defaultView ?? viewOf(tabs[0]);
  activate(initial);

  if (!viewFromHash()) {
    history.replaceState(null, "", `#${initial}`);
  }
}
