/* SPDX-FileCopyrightText: © 2024-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

use crate::encoded_field_mask::EncodedFieldMask;
use crate::opcodes::{OpcodeCategory, OpcodeCategoryDescriptor, OPCODE_CATEGORIES};

impl OpcodeCategory {
    #[must_use]
    pub fn get_descriptor(&self) -> &'static OpcodeCategoryDescriptor {
        &OPCODE_CATEGORIES[*self]
    }
}

impl OpcodeCategory {
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.get_descriptor().name()
    }

    #[must_use]
    pub fn field_mask(&self) -> EncodedFieldMask {
        self.get_descriptor().field_mask()
    }
    #[must_use]
    pub fn trailing_bits(&self) -> u32 {
        self.get_descriptor().trailing_bits()
    }

    #[must_use]
    pub fn handwritten_category(&self) -> bool {
        self.get_descriptor().handwritten_category()
    }
}
