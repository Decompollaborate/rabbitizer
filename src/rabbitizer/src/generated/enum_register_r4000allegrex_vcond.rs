/* SPDX-FileCopyrightText: © 2022-2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum R4000AllegrexVCond {
    fl = 0,
    eq = 1,
    lt = 2,
    le = 3,
    tr = 4,
    ne = 5,
    ge = 6,
    gt = 7,
    ez = 8,
    en = 9,
    ei = 10,
    es = 11,
    nz = 12,
    nn = 13,
    ni = 14,
    ns = 15,
}

pub static R4000ALLEGREX_VCOND: [RegisterDescriptor; R4000AllegrexVCond::COUNT] = {
    let mut table = [RegisterDescriptor::default(); R4000AllegrexVCond::COUNT];

    {
        table[R4000AllegrexVCond::fl as usize] = RegisterDescriptor {
            name_numeric: "fl",
            ..RegisterDescriptor::new("fl", 0, "$0", false)
        };
    }
    {
        table[R4000AllegrexVCond::eq as usize] = RegisterDescriptor {
            name_numeric: "eq",
            ..RegisterDescriptor::new("eq", 1, "$1", false)
        };
    }
    {
        table[R4000AllegrexVCond::lt as usize] = RegisterDescriptor {
            name_numeric: "lt",
            ..RegisterDescriptor::new("lt", 2, "$2", false)
        };
    }
    {
        table[R4000AllegrexVCond::le as usize] = RegisterDescriptor {
            name_numeric: "le",
            ..RegisterDescriptor::new("le", 3, "$3", false)
        };
    }
    {
        table[R4000AllegrexVCond::tr as usize] = RegisterDescriptor {
            name_numeric: "tr",
            ..RegisterDescriptor::new("tr", 4, "$4", false)
        };
    }
    {
        table[R4000AllegrexVCond::ne as usize] = RegisterDescriptor {
            name_numeric: "ne",
            ..RegisterDescriptor::new("ne", 5, "$5", false)
        };
    }
    {
        table[R4000AllegrexVCond::ge as usize] = RegisterDescriptor {
            name_numeric: "ge",
            ..RegisterDescriptor::new("ge", 6, "$6", false)
        };
    }
    {
        table[R4000AllegrexVCond::gt as usize] = RegisterDescriptor {
            name_numeric: "gt",
            ..RegisterDescriptor::new("gt", 7, "$7", false)
        };
    }
    {
        table[R4000AllegrexVCond::ez as usize] = RegisterDescriptor {
            name_numeric: "ez",
            ..RegisterDescriptor::new("ez", 8, "$8", false)
        };
    }
    {
        table[R4000AllegrexVCond::en as usize] = RegisterDescriptor {
            name_numeric: "en",
            ..RegisterDescriptor::new("en", 9, "$9", false)
        };
    }
    {
        table[R4000AllegrexVCond::ei as usize] = RegisterDescriptor {
            name_numeric: "ei",
            ..RegisterDescriptor::new("ei", 10, "$10", false)
        };
    }
    {
        table[R4000AllegrexVCond::es as usize] = RegisterDescriptor {
            name_numeric: "es",
            ..RegisterDescriptor::new("es", 11, "$11", false)
        };
    }
    {
        table[R4000AllegrexVCond::nz as usize] = RegisterDescriptor {
            name_numeric: "nz",
            ..RegisterDescriptor::new("nz", 12, "$12", false)
        };
    }
    {
        table[R4000AllegrexVCond::nn as usize] = RegisterDescriptor {
            name_numeric: "nn",
            ..RegisterDescriptor::new("nn", 13, "$13", false)
        };
    }
    {
        table[R4000AllegrexVCond::ni as usize] = RegisterDescriptor {
            name_numeric: "ni",
            ..RegisterDescriptor::new("ni", 14, "$14", false)
        };
    }
    {
        table[R4000AllegrexVCond::ns as usize] = RegisterDescriptor {
            name_numeric: "ns",
            ..RegisterDescriptor::new("ns", 15, "$15", false)
        };
    }

    table
};

impl R4000AllegrexVCond {
    pub const COUNT: usize = 16;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::fl),
            1 => Ok(Self::eq),
            2 => Ok(Self::lt),
            3 => Ok(Self::le),
            4 => Ok(Self::tr),
            5 => Ok(Self::ne),
            6 => Ok(Self::ge),
            7 => Ok(Self::gt),
            8 => Ok(Self::ez),
            9 => Ok(Self::en),
            10 => Ok(Self::ei),
            11 => Ok(Self::es),
            12 => Ok(Self::nz),
            13 => Ok(Self::nn),
            14 => Ok(Self::ni),
            15 => Ok(Self::ns),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "R4000AllegrexVCond",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for R4000AllegrexVCond {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for R4000AllegrexVCond {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<R4000AllegrexVCond> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: R4000AllegrexVCond) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &R4000ALLEGREX_VCOND {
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
        for (i, x) in R4000ALLEGREX_VCOND.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
