/* SPDX-FileCopyrightText: © 2022-2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum R4000AllegrexPrefixDst {
    none = 0,
    zero = 1,
    INVALID_2 = 2,
    one = 3,
    M = 4,
    INVALID_5 = 5,
    INVALID_6 = 6,
    INVALID_7 = 7,
}

pub static R4000ALLEGREX_PREFIX_DST: [RegisterDescriptor; R4000AllegrexPrefixDst::COUNT] = {
    let mut table = [RegisterDescriptor::default(); R4000AllegrexPrefixDst::COUNT];

    {
        table[R4000AllegrexPrefixDst::none as usize] = RegisterDescriptor {
            name: "",
            name_numeric: "",
            ..RegisterDescriptor::new("none", 0, "$0", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::zero as usize] = RegisterDescriptor {
            name: "0",
            name_numeric: "0",
            ..RegisterDescriptor::new("zero", 1, "$1", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::INVALID_2 as usize] = RegisterDescriptor {
            name_numeric: "INVALID_2",
            ..RegisterDescriptor::new("INVALID_2", 2, "$2", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::one as usize] = RegisterDescriptor {
            name: "1",
            name_numeric: "1",
            ..RegisterDescriptor::new("one", 3, "$3", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::M as usize] = RegisterDescriptor {
            name_numeric: "M",
            ..RegisterDescriptor::new("M", 4, "$4", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::INVALID_5 as usize] = RegisterDescriptor {
            name_numeric: "INVALID_5",
            ..RegisterDescriptor::new("INVALID_5", 5, "$5", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::INVALID_6 as usize] = RegisterDescriptor {
            name_numeric: "INVALID_6",
            ..RegisterDescriptor::new("INVALID_6", 6, "$6", false)
        };
    }
    {
        table[R4000AllegrexPrefixDst::INVALID_7 as usize] = RegisterDescriptor {
            name_numeric: "INVALID_7",
            ..RegisterDescriptor::new("INVALID_7", 7, "$7", false)
        };
    }

    table
};

impl R4000AllegrexPrefixDst {
    pub const COUNT: usize = 8;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::none),
            1 => Ok(Self::zero),
            2 => Ok(Self::INVALID_2),
            3 => Ok(Self::one),
            4 => Ok(Self::M),
            5 => Ok(Self::INVALID_5),
            6 => Ok(Self::INVALID_6),
            7 => Ok(Self::INVALID_7),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "R4000AllegrexPrefixDst",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for R4000AllegrexPrefixDst {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for R4000AllegrexPrefixDst {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<R4000AllegrexPrefixDst> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: R4000AllegrexPrefixDst) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &R4000ALLEGREX_PREFIX_DST {
            if x.has_dollar {
                assert!(
                    x.name.starts_with('$'),
                    "Register {} is missing dollar sign",
                    x.name
                );
                assert!(
                    x.name_o32.is_none_or(|x| x.starts_with('$')),
                    "Register {:?} is missing dollar sign",
                    x.name_o32
                );
                assert!(
                    x.name_o64.is_none_or(|x| x.starts_with('$')),
                    "Register {:?} is missing dollar sign",
                    x.name_o64
                );
                assert!(
                    x.name_n32.is_none_or(|x| x.starts_with('$')),
                    "Register {:?} is missing dollar sign",
                    x.name_n32
                );
                assert!(
                    x.name_n64.is_none_or(|x| x.starts_with('$')),
                    "Register {:?} is missing dollar sign",
                    x.name_n64
                );
                assert!(
                    x.name_eabi32.is_none_or(|x| x.starts_with('$')),
                    "Register {:?} is missing dollar sign",
                    x.name_eabi32
                );
                assert!(
                    x.name_eabi64.is_none_or(|x| x.starts_with('$')),
                    "Register {:?} is missing dollar sign",
                    x.name_eabi64
                );
            } else {
                assert!(
                    !x.name.starts_with('$'),
                    "Register {} has dollar sign when it shouldn't",
                    x.name
                );
                assert!(
                    x.name_o32.is_none_or(|x| !x.starts_with('$')),
                    "Register {:?} has dollar sign when it shouldn't",
                    x.name_o32
                );
                assert!(
                    x.name_o64.is_none_or(|x| !x.starts_with('$')),
                    "Register {:?} has dollar sign when it shouldn't",
                    x.name_o64
                );
                assert!(
                    x.name_n32.is_none_or(|x| !x.starts_with('$')),
                    "Register {:?} has dollar sign when it shouldn't",
                    x.name_n32
                );
                assert!(
                    x.name_n64.is_none_or(|x| !x.starts_with('$')),
                    "Register {:?} has dollar sign when it shouldn't",
                    x.name_n64
                );
                assert!(
                    x.name_eabi32.is_none_or(|x| !x.starts_with('$')),
                    "Register {:?} has dollar sign when it shouldn't",
                    x.name_eabi32
                );
                assert!(
                    x.name_eabi64.is_none_or(|x| !x.starts_with('$')),
                    "Register {:?} has dollar sign when it shouldn't",
                    x.name_eabi64
                );
            }
        }
    }
    #[test]
    fn check_descriptor_valid() {
        for (i, x) in R4000ALLEGREX_PREFIX_DST.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
