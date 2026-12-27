/* SPDX-FileCopyrightText: © 2022-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum R4000AllegrexVConstant {
    INVALID_0 = 0,
    VFPU_HUGE = 1,
    VFPU_SQRT2 = 2,
    VFPU_SQRT1_2 = 3,
    VFPU_2_SQRTPI = 4,
    VFPU_2_PI = 5,
    VFPU_1_PI = 6,
    VFPU_PI_4 = 7,
    VFPU_PI_2 = 8,
    VFPU_PI = 9,
    VFPU_E = 10,
    VFPU_LOG2E = 11,
    VFPU_LOG10E = 12,
    VFPU_LN2 = 13,
    VFPU_LN10 = 14,
    VFPU_2PI = 15,
    VFPU_PI_6 = 16,
    VFPU_LOG10TWO = 17,
    VFPU_LOG2TEN = 18,
    VFPU_SQRT3_2 = 19,
    INVALID_20 = 20,
    INVALID_21 = 21,
    INVALID_22 = 22,
    INVALID_23 = 23,
    INVALID_24 = 24,
    INVALID_25 = 25,
    INVALID_26 = 26,
    INVALID_27 = 27,
    INVALID_28 = 28,
    INVALID_29 = 29,
    INVALID_30 = 30,
    INVALID_31 = 31,
}

pub static R4000ALLEGREX_VCONSTANT: [RegisterDescriptor; R4000AllegrexVConstant::COUNT] = {
    let mut table = [RegisterDescriptor::default(); R4000AllegrexVConstant::COUNT];

    {
        table[R4000AllegrexVConstant::INVALID_0 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_0", 0, "$0", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_HUGE as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_HUGE", 1, "$1", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_SQRT2 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_SQRT2", 2, "$2", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_SQRT1_2 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_SQRT1_2", 3, "$3", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_2_SQRTPI as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_2_SQRTPI", 4, "$4", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_2_PI as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_2_PI", 5, "$5", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_1_PI as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_1_PI", 6, "$6", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_PI_4 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_PI_4", 7, "$7", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_PI_2 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_PI_2", 8, "$8", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_PI as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_PI", 9, "$9", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_E as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_E", 10, "$10", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_LOG2E as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_LOG2E", 11, "$11", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_LOG10E as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_LOG10E", 12, "$12", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_LN2 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_LN2", 13, "$13", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_LN10 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_LN10", 14, "$14", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_2PI as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_2PI", 15, "$15", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_PI_6 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_PI_6", 16, "$16", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_LOG10TWO as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_LOG10TWO", 17, "$17", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_LOG2TEN as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_LOG2TEN", 18, "$18", false)
        };
    }
    {
        table[R4000AllegrexVConstant::VFPU_SQRT3_2 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("VFPU_SQRT3_2", 19, "$19", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_20 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_20", 20, "$20", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_21 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_21", 21, "$21", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_22 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_22", 22, "$22", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_23 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_23", 23, "$23", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_24 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_24", 24, "$24", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_25 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_25", 25, "$25", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_26 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_26", 26, "$26", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_27 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_27", 27, "$27", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_28 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_28", 28, "$28", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_29 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_29", 29, "$29", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_30 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_30", 30, "$30", false)
        };
    }
    {
        table[R4000AllegrexVConstant::INVALID_31 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("INVALID_31", 31, "$31", false)
        };
    }

    table
};

impl R4000AllegrexVConstant {
    pub const COUNT: usize = 32;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::INVALID_0),
            1 => Ok(Self::VFPU_HUGE),
            2 => Ok(Self::VFPU_SQRT2),
            3 => Ok(Self::VFPU_SQRT1_2),
            4 => Ok(Self::VFPU_2_SQRTPI),
            5 => Ok(Self::VFPU_2_PI),
            6 => Ok(Self::VFPU_1_PI),
            7 => Ok(Self::VFPU_PI_4),
            8 => Ok(Self::VFPU_PI_2),
            9 => Ok(Self::VFPU_PI),
            10 => Ok(Self::VFPU_E),
            11 => Ok(Self::VFPU_LOG2E),
            12 => Ok(Self::VFPU_LOG10E),
            13 => Ok(Self::VFPU_LN2),
            14 => Ok(Self::VFPU_LN10),
            15 => Ok(Self::VFPU_2PI),
            16 => Ok(Self::VFPU_PI_6),
            17 => Ok(Self::VFPU_LOG10TWO),
            18 => Ok(Self::VFPU_LOG2TEN),
            19 => Ok(Self::VFPU_SQRT3_2),
            20 => Ok(Self::INVALID_20),
            21 => Ok(Self::INVALID_21),
            22 => Ok(Self::INVALID_22),
            23 => Ok(Self::INVALID_23),
            24 => Ok(Self::INVALID_24),
            25 => Ok(Self::INVALID_25),
            26 => Ok(Self::INVALID_26),
            27 => Ok(Self::INVALID_27),
            28 => Ok(Self::INVALID_28),
            29 => Ok(Self::INVALID_29),
            30 => Ok(Self::INVALID_30),
            31 => Ok(Self::INVALID_31),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "R4000AllegrexVConstant",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for R4000AllegrexVConstant {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for R4000AllegrexVConstant {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<R4000AllegrexVConstant> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: R4000AllegrexVConstant) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &R4000ALLEGREX_VCONSTANT {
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
        for (i, x) in R4000ALLEGREX_VCONSTANT.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
