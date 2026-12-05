/**
 * Bridge between the UI and the Rust simulator, through Tauri commands.
 *
 * All `invoke` calls live here so the UI code never talks to Tauri directly.
 * Only `parse` exists on the backend so far; `execute` / `reset` still need to
 * be added in `app/src-tauri/src/lib.rs`.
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
