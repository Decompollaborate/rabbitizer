/* SPDX-FileCopyrightText: © 2022-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum RspVector {
    v0 = 0,
    v1 = 1,
    v2 = 2,
    v3 = 3,
    v4 = 4,
    v5 = 5,
    v6 = 6,
    v7 = 7,
    v8 = 8,
    v9 = 9,
    v10 = 10,
    v11 = 11,
    v12 = 12,
    v13 = 13,
    v14 = 14,
    v15 = 15,
    v16 = 16,
    v17 = 17,
    v18 = 18,
    v19 = 19,
    v20 = 20,
    v21 = 21,
    v22 = 22,
    v23 = 23,
    v24 = 24,
    v25 = 25,
    v26 = 26,
    v27 = 27,
    v28 = 28,
    v29 = 29,
    v30 = 30,
    v31 = 31,
}

pub static RSP_VECTOR: [RegisterDescriptor; RspVector::COUNT] = {
    let mut table = [RegisterDescriptor::default(); RspVector::COUNT];

    {
        table[RspVector::v0 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v0", 0, "$0", true)
        };
    }
    {
        table[RspVector::v1 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v1", 1, "$1", true)
        };
    }
    {
        table[RspVector::v2 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v2", 2, "$2", true)
        };
    }
    {
        table[RspVector::v3 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v3", 3, "$3", true)
        };
    }
    {
        table[RspVector::v4 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v4", 4, "$4", true)
        };
    }
    {
        table[RspVector::v5 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v5", 5, "$5", true)
        };
    }
    {
        table[RspVector::v6 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v6", 6, "$6", true)
        };
    }
    {
        table[RspVector::v7 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v7", 7, "$7", true)
        };
    }
    {
        table[RspVector::v8 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v8", 8, "$8", true)
        };
    }
    {
        table[RspVector::v9 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v9", 9, "$9", true)
        };
    }
    {
        table[RspVector::v10 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v10", 10, "$10", true)
        };
    }
    {
        table[RspVector::v11 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v11", 11, "$11", true)
        };
    }
    {
        table[RspVector::v12 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v12", 12, "$12", true)
        };
    }
    {
        table[RspVector::v13 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v13", 13, "$13", true)
        };
    }
    {
        table[RspVector::v14 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v14", 14, "$14", true)
        };
    }
    {
        table[RspVector::v15 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v15", 15, "$15", true)
        };
    }
    {
        table[RspVector::v16 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v16", 16, "$16", true)
        };
    }
    {
        table[RspVector::v17 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v17", 17, "$17", true)
        };
    }
    {
        table[RspVector::v18 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v18", 18, "$18", true)
        };
    }
    {
        table[RspVector::v19 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v19", 19, "$19", true)
        };
    }
    {
        table[RspVector::v20 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v20", 20, "$20", true)
        };
    }
    {
        table[RspVector::v21 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v21", 21, "$21", true)
        };
    }
    {
        table[RspVector::v22 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v22", 22, "$22", true)
        };
    }
    {
        table[RspVector::v23 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v23", 23, "$23", true)
        };
    }
    {
        table[RspVector::v24 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v24", 24, "$24", true)
        };
    }
    {
        table[RspVector::v25 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v25", 25, "$25", true)
        };
    }
    {
        table[RspVector::v26 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v26", 26, "$26", true)
        };
    }
    {
        table[RspVector::v27 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v27", 27, "$27", true)
        };
    }
    {
        table[RspVector::v28 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v28", 28, "$28", true)
        };
    }
    {
        table[RspVector::v29 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v29", 29, "$29", true)
        };
    }
    {
        table[RspVector::v30 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v30", 30, "$30", true)
        };
    }
    {
        table[RspVector::v31 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("$v31", 31, "$31", true)
        };
    }

    table
};

impl RspVector {
    pub const COUNT: usize = 32;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::v0),
            1 => Ok(Self::v1),
            2 => Ok(Self::v2),
            3 => Ok(Self::v3),
            4 => Ok(Self::v4),
            5 => Ok(Self::v5),
            6 => Ok(Self::v6),
            7 => Ok(Self::v7),
            8 => Ok(Self::v8),
            9 => Ok(Self::v9),
            10 => Ok(Self::v10),
            11 => Ok(Self::v11),
            12 => Ok(Self::v12),
            13 => Ok(Self::v13),
            14 => Ok(Self::v14),
            15 => Ok(Self::v15),
            16 => Ok(Self::v16),
            17 => Ok(Self::v17),
            18 => Ok(Self::v18),
            19 => Ok(Self::v19),
            20 => Ok(Self::v20),
            21 => Ok(Self::v21),
            22 => Ok(Self::v22),
            23 => Ok(Self::v23),
            24 => Ok(Self::v24),
            25 => Ok(Self::v25),
            26 => Ok(Self::v26),
            27 => Ok(Self::v27),
            28 => Ok(Self::v28),
            29 => Ok(Self::v29),
            30 => Ok(Self::v30),
            31 => Ok(Self::v31),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "RspVector",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for RspVector {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for RspVector {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<RspVector> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: RspVector) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &RSP_VECTOR {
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
        for (i, x) in RSP_VECTOR.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
