use crate::components::control_unit::{BranchKind, ControlSignals};

pub fn active_components(control: &ControlSignals) -> Vec<String> {
    let mut components: Vec<&'static str> = vec![
        "pc",
        "instruction-memory",
        "add-pc4",
        "control",
        "pcsrc-mux",
        "jump-mux",
    ];

    if control.jump {
        components.push("shift-jump");
    } else if control.branch != BranchKind::None {
        components.extend([
            "registers",
            "alu",
            "alu-control",
            "alusrc-mux",
            "sign-extend",
            "shift-branch",
            "add-branch",
            "and-gate",
        ]);
    } else if control.mem_write {
        components.extend([
            "registers",
            "alu",
            "alu-control",
            "alusrc-mux",
            "sign-extend",
            "data-memory",
        ]);
    } else if control.mem_read {
        components.extend([
            "registers",
            "alu",
            "alu-control",
            "alusrc-mux",
            "sign-extend",
            "data-memory",
            "regdst-mux",
            "memtoreg-mux",
        ]);
    } else if control.reg_write && control.reg_dst {
        // R-type
        components.extend([
            "registers",
            "alu",
            "alu-control",
            "alusrc-mux",
            "regdst-mux",
            "memtoreg-mux",
        ]);
    } else if control.reg_write {
        // I-type ALU
        components.extend([
            "registers",
            "alu",
            "alu-control",
            "alusrc-mux",
            "sign-extend",
            "regdst-mux",
            "memtoreg-mux",
        ]);
    } else if control.syscall {
        components.push("alu-control");
    }

    components.into_iter().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::active_components;

    fn components_for(source: &str) -> Vec<String> {
        let instruction = crate::asm::parser::parse(source).unwrap();
        let word = crate::asm::encoder::encode(instruction, 0).unwrap();
        let decoded = crate::asm::decode::decode(word);
        let control =
            crate::components::control_unit::control_unit(decoded.opcode, decoded.funct).unwrap();

        active_components(&control)
    }

    fn expected(components: &[&str]) -> Vec<String> {
        components
            .iter()
            .map(|component| (*component).to_string())
            .collect()
    }

    const BASE: [&str; 6] = [
        "pc",
        "instruction-memory",
        "add-pc4",
        "control",
        "pcsrc-mux",
        "jump-mux",
    ];

    #[test]
    fn r_type_components_match_the_datapath() {
        assert_eq!(
            components_for("add $t0, $t1, $t2"),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                "registers",
                "alu",
                "alu-control",
                "alusrc-mux",
                "regdst-mux",
                "memtoreg-mux",
            ])
        );
    }

    #[test]
    fn i_type_components_match_the_datapath() {
        assert_eq!(
            components_for("addi $t0, $t1, 4"),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                "registers",
                "alu",
                "alu-control",
                "alusrc-mux",
                "sign-extend",
                "regdst-mux",
                "memtoreg-mux",
            ])
        );
    }

    #[test]
    fn lw_components_match_the_datapath() {
        assert_eq!(
            components_for("lw $t0, 4($sp)"),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                "registers",
                "alu",
                "alu-control",
                "alusrc-mux",
                "sign-extend",
                "data-memory",
                "regdst-mux",
                "memtoreg-mux",
            ])
        );
    }

    #[test]
    fn sw_components_match_the_datapath() {
        assert_eq!(
            components_for("sw $t0, 4($sp)"),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                "registers",
                "alu",
                "alu-control",
                "alusrc-mux",
                "sign-extend",
                "data-memory",
            ])
        );
    }

    #[test]
    fn branch_components_match_the_datapath() {
        let expected_components = expected(&[
            BASE[0],
            BASE[1],
            BASE[2],
            BASE[3],
            BASE[4],
            BASE[5],
            "registers",
            "alu",
            "alu-control",
            "alusrc-mux",
            "sign-extend",
            "shift-branch",
            "add-branch",
            "and-gate",
        ]);

        assert_eq!(components_for("beq $t0, $t1, 8"), expected_components);
        assert_eq!(components_for("bne $t0, $t1, 8"), expected_components);
    }

    #[test]
    fn jump_components_match_the_datapath() {
        assert_eq!(
            components_for("j 0x00400000"),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                "shift-jump",
            ])
        );
    }
}
