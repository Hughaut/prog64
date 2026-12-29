//! Module de définition d'un programme et de son exécution sur des entrées données

use crate::encoding::{decode_instruction, NB_LINES, Op};

/// Fonction d'application d'une operation en fonction de l'entrée et de 2 variables a et b. Retourne le résultat de l'opération.
/// Si l'opération est une division et que b est égal à 0, retourne 0 pour éviter la division par zéro.
/// Si le résultat de l'opération n'est pas un nombre fini (NaN ou infini), retourne 0.
pub fn apply_operation(op: Op, a: f32, b: f32) -> f32 {
    let result = match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => {
            if b == 0.0 {
                0.0
            } else {
                a / b
            }
        }
    };
    if result.is_finite() {
        result
    } else {
        0.0
    }
}

/// Structure représentant un programme composé de 8 instructions codées sur 64 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Program (pub u64);

impl Program {

    /// Exécute le programme sur les entrées données et retourne la valeur du registre R0 après l'exécution.
    /// Initialisation des registres à 0.0.
    /// Chaque instruction est exécutée dans l'ordre
    /// On lit une ligne d'instruction, on applique l'opération sur le registre source et l'entrée correspondante, et on stocke le résultat dans le registre destination.
    /// R0 est retrouné à la fin de l'exécution du programme.
    pub fn run(&self, inputs: [f32; 4]) -> f32 {
        let mut registers: [f32; 4] = [0.0; 4];

        for line in 0..NB_LINES {
            let instruction = decode_instruction(self.0, line);
            let res = apply_operation(instruction.op, registers[instruction.reg as usize], inputs[instruction.input as usize]);
            registers[instruction.dest as usize] = res;
        }

        registers[0]
    }
}

/// Traduit un programme en texte lisible : une ligne par instruction,
/// sous la forme "R[dest] = R[reg] <op> I[input]".
/// Exemple : "000: R3 = R1 / I2"
pub fn disassemble(program: &Program) -> String {
    let mut lines = Vec::with_capacity(NB_LINES);

    for line in 0..NB_LINES {
        let instr = decode_instruction(program.0, line);
        lines.push(format!(
            "{:3}: R{} = R{} {} I{}",
            line,
            instr.dest as usize,
            instr.reg as usize,
            instr.op,
            instr.input as usize
        ));
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests_program {
    use super::*;

    #[test]
    fn test_run_program() {
        let program = Program(0b00_00_00_00u64 | (0b01_00_00_00u64 << 8) | (0b10_01_00_00u64 << 16) | (0b11_10_00_00u64 << 24)
            | (0b00_11_00_00u64 << 32) | (0b01_01_00_00u64 << 40) | (0b10_10_00_00u64 << 48) | (0b11_11_00_00u64 << 56));

        let inputs = [1.0, 2.0, 3.0, 4.0];
        let result = program.run(inputs);
        assert_eq!(result, 1.5);
    }

     #[test]
    fn test_apply_operation() {
        assert_eq!(apply_operation(Op::Add, 2.0, 3.0), 5.0);
        assert_eq!(apply_operation(Op::Sub, 5.0, 3.0), 2.0);
        assert_eq!(apply_operation(Op::Mul, 2.0, 3.0), 6.0);
        assert_eq!(apply_operation(Op::Div, 6.0, 3.0), 2.0);
        assert_eq!(apply_operation(Op::Div, 6.0, 0.0), 0.0); // division par zéro
    }

    #[test]
    fn test_disassemble() {
        // ligne 0 : OP=Div(11) INPUT=I2(10) REG=R1(01) DEST=R3(11) → 0b11_10_01_11
        // ligne 1 : OP=Add(00) INPUT=I0(00) REG=R0(00) DEST=R0(00) → 0
        let program = Program((0b11_10_01_11u64) | (0u64 << 8));

        let text = disassemble(&program);
        let lines: Vec<&str> = text.lines().collect();

        assert_eq!(lines[0], "  0: R3 = R1 / I2");
        assert_eq!(lines[1], "  1: R0 = R0 + I0");
        assert_eq!(lines.len(), NB_LINES as usize); // 8 lignes, même si 0
    }
}