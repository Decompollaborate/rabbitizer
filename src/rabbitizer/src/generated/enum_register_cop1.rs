/* SPDX-FileCopyrightText: © 2022-2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum Cop1 {
    fv0 = 0,
    fv0f = 1,
    fv1 = 2,
    fv1f = 3,
    ft0 = 4,
    ft0f = 5,
    ft1 = 6,
    ft1f = 7,
    ft2 = 8,
    ft2f = 9,
    ft3 = 10,
    ft3f = 11,
    fa0 = 12,
    fa0f = 13,
    fa1 = 14,
    fa1f = 15,
    ft4 = 16,
    ft4f = 17,
    ft5 = 18,
    ft5f = 19,
    fs0 = 20,
    fs0f = 21,
    fs1 = 22,
    fs1f = 23,
    fs2 = 24,
    fs2f = 25,
    fs3 = 26,
    fs3f = 27,
    fs4 = 28,
    fs4f = 29,
    fs5 = 30,
    fs5f = 31,
}

pub static COP1: [RegisterDescriptor; Cop1::COUNT] = {
    let mut table = [RegisterDescriptor::default(); Cop1::COUNT];

    {
        table[Cop1::fv0 as usize] = RegisterDescriptor {
            name_o64: Some("$fv0"),
            name_n32: Some("$fv0"),
            name_n64: Some("$fv0"),
            name_eabi32: Some("$fv0"),
            name_eabi64: Some("$fv0"),
            ..RegisterDescriptor::new("$fv0", 0, "$f0", true)
        };
    }
    {
        table[Cop1::fv0f as usize] = RegisterDescriptor {
            name_o64: Some("$fv1"),
            name_n32: Some("$ft14"),
            name_n64: Some("$ft12"),
            name_eabi32: Some("$fv0f"),
            name_eabi64: Some("$fv1"),
            ..RegisterDescriptor::new("$fv0f", 1, "$f1", true)
        };
    }
    {
        table[Cop1::fv1 as usize] = RegisterDescriptor {
            name_o64: Some("$ft0"),
            name_n32: Some("$fv1"),
            name_n64: Some("$fv1"),
            name_eabi32: Some("$fv1"),
            name_eabi64: Some("$ft0"),
            ..RegisterDescriptor::new("$fv1", 2, "$f2", true)
        };
    }
    {
        table[Cop1::fv1f as usize] = RegisterDescriptor {
            name_o64: Some("$ft1"),
            name_n32: Some("$ft15"),
            name_n64: Some("$ft13"),
            name_eabi32: Some("$fv1f"),
            name_eabi64: Some("$ft1"),
            ..RegisterDescriptor::new("$fv1f", 3, "$f3", true)
        };
    }
    {
        table[Cop1::ft0 as usize] = RegisterDescriptor {
            name_o64: Some("$ft2"),
            name_n32: Some("$ft0"),
            name_n64: Some("$ft0"),
            name_eabi32: Some("$ft0"),
            name_eabi64: Some("$ft2"),
            ..RegisterDescriptor::new("$ft0", 4, "$f4", true)
        };
    }
    {
        table[Cop1::ft0f as usize] = RegisterDescriptor {
            name_o64: Some("$ft3"),
            name_n32: Some("$ft1"),
            name_n64: Some("$ft1"),
            name_eabi32: Some("$ft0f"),
            name_eabi64: Some("$ft3"),
            ..RegisterDescriptor::new("$ft0f", 5, "$f5", true)
        };
    }
    {
        table[Cop1::ft1 as usize] = RegisterDescriptor {
            name_o64: Some("$ft4"),
            name_n32: Some("$ft2"),
            name_n64: Some("$ft2"),
            name_eabi32: Some("$ft1"),
            name_eabi64: Some("$ft4"),
            ..RegisterDescriptor::new("$ft1", 6, "$f6", true)
        };
    }
    {
        table[Cop1::ft1f as usize] = RegisterDescriptor {
            name_o64: Some("$ft5"),
            name_n32: Some("$ft3"),
            name_n64: Some("$ft3"),
            name_eabi32: Some("$ft1f"),
            name_eabi64: Some("$ft5"),
            ..RegisterDescriptor::new("$ft1f", 7, "$f7", true)
        };
    }
    {
        table[Cop1::ft2 as usize] = RegisterDescriptor {
            name_o64: Some("$ft6"),
            name_n32: Some("$ft4"),
            name_n64: Some("$ft4"),
            name_eabi32: Some("$ft2"),
            name_eabi64: Some("$ft6"),
            ..RegisterDescriptor::new("$ft2", 8, "$f8", true)
        };
    }
    {
        table[Cop1::ft2f as usize] = RegisterDescriptor {
            name_o64: Some("$ft7"),
            name_n32: Some("$ft5"),
            name_n64: Some("$ft5"),
            name_eabi32: Some("$ft2f"),
            name_eabi64: Some("$ft7"),
            ..RegisterDescriptor::new("$ft2f", 9, "$f9", true)
        };
    }
    {
        table[Cop1::ft3 as usize] = RegisterDescriptor {
            name_o64: Some("$ft8"),
            name_n32: Some("$ft6"),
            name_n64: Some("$ft6"),
            name_eabi32: Some("$ft3"),
            name_eabi64: Some("$ft8"),
            ..RegisterDescriptor::new("$ft3", 10, "$f10", true)
        };
    }
    {
        table[Cop1::ft3f as usize] = RegisterDescriptor {
            name_o64: Some("$ft9"),
            name_n32: Some("$ft7"),
            name_n64: Some("$ft7"),
            name_eabi32: Some("$ft3f"),
            name_eabi64: Some("$ft9"),
            ..RegisterDescriptor::new("$ft3f", 11, "$f11", true)
        };
    }
    {
        table[Cop1::fa0 as usize] = RegisterDescriptor {
            name_o64: Some("$fa0"),
            name_n32: Some("$fa0"),
            name_n64: Some("$fa0"),
            name_eabi32: Some("$fa0"),
            name_eabi64: Some("$fa0"),
            ..RegisterDescriptor::new("$fa0", 12, "$f12", true)
        };
    }
    {
        table[Cop1::fa0f as usize] = RegisterDescriptor {
            name_o64: Some("$fa1"),
            name_n32: Some("$fa1"),
            name_n64: Some("$fa1"),
            name_eabi32: Some("$fa0f"),
            name_eabi64: Some("$fa1"),
            ..RegisterDescriptor::new("$fa0f", 13, "$f13", true)
        };
    }
    {
        table[Cop1::fa1 as usize] = RegisterDescriptor {
            name_o64: Some("$ft10"),
            name_n32: Some("$fa2"),
            name_n64: Some("$fa2"),
            name_eabi32: Some("$fa1"),
            name_eabi64: Some("$fa2"),
            ..RegisterDescriptor::new("$fa1", 14, "$f14", true)
        };
    }
    {
        table[Cop1::fa1f as usize] = RegisterDescriptor {
            name_o64: Some("$ft11"),
            name_n32: Some("$fa3"),
            name_n64: Some("$fa3"),
            name_eabi32: Some("$fa1f"),
            name_eabi64: Some("$fa3"),
            ..RegisterDescriptor::new("$fa1f", 15, "$f15", true)
        };
    }
    {
        table[Cop1::ft4 as usize] = RegisterDescriptor {
            name_o64: Some("$ft12"),
            name_n32: Some("$fa4"),
            name_n64: Some("$fa4"),
            name_eabi32: Some("$fa2"),
            name_eabi64: Some("$fa4"),
            ..RegisterDescriptor::new("$ft4", 16, "$f16", true)
        };
    }
    {
        table[Cop1::ft4f as usize] = RegisterDescriptor {
            name_o64: Some("$ft13"),
            name_n32: Some("$fa5"),
            name_n64: Some("$fa5"),
            name_eabi32: Some("$fa2f"),
            name_eabi64: Some("$fa5"),
            ..RegisterDescriptor::new("$ft4f", 17, "$f17", true)
        };
    }
    {
        table[Cop1::ft5 as usize] = RegisterDescriptor {
            name_o64: Some("$ft14"),
            name_n32: Some("$fa6"),
            name_n64: Some("$fa6"),
            name_eabi32: Some("$fa3"),
            name_eabi64: Some("$fa6"),
            ..RegisterDescriptor::new("$ft5", 18, "$f18", true)
        };
    }
    {
        table[Cop1::ft5f as usize] = RegisterDescriptor {
            name_o64: Some("$ft15"),
            name_n32: Some("$fa7"),
            name_n64: Some("$fa7"),
            name_eabi32: Some("$fa3f"),
            name_eabi64: Some("$fa7"),
            ..RegisterDescriptor::new("$ft5f", 19, "$f19", true)
        };
    }
    {
        table[Cop1::fs0 as usize] = RegisterDescriptor {
            name_o64: Some("$fs0"),
            name_n32: Some("$fs0"),
            name_n64: Some("$ft8"),
            name_eabi32: Some("$fs0"),
            name_eabi64: Some("$fs0"),
            ..RegisterDescriptor::new("$fs0", 20, "$f20", true)
        };
    }
    {
        table[Cop1::fs0f as usize] = RegisterDescriptor {
            name_o64: Some("$fs1"),
            name_n32: Some("$ft8"),
            name_n64: Some("$ft9"),
            name_eabi32: Some("$fs0f"),
            name_eabi64: Some("$fs1"),
            ..RegisterDescriptor::new("$fs0f", 21, "$f21", true)
        };
    }
    {
        table[Cop1::fs1 as usize] = RegisterDescriptor {
            name_o64: Some("$fs2"),
            name_n32: Some("$fs1"),
            name_n64: Some("$ft10"),
            name_eabi32: Some("$fs1"),
            name_eabi64: Some("$fs2"),
            ..RegisterDescriptor::new("$fs1", 22, "$f22", true)
        };
    }
    {
        table[Cop1::fs1f as usize] = RegisterDescriptor {
            name_o64: Some("$fs3"),
            name_n32: Some("$ft9"),
            name_n64: Some("$ft11"),
            name_eabi32: Some("$fs1f"),
            name_eabi64: Some("$fs3"),
            ..RegisterDescriptor::new("$fs1f", 23, "$f23", true)
        };
    }
    {
        table[Cop1::fs2 as usize] = RegisterDescriptor {
            name_o64: Some("$fs4"),
            name_n32: Some("$fs2"),
            name_n64: Some("$fs0"),
            name_eabi32: Some("$fs2"),
            name_eabi64: Some("$fs4"),
            ..RegisterDescriptor::new("$fs2", 24, "$f24", true)
        };
    }
    {
        table[Cop1::fs2f as usize] = RegisterDescriptor {
            name_o64: Some("$fs5"),
            name_n32: Some("$ft10"),
            name_n64: Some("$fs1"),
            name_eabi32: Some("$fs2f"),
            name_eabi64: Some("$fs5"),
            ..RegisterDescriptor::new("$fs2f", 25, "$f25", true)
        };
    }
    {
        table[Cop1::fs3 as usize] = RegisterDescriptor {
            name_o64: Some("$fs6"),
            name_n32: Some("$fs3"),
            name_n64: Some("$fs2"),
            name_eabi32: Some("$fs3"),
            name_eabi64: Some("$fs6"),
            ..RegisterDescriptor::new("$fs3", 26, "$f26", true)
        };
    }
    {
        table[Cop1::fs3f as usize] = RegisterDescriptor {
            name_o64: Some("$fs7"),
            name_n32: Some("$ft11"),
            name_n64: Some("$fs3"),
            name_eabi32: Some("$fs3f"),
            name_eabi64: Some("$fs7"),
            ..RegisterDescriptor::new("$fs3f", 27, "$f27", true)
        };
    }
    {
        table[Cop1::fs4 as usize] = RegisterDescriptor {
            name_o64: Some("$fs8"),
            name_n32: Some("$fs4"),
            name_n64: Some("$fs4"),
            name_eabi32: Some("$fs4"),
            name_eabi64: Some("$fs8"),
            ..RegisterDescriptor::new("$fs4", 28, "$f28", true)
        };
    }
    {
        table[Cop1::fs4f as usize] = RegisterDescriptor {
            name_o64: Some("$fs9"),
            name_n32: Some("$ft12"),
            name_n64: Some("$fs5"),
            name_eabi32: Some("$fs4f"),
            name_eabi64: Some("$fs9"),
            ..RegisterDescriptor::new("$fs4f", 29, "$f29", true)
        };
    }
    {
        table[Cop1::fs5 as usize] = RegisterDescriptor {
            name_o64: Some("$fs10"),
            name_n32: Some("$fs5"),
            name_n64: Some("$fs6"),
            name_eabi32: Some("$fs5"),
            name_eabi64: Some("$fs10"),
            ..RegisterDescriptor::new("$fs5", 30, "$f30", true)
        };
    }
    {
        table[Cop1::fs5f as usize] = RegisterDescriptor {
            name_o64: Some("$fs11"),
            name_n32: Some("$ft13"),
            name_n64: Some("$fs7"),
            name_eabi32: Some("$fs5f"),
            name_eabi64: Some("$fs11"),
            ..RegisterDescriptor::new("$fs5f", 31, "$f31", true)
        };
    }

    table
};

impl Cop1 {
    pub const COUNT: usize = 32;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::fv0),
            1 => Ok(Self::fv0f),
            2 => Ok(Self::fv1),
            3 => Ok(Self::fv1f),
            4 => Ok(Self::ft0),
            5 => Ok(Self::ft0f),
            6 => Ok(Self::ft1),
            7 => Ok(Self::ft1f),
            8 => Ok(Self::ft2),
            9 => Ok(Self::ft2f),
            10 => Ok(Self::ft3),
            11 => Ok(Self::ft3f),
            12 => Ok(Self::fa0),
            13 => Ok(Self::fa0f),
            14 => Ok(Self::fa1),
            15 => Ok(Self::fa1f),
            16 => Ok(Self::ft4),
            17 => Ok(Self::ft4f),
            18 => Ok(Self::ft5),
            19 => Ok(Self::ft5f),
            20 => Ok(Self::fs0),
            21 => Ok(Self::fs0f),
            22 => Ok(Self::fs1),
            23 => Ok(Self::fs1f),
            24 => Ok(Self::fs2),
            25 => Ok(Self::fs2f),
            26 => Ok(Self::fs3),
            27 => Ok(Self::fs3f),
            28 => Ok(Self::fs4),
            29 => Ok(Self::fs4f),
            30 => Ok(Self::fs5),
            31 => Ok(Self::fs5f),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "Cop1",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for Cop1 {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for Cop1 {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<Cop1> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: Cop1) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &COP1 {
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
        for (i, x) in COP1.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
