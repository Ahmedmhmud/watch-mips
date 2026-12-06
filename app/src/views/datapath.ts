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

// ───────────────────────── mock data for testing ─────────────────────────
// This is what the backend should send for each instruction.
// The names are the ids of the SVG elements.

const R_TYPE: DatapathState = {
  activeComponents: [
    "pc", "instruction-memory", "add-pc4", "control", "pcsrc-mux", "jump-mux",
    "registers", "alu", "alu-control", "alusrc-mux", "regdst-mux", "memtoreg-mux",
  ],
  activeWires: [
    "pc-imem", "pc-add4", "const4", "add4-pcsrc", "instr-ctrl", "pcsrc-jump", "jump-pc",
    "instr-rr1", "instr-rr2", "rd1-alu", "instr-aluctl", "aluop", "alu-ctrl",
    "alusrc", "mux-alu", "rd2-mux",
    "regdst", "regwrite", "memtoreg", "regdst-wr", "writeback",
    "instr-mux1", "alu-memtoreg",
  ],
};

const I_TYPE: DatapathState = {
  activeComponents: [
    "pc", "instruction-memory", "add-pc4", "control", "pcsrc-mux", "jump-mux",
    "registers", "alu", "alu-control", "alusrc-mux", "sign-extend",
    "regdst-mux", "memtoreg-mux",
  ],
  activeWires: [
    "pc-imem", "pc-add4", "const4", "add4-pcsrc", "instr-ctrl", "pcsrc-jump", "jump-pc",
    "instr-rr1", "instr-rr2", "rd1-alu", "instr-aluctl", "aluop", "alu-ctrl",
    "alusrc", "mux-alu", "sign-mux", "instr-sign",
    "regdst", "regwrite", "memtoreg", "regdst-wr", "writeback",
    "instr-mux0", "alu-memtoreg",
  ],
};

const LW: DatapathState = {
  activeComponents: [
    "pc", "instruction-memory", "add-pc4", "control", "pcsrc-mux", "jump-mux",
    "registers", "alu", "alu-control", "alusrc-mux", "sign-extend",
    "data-memory", "regdst-mux", "memtoreg-mux",
  ],
  activeWires: [
    "pc-imem", "pc-add4", "const4", "add4-pcsrc", "instr-ctrl", "pcsrc-jump", "jump-pc",
    "instr-rr1", "instr-rr2", "rd1-alu", "instr-aluctl", "aluop", "alu-ctrl",
    "alusrc", "mux-alu", "sign-mux", "instr-sign",
    "alu-dm", "memread", "dm-memtoreg",
    "regdst", "regwrite", "memtoreg", "regdst-wr", "writeback",
    "instr-mux0",
  ],
};

const SW: DatapathState = {
  activeComponents: [
    "pc", "instruction-memory", "add-pc4", "control", "pcsrc-mux", "jump-mux",
    "registers", "alu", "alu-control", "alusrc-mux", "sign-extend", "data-memory",
  ],
  activeWires: [
    "pc-imem", "pc-add4", "const4", "add4-pcsrc", "instr-ctrl", "pcsrc-jump", "jump-pc",
    "instr-rr1", "instr-rr2", "rd1-alu", "instr-aluctl", "aluop", "alu-ctrl",
    "alusrc", "mux-alu", "sign-mux", "instr-sign",
    "alu-dm", "memwrite", "rd2-dm",
  ],
};

// beq or bne when the branch is taken
const BRANCH_TAKEN: DatapathState = {
  activeComponents: [
    "pc", "instruction-memory", "add-pc4", "control", "pcsrc-mux", "jump-mux",
    "registers", "alu", "alu-control", "alusrc-mux", "sign-extend",
    "shift-branch", "add-branch", "and-gate",
  ],
  activeWires: [
    "pc-imem", "pc-add4", "const4", "add4-pcsrc", "instr-ctrl", "pcsrc-jump", "jump-pc",
    "instr-rr1", "instr-rr2", "rd1-alu", "instr-aluctl", "aluop", "alu-ctrl",
    "alusrc", "mux-alu", "rd2-mux", "instr-sign",
    "sign-shift", "shiftbr-add", "add4-branch", "add-pcsrc", "zero-and", "branch",
    "and-pcsrc",
  ],
};

// same, but the branch is not taken (the AND gate still works, but its
// output does not reach the PCSrc mux)
const BRANCH_NOT_TAKEN: DatapathState = {
  activeComponents: BRANCH_TAKEN.activeComponents,
  activeWires: (BRANCH_TAKEN.activeWires ?? []).filter((w) => w !== "and-pcsrc"),
};

const JUMP: DatapathState = {
  activeComponents: [
    "pc", "instruction-memory", "add-pc4", "control", "pcsrc-mux", "jump-mux",
    "shift-jump",
  ],
  activeWires: [
    "pc-imem", "pc-add4", "const4", "add4-pcsrc", "instr-ctrl", "pcsrc-jump", "jump-pc",
    "instr-jump", "shiftj-mux", "jump",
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

  root.innerHTML = `
    <!-- viewBox -->
            <svg id="datapath"
                 viewBox="0 0 1400 1200"
                 preserveAspectRatio="xMidYMid meet"
                 xmlns="http://www.w3.org/2000/svg">


                <!-- ================= WIRES ================= -->
                <g id="wires">

                    <!-- ---------- data wires ---------- -->
                    <g id="data-wires">
                        <!-- PC -->
                        <path id="pc-imem"      class="wire" d="M130 750 H170"><title>PC → Read address</title></path>
                        <path id="pc-add4"      class="wire" d="M143 750 V175 H210"><title>PC → Add</title></path>
                        <path id="const4"       class="wire" d="M180 235 H210"><title>constant 4</title></path>
                        <path id="add4-pcsrc"   class="wire" d="M330 205 H400 V20 H1150 V165 H1180"><title>PC+4 → PCSrc MUX</title></path>
                        <path id="add4-branch"  class="wire" d="M960 20 V155 H990"><title>PC+4 → Branch Add</title></path>

                        <!-- instruction Memory outputs -->
                        <path id="instr-jump"   class="wire" d="M340 727 H365 V80 H460"><title>Instruction [25-0]</title></path>
                        <path id="instr-ctrl"   class="wire" d="M340 735 H395 V465 H455"><title>Instruction [31-26]</title></path>
                        <path id="instr-rr1"    class="wire" d="M340 743 H420 V715 H590"><title>Instruction [25-21]</title></path>
                        <path id="instr-rr2"    class="wire" d="M340 752 H590"><title>Instruction [20-16]</title></path>
                        <path id="instr-mux0"   class="wire" d="M470 752 V830 H495"><title>Instruction [20-16] → RegDst MUX</title></path>
                        <path id="instr-mux1"   class="wire" d="M340 850 H455 V900 H495"><title>Instruction [15-11]</title></path>
                        <path id="instr-sign"   class="wire" d="M340 890 H430 V1110 H590"><title>Instruction [15-0]</title></path>
                        <path id="instr-aluctl" class="wire" d="M340 910 H410 V1170 H880 V1110 H920"><title>Instruction [5-0]</title></path>

                        <!-- registers -->
                        <path id="regdst-wr"    class="wire" d="M540 865 H590"><title>RegDst MUX → Write register</title></path>
                        <path id="rd1-alu"      class="wire" d="M770 740 H930"><title>Read data 1 → ALU</title></path>
                        <path id="rd2-mux"      class="wire" d="M770 850 H830"><title>Read data 2 → ALUSrc MUX</title></path>
                        <path id="rd2-dm"       class="wire" d="M800 850 V990 H1085 V880 H1100"><title>Read data 2 → Write data</title></path>

                        <!-- sign-extend -->
                        <path id="sign-shift"   class="wire" d="M770 1110 H785 V305 H800"><title>Sign-extend → Shift Left 2</title></path>
                        <path id="sign-mux"     class="wire" d="M785 920 H830"><title>Sign-extend → ALUSrc MUX</title></path>

                        <!-- ALU -->
                        <path id="mux-alu"      class="wire" d="M875 885 H895 V830 H930"><title>ALUSrc MUX → ALU</title></path>
                        <path id="alu-dm"       class="wire" d="M1040 785 H1100"><title>ALU result → Address</title></path>
                        <path id="alu-memtoreg" class="wire" d="M1070 785 V960 H1280 V870 H1300"><title>ALU result → MemToReg MUX</title></path>
                        <path id="zero-and"     class="wire" d="M1013 740 H1075 V360 H1100"><title>Zero → AND</title></path>

                        <!-- data Memory / write back -->
                        <path id="dm-memtoreg"  class="wire" d="M1255 790 H1300"><title>Read data → MemToReg MUX</title></path>
                        <path id="writeback"    class="wire" d="M1345 830 H1365 V1010 H560 V930 H590"><title>MemToReg MUX → Write data</title></path>

                        <!-- branch / jump -->
                        <path id="shiftbr-add"  class="wire" d="M940 305 H960 V215 H988"><title>Shift Left 2 → Branch Add</title></path>
                        <path id="add-pcsrc"    class="wire" d="M1100 185 H1140 V230 H1180"><title>Branch target → PCSrc MUX</title></path>
                        <path id="shiftj-mux"   class="wire" d="M620 80 H1270 V150 H1300"><title>Jump address → Jump MUX</title></path>
                        <path id="pcsrc-jump"   class="wire" d="M1225 190 H1262 V210 H1300"><title>PCSrc MUX → Jump MUX</title></path>
                        <path id="jump-pc"      class="wire" d="M1345 190 H1385 V1190 H15 V750 H40"><title>Jump MUX → PC</title></path>
                    </g>

                    <!-- ---------- control wires ---------- -->
                    <g id="control-wires">
                        <path id="and-pcsrc"  class="wire wire-ctrl" d="M1170 340 H1203 V250"><title>AND → PCSrc</title></path>
                        <path id="branch"     class="wire wire-ctrl" d="M614 400 H1060 V320 H1100"><title>Branch</title></path>
                        <path id="jump"       class="wire wire-ctrl" d="M620 420 H1322 V250"><title>Jump</title></path>
                        <path id="memtoreg"   class="wire wire-ctrl" d="M623 440 H1322 V750"><title>MemToReg</title></path>
                        <path id="memread"    class="wire wire-ctrl" d="M625 460 H1180 V730"><title>MemRead</title></path>
                        <path id="memwrite"   class="wire wire-ctrl" d="M624 480 H1230 V730"><title>MemWrite</title></path>
                        <path id="alusrc"     class="wire wire-ctrl" d="M622 500 H852 V820"><title>ALUSrc</title></path>
                        <path id="regdst"     class="wire wire-ctrl" d="M520 596 V805"><title>RegDst</title></path>
                        <path id="regwrite"   class="wire wire-ctrl" d="M600 560 H660 V690"><title>RegWrite</title></path>
                        <path id="aluop"      class="wire wire-ctrl" d="M580 584 H905 V1081 H935"><title>ALUOp</title></path>
                        <path id="alu-ctrl"   class="wire wire-ctrl" d="M960 1067 V870"><title>ALU control → ALU</title></path>
                    </g>

                    <!-- junction points -->
                    <g id="junctions">
                        <circle class="junction" cx="143"  cy="750" r="5"/>
                        <circle class="junction" cx="470"  cy="752" r="5"/>
                        <circle class="junction" cx="785"  cy="920" r="5"/>
                        <circle class="junction" cx="800"  cy="850" r="5"/>
                        <circle class="junction" cx="960"  cy="20"  r="5"/>
                        <circle class="junction" cx="1070" cy="785" r="5"/>
                    </g>

                    <text x="172" y="240" class="signal-text" text-anchor="end">4</text>
                </g>


                <!-- ================= COMPONENTS ================= -->

                <!-- add (PC + 4) -->
                <g id="add-pc4">
                    <polygon class="component adder"
                        points="200,150 278,150 330,205 278,260 200,260 220,205"/>
                    <text x="258" y="205" class="component-text">Add</text>
                </g>

                <!-- shift left 2 (Jump) -->
                <g id="shift-jump">
                    <rect class="component shift" x="460" y="40"
                          width="160" height="80" rx="5"/>
                    <text x="540" y="80" class="component-text">Shift Left 2</text>
                </g>

                <!-- shift left 2 (branch) -->
                <g id="shift-branch">
                    <rect class="component shift" x="800" y="270"
                          width="140" height="70" rx="5"/>
                    <text x="870" y="305" class="component-text">Shift Left 2</text>
                </g>

                <!-- add (branch target) -->
                <g id="add-branch">
                    <polygon class="component adder"
                        points="980,130 1052,130 1100,185 1052,240 980,240 998,185"/>
                    <text x="1033" y="185" class="component-text">Add</text>
                </g>

                <!-- PC source MUX -->
                <g id="pcsrc-mux">
                    <polygon class="mux"
                        points="1180,120 1225,140 1225,240 1180,260"/>
                    <text x="1202" y="193" class="small-text">MUX</text>
                </g>

                <!-- jump MUX -->
                <g id="jump-mux">
                    <polygon class="mux"
                        points="1300,120 1345,140 1345,240 1300,260"/>
                    <text x="1322" y="193" class="small-text">MUX</text>
                </g>

                <!-- branch AND gate -->
                <g id="and-gate">
                    <path class="gate"
                        d="M 1100 300 L 1130 300
                           A 40 40 0 0 1 1130 380
                           L 1100 380 Z"/>
                    <text x="1134" y="340" class="small-text">AND</text>
                </g>


                <g id="control">
                    <ellipse class="component control"
                             cx="540" cy="465" rx="85" ry="135"/>
                    <text x="540" y="465" class="component-text">Control</text>
                </g>


                <!-- PC -->
                <g id="pc">
                    <rect class="component" x="40" y="700"
                          width="90" height="100" rx="5"/>
                    <text x="85" y="750" class="component-text">PC</text>
                </g>

                <!-- instruction memory -->
                <g id="instruction-memory">
                    <rect class="component" x="170" y="720"
                          width="170" height="200" rx="5"/>
                    <text x="255" y="820" class="component-text">Instruction</text>
                    <text x="255" y="837.5" class="component-text">Memory</text>
                </g>

                <!-- register destination MUX -->
                <g id="regdst-mux">
                    <polygon class="mux"
                        points="495,790 540,810 540,920 495,940"/>
                    <text x="517" y="868" class="small-text">MUX</text>
                </g>

                <!-- registers -->
                <g id="registers">
                    <rect class="component" x="590" y="690"
                          width="180" height="290" rx="5"/>
                    <text x="680" y="835" class="component-text">Registers</text>
                </g>

                <!-- ALU source MUX -->
                <g id="alusrc-mux">
                    <polygon class="mux"
                        points="830,810 875,830 875,940 830,960"/>
                    <text x="852" y="888" class="small-text">MUX</text>
                </g>

                <!-- ALU -->
                <g id="alu">
                    <polygon class="component alu"
                        points="920,700 990,700 1040,785 990,870 920,870 942,785"/>
                    <text x="975" y="785" class="component-text">ALU</text>
                </g>

                <!-- data memory -->
                <g id="data-memory">
                    <rect class="component" x="1100" y="730"
                          width="155" height="200" rx="5"/>
                    <text x="1177" y="830" class="component-text">Data Memory</text>
                </g>

                <!-- memory to register MUX -->
                <g id="memtoreg-mux">
                    <polygon class="mux"
                        points="1300,740 1345,760 1345,900 1300,920"/>
                    <text x="1322" y="830" class="small-text">MUX</text>
                </g>

                <!-- sign-extend -->
                <g id="sign-extend">
                    <rect class="component" x="590" y="1070"
                          width="180" height="80" rx="5"/>
                    <text x="680" y="1110" class="component-text">Sign-extend</text>
                </g>

                <!-- ALU control -->
                <g id="alu-control">
                    <ellipse class="component control"
                             cx="1000" cy="1110"
                             rx="80" ry="50"/>
                    <text x="1000" y="1110" class="component-text">ALU control</text>
                </g>

            </svg>
  `;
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
      const el = root.querySelector(`[id="${id}"]`);

      if (el) {
        el.classList.add("active");
      } else {
        console.warn("ID not found:", id);
      }
    });
  }

  const delay = (ms: number) =>
    new Promise((resolve) => setTimeout(resolve, ms));

  let currentRun = 0;

  async function render(
    components: string[],
    wires: string[]
  ): Promise<void> {
    const run = ++currentRun;

    clearAll();

    await delay(300);

    if (run !== currentRun) return;

    turnOn(components);
    turnOn(wires);
  }

  function update(state: DatapathState): void {
    // nothing to draw (for example only pc was sent), keep what is on screen
    if (state.activeComponents === undefined && state.activeWires === undefined) {
      return;
    }
    void render(
      state.activeComponents ?? [],
      state.activeWires ?? []
    );
  }

  return { element: root, update };
}