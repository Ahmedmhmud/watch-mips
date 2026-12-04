// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, parse])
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

#[cfg(test)]
mod tests {
    use super::parse_instruction;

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
}
