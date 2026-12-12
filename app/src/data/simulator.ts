/**
 * Bridge between the UI and the Rust simulator, through Tauri commands.
 *
 * All `invoke` calls live here so the UI code never talks to Tauri directly.
 */

import { invoke } from "@tauri-apps/api/core";

/**
 * Validate one MIPS instruction.
 *
 * Contract (matches the Rust command):
 *   command:   parse
 *   arguments: { input: string }
 *   returns:   null when valid, an error string when invalid
 *
 * Validation errors are returned as values, not thrown. Only a broken bridge
 * (missing command) makes the promise reject.
 */
export async function parseInstruction(input: string): Promise<string | null> {
  return invoke<string | null>("parse", { input });
}

export type BranchKind = "None" | "Eq" | "Ne";
export type AluOp = "Add" | "Sub" | "Funct" | "And" | "Or" | "Slt";
export type ImmExt = "Sign" | "Zero";

/** Fields of the instruction word, as decoded by the backend. */
export interface DecodedInstruction {
  opcode: number;
  rs: number;
  rt: number;
  rd: number;
  funct: number;
  imm16: number;
  addr26: number;
}

export interface ControlSignals {
  reg_dst: boolean;
  alu_src: boolean;
  mem_to_reg: boolean;
  reg_write: boolean;
  mem_read: boolean;
  mem_write: boolean;
  branch: BranchKind;
  jump: boolean;
  alu_op: AluOp;
  ext: ImmExt;
  syscall: boolean;
}

/** A read syscall that is waiting for the frontend to provide a value. */
export type WaitingForInput = "Int" | "Char";

/** One simulation step, returned by the `execute` command. */
export interface Snapshot {
  decoded: DecodedInstruction;
  control_signals: ControlSignals;
  alu_result: number;
  memory_output: number;
  write_back_data: number;
  next_pc: number;
  registers: number[];
  active_wires: string[];
  active_components: string[];
  output: string | null;
  waiting_for_input: WaitingForInput | null;
}

/**
 * Execute one instruction and return the resulting datapath snapshot.
 *
 * Contract (matches the Rust command):
 *   command:   execute
 *   arguments: { input: string }
 *   returns:   Snapshot
 *
 * The backend assumes the input is valid; call `parseInstruction` first.
 */
export async function executeInstruction(input: string): Promise<Snapshot> {
  return invoke<Snapshot>("execute", { input });
}

/**
 * Provide the value requested by a pending read syscall.
 *
 * Call this when `Snapshot.waiting_for_input` is set. The returned snapshot
 * contains the value written to `$v0`.
 */
export async function provideInput(value: string): Promise<Snapshot> {
  return invoke<Snapshot>("provide_input", { value });
}

/**
 * Reset the CPU, registers, and memories.
 *
 * Contract (matches the Rust command):
 *   command:   clear
 *   arguments: none
 */
export async function clearSimulator(): Promise<void> {
  return invoke<void>("clear");
}
