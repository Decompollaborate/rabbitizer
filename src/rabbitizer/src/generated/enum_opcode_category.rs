/* SPDX-FileCopyrightText: © 2022-2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::encoded_field_mask::EncodedFieldMask;
use crate::opcodes::OpcodeCategoryDescriptor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum OpcodeCategory {
    CORE_NORMAL,
    CORE_SPECIAL,
    CORE_REGIMM,
    CORE_COP0,
    CORE_COP0_BC0,
    CORE_COP0_TLB,
    CORE_COP1,
    CORE_COP1_BC1,
    CORE_COP1_FPUS,
    CORE_COP1_FPUD,
    CORE_COP1_FPUW,
    CORE_COP1_FPUL,
    CORE_COP2,
    #[cfg(feature = "RSP")]
    RSP_NORMAL,
    #[cfg(feature = "RSP")]
    RSP_NORMAL_LWC2,
    #[cfg(feature = "RSP")]
    RSP_NORMAL_SWC2,
    #[cfg(feature = "RSP")]
    RSP_SPECIAL,
    #[cfg(feature = "RSP")]
    RSP_REGIMM,
    #[cfg(feature = "RSP")]
    RSP_COP0,
    #[cfg(feature = "RSP")]
    RSP_COP1,
    #[cfg(feature = "RSP")]
    RSP_COP2,
    #[cfg(feature = "RSP")]
    RSP_COP2_VU,
    #[cfg(feature = "R3000GTE")]
    R3000GTE_NORMAL,
    #[cfg(feature = "R3000GTE")]
    R3000GTE_COP2,
    #[cfg(feature = "R3000GTE")]
    R3000GTE_COP2_GTE,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_NORMAL,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_SPECIAL,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_SPECIAL_RS,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_SPECIAL_SA,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_REGIMM,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_SPECIAL2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_SPECIAL3,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_SPECIAL3_BSHFL,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP0,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP0_BC0,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP0_TLB,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP1,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP1_BC1,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP1_FPUS,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP1_FPUW,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP2_BC2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP2_MFHC2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP2_MFHC2_P,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP2_MFHC2_P_S,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_COP2_MTHC2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU0,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU1,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU3,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_FMT0,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_FMT2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_FMT3,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_RND,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_CVTFLT,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_CVTINT,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_FMT8,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_FMT9,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_CONTROL,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_COLOR,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT0_CST,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT2,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU4_FMT2_CNDMOVE,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_LVL,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU5,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU6,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU6_FMT7,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU6_FMT7_FMT0,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_QUADLR,
    #[cfg(feature = "R4000ALLEGREX")]
    R4000ALLEGREX_VFPU7,
    #[cfg(feature = "R5900EE")]
    R5900EE_NORMAL,
    #[cfg(feature = "R5900EE")]
    R5900EE_SPECIAL,
    #[cfg(feature = "R5900EE")]
    R5900EE_REGIMM,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP0,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP0_TLB,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP1,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP1_FPUS,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2_NI,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2_I,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2_BC2,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2_SPECIAL1,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2_SPECIAL2,
    #[cfg(feature = "R5900EE")]
    R5900EE_COP2_VIWR,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI_0,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI_1,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI_2,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI_3,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI_PMFHL,
    #[cfg(feature = "R5900EE")]
    R5900EE_MMI_PMTHL,
}

impl OpcodeCategory {
    pub const COUNT: usize = {
        let mut count = 13;

        if cfg!(feature = "MIPS_II") {
            count += 0;
        }
        if cfg!(feature = "MIPS_III") {
            count += 0;
        }
        if cfg!(feature = "MIPS_IV") {
            count += 0;
        }

        if cfg!(feature = "RSP") {
            count += 9;
        }
        if cfg!(feature = "R3000GTE") {
            count += 3;
        }
        if cfg!(feature = "R4000ALLEGREX") {
            count += 46;
        }
        if cfg!(feature = "R5900EE") {
            count += 21;
        }

        count
    };
}

pub static OPCODE_CATEGORIES: [OpcodeCategoryDescriptor; OpcodeCategory::COUNT] = {
    let mut table = [OpcodeCategoryDescriptor::default(); OpcodeCategory::COUNT];

    {
        table[OpcodeCategory::CORE_NORMAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_NORMAL,
                "CORE_NORMAL",
                EncodedFieldMask::opcode,
                0x0,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_SPECIAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_SPECIAL,
                "CORE_SPECIAL",
                EncodedFieldMask::function,
                0x0,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_REGIMM as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_REGIMM,
                "CORE_REGIMM",
                EncodedFieldMask::rt,
                0x4000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP0 as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP0,
                "CORE_COP0",
                EncodedFieldMask::fmt,
                0x40000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP0_BC0 as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP0_BC0,
                "CORE_COP0_BC0",
                EncodedFieldMask::bc_fmt,
                0x41000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP0_TLB as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP0_TLB,
                "CORE_COP0_TLB",
                EncodedFieldMask::function,
                0x42000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP1,
                "CORE_COP1",
                EncodedFieldMask::fmt,
                0x44000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP1_BC1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP1_BC1,
                "CORE_COP1_BC1",
                EncodedFieldMask::bc_fmt,
                0x45000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP1_FPUS as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP1_FPUS,
                "CORE_COP1_FPUS",
                EncodedFieldMask::function,
                0x46000000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP1_FPUD as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP1_FPUD,
                "CORE_COP1_FPUD",
                EncodedFieldMask::function,
                0x46200000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP1_FPUW as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP1_FPUW,
                "CORE_COP1_FPUW",
                EncodedFieldMask::function,
                0x46800000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP1_FPUL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP1_FPUL,
                "CORE_COP1_FPUL",
                EncodedFieldMask::function,
                0x46A00000,
            )
        };
    }
    {
        table[OpcodeCategory::CORE_COP2 as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::CORE_COP2,
                "CORE_COP2",
                EncodedFieldMask::fmt,
                0x48000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_NORMAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_NORMAL,
                "RSP_NORMAL",
                EncodedFieldMask::opcode,
                0x0,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_NORMAL_LWC2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_NORMAL_LWC2,
                "RSP_NORMAL_LWC2",
                EncodedFieldMask::rd,
                0xC8000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_NORMAL_SWC2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_NORMAL_SWC2,
                "RSP_NORMAL_SWC2",
                EncodedFieldMask::rd,
                0xE8000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_SPECIAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_SPECIAL,
                "RSP_SPECIAL",
                EncodedFieldMask::function,
                0x0,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_REGIMM as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_REGIMM,
                "RSP_REGIMM",
                EncodedFieldMask::rt,
                0x4000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_COP0 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_COP0,
                "RSP_COP0",
                EncodedFieldMask::fmt,
                0x40000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_COP1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_COP1,
                "RSP_COP1",
                EncodedFieldMask::fmt,
                0x44000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_COP2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_COP2,
                "RSP_COP2",
                EncodedFieldMask::fmt,
                0x48000000,
            )
        };
    }
    #[cfg(feature = "RSP")]
    {
        table[OpcodeCategory::RSP_COP2_VU as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::RSP_COP2_VU,
                "RSP_COP2_VU",
                EncodedFieldMask::function,
                0x4A000000,
            )
        };
    }
    #[cfg(feature = "R3000GTE")]
    {
        table[OpcodeCategory::R3000GTE_NORMAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R3000GTE_NORMAL,
                "R3000GTE_NORMAL",
                EncodedFieldMask::opcode,
                0x0,
            )
        };
    }
    #[cfg(feature = "R3000GTE")]
    {
        table[OpcodeCategory::R3000GTE_COP2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R3000GTE_COP2,
                "R3000GTE_COP2",
                EncodedFieldMask::fmt,
                0x48000000,
            )
        };
    }
    #[cfg(feature = "R3000GTE")]
    {
        table[OpcodeCategory::R3000GTE_COP2_GTE as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R3000GTE_COP2_GTE,
                "R3000GTE_COP2_GTE",
                EncodedFieldMask::function,
                0x4A000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_NORMAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_NORMAL,
                "R4000ALLEGREX_NORMAL",
                EncodedFieldMask::opcode,
                0x0,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_SPECIAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_SPECIAL,
                "R4000ALLEGREX_SPECIAL",
                EncodedFieldMask::function,
                0x0,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_SPECIAL_RS as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_SPECIAL_RS,
                "R4000ALLEGREX_SPECIAL_RS",
                EncodedFieldMask::rs,
                0x2,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_SPECIAL_SA as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_SPECIAL_SA,
                "R4000ALLEGREX_SPECIAL_SA",
                EncodedFieldMask::sa,
                0x6,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_REGIMM as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_REGIMM,
                "R4000ALLEGREX_REGIMM",
                EncodedFieldMask::rt,
                0x4000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_SPECIAL2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_SPECIAL2,
                "R4000ALLEGREX_SPECIAL2",
                EncodedFieldMask::function,
                0x70000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_SPECIAL3 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_SPECIAL3,
                "R4000ALLEGREX_SPECIAL3",
                EncodedFieldMask::function,
                0x7C000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_SPECIAL3_BSHFL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_SPECIAL3_BSHFL,
                "R4000ALLEGREX_SPECIAL3_BSHFL",
                EncodedFieldMask::sa,
                0x7C000020,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP0 as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP0,
                "R4000ALLEGREX_COP0",
                EncodedFieldMask::fmt,
                0x40000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP0_BC0 as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP0_BC0,
                "R4000ALLEGREX_COP0_BC0",
                EncodedFieldMask::bc_fmt,
                0x41000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP0_TLB as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP0_TLB,
                "R4000ALLEGREX_COP0_TLB",
                EncodedFieldMask::function,
                0x42000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP1,
                "R4000ALLEGREX_COP1",
                EncodedFieldMask::fmt,
                0x44000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP1_BC1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP1_BC1,
                "R4000ALLEGREX_COP1_BC1",
                EncodedFieldMask::bc_fmt,
                0x45000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP1_FPUS as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP1_FPUS,
                "R4000ALLEGREX_COP1_FPUS",
                EncodedFieldMask::function,
                0x46000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP1_FPUW as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP1_FPUW,
                "R4000ALLEGREX_COP1_FPUW",
                EncodedFieldMask::function,
                0x46800000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP2,
                "R4000ALLEGREX_COP2",
                EncodedFieldMask::fmt,
                0x48000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP2_BC2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP2_BC2,
                "R4000ALLEGREX_COP2_BC2",
                EncodedFieldMask::r4000allegrex_bc2_fmt,
                0x49000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP2_MFHC2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP2_MFHC2,
                "R4000ALLEGREX_COP2_MFHC2",
                EncodedFieldMask::r4000allegrex_mxhc2,
                0x48600000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP2_MFHC2_P as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP2_MFHC2_P,
                "R4000ALLEGREX_COP2_MFHC2_P",
                EncodedFieldMask::r4000allegrex_mfhc2_p_fmt,
                0x48600080,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP2_MFHC2_P_S as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP2_MFHC2_P_S,
                "R4000ALLEGREX_COP2_MFHC2_P_S",
                EncodedFieldMask::r4000allegrex_mfhc2_p_s_fmt,
                0x486000F0,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_COP2_MTHC2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_COP2_MTHC2,
                "R4000ALLEGREX_COP2_MTHC2",
                EncodedFieldMask::r4000allegrex_mxhc2,
                0x48E00000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU0 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU0,
                "R4000ALLEGREX_VFPU0",
                EncodedFieldMask::r4000allegrex_vfpu0_fmt,
                0x60000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU1,
                "R4000ALLEGREX_VFPU1",
                EncodedFieldMask::r4000allegrex_vfpu0_fmt,
                0x64000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU3 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU3,
                "R4000ALLEGREX_VFPU3",
                EncodedFieldMask::r4000allegrex_vfpu0_fmt,
                0x6C000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4,
                "R4000ALLEGREX_VFPU4",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt,
                0xD0000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0,
                "R4000ALLEGREX_VFPU4_FMT0",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt,
                0xD0000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT0 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT0,
                "R4000ALLEGREX_VFPU4_FMT0_FMT0",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT2,
                "R4000ALLEGREX_VFPU4_FMT0_FMT2",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0100000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT3 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT3,
                "R4000ALLEGREX_VFPU4_FMT0_FMT3",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0180000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_RND as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_RND,
                "R4000ALLEGREX_VFPU4_FMT0_RND",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0200000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CVTFLT as usize] =
            OpcodeCategoryDescriptor {
                ..OpcodeCategoryDescriptor::new(
                    OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CVTFLT,
                    "R4000ALLEGREX_VFPU4_FMT0_CVTFLT",
                    EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                    0xD0300000,
                )
            };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CVTINT as usize] =
            OpcodeCategoryDescriptor {
                ..OpcodeCategoryDescriptor::new(
                    OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CVTINT,
                    "R4000ALLEGREX_VFPU4_FMT0_CVTINT",
                    EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                    0xD0380000,
                )
            };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT8 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT8,
                "R4000ALLEGREX_VFPU4_FMT0_FMT8",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0400000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT9 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_FMT9,
                "R4000ALLEGREX_VFPU4_FMT0_FMT9",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0480000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CONTROL as usize] =
            OpcodeCategoryDescriptor {
                ..OpcodeCategoryDescriptor::new(
                    OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CONTROL,
                    "R4000ALLEGREX_VFPU4_FMT0_CONTROL",
                    EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                    0xD0500000,
                )
            };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_COLOR as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_COLOR,
                "R4000ALLEGREX_VFPU4_FMT0_COLOR",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt0_fmt0_fmt,
                0xD0580000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CST as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT0_CST,
                "R4000ALLEGREX_VFPU4_FMT0_CST",
                EncodedFieldMask::r4000allegrex_tp,
                0xD0600000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU4_FMT2,
                "R4000ALLEGREX_VFPU4_FMT2",
                EncodedFieldMask::r4000allegrex_vfpu4_fmt2_fmt,
                0xD2000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU4_FMT2_CNDMOVE as usize] =
            OpcodeCategoryDescriptor {
                ..OpcodeCategoryDescriptor::new(
                    OpcodeCategory::R4000ALLEGREX_VFPU4_FMT2_CNDMOVE,
                    "R4000ALLEGREX_VFPU4_FMT2_CNDMOVE",
                    EncodedFieldMask::r4000allegrex_vfpu4_fmt2_cndmove_fmt,
                    0xD2A00000,
                )
            };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_LVL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_LVL,
                "R4000ALLEGREX_LVL",
                EncodedFieldMask::r4000allegrex_wb,
                0xD4000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU5 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU5,
                "R4000ALLEGREX_VFPU5",
                EncodedFieldMask::r4000allegrex_vfpu5_fmt,
                0xDC000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU6 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU6,
                "R4000ALLEGREX_VFPU6",
                EncodedFieldMask::r4000allegrex_vfpu6_fmt,
                0xF0000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU6_FMT7 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU6_FMT7,
                "R4000ALLEGREX_VFPU6_FMT7",
                EncodedFieldMask::r4000allegrex_vfpu6_fmt7_fmt,
                0xF3800000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU6_FMT7_FMT0 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU6_FMT7_FMT0,
                "R4000ALLEGREX_VFPU6_FMT7_FMT0",
                EncodedFieldMask::r4000allegrex_vfpu6_fmt7_fmt0_fmt,
                0xF3800000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_QUADLR as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_QUADLR,
                "R4000ALLEGREX_QUADLR",
                EncodedFieldMask::r4000allegrex_wb,
                0xF4000000,
            )
        };
    }
    #[cfg(feature = "R4000ALLEGREX")]
    {
        table[OpcodeCategory::R4000ALLEGREX_VFPU7 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R4000ALLEGREX_VFPU7,
                "R4000ALLEGREX_VFPU7",
                EncodedFieldMask::r4000allegrex_vfpu7_fmt,
                0xFC000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_NORMAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_NORMAL,
                "R5900EE_NORMAL",
                EncodedFieldMask::opcode,
                0x0,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_SPECIAL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_SPECIAL,
                "R5900EE_SPECIAL",
                EncodedFieldMask::function,
                0x0,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_REGIMM as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_REGIMM,
                "R5900EE_REGIMM",
                EncodedFieldMask::rt,
                0x4000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP0 as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP0,
                "R5900EE_COP0",
                EncodedFieldMask::fmt,
                0x40000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP0_TLB as usize] = OpcodeCategoryDescriptor {
            handwritten_category: true,
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP0_TLB,
                "R5900EE_COP0_TLB",
                EncodedFieldMask::function,
                0x42000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP1,
                "R5900EE_COP1",
                EncodedFieldMask::fmt,
                0x44000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP1_FPUS as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP1_FPUS,
                "R5900EE_COP1_FPUS",
                EncodedFieldMask::function,
                0x46000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2,
                "R5900EE_COP2",
                EncodedFieldMask::r5900ee_cop2_discriminant,
                0x48000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2_NI as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2_NI,
                "R5900EE_COP2_NI",
                EncodedFieldMask::r5900ee_cop2_ini_fmt,
                0x48000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2_I as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2_I,
                "R5900EE_COP2_I",
                EncodedFieldMask::r5900ee_cop2_ini_fmt,
                0x48000001,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2_BC2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2_BC2,
                "R5900EE_COP2_BC2",
                EncodedFieldMask::bc_fmt,
                0x49000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2_SPECIAL1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2_SPECIAL1,
                "R5900EE_COP2_SPECIAL1",
                EncodedFieldMask::function,
                0x4A000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2_SPECIAL2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2_SPECIAL2,
                "R5900EE_COP2_SPECIAL2",
                EncodedFieldMask::r5900ee_fhi_flo,
                0x4A00003C,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_COP2_VIWR as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_COP2_VIWR,
                "R5900EE_COP2_VIWR",
                EncodedFieldMask::r5900ee_viwr_fhilo,
                0x4A0003FC,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI,
                "R5900EE_MMI",
                EncodedFieldMask::function,
                0x70000000,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI_0 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI_0,
                "R5900EE_MMI_0",
                EncodedFieldMask::r5900ee_mmi_function,
                0x70000008,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI_1 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI_1,
                "R5900EE_MMI_1",
                EncodedFieldMask::r5900ee_mmi_function,
                0x70000028,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI_2 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI_2,
                "R5900EE_MMI_2",
                EncodedFieldMask::r5900ee_mmi_function,
                0x70000009,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI_3 as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI_3,
                "R5900EE_MMI_3",
                EncodedFieldMask::r5900ee_mmi_function,
                0x70000029,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI_PMFHL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI_PMFHL,
                "R5900EE_MMI_PMFHL",
                EncodedFieldMask::r5900ee_mmi_function,
                0x70000030,
            )
        };
    }
    #[cfg(feature = "R5900EE")]
    {
        table[OpcodeCategory::R5900EE_MMI_PMTHL as usize] = OpcodeCategoryDescriptor {
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::R5900EE_MMI_PMTHL,
                "R5900EE_MMI_PMTHL",
                EncodedFieldMask::r5900ee_mmi_function,
                0x70000031,
            )
        };
    }

    table
};
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_descriptor_valid() {
        for (index, x) in OPCODE_CATEGORIES.iter().enumerate() {
            x.check_valid_entry(index);
        }
    }
}
