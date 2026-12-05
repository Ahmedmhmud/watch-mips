/**
 * Datapath view — the working area for the datapath team.
 *
 * The tab wiring is already done, and this module should not know about it:
 *
 *   - `main.ts` mounts this view once at startup.
 *   - The "Datapath" tab only toggles the `hidden` attribute of
 *     `#view-datapath`. The tab button does not send anything here.
 *
 * Work inside this file:
 *   1. STEP 1 — replace the placeholder markup with the real diagram.
 *   2. STEP 2 — keep references to the elements that change.
 *   3. STEP 3 — toggle classes / text in `update(state)`.
 *
 * Values always come from outside: the data layer calls `update({ pc, signals })`.
 * This file never calls Tauri and never reads the DOM for data.
 *
 * Until the data layer is connected, test it from the browser console:
 *
 *   datapath.update({ pc: 0x00400000, signals: { regWrite: 1, aluSrc: 0 } })
 */

export interface DatapathState {
  /** Program counter, unsigned 32-bit. */
  pc?: number;
  /** Control signals by name: regWrite, aluSrc, memRead, ... */
  signals?: Record<string, string | number>;
  /** Wire names that are active, straight from `Snapshot.active_wires`. */
  activeWires?: string[];
  /** Component names that are active, straight from `Snapshot.active_components`. */
  activeComponents?: string[];
}

export interface DatapathView {
  /** The element the view was rendered into. */
  readonly element: HTMLElement;
  /** Update the diagram from a simulator snapshot. Safe to call while hidden. */
  update(state: DatapathState): void;
}

/**
 * Build the datapath view inside `container`. Called once from `main.ts`.
 */
export function createDatapath(container: HTMLElement): DatapathView {
  container.replaceChildren();

  const root = document.createElement("div");
  root.className = "datapath";

  // ── STEP 1: draw the diagram here ─────────────────────────────────────
  // Replace the placeholder markup below with your SVG / HTML.
  // Give every element you will update a stable hook:
  //   <g data-part="pc"> ... </g>
  //   <path data-wire="reg-write" ... />
  root.innerHTML = `
    <div class="panel-placeholder">
      <h2>Datapath — work area</h2>
      <p>This panel is already wired to the Datapath tab and stays alive while hidden.</p>
      <p class="panel-placeholder__note">
        Replace this block with the diagram, then update it from
        <code>update(state)</code>. Test from the console:<br />
        <code>datapath.update({ pc: 0x00400000, signals: { regWrite: 1 } })</code>
      </p>
      <output class="datapath__state" aria-live="polite"></output>
    </div>
  `;
  container.append(root);

  // ── STEP 2: cache the elements you will update ────────────────────────
  // Example:
  //   const pcLabel = root.querySelector<SVGTextElement>("[data-part='pc'] text");
  const stateLine = root.querySelector<HTMLOutputElement>(".datapath__state");

  // ── STEP 3: react to values here ──────────────────────────────────────
  // `state.pc` and `state.signals` are written by the data layer.
  // Example:
  //   pcLabel.textContent = formatPc(state.pc);
  //   root.querySelector('[data-wire="reg-write"]')
  //     ?.classList.toggle("is-active", Number(state.signals?.regWrite) === 1);
  function update(state: DatapathState): void {
    // The demo line below only proves that data reaches the view.
    if (!stateLine) {
      return;
    }

    const pc =
      state.pc === undefined
        ? "—"
        : `0x${(state.pc >>> 0).toString(16).toUpperCase().padStart(8, "0")}`;

    const signals = Object.entries(state.signals ?? {})
      .map(([name, value]) => `${name}=${value}`)
      .join(" ");

    stateLine.textContent = `pc: ${pc}${signals ? ` · ${signals}` : ""}`;
  }

  update({});

  return { element: root, update };
}
