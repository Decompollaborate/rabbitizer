/* SPDX-FileCopyrightText: © 2024-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

use super::{InstrSuffix, InstrSuffixDescriptor, InstrSuffixDisplay, INSTR_SUFFIXES};

use crate::{Instruction, InstructionDisplayFlags};

impl InstrSuffix {
    #[must_use]
    pub fn get_descriptor(&self) -> &'static InstrSuffixDescriptor {
        &INSTR_SUFFIXES[*self]
    }
}

impl InstrSuffix {
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.get_descriptor().name()
    }
}

impl InstrSuffix {
    pub const fn display<'ins, 'flg>(
        &self,
        instr: &'ins Instruction,
        display_flags: &'flg InstructionDisplayFlags,
    ) -> InstrSuffixDisplay<'ins, 'flg> {
        InstrSuffixDisplay::new(*self, instr, display_flags)
    }
}
