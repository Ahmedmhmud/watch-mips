import { setupCodeEditor } from "./code-editor";
// >>> BEGIN: simulator imports
import {
  clearSimulator,
  executeInstruction,
  parseInstruction,
  provideInput,
} from "./data/simulator";
import type { Snapshot } from "./data/simulator";
// <<< END: simulator imports
import { setupTabs } from "./layout/tabs";
import { createRegisterFile, formatHex, REGISTER_COUNT } from "./register-file";
import { createDatapath } from "./views/datapath";

setupTabs(document, { defaultView: "registers" });

const container = document.querySelector<HTMLElement>("#registerFile");

if (!container) {
  throw new Error("Missing #registerFile element in index.html");
}

const registerFile = createRegisterFile(container);

// Initial state: everything at 0. Later, replace this with the state that
// comes from the simulator.
registerFile.render({ registers: new Array<number>(REGISTER_COUNT).fill(0) });

// Handy while developing: open the browser console and try
//   registerFile.setRegister(8, 0xdeadbeef)
// to see a single register update + the highlight animation.
Object.assign(window, { registerFile });

// ---------------------------------------------------------------------------
// Datapath view
// ---------------------------------------------------------------------------

// Mounted once at startup, independently of which tab is visible. The tab
// only hides/shows #view-datapath; it does not send anything to this view.
const datapathView = document.querySelector<HTMLElement>("#view-datapath");

// >>> BEGIN: keep a datapath reference
let datapath: ReturnType<typeof createDatapath> | undefined;
// <<< END: keep a datapath reference

if (datapathView) {
  datapath = createDatapath(datapathView);

  // Try it from the console:
  //   datapath.update({ pc: 0x00400000, signals: { regWrite: 1 } })
  Object.assign(window, { datapath });
}

// ---------------------------------------------------------------------------
// Instruction panel
// ---------------------------------------------------------------------------

const programInput =
  document.querySelector<HTMLTextAreaElement>("#program-input");
const resetButton = document.querySelector<HTMLButtonElement>("#reset-button");
const executeButton =
  document.querySelector<HTMLButtonElement>("#execute-button");
const programStatus =
  document.querySelector<HTMLOutputElement>("#program-status");

if (programInput) {
  setupCodeEditor(programInput);
}

function setStatus(message: string): void {
  if (programStatus) {
    programStatus.classList.remove("is-error");
    programStatus.textContent = message;
  }
}

function setError(message: string): void {
  if (programStatus) {
    programStatus.classList.add("is-error");
    programStatus.textContent = message;
  }
}

const consoleOutput = document.querySelector<HTMLElement>("#console-output");
const consoleForm = document.querySelector<HTMLFormElement>("#console-form");
const consoleInput = document.querySelector<HTMLInputElement>("#console-input");
const pcValue = document.querySelector<HTMLElement>("#pc-value");

let pendingInput: Snapshot["waiting_for_input"] = null;

function appendConsoleOutput(text: string): void {
  if (!consoleOutput) {
    return;
  }

  consoleOutput.append(document.createTextNode(text));
  consoleOutput.scrollTop = consoleOutput.scrollHeight;
}

function syncConsoleInput(waiting: Snapshot["waiting_for_input"]): void {
  pendingInput = waiting;

  if (executeButton) {
    executeButton.disabled = waiting !== null;
  }

  if (consoleForm) {
    consoleForm.hidden = waiting === null;
  }

  if (!consoleInput) {
    return;
  }

  consoleInput.disabled = waiting === null;

  if (waiting !== null) {
    consoleInput.value = "";
    consoleInput.focus();
    setStatus(
      waiting === "Int"
        ? "Waiting for a whole number in the console…"
        : "Waiting for a character in the console…",
    );
  }
}

function resetConsole(): void {
  consoleOutput?.replaceChildren();
  syncConsoleInput(null);
}

// >>> BEGIN: apply simulator result
function applySnapshot(snapshot: Snapshot): void {
  registerFile.render({ registers: snapshot.registers });

  if (pcValue) {
    pcValue.textContent = formatHex(snapshot.next_pc);
  }

  if (snapshot.output !== null) {
    appendConsoleOutput(snapshot.output);
  }

  syncConsoleInput(snapshot.waiting_for_input);

  const signals = snapshot.control_signals;
  const signalValues: Record<string, string | number> = {
    regDst: Number(signals.reg_dst),
    branch: Number(signals.branch !== "None"),
    memRead: Number(signals.mem_read),
    memToReg: Number(signals.mem_to_reg),
    aluOp: signals.alu_op,
    memWrite: Number(signals.mem_write),
    aluSrc: Number(signals.alu_src),
    regWrite: Number(signals.reg_write),
    zero: Number(snapshot.alu_result === 0),
  };

  for (const [name, value] of Object.entries(signalValues)) {
    const element = document.querySelector<HTMLElement>(
      `[data-signal="${name}"]`,
    );

    if (element) {
      element.textContent = String(value);
    }
  }

  datapath?.update({
    pc: snapshot.next_pc,
    signals: signalValues,
    activeWires: snapshot.active_wires,
    activeComponents: snapshot.active_components,
  });
}
// <<< END: apply simulator result

// >>> BEGIN: reset simulator
resetButton?.addEventListener("click", async () => {
  try {
    await clearSimulator();
    registerFile.reset();
    resetConsole();
    if (pcValue) {
      pcValue.textContent = formatHex(0);
    }

    document
      .querySelectorAll<HTMLElement>("[data-signal]")
      .forEach((element) => {
        element.textContent = element.dataset.signal === "aluOp" ? "00" : "0";
      });

    datapath?.clear();
    setStatus("Simulator reset.");
  } catch (cause) {
    setError(cause instanceof Error ? cause.message : String(cause));
  }
});
// <<< END: reset simulator

// >>> BEGIN: validate and execute instruction
executeButton?.addEventListener("click", async () => {
  const program = programInput?.value.trim() ?? "";

  if (program === "") {
    datapath?.clear();
    setStatus("Write an instruction first.");
    return;
  }

  executeButton.disabled = true;
  setStatus("Checking instruction…");

  try {
    const validationError = await parseInstruction(program);

    if (validationError !== null) {
      datapath?.clear();
      setError(validationError);
      return;
    }

    setStatus("Executing instruction…");
    const snapshot = await executeInstruction(program);
    applySnapshot(snapshot);

    if (snapshot.waiting_for_input === null) {
      setStatus("Instruction executed successfully.");
    }
  } catch (cause) {
    datapath?.clear();
    setError(cause instanceof Error ? cause.message : String(cause));
  } finally {
    executeButton.disabled = pendingInput !== null;
  }
});
// <<< END: validate and execute instruction

consoleForm?.addEventListener("submit", async (event) => {
  event.preventDefault();

  if (!consoleInput || consoleInput.disabled) {
    return;
  }

  const value = consoleInput.value;
  const echoed = pendingInput === "Char" ? value.charAt(0) : value;

  consoleInput.value = "";
  appendConsoleOutput(`${echoed}\n`);

  try {
    const snapshot = await provideInput(value);
    applySnapshot(snapshot);
    setStatus("Input accepted.");
  } catch (cause) {
    setError(cause instanceof Error ? cause.message : String(cause));
    consoleInput.focus();
  }
});
