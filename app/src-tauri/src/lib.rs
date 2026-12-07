use std::sync::{Mutex, MutexGuard};

use simulator::{Cpu, Snapshot};
use tauri::State;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(Cpu::new()))
        .invoke_handler(tauri::generate_handler![parse, execute, clear])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn parse_instruction(input: &str) -> Option<String> {
    simulator::parse(input).err().map(|e| e.kind.to_string())
}

#[tauri::command]
fn parse(input: &str) -> Option<String> {
    parse_instruction(input)
}

fn lock_cpu(cpu: &Mutex<Cpu>) -> Result<MutexGuard<'_, Cpu>, String> {
    cpu.lock()
        .map_err(|_| "simulator state is poisoned".to_string())
}

fn execute_instruction(cpu: &Mutex<Cpu>, input: &str) -> Result<Snapshot, String> {
    let mut cpu = lock_cpu(cpu)?;

    cpu.execute(input).map_err(|error| error.to_string())
}

#[tauri::command]
fn execute(input: String, cpu: State<'_, Mutex<Cpu>>) -> Result<Snapshot, String> {
    execute_instruction(cpu.inner(), &input)
}

fn clear_simulator(cpu: &Mutex<Cpu>) -> Result<(), String> {
    lock_cpu(cpu)?.clear();

    Ok(())
}

#[tauri::command]
fn clear(cpu: State<'_, Mutex<Cpu>>) -> Result<(), String> {
    clear_simulator(cpu.inner())
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use simulator::Cpu;

    use super::{clear_simulator, execute_instruction, parse_instruction};

    #[test]
    fn accepts_valid_instruction() {
        assert_eq!(parse_instruction("add $t0, $t1, $t2"), None);
    }

    #[test]
    fn rejects_unknown_mnemonic() {
        assert_eq!(
            parse_instruction("li $t0, 5").as_deref(),
            Some("unknown instruction `li`")
        );
    }

    #[test]
    fn rejects_missing_comma() {
        assert_eq!(
            parse_instruction("add $t0 $t1 $t2").as_deref(),
            Some("expected `,`")
        );
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse_instruction("   ").as_deref(), Some("empty input"));
    }

    #[test]
    fn executes_and_returns_a_snapshot() {
        let cpu = Mutex::new(Cpu::new());

        let snapshot = execute_instruction(&cpu, "addi $t0, $zero, 4").unwrap();

        assert_eq!(snapshot.next_pc, 4);
        assert_eq!(snapshot.registers[8], 4);
        assert!(snapshot.active_wires.iter().any(|wire| wire == "regwrite"));
    }

    #[test]
    fn clear_resets_the_cpu() {
        let cpu = Mutex::new(Cpu::new());

        execute_instruction(&cpu, "addi $t0, $zero, 4").unwrap();
        clear_simulator(&cpu).unwrap();
        let snapshot = execute_instruction(&cpu, "addi $t0, $zero, 1").unwrap();

        assert_eq!(snapshot.next_pc, 4);
        assert_eq!(snapshot.registers[8], 1);
    }

    #[test]
    fn snapshot_serializes_to_json() {
        let cpu = Mutex::new(Cpu::new());
        let snapshot = execute_instruction(&cpu, "addi $t0, $zero, 4").unwrap();

        let json = serde_json::to_value(snapshot).unwrap();

        assert_eq!(json["next_pc"], 4);
        assert_eq!(json["registers"][8], 4);
        assert!(json["active_wires"].is_array());
        assert!(json["active_components"].is_array());
    }
}
