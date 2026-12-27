/* SPDX-FileCopyrightText: © 2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

use crate::opcodes::{Opcode, ValuedOpcode};

impl ValuedOpcode {
    /// Returns a default value.
    #[must_use]
    pub const fn default() -> Self {
        Self::ALL_INVALID {}
    }
}

impl Default for ValuedOpcode {
    fn default() -> Self {
        Self::default()
    }
}

impl From<ValuedOpcode> for Opcode {
    fn from(val: ValuedOpcode) -> Self {
        Self::from_valued_opcode(val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use address_space::Vram;

    use crate::instr::{Instruction, InstructionFlags};
    use crate::registers::Gpr;

    #[test]
    fn test_valued_operand_iter_addiu() {
        let instr = Instruction::new(
            0x27A40010,
            Vram::new(0x00000000),
            InstructionFlags::default(),
        );
        let valued_opcode = instr.valued_opcode();
        assert!(matches!(valued_opcode, ValuedOpcode::core_addiu { .. }));

        let ValuedOpcode::core_addiu {
            core_rt,
            core_rs,
            core_imm_i16,
        } = valued_opcode
        else {
            assert!(false);
            unreachable!()
        };

        assert_eq!(core_rt, Gpr::a0);
        assert_eq!(core_rs, Gpr::sp);
        assert_eq!(core_imm_i16, 0x10);
    }
}
