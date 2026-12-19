# Watch-MIPS

<p align="center">
  <img src="assets/watch-mips-demo.gif" width="800" alt="Watch-MIPS Demo">
</p>

<p align="center">
  <em>"Bringing processor architecture to life, one instruction at a time."</em>
</p>

## Overview

**Watch-MIPS** is an educational **MIPS processor simulator** that provides an interactive environment for understanding instruction execution and processor architecture.

It combines a **Rust-based simulation engine** with a graphical frontend built using **TypeScript** and **Tauri**. Users can execute MIPS assembly instructions and observe how they affect the processor's internal state, including `registers`, `memory`, `control signals`, and `datapath components`.

The project aims to bridge the gap between theoretical computer architecture concepts and their practical implementation through interactive simulation and visualization.

---

## Features

Watch-MIPS combines simulation capabilities with an interactive visualizer, providing the following features:

### Backend — Rust

- **Assembly Parsing:** Parse and decode supported MIPS assembly instructions.
- **Control Unit:** Generate control signals required for instruction execution.
- **Memory Management:** Handle memory read and write operations.
- **Instruction Execution:** Execute instructions and manage processor state.
- **System Calls:** Support implemented MIPS system calls.

### Frontend — TypeScript & Tauri

- **Instruction Editor:** Write MIPS assembly instructions.
- **Register Visualization:** Display register values in hexadecimal and decimal formats.
- **Datapath Visualization:** Visualize processor components and active data paths.
- **PC and Control Signal Monitoring:** Display the current Program Counter (`PC`) and control signal values.
- **Interactive Console:** Display program output and handle input requests.

---

## Simulator

The **MIPS Simulator** is the core execution component of **Watch-MIPS**, implemented as a **Rust Library Crate**. It is responsible for processing MIPS assembly instructions, simulating their execution, and managing the processor's internal state.

The simulator models the essential components of a MIPS processor, including the control unit, ALU, register file, and memory. It also handles system calls and provides execution results and processor state information that can be used by the **Visualizer** to display the effects of each instruction.

### 1. Instruction Processing

responsible for preparing MIPS assembly instructions and converting them into a format that the processor can understand and execute.

- **Parsing:** Analyzes the assembly instruction, identifies its components (such as the operation and operands), and validates its syntax.
- **Encoding:** Converts the parsed instruction into its corresponding `32-bit machine code` representation according to the MIPS instruction format.
- **Decoding:** Interprets the encoded instruction to identify its operation and extract the required fields, such as register indices, immediate values, and instruction-specific information.

### 2. Control Components

responsible for generating and determining the `control signals` required to coordinate processor operations during instruction execution.

- **Control Unit:** Decodes the instruction's `opcode` and generates the main control signals that determine how the processor handles the instruction, including register access, memory operations, and data selection.

- **ALU Control:** Determines the specific operation that the `ALU` must perform based on the control information and instruction function fields.

### 3. Execution Components

perform the operations required during instruction execution and prepare the data needed by the processor.

- **Arithmetic Logic Unit (ALU):** Performs arithmetic and logical operations, such as addition, subtraction, and comparisons. It also calculates memory addresses and evaluates branch conditions.

- **Sign Extension:** Extends a signed `16-bit immediate value` to `32 bits` while preserving its sign, allowing it to be used in 32-bit processor operations.
- **Multiplexers (MUX):** Select between multiple input values based on `control signals`, determining which data is passed to the next processing stage.

### 4. Storage Components

manage the storage and retrieval of instructions and data within the simulated processor.

- **Register File:** Contains the `32 general-purpose MIPS registers`. It supports reading register values and writing updated values during instruction execution.
- **Memory:** Represents the processor's `data memory`, providing read and write operations for instructions that access memory.
- **Instruction Memory:** Stores the encoded machine instructions, making them available to the processor during execution.

### 5. System Call Handling

processes system calls requested by MIPS programs, providing basic input and output functionality and other supported services.

It identifies the requested service and performs the corresponding operation, such as displaying output or requesting user input through the application's console.

### 6. Execution Snapshot

captures the processor's state after an instruction has been executed. It contains the updated information needed by the **Visualizer** to reflect the results of the simulation.

This includes register values, the current Program Counter (`PC`), control signals, and the active components and wires within the datapath. The snapshot provides a structured representation of the execution state that allows the frontend to update its visualizations accordingly.

---

## Visualizer

The **Watch-MIPS Visualizer** is an interactive graphical interface built with **TypeScript** that allows users to write MIPS assembly programs, execute instructions, and observe how the processor operates.

It provides visual representations of the processor's internal state, including register values, datapath components, control signals, and program output. By combining these views, the Visualizer helps users understand how instructions affect the processor and how data flows through its components during execution.

### 1. Instruction Editor

provides an interface for writing and submitting MIPS assembly programs to the simulator. It allows users to enter instructions that will be processed and executed by the backend.

- **Execution Controls:** Provide the controls needed to execute the submitted program and reset the simulator to its initial state.
- **Error Messages:** Display errors encountered during instruction processing or execution, helping users identify invalid instructions or other issues.

### 2. Registers View

displays the values of the `32 general-purpose MIPS registers`, allowing users to monitor changes in the processor's register state during instruction execution.

It presents register values in both **Hexadecimal** and **Decimal** formats, making it easier to inspect and understand how instructions modify register contents.

<details>
<summary>Registers View</summary>

![Registers View](./assets/registers-view.png)

</details>

### 3. Datapath View

provides a graphical representation of the MIPS processor's datapath, displaying its main components and the connections between them.

It highlights the active components and data paths during instruction execution, allowing users to observe how data moves through the processor and how different components participate in executing each instruction.

<details>
<summary>Datapath View</summary>

![Datapath View](./assets/datapath-view.png)

</details>

### 4. Control Signals Panel

displays the control signals generated by the processor's control unit, allowing users to monitor how each instruction affects the processor's operation.

It provides visibility into the control decisions made during instruction execution, including signals responsible for register operations, memory access, and data selection.

The panel also displays the current **Program Counter (`PC`)**, which indicates the address of the instruction being executed and helps users track the processor's execution progress.

### 5. Console

provides an interface for interacting with MIPS programs through system calls. It displays program output and handles input requests when required.

It allows users to view text and other supported output generated during execution, as well as provide input values requested by the program.

---

## Architecture

### Overall Architecture

The following diagram illustrates the high-level architecture of Watch-MIPS and the interaction between its main components.

```mermaid
flowchart LR
    U([User])

    subgraph APP["Desktop Application"]
        subgraph FE["Frontend — TypeScript"]
            UI["User Interface"]
            COMM["Simulator Communication"]
        end

        subgraph TAURI["Tauri Layer"]
            BRIDGE["Tauri Commands"]
        end
    end

    subgraph BE["Rust Backend"]
        SIM["MIPS Simulator"]
    end

    U --> UI
    UI <--> COMM
    COMM <--> BRIDGE
    BRIDGE <--> SIM
```

### Simulator Architecture

The **MIPS Simulator** is the core processing component of **Watch-MIPS**, implemented as a **Rust Library Crate**. It is responsible for processing MIPS assembly instructions, coordinating their execution, and maintaining the processor state.

The execution process consists of several stages, starting with **Assembly Parsing and Encoding**, followed by **Instruction Decoding** and processor operations. The simulator then updates the **CPU State**, handles **System Calls** when required, and produces an **Execution Snapshot** containing the updated state and execution information for the **Visualizer**.

The following diagram illustrates the instruction execution flow within the simulator.

```mermaid
flowchart TD
    INPUT["Assembly Instruction Input"]
    PREPARE["Parsing and Encoding"]
    DECODE["Instruction Decoding"]
    CONTROL["Control Signal Generation"]
    REGISTERS["Register Reading and Operand Selection"]
    ALU["ALU Execution and Next PC Calculation"]
    MEMORY["Memory Access"]
    WRITEBACK["Write-Back and CPU State Update"]
    SYSCALL["System Call Handling"]
    SNAPSHOT["Execution Snapshot"]

    IMEM["Instruction Memory"]
    IO["Input / Output"]

    INPUT --> PREPARE
    PREPARE --> DECODE
    PREPARE -.->|Encoded instruction stored| IMEM
    DECODE --> CONTROL
    CONTROL --> REGISTERS
    REGISTERS --> ALU
    ALU --> WRITEBACK
    ALU --> |Load/Store Instructions| MEMORY
    MEMORY --> WRITEBACK
    WRITEBACK --> SNAPSHOT
    WRITEBACK --> |If syscall| SYSCALL
    SYSCALL --> SNAPSHOT
    SYSCALL -.-> |If input/output is needed| IO

    classDef note stroke-dasharray: 5 5
    class IMEM,IO note
```

## Visualizer Architecture

The **Visualizer** provides an interactive interface for monitoring the MIPS processor during instruction execution. It communicates with the Rust backend through **Tauri Commands**, allowing the frontend to request simulator operations and receive execution results.

When a user interacts with the interface, the **UI Event Handler** processes the event and forwards the request through the **Simulator Communication Bridge** to the backend. The backend invokes the appropriate simulator operation, such as parsing instructions, executing them, clearing the simulator state, or providing input.

After execution, the simulator returns an **Execution Snapshot** containing the updated processor state. The **Snapshot Handler** processes the returned snapshot and updates the User Interface to reflect the latest simulation state.

```mermaid
flowchart TD
    UI["User Interface"]
    EVENT["UI Event Handler"]
    BRIDGE["Simulator Communication Bridge"]
    COMMANDS["Tauri Commands"]
    SIMULATOR["MIPS Simulator"]
    SNAPSHOT["Execution Snapshot"]
    HANDLER["Snapshot Handler"]

    UI --> EVENT
    EVENT -->|Invoke request| BRIDGE
    BRIDGE -->|Tauri Invoke| COMMANDS

    COMMANDS -->|Execute / Clear / Parse / Provide Input| SIMULATOR

    SIMULATOR -->|Execution result| SNAPSHOT
    SNAPSHOT -->|Return snapshot| HANDLER
    HANDLER --> UI
```

---

## Supported Instructions

Watch-MIPS supports a set of MIPS instructions covering arithmetic, logical, comparison, memory access, and control flow operations. The following categories summarize the supported instructions.

- **Arithmetic:** `ADD`, `SUB`, `ADDI`
- **Logical:** `AND`, `OR`, `NOR`, `XOR`, `ANDI`, `ORI`
- **Comparison:** `SLT`, `SLTI`
- **Memory Access:** `LW`, `SW`
- **Branch:** `BEQ`, `BNE`
- **Jump:** `J`
- **System Calls:** `SYSCALL`

### Instruction Reference

The following table provides a description and an example of each supported instruction.

| Instruction | Description                                                                                                             |        Example         |
| :---------: | :---------------------------------------------------------------------------------------------------------------------- | :--------------------: |
|    `ADD`    | Adds two registers and stores the result in a destination register.                                                     |  `add $t0, $t1, $t2`   |
|    `SUB`    | Subtracts the value of one register from another.                                                                       |  `sub $t0, $t1, $t2`   |
|   `ADDI`    | Adds an immediate value to a register.                                                                                  |  `addi $t0, $t1, 10`   |
|    `AND`    | Performs a bitwise AND operation on two registers.                                                                      |  `and $t0, $t1, $t2`   |
|    `OR`     | Performs a bitwise OR operation on two registers.                                                                       |   `or $t0, $t1, $t2`   |
|    `NOR`    | Performs a bitwise NOR operation on two registers.                                                                      |  `nor $t0, $t1, $t2`   |
|    `XOR`    | Performs a bitwise XOR operation on two registers.                                                                      |  `xor $t0, $t1, $t2`   |
|   `ANDI`    | Performs a bitwise AND operation between a register and an immediate value.                                             |  `andi $t0, $t1, 15`   |
|    `ORI`    | Performs a bitwise OR operation between a register and an immediate value.                                              |   `ori $t0, $t1, 15`   |
|    `SLT`    | Sets the destination register to `1` if the first register is less than the second; otherwise, sets it to `0`.          |  `slt $t0, $t1, $t2`   |
|   `SLTI`    | Sets the destination register to `1` if the register value is less than the immediate value; otherwise, sets it to `0`. |  `slti $t0, $t1, 10`   |
|    `LW`     | Loads a word from memory into a register.                                                                               |    `lw $t0, 0($t1)`    |
|    `SW`     | Stores a word from a register into memory.                                                                              |    `sw $t0, 0($t1)`    |
|    `BEQ`    | Branches to a target address if two registers are equal.                                                                | `beq $t0, $t1, target` |
|    `BNE`    | Branches to a target address if two registers are not equal.                                                            | `bne $t0, $t1, target` |
|     `J`     | Unconditionally jumps to a target address.                                                                              |       `j target`       |
|  `SYSCALL`  | Invokes a system call to perform a supported input/output or other system service.                                      |       `syscall`        |

---

## Project Structure

The repository follows a modular structure, separating the core implementation, user interface, and supporting project resources. The tables below outline the directory organization and the purpose of its main files.

### Simulator

The Simulator is implemented as a Rust library crate. Its source code is organized into modules, each responsible for a specific part of the instruction processing and execution pipeline.

| Files                                                 | Description                                                                                                       |
| ----------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `parser.rs`, `encoder.rs`, `decode.rs`                | Handle assembly instruction parsing, machine code encoding, and instruction decoding.                             |
| `control_unit.rs`                                     | Generates the main control signals required to coordinate processor operations.                                   |
| `alu_control.rs`, `alu.rs`                            | Determine and perform the arithmetic, logical, and comparison operations required during execution.               |
| `sign_extend.rs`                                      | Extends signed immediate values from 16 bits to 32 bits.                                                          |
| `mux.rs`                                              | Implements multiplexers used to select data based on control signals.                                             |
| `memory.rs`, `instruction_mem.rs`, `register_file.rs` | Implement the processor's data memory, instruction memory, and register file.                                     |
| `isa.rs`, `opcodes.rs`                                | Define the supported instruction types, operations, and their corresponding opcodes.                              |
| `active_components.rs`, `wires.rs`, `result.rs`       | Represent execution results and provide information about active datapath components and wires for visualization. |
| `mips.rs`, `syscall.rs`                               | Coordinate instruction execution, manage processor state, and handle supported system calls.                      |

### Visualizer

The Visualizer is built using TypeScript and Tauri. Its source files handle the user interface, simulator communication, and graphical representation of processor operations.

| Files                                | Description                                                                                                |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| `index.html`                         | Provides the main HTML entry point for the frontend application.                                           |
| `code-editor.ts`, `register-file.ts` | Implement the assembly code editor and register file visualization.                                        |
| `datapath.ts`, `datapath.css`        | Implement and style the graphical datapath visualization, including its components and active connections. |
| `main.ts`                            | Initializes the frontend application, sets up the interface, and coordinates user interactions.            |
| `simulator.ts`                       | Handles communication between the frontend and the Rust simulator through Tauri commands.                  |
| `src-tauri/src/lib.rs`               | Defines the Tauri backend commands used to expose simulator functionality to the frontend.                 |

### Configuration & Documentation

These files manage repository configuration and organize project documentation and testing resources.

| Files        | Description                                                                              |
| ------------ | ---------------------------------------------------------------------------------------- |
| `docs/`      | Contains the project report and test cases documenting the simulator's functionality     |
| `.gitignore` | Specifies files and directories that should be excluded from version control.            |
| `README.md`  | Provides an overview of the project, its features, architecture, and usage instructions. |

---

## Testing

Watch-MIPS includes documented test cases covering the supported instruction categories and system calls.

The test documentation and individual test cases are available in the `docs/tests/` directory. Start with the [Tests Documentations](docs/tests/README.md) for an overview of the testing process.

---

## Getting Started

### Prerequisites

Make sure the following tools are installed before running the project:

- [Node.js](https://nodejs.org/)
- [Rust](https://www.rust-lang.org/tools/install)

### Installation

Navigate to the `app/` directory and install the required dependencies:

```bash
npm install
```

### Running the Application

Start the application in development mode:

```bash
npm run tauri dev
```

---

## Contributors

<div style="text-align: center">
    <a href="https://github.com/Ahmedmhmud" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/176581958" width="80" alt="Ahmedmhmud" />
    </a>
    <a href="https://github.com/JooNull" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/200158510" width="80" alt="JooNull" />
    </a>
    <a href="https://github.com/Ma7moudEGY" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/69058085" width="80" alt="Ma7moudEGY" />
    </a>
    <a href="https://github.com/Muhammdaly" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/177173580" width="80" alt="Muhammdaly" />
    </a>
    <a href="https://github.com/mohamedeldk" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/275501936" width="80" alt="mohamedeldk" />
    </a>
    <a href="https://github.com/alaamohamed179" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/192259393" width="80" alt="alaamohamed179" />
    </a>
    <a href="https://github.com/elsalawy" target="_blank">
        <img src="https://avatars.githubusercontent.com/u/192645463" width="80" alt="elsalawy" />
    </a>
</div>
