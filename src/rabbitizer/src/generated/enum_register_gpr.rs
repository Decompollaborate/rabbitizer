/* SPDX-FileCopyrightText: © 2022-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum Gpr {
    zero = 0,
    at = 1,
    v0 = 2,
    v1 = 3,
    a0 = 4,
    a1 = 5,
    a2 = 6,
    a3 = 7,
    t0 = 8,
    t1 = 9,
    t2 = 10,
    t3 = 11,
    t4 = 12,
    t5 = 13,
    t6 = 14,
    t7 = 15,
    s0 = 16,
    s1 = 17,
    s2 = 18,
    s3 = 19,
    s4 = 20,
    s5 = 21,
    s6 = 22,
    s7 = 23,
    t8 = 24,
    t9 = 25,
    k0 = 26,
    k1 = 27,
    gp = 28,
    sp = 29,
    s8 = 30,
    ra = 31,
}

pub static GPR: [RegisterDescriptor; Gpr::COUNT] = {
    let mut table = [RegisterDescriptor::default(); Gpr::COUNT];

    {
        table[Gpr::zero as usize] = RegisterDescriptor {
            name_numeric: "$zero",
            is_zero: true,
            ..RegisterDescriptor::new("$zero", 0, "$0", true)
        };
    }
    {
        table[Gpr::at as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_assembler_temp: true,
            ..RegisterDescriptor::new("$at", 1, "$1", true)
        };
    }
    {
        table[Gpr::v0 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            holds_return_value: true,
            ..RegisterDescriptor::new("$v0", 2, "$2", true)
        };
    }
    {
        table[Gpr::v1 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            holds_return_value: true,
            ..RegisterDescriptor::new("$v1", 3, "$3", true)
        };
    }
    {
        table[Gpr::a0 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_arg: true,
            ..RegisterDescriptor::new("$a0", 4, "$4", true)
        };
    }
    {
        table[Gpr::a1 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_arg: true,
            ..RegisterDescriptor::new("$a1", 5, "$5", true)
        };
    }
    {
        table[Gpr::a2 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_arg: true,
            ..RegisterDescriptor::new("$a2", 6, "$6", true)
        };
    }
    {
        table[Gpr::a3 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_arg: true,
            ..RegisterDescriptor::new("$a3", 7, "$7", true)
        };
    }
    {
        table[Gpr::t0 as usize] = RegisterDescriptor {
            name_n32: Some("$a4"),
            name_n64: Some("$a4"),
            name_eabi32: Some("$a4"),
            name_eabi64: Some("$a4"),
            is_clobbered_by_func_call: true,
            is_temp: true,
            is_arg: true,
            either_arg_or_temp: true,
            ..RegisterDescriptor::new("$t0", 8, "$8", true)
        };
    }
    {
        table[Gpr::t1 as usize] = RegisterDescriptor {
            name_n32: Some("$a5"),
            name_n64: Some("$a5"),
            name_eabi32: Some("$a5"),
            name_eabi64: Some("$a5"),
            is_clobbered_by_func_call: true,
            is_temp: true,
            is_arg: true,
            either_arg_or_temp: true,
            ..RegisterDescriptor::new("$t1", 9, "$9", true)
        };
    }
    {
        table[Gpr::t2 as usize] = RegisterDescriptor {
            name_n32: Some("$a6"),
            name_n64: Some("$a6"),
            name_eabi32: Some("$a6"),
            name_eabi64: Some("$a6"),
            is_clobbered_by_func_call: true,
            is_temp: true,
            is_arg: true,
            either_arg_or_temp: true,
            ..RegisterDescriptor::new("$t2", 10, "$10", true)
        };
    }
    {
        table[Gpr::t3 as usize] = RegisterDescriptor {
            name_n32: Some("$a7"),
            name_n64: Some("$a7"),
            name_eabi32: Some("$a7"),
            name_eabi64: Some("$a7"),
            is_clobbered_by_func_call: true,
            is_temp: true,
            is_arg: true,
            either_arg_or_temp: true,
            ..RegisterDescriptor::new("$t3", 11, "$11", true)
        };
    }
    {
        table[Gpr::t4 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_temp: true,
            ..RegisterDescriptor::new("$t4", 12, "$12", true)
        };
    }
    {
        table[Gpr::t5 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_temp: true,
            ..RegisterDescriptor::new("$t5", 13, "$13", true)
        };
    }
    {
        table[Gpr::t6 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_temp: true,
            ..RegisterDescriptor::new("$t6", 14, "$14", true)
        };
    }
    {
        table[Gpr::t7 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_temp: true,
            ..RegisterDescriptor::new("$t7", 15, "$15", true)
        };
    }
    {
        table[Gpr::s0 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s0", 16, "$16", true)
        };
    }
    {
        table[Gpr::s1 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s1", 17, "$17", true)
        };
    }
    {
        table[Gpr::s2 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s2", 18, "$18", true)
        };
    }
    {
        table[Gpr::s3 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s3", 19, "$19", true)
        };
    }
    {
        table[Gpr::s4 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s4", 20, "$20", true)
        };
    }
    {
        table[Gpr::s5 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s5", 21, "$21", true)
        };
    }
    {
        table[Gpr::s6 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s6", 22, "$22", true)
        };
    }
    {
        table[Gpr::s7 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s7", 23, "$23", true)
        };
    }
    {
        table[Gpr::t8 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_temp: true,
            ..RegisterDescriptor::new("$t8", 24, "$24", true)
        };
    }
    {
        table[Gpr::t9 as usize] = RegisterDescriptor {
            is_clobbered_by_func_call: true,
            is_temp: true,
            ..RegisterDescriptor::new("$t9", 25, "$25", true)
        };
    }
    {
        table[Gpr::k0 as usize] = RegisterDescriptor {
            is_kernel: true,
            ..RegisterDescriptor::new("$k0", 26, "$26", true)
        };
    }
    {
        table[Gpr::k1 as usize] = RegisterDescriptor {
            is_kernel: true,
            ..RegisterDescriptor::new("$k1", 27, "$27", true)
        };
    }
    {
        table[Gpr::gp as usize] = RegisterDescriptor {
            is_global_pointer: true,
            ..RegisterDescriptor::new("$gp", 28, "$28", true)
        };
    }
    {
        table[Gpr::sp as usize] = RegisterDescriptor {
            is_stack_pointer: true,
            ..RegisterDescriptor::new("$sp", 29, "$29", true)
        };
    }
    {
        table[Gpr::s8 as usize] = RegisterDescriptor {
            is_saved: true,
            ..RegisterDescriptor::new("$s8", 30, "$30", true)
        };
    }
    {
        table[Gpr::ra as usize] = RegisterDescriptor {
            name_numeric: "$ra",
            is_clobbered_by_func_call: true,
            holds_return_address: true,
            ..RegisterDescriptor::new("$ra", 31, "$31", true)
        };
    }

    table
};

impl Gpr {
    pub const COUNT: usize = 32;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::zero),
            1 => Ok(Self::at),
            2 => Ok(Self::v0),
            3 => Ok(Self::v1),
            4 => Ok(Self::a0),
            5 => Ok(Self::a1),
            6 => Ok(Self::a2),
            7 => Ok(Self::a3),
            8 => Ok(Self::t0),
            9 => Ok(Self::t1),
            10 => Ok(Self::t2),
            11 => Ok(Self::t3),
            12 => Ok(Self::t4),
            13 => Ok(Self::t5),
            14 => Ok(Self::t6),
            15 => Ok(Self::t7),
            16 => Ok(Self::s0),
            17 => Ok(Self::s1),
            18 => Ok(Self::s2),
            19 => Ok(Self::s3),
            20 => Ok(Self::s4),
            21 => Ok(Self::s5),
            22 => Ok(Self::s6),
            23 => Ok(Self::s7),
            24 => Ok(Self::t8),
            25 => Ok(Self::t9),
            26 => Ok(Self::k0),
            27 => Ok(Self::k1),
            28 => Ok(Self::gp),
            29 => Ok(Self::sp),
            30 => Ok(Self::s8),
            31 => Ok(Self::ra),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "Gpr",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for Gpr {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for Gpr {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<Gpr> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: Gpr) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &GPR {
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
        for (i, x) in GPR.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
