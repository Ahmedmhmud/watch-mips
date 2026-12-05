/**
 * Register file view.
 *
 * This module only handles presentation of the 32 MIPS registers.
 * It does not know where the values come from: the simulator/data layer
 * calls `render()` (whole state) or `setRegister()` (single register).
 */

export const REGISTER_COUNT = 32;

/** MIPS register names, index = register number. */
export const REGISTER_NAMES: readonly string[] = [
  "$zero", "$at", "$v0", "$v1", "$a0", "$a1", "$a2", "$a3",
  "$t0", "$t1", "$t2", "$t3", "$t4", "$t5", "$t6", "$t7",
  "$s0", "$s1", "$s2", "$s3", "$s4", "$s5", "$s6", "$s7",
  "$t8", "$t9", "$k0", "$k1", "$gp", "$sp", "$fp", "$ra",
];

/** Full register file state, as produced by the simulator. */
export interface RegisterFileState {
  /** 32 values, index = register number. 32-bit values. */
  readonly registers: readonly number[];
}

export interface RegisterFile {
  /** The element the grid was rendered into. */
  readonly element: HTMLElement;
  /** Replace the whole state. Only registers that changed are highlighted. */
  render(state: RegisterFileState): void;
  /** Update one register (0..31). */
  setRegister(index: number, value: number): void;
  /** Current value of one register (unsigned 32-bit). */
  getRegister(index: number): number;
  /** Set every register back to 0. */
  reset(): void;
}

interface RegisterCell {
  root: HTMLElement;
  hex: HTMLElement;
  decimal: HTMLElement;
}

/** Format a value as 0x + 8 uppercase hex digits. */
export function formatHex(value: number): string {
  return "0x" + (value >>> 0).toString(16).toUpperCase().padStart(8, "0");
}

/** Format a value as a signed 32-bit decimal. */
export function formatSigned(value: number): string {
  return String(value | 0);
}

/**
 * Build the 32-register grid inside `container`.
 *
 * @example
 * const regs = createRegisterFile(document.querySelector("#registerFile")!);
 * regs.setRegister(8, 0x1234);
 */
export function createRegisterFile(container: HTMLElement): RegisterFile {
  container.classList.add("register-grid");
  container.replaceChildren();

  const cells: RegisterCell[] = [];
  const values = new Array<number>(REGISTER_COUNT).fill(0);
  let hasRendered = false;

  for (let i = 0; i < REGISTER_COUNT; i++) {
    const root = document.createElement("div");
    root.className = "reg";
    root.dataset.registerIndex = String(i);
    root.setAttribute("role", "group");
    root.setAttribute("aria-label", `Register ${i} ${REGISTER_NAMES[i]}`);

    const header = document.createElement("div");
    header.className = "reg__header";

    const index = document.createElement("span");
    index.className = "reg__index";
    index.textContent = String(i);

    const name = document.createElement("span");
    name.className = "reg__name";
    name.textContent = REGISTER_NAMES[i];

    header.append(index, name);

    const hex = document.createElement("div");
    hex.className = "reg__hex";
    hex.textContent = formatHex(0);

    const decimal = document.createElement("div");
    decimal.className = "reg__dec";
    decimal.textContent = "0";

    root.append(header, hex, decimal);
    container.append(root);
    cells.push({ root, hex, decimal });
  }

  function paint(index: number, value: number, highlight: boolean): void {
    const cell = cells[index];
    // Register 0 ($zero) is hardwired to 0.
    const next = index === 0 ? 0 : value >>> 0;
    const changed = next !== values[index];
    values[index] = next;

    cell.hex.textContent = formatHex(next);
    cell.decimal.textContent = formatSigned(next);
    cell.root.classList.toggle("is-zero", index === 0);

    if (highlight && changed) {
      cell.root.classList.remove("is-changed");
      // Force a reflow so the animation restarts on every change.
      void cell.root.offsetWidth;
      cell.root.classList.add("is-changed");
    }
  }

  function setRegister(index: number, value: number): void {
    if (!Number.isInteger(index) || index < 0 || index >= REGISTER_COUNT) {
      throw new RangeError(
        `Register index must be an integer in 0..${REGISTER_COUNT - 1}, got ${index}`,
      );
    }
    paint(index, value, true);
  }

  function render(state: RegisterFileState): void {
    if (state.registers.length !== REGISTER_COUNT) {
      throw new Error(
        `Expected ${REGISTER_COUNT} register values, got ${state.registers.length}`,
      );
    }
    for (let i = 0; i < REGISTER_COUNT; i++) {
      paint(i, state.registers[i], hasRendered);
    }
    hasRendered = true;
  }

  return {
    element: container,
    render,
    setRegister,
    getRegister: (index) => values[index],
    reset: () => {
      render({ registers: new Array<number>(REGISTER_COUNT).fill(0) });
    },
  };
}
