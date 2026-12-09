/**
 * Datapath view — the working area for the datapath team.
 *
 * The tab wiring is already done, and this module should not know about it:
 *
 *   - `main.ts` mounts this view once at startup.
 *   - The "Datapath" tab only toggles the `hidden` attribute of
 *     `#view-datapath`. The tab button does not send anything here.
 *
 * Values always come from outside: the data layer calls `update({ activeWires, activeComponents })`
 * This file never calls Tauri and never reads the DOM for data.
 *
 * Until the data layer is connected, test it from the browser console:
 *
 *   datapath.update({activeComponents: ["pc", "alu"], activeWires: ["pc-imem"] })
 */

import "./datapath.css";
import svgDP from "../assets/datapath.svg?raw";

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
  /** Remove every active highlight and stop its animation. */
  clear(): void;
}

// ───────────────────────── mock data for testing ─────────────────────────
// This is what the backend should send for each instruction.
// The names are the ids of the SVG elements.

const R_TYPE: DatapathState = {
  activeComponents: [
    "pc",
    "instruction-memory",
    "add-pc4",
    "control",
    "pcsrc-mux",
    "jump-mux",
    "registers",
    "alu",
    "alu-control",
    "alusrc-mux",
    "regdst-mux",
    "memtoreg-mux",
  ],
  activeWires: [
    "pc-imem",
    "pc-add4",
    "const4",
    "add4-pcsrc",
    "instr-ctrl",
    "pcsrc-jump",
    "jump-pc",
    "instr-rr1",
    "instr-rr2",
    "rd1-alu",
    "instr-aluctl",
    "aluop",
    "alu-ctrl",
    "alusrc",
    "mux-alu",
    "rd2-mux",
    "regdst",
    "regwrite",
    "memtoreg",
    "regdst-wr",
    "writeback",
    "instr-mux1",
    "alu-memtoreg",
  ],
};

const I_TYPE: DatapathState = {
  activeComponents: [
    "pc",
    "instruction-memory",
    "add-pc4",
    "control",
    "pcsrc-mux",
    "jump-mux",
    "registers",
    "alu",
    "alu-control",
    "alusrc-mux",
    "sign-extend",
    "regdst-mux",
    "memtoreg-mux",
  ],
  activeWires: [
    "pc-imem",
    "pc-add4",
    "const4",
    "add4-pcsrc",
    "instr-ctrl",
    "pcsrc-jump",
    "jump-pc",
    "instr-rr1",
    "instr-rr2",
    "rd1-alu",
    "instr-aluctl",
    "aluop",
    "alu-ctrl",
    "alusrc",
    "mux-alu",
    "sign-mux",
    "instr-sign",
    "regdst",
    "regwrite",
    "memtoreg",
    "regdst-wr",
    "writeback",
    "instr-mux0",
    "alu-memtoreg",
  ],
};

const LW: DatapathState = {
  activeComponents: [
    "pc",
    "instruction-memory",
    "add-pc4",
    "control",
    "pcsrc-mux",
    "jump-mux",
    "registers",
    "alu",
    "alu-control",
    "alusrc-mux",
    "sign-extend",
    "data-memory",
    "regdst-mux",
    "memtoreg-mux",
  ],
  activeWires: [
    "pc-imem",
    "pc-add4",
    "const4",
    "add4-pcsrc",
    "instr-ctrl",
    "pcsrc-jump",
    "jump-pc",
    "instr-rr1",
    "instr-rr2",
    "rd1-alu",
    "instr-aluctl",
    "aluop",
    "alu-ctrl",
    "alusrc",
    "mux-alu",
    "sign-mux",
    "instr-sign",
    "alu-dm",
    "memread",
    "dm-memtoreg",
    "regdst",
    "regwrite",
    "memtoreg",
    "regdst-wr",
    "writeback",
    "instr-mux0",
  ],
};

const SW: DatapathState = {
  activeComponents: [
    "pc",
    "instruction-memory",
    "add-pc4",
    "control",
    "pcsrc-mux",
    "jump-mux",
    "registers",
    "alu",
    "alu-control",
    "alusrc-mux",
    "sign-extend",
    "data-memory",
  ],
  activeWires: [
    "pc-imem",
    "pc-add4",
    "const4",
    "add4-pcsrc",
    "instr-ctrl",
    "pcsrc-jump",
    "jump-pc",
    "instr-rr1",
    "instr-rr2",
    "rd1-alu",
    "instr-aluctl",
    "aluop",
    "alu-ctrl",
    "alusrc",
    "mux-alu",
    "sign-mux",
    "instr-sign",
    "alu-dm",
    "memwrite",
    "rd2-dm",
  ],
};

// beq or bne when the branch is taken
const BRANCH_TAKEN: DatapathState = {
  activeComponents: [
    "pc",
    "instruction-memory",
    "add-pc4",
    "control",
    "pcsrc-mux",
    "jump-mux",
    "registers",
    "alu",
    "alu-control",
    "alusrc-mux",
    "sign-extend",
    "shift-branch",
    "add-branch",
    "and-gate",
  ],
  activeWires: [
    "pc-imem",
    "pc-add4",
    "const4",
    "add4-pcsrc",
    "instr-ctrl",
    "pcsrc-jump",
    "jump-pc",
    "instr-rr1",
    "instr-rr2",
    "rd1-alu",
    "instr-aluctl",
    "aluop",
    "alu-ctrl",
    "alusrc",
    "mux-alu",
    "rd2-mux",
    "instr-sign",
    "sign-shift",
    "shiftbr-add",
    "add4-branch",
    "add-pcsrc",
    "zero-and",
    "branch",
    "and-pcsrc",
  ],
};

// same, but the branch is not taken (the AND gate still works, but its
// output does not reach the PCSrc mux)
const BRANCH_NOT_TAKEN: DatapathState = {
  activeComponents: BRANCH_TAKEN.activeComponents,
  activeWires: (BRANCH_TAKEN.activeWires ?? []).filter(
    (w) => w !== "and-pcsrc",
  ),
};

const JUMP: DatapathState = {
  activeComponents: [
    "pc",
    "instruction-memory",
    "add-pc4",
    "control",
    "pcsrc-mux",
    "jump-mux",
    "shift-jump",
  ],
  activeWires: [
    "pc-imem",
    "pc-add4",
    "const4",
    "add4-pcsrc",
    "instr-ctrl",
    "pcsrc-jump",
    "jump-pc",
    "instr-jump",
    "shiftj-mux",
    "jump",
  ],
};

export const MOCKS: Record<string, DatapathState> = {
  add: R_TYPE,
  sub: R_TYPE,
  and: R_TYPE,
  or: R_TYPE,
  xor: R_TYPE,
  nor: R_TYPE,
  slt: R_TYPE,

  addi: I_TYPE,
  andi: I_TYPE,
  ori: I_TYPE,
  slti: I_TYPE,

  lw: LW,
  sw: SW,

  beq: BRANCH_TAKEN,
  bne: BRANCH_TAKEN,
  beq_not_taken: BRANCH_NOT_TAKEN,

  j: JUMP,
};

/**
 * Build the datapath view inside `container`. Called once from `main.ts`.
 */
export function createDatapath(container: HTMLElement): DatapathView {
  container.replaceChildren();

  const root = document.createElement("div");
  root.className = "datapath";

  root.innerHTML = svgDP;
  container.append(root);

  // remove active class from everything in the drawing
  function clearAll(): void {
    root
      .querySelectorAll(".active")
      .forEach((el) => el.classList.remove("active"));
  }

  // activate SVG elements by their ID
  function turnOn(ids: string[]): void {
    ids.forEach((id) => {
      const els = root.querySelectorAll(`[id="${id}"], [data-wire~="${id}"]`);
      if (els.length === 0) console.warn("ID not found:", id);
      els.forEach((el) => el.classList.add("active"));
    });
  }

  const delay = (ms: number) =>
    new Promise((resolve) => setTimeout(resolve, ms));

  let currentRun = 0;

  async function render(components: string[], wires: string[]): Promise<void> {
    const run = ++currentRun;

    clearAll();

    // >>> BEGIN: mark active path and clear it on reset
    const hasActiveElements = components.length > 0 || wires.length > 0;

    root.classList.toggle("has-active", hasActiveElements);

    if (!hasActiveElements) {
      return;
    }
    // <<< END: mark active path and clear it on reset

    await delay(300);

    if (run !== currentRun) return;

    turnOn(components);
    turnOn(wires);
  }

  function clear(): void {
    // Cancel any render that is still waiting for its delay.
    currentRun++;

    clearAll();
    root.classList.remove("has-active");
  }

  function update(state: DatapathState): void {
    // nothing to draw (for example only pc was sent), keep what is on screen
    if (
      state.activeComponents === undefined &&
      state.activeWires === undefined
    ) {
      return;
    }
    void render(state.activeComponents ?? [], state.activeWires ?? []);
  }

  return { element: root, update, clear };
}
