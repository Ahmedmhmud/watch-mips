use crate::components::control_unit::{BranchKind, ControlSignals};

pub fn active_wires(control: &ControlSignals, branch_taken: bool, zero: bool) -> Vec<String> {
    let mut wires: Vec<&'static str> = vec![
        "pc-imem",
        "pc-add4",
        "const4",
        "add4-pcsrc",
        "instr-ctrl",
        "pcsrc-jump",
        "jump-pc",
    ];

    if control.jump {
        wires.extend(["instr-jump", "shiftj-mux", "jump"]);
    } else if control.branch != BranchKind::None {
        wires.extend([
            "instr-rr1",
            "instr-rr2",
            "rd1-alu",
            "instr-aluctl",
            "aluop",
            "alu-ctrl",
            "alusrc",
            "mux-alu",
            "rd2-mux",
            "instr-sign",
            "sign-shift",
            "shiftbr-add",
            "add4-branch",
            "add-pcsrc",
            "branch",
        ]);

        if branch_taken {
            wires.push("and-pcsrc");
        }
    } else if control.mem_write {
        wires.extend([
            "instr-rr1",
            "instr-rr2",
            "rd1-alu",
            "instr-aluctl",
            "aluop",
            "alu-ctrl",
            "alusrc",
            "mux-alu",
            "sign-mux",
            "instr-sign",
            "alu-dm",
            "memwrite",
            "rd2-dm",
        ]);
    } else if control.mem_read {
        wires.extend([
            "instr-rr1",
            "instr-rr2",
            "rd1-alu",
            "instr-aluctl",
            "aluop",
            "alu-ctrl",
            "alusrc",
            "mux-alu",
            "sign-mux",
            "instr-sign",
            "alu-dm",
            "memread",
            "dm-memtoreg",
            "regdst",
            "regwrite",
            "memtoreg",
            "regdst-wr",
            "writeback",
            "instr-mux0",
        ]);
    } else if control.reg_write && control.reg_dst {
        // R-type
        wires.extend([
            "instr-rr1",
            "instr-rr2",
            "rd1-alu",
            "instr-aluctl",
            "aluop",
            "alu-ctrl",
            "alusrc",
            "mux-alu",
            "rd2-mux",
            "regdst",
            "regwrite",
            "memtoreg",
            "regdst-wr",
            "writeback",
            "instr-mux1",
            "alu-memtoreg",
        ]);
    } else if control.reg_write {
        // I-type ALU
        wires.extend([
            "instr-rr1",
            "instr-rr2",
            "rd1-alu",
            "instr-aluctl",
            "aluop",
            "alu-ctrl",
            "alusrc",
            "mux-alu",
            "sign-mux",
            "instr-sign",
            "regdst",
            "regwrite",
            "memtoreg",
            "regdst-wr",
            "writeback",
            "instr-mux0",
            "alu-memtoreg",
        ]);
    } else if control.syscall {
        wires.push("instr-aluctl");
    }

    let zero_wire = if control.branch == BranchKind::None {
        if control.syscall {
            false
        } else {
            zero
        }
    } else {
        branch_taken
    };

    if zero_wire && !control.jump {
        wires.push("zero-and");
    }

    wires.into_iter().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::active_wires;

    fn wires_for(source: &str, branch_taken: bool, zero: bool) -> Vec<String> {
        let instruction = crate::asm::parser::parse(source).unwrap();
        let word = crate::asm::encoder::encode(instruction, 0).unwrap();
        let decoded = crate::asm::decode::decode(word);
        let control =
            crate::components::control_unit::control_unit(decoded.opcode, decoded.funct).unwrap();

        active_wires(&control, branch_taken, zero)
    }

    fn expected(wires: &[&str]) -> Vec<String> {
        wires.iter().map(|wire| (*wire).to_string()).collect()
    }

    const BASE: [&str; 7] = [
        "pc-imem",
        "pc-add4",
        "const4",
        "add4-pcsrc",
        "instr-ctrl",
        "pcsrc-jump",
        "jump-pc",
    ];

    #[test]
    fn r_type_matches_the_datapath() {
        assert_eq!(
            wires_for("add $t0, $t1, $t2", false, false),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                BASE[6],
                "instr-rr1",
                "instr-rr2",
                "rd1-alu",
                "instr-aluctl",
                "aluop",
                "alu-ctrl",
                "alusrc",
                "mux-alu",
                "rd2-mux",
                "regdst",
                "regwrite",
                "memtoreg",
                "regdst-wr",
                "writeback",
                "instr-mux1",
                "alu-memtoreg",
            ])
        );
    }

    #[test]
    fn i_type_matches_the_datapath() {
        assert_eq!(
            wires_for("addi $t0, $t1, 4", false, false),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                BASE[6],
                "instr-rr1",
                "instr-rr2",
                "rd1-alu",
                "instr-aluctl",
                "aluop",
                "alu-ctrl",
                "alusrc",
                "mux-alu",
                "sign-mux",
                "instr-sign",
                "regdst",
                "regwrite",
                "memtoreg",
                "regdst-wr",
                "writeback",
                "instr-mux0",
                "alu-memtoreg",
            ])
        );
    }

    #[test]
    fn lw_matches_the_datapath() {
        assert_eq!(
            wires_for("lw $t0, 4($sp)", false, false),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                BASE[6],
                "instr-rr1",
                "instr-rr2",
                "rd1-alu",
                "instr-aluctl",
                "aluop",
                "alu-ctrl",
                "alusrc",
                "mux-alu",
                "sign-mux",
                "instr-sign",
                "alu-dm",
                "memread",
                "dm-memtoreg",
                "regdst",
                "regwrite",
                "memtoreg",
                "regdst-wr",
                "writeback",
                "instr-mux0",
            ])
        );
    }

    #[test]
    fn sw_matches_the_datapath() {
        assert_eq!(
            wires_for("sw $t0, 4($sp)", false, false),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                BASE[6],
                "instr-rr1",
                "instr-rr2",
                "rd1-alu",
                "instr-aluctl",
                "aluop",
                "alu-ctrl",
                "alusrc",
                "mux-alu",
                "sign-mux",
                "instr-sign",
                "alu-dm",
                "memwrite",
                "rd2-dm",
            ])
        );
    }

    #[test]
    fn taken_branch_matches_the_datapath() {
        assert_eq!(
            wires_for("beq $t0, $t1, 8", true, true),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                BASE[6],
                "instr-rr1",
                "instr-rr2",
                "rd1-alu",
                "instr-aluctl",
                "aluop",
                "alu-ctrl",
                "alusrc",
                "mux-alu",
                "rd2-mux",
                "instr-sign",
                "sign-shift",
                "shiftbr-add",
                "add4-branch",
                "add-pcsrc",
                "branch",
                "and-pcsrc",
                "zero-and",
            ])
        );
    }

    #[test]
    fn untaken_branch_omits_the_pcsrc_wire() {
        let wires = wires_for("bne $t0, $t1, 8", false, false);

        assert!(wires.iter().any(|wire| wire == "branch"));
        assert!(!wires.iter().any(|wire| wire == "and-pcsrc"));
        assert!(!wires.iter().any(|wire| wire == "zero-and"));
    }

    #[test]
    fn zero_flag_lights_for_a_non_branch_zero_result() {
        let wires = wires_for("sub $t0, $t1, $t2", false, true);

        assert!(wires.iter().any(|wire| wire == "zero-and"));
    }

    #[test]
    fn zero_flag_stays_off_for_a_non_zero_result() {
        let wires = wires_for("sub $t0, $t1, $t2", false, false);

        assert!(!wires.iter().any(|wire| wire == "zero-and"));
    }

    #[test]
    fn taken_bne_lights_the_whole_branch_path() {
        let wires = wires_for("bne $t0, $t1, 8", true, false);

        assert!(wires.iter().any(|wire| wire == "branch"));
        assert!(wires.iter().any(|wire| wire == "zero-and"));
        assert!(wires.iter().any(|wire| wire == "and-pcsrc"));
        assert!(wires.iter().any(|wire| wire == "pcsrc-jump"));
    }

    #[test]
    fn untaken_bne_with_zero_flag_does_not_light_the_branch_path() {
        let wires = wires_for("bne $t0, $t1, 8", false, true);

        assert!(wires.iter().any(|wire| wire == "branch"));
        assert!(!wires.iter().any(|wire| wire == "zero-and"));
        assert!(!wires.iter().any(|wire| wire == "and-pcsrc"));
    }

    #[test]
    fn jump_matches_the_datapath() {
        assert_eq!(
            wires_for("j 0x00400000", false, false),
            expected(&[
                BASE[0],
                BASE[1],
                BASE[2],
                BASE[3],
                BASE[4],
                BASE[5],
                BASE[6],
                "instr-jump",
                "shiftj-mux",
                "jump",
            ])
        );
    }
}
