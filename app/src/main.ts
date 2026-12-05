import { setupCodeEditor } from "./code-editor";
import { parseInstruction } from "./data/simulator";
import { setupTabs } from "./layout/tabs";
import { createRegisterFile, REGISTER_COUNT } from "./register-file";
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

if (datapathView) {
  const datapath = createDatapath(datapathView);

  // Try it from the console:
  //   datapath.update({ pc: 0x00400000, signals: { regWrite: 1 } })
  Object.assign(window, { datapath });
}

// ---------------------------------------------------------------------------
// Instruction panel
// ---------------------------------------------------------------------------

const programInput = document.querySelector<HTMLTextAreaElement>("#program-input");
const resetButton = document.querySelector<HTMLButtonElement>("#reset-button");
const executeButton = document.querySelector<HTMLButtonElement>("#execute-button");
const programStatus = document.querySelector<HTMLOutputElement>("#program-status");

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

resetButton?.addEventListener("click", () => {
  registerFile.reset();
  setStatus("Registers reset to 0.");
});

executeButton?.addEventListener("click", async () => {
  const program = programInput?.value.trim() ?? "";

  if (program === "") {
    setStatus("Write an instruction first.");
    return;
  }

  // Validate before executing. `parse` returns a string on error and `null`
  // when the instruction is valid.
  executeButton.disabled = true;
  setStatus("Checking instruction…");

  try {
    const error = await parseInstruction(program);

    if (error !== null) {
      setError(error);
      return;
    }
  } catch (cause) {
    setError(
      cause instanceof Error ? cause.message : `Validation failed: ${String(cause)}`,
    );
    return;
  } finally {
    executeButton.disabled = false;
  }

  // The simulator is not wired yet. This event is the hook for the data
  // layer: listen for "app:execute" and call the Tauri command there.
  window.dispatchEvent(new CustomEvent("app:execute", { detail: { program } }));

  setStatus("Instruction is valid — simulator is not connected yet.");
});
