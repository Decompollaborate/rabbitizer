/* SPDX-FileCopyrightText: © 2022-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum R4000AllegrexM2x2 {
    M000 = 0,
    M010 = 1,
    M020 = 2,
    M030 = 3,
    M100 = 4,
    M110 = 5,
    M120 = 6,
    M130 = 7,
    M200 = 8,
    M210 = 9,
    M220 = 10,
    M230 = 11,
    M300 = 12,
    M310 = 13,
    M320 = 14,
    M330 = 15,
    M400 = 16,
    M410 = 17,
    M420 = 18,
    M430 = 19,
    M500 = 20,
    M510 = 21,
    M520 = 22,
    M530 = 23,
    M600 = 24,
    M610 = 25,
    M620 = 26,
    M630 = 27,
    M700 = 28,
    M710 = 29,
    M720 = 30,
    M730 = 31,
    E000 = 32,
    E001 = 33,
    E002 = 34,
    E003 = 35,
    E100 = 36,
    E101 = 37,
    E102 = 38,
    E103 = 39,
    E200 = 40,
    E201 = 41,
    E202 = 42,
    E203 = 43,
    E300 = 44,
    E301 = 45,
    E302 = 46,
    E303 = 47,
    E400 = 48,
    E401 = 49,
    E402 = 50,
    E403 = 51,
    E500 = 52,
    E501 = 53,
    E502 = 54,
    E503 = 55,
    E600 = 56,
    E601 = 57,
    E602 = 58,
    E603 = 59,
    E700 = 60,
    E701 = 61,
    E702 = 62,
    E703 = 63,
    M002 = 64,
    M012 = 65,
    M022 = 66,
    M032 = 67,
    M102 = 68,
    M112 = 69,
    M122 = 70,
    M132 = 71,
    M202 = 72,
    M212 = 73,
    M222 = 74,
    M232 = 75,
    M302 = 76,
    M312 = 77,
    M322 = 78,
    M332 = 79,
    M402 = 80,
    M412 = 81,
    M422 = 82,
    M432 = 83,
    M502 = 84,
    M512 = 85,
    M522 = 86,
    M532 = 87,
    M602 = 88,
    M612 = 89,
    M622 = 90,
    M632 = 91,
    M702 = 92,
    M712 = 93,
    M722 = 94,
    M732 = 95,
    E020 = 96,
    E021 = 97,
    E022 = 98,
    E023 = 99,
    E120 = 100,
    E121 = 101,
    E122 = 102,
    E123 = 103,
    E220 = 104,
    E221 = 105,
    E222 = 106,
    E223 = 107,
    E320 = 108,
    E321 = 109,
    E322 = 110,
    E323 = 111,
    E420 = 112,
    E421 = 113,
    E422 = 114,
    E423 = 115,
    E520 = 116,
    E521 = 117,
    E522 = 118,
    E523 = 119,
    E620 = 120,
    E621 = 121,
    E622 = 122,
    E623 = 123,
    E720 = 124,
    E721 = 125,
    E722 = 126,
    E723 = 127,
}

pub static R4000ALLEGREX_M2X2: [RegisterDescriptor; R4000AllegrexM2x2::COUNT] = {
    let mut table = [RegisterDescriptor::default(); R4000AllegrexM2x2::COUNT];

    {
        table[R4000AllegrexM2x2::M000 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M000", 0, "$0", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M010 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M010", 1, "$1", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M020 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M020", 2, "$2", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M030 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M030", 3, "$3", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M100 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M100", 4, "$4", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M110 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M110", 5, "$5", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M120 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M120", 6, "$6", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M130 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M130", 7, "$7", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M200 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M200", 8, "$8", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M210 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M210", 9, "$9", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M220 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M220", 10, "$10", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M230 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M230", 11, "$11", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M300 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M300", 12, "$12", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M310 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M310", 13, "$13", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M320 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M320", 14, "$14", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M330 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M330", 15, "$15", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M400 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M400", 16, "$16", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M410 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M410", 17, "$17", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M420 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M420", 18, "$18", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M430 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M430", 19, "$19", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M500 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M500", 20, "$20", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M510 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M510", 21, "$21", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M520 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M520", 22, "$22", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M530 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M530", 23, "$23", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M600 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M600", 24, "$24", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M610 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M610", 25, "$25", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M620 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M620", 26, "$26", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M630 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M630", 27, "$27", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M700 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M700", 28, "$28", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M710 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M710", 29, "$29", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M720 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M720", 30, "$30", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M730 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M730", 31, "$31", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E000 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E000", 32, "$32", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E001 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E001", 33, "$33", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E002 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E002", 34, "$34", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E003 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E003", 35, "$35", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E100 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E100", 36, "$36", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E101 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E101", 37, "$37", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E102 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E102", 38, "$38", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E103 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E103", 39, "$39", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E200 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E200", 40, "$40", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E201 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E201", 41, "$41", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E202 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E202", 42, "$42", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E203 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E203", 43, "$43", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E300 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E300", 44, "$44", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E301 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E301", 45, "$45", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E302 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E302", 46, "$46", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E303 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E303", 47, "$47", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E400 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E400", 48, "$48", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E401 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E401", 49, "$49", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E402 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E402", 50, "$50", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E403 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E403", 51, "$51", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E500 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E500", 52, "$52", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E501 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E501", 53, "$53", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E502 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E502", 54, "$54", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E503 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E503", 55, "$55", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E600 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E600", 56, "$56", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E601 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E601", 57, "$57", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E602 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E602", 58, "$58", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E603 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E603", 59, "$59", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E700 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E700", 60, "$60", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E701 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E701", 61, "$61", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E702 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E702", 62, "$62", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E703 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E703", 63, "$63", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M002 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M002", 64, "$64", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M012 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M012", 65, "$65", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M022 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M022", 66, "$66", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M032 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M032", 67, "$67", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M102 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M102", 68, "$68", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M112 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M112", 69, "$69", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M122 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M122", 70, "$70", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M132 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M132", 71, "$71", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M202 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M202", 72, "$72", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M212 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M212", 73, "$73", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M222 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M222", 74, "$74", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M232 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M232", 75, "$75", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M302 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M302", 76, "$76", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M312 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M312", 77, "$77", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M322 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M322", 78, "$78", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M332 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M332", 79, "$79", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M402 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M402", 80, "$80", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M412 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M412", 81, "$81", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M422 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M422", 82, "$82", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M432 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M432", 83, "$83", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M502 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M502", 84, "$84", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M512 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M512", 85, "$85", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M522 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M522", 86, "$86", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M532 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M532", 87, "$87", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M602 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M602", 88, "$88", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M612 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M612", 89, "$89", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M622 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M622", 90, "$90", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M632 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M632", 91, "$91", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M702 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M702", 92, "$92", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M712 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M712", 93, "$93", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M722 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M722", 94, "$94", false)
        };
    }
    {
        table[R4000AllegrexM2x2::M732 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("M732", 95, "$95", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E020 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E020", 96, "$96", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E021 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E021", 97, "$97", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E022 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E022", 98, "$98", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E023 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E023", 99, "$99", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E120 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E120", 100, "$100", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E121 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E121", 101, "$101", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E122 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E122", 102, "$102", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E123 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E123", 103, "$103", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E220 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E220", 104, "$104", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E221 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E221", 105, "$105", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E222 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E222", 106, "$106", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E223 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E223", 107, "$107", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E320 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E320", 108, "$108", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E321 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E321", 109, "$109", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E322 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E322", 110, "$110", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E323 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E323", 111, "$111", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E420 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E420", 112, "$112", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E421 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E421", 113, "$113", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E422 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E422", 114, "$114", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E423 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E423", 115, "$115", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E520 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E520", 116, "$116", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E521 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E521", 117, "$117", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E522 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E522", 118, "$118", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E523 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E523", 119, "$119", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E620 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E620", 120, "$120", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E621 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E621", 121, "$121", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E622 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E622", 122, "$122", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E623 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E623", 123, "$123", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E720 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E720", 124, "$124", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E721 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E721", 125, "$125", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E722 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E722", 126, "$126", false)
        };
    }
    {
        table[R4000AllegrexM2x2::E723 as usize] = RegisterDescriptor {
            ..RegisterDescriptor::new("E723", 127, "$127", false)
        };
    }

    table
};

impl R4000AllegrexM2x2 {
    pub const COUNT: usize = 128;

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {
        match value {
            0 => Ok(Self::M000),
            1 => Ok(Self::M010),
            2 => Ok(Self::M020),
            3 => Ok(Self::M030),
            4 => Ok(Self::M100),
            5 => Ok(Self::M110),
            6 => Ok(Self::M120),
            7 => Ok(Self::M130),
            8 => Ok(Self::M200),
            9 => Ok(Self::M210),
            10 => Ok(Self::M220),
            11 => Ok(Self::M230),
            12 => Ok(Self::M300),
            13 => Ok(Self::M310),
            14 => Ok(Self::M320),
            15 => Ok(Self::M330),
            16 => Ok(Self::M400),
            17 => Ok(Self::M410),
            18 => Ok(Self::M420),
            19 => Ok(Self::M430),
            20 => Ok(Self::M500),
            21 => Ok(Self::M510),
            22 => Ok(Self::M520),
            23 => Ok(Self::M530),
            24 => Ok(Self::M600),
            25 => Ok(Self::M610),
            26 => Ok(Self::M620),
            27 => Ok(Self::M630),
            28 => Ok(Self::M700),
            29 => Ok(Self::M710),
            30 => Ok(Self::M720),
            31 => Ok(Self::M730),
            32 => Ok(Self::E000),
            33 => Ok(Self::E001),
            34 => Ok(Self::E002),
            35 => Ok(Self::E003),
            36 => Ok(Self::E100),
            37 => Ok(Self::E101),
            38 => Ok(Self::E102),
            39 => Ok(Self::E103),
            40 => Ok(Self::E200),
            41 => Ok(Self::E201),
            42 => Ok(Self::E202),
            43 => Ok(Self::E203),
            44 => Ok(Self::E300),
            45 => Ok(Self::E301),
            46 => Ok(Self::E302),
            47 => Ok(Self::E303),
            48 => Ok(Self::E400),
            49 => Ok(Self::E401),
            50 => Ok(Self::E402),
            51 => Ok(Self::E403),
            52 => Ok(Self::E500),
            53 => Ok(Self::E501),
            54 => Ok(Self::E502),
            55 => Ok(Self::E503),
            56 => Ok(Self::E600),
            57 => Ok(Self::E601),
            58 => Ok(Self::E602),
            59 => Ok(Self::E603),
            60 => Ok(Self::E700),
            61 => Ok(Self::E701),
            62 => Ok(Self::E702),
            63 => Ok(Self::E703),
            64 => Ok(Self::M002),
            65 => Ok(Self::M012),
            66 => Ok(Self::M022),
            67 => Ok(Self::M032),
            68 => Ok(Self::M102),
            69 => Ok(Self::M112),
            70 => Ok(Self::M122),
            71 => Ok(Self::M132),
            72 => Ok(Self::M202),
            73 => Ok(Self::M212),
            74 => Ok(Self::M222),
            75 => Ok(Self::M232),
            76 => Ok(Self::M302),
            77 => Ok(Self::M312),
            78 => Ok(Self::M322),
            79 => Ok(Self::M332),
            80 => Ok(Self::M402),
            81 => Ok(Self::M412),
            82 => Ok(Self::M422),
            83 => Ok(Self::M432),
            84 => Ok(Self::M502),
            85 => Ok(Self::M512),
            86 => Ok(Self::M522),
            87 => Ok(Self::M532),
            88 => Ok(Self::M602),
            89 => Ok(Self::M612),
            90 => Ok(Self::M622),
            91 => Ok(Self::M632),
            92 => Ok(Self::M702),
            93 => Ok(Self::M712),
            94 => Ok(Self::M722),
            95 => Ok(Self::M732),
            96 => Ok(Self::E020),
            97 => Ok(Self::E021),
            98 => Ok(Self::E022),
            99 => Ok(Self::E023),
            100 => Ok(Self::E120),
            101 => Ok(Self::E121),
            102 => Ok(Self::E122),
            103 => Ok(Self::E123),
            104 => Ok(Self::E220),
            105 => Ok(Self::E221),
            106 => Ok(Self::E222),
            107 => Ok(Self::E223),
            108 => Ok(Self::E320),
            109 => Ok(Self::E321),
            110 => Ok(Self::E322),
            111 => Ok(Self::E323),
            112 => Ok(Self::E420),
            113 => Ok(Self::E421),
            114 => Ok(Self::E422),
            115 => Ok(Self::E423),
            116 => Ok(Self::E520),
            117 => Ok(Self::E521),
            118 => Ok(Self::E522),
            119 => Ok(Self::E523),
            120 => Ok(Self::E620),
            121 => Ok(Self::E621),
            122 => Ok(Self::E622),
            123 => Ok(Self::E623),
            124 => Ok(Self::E720),
            125 => Ok(Self::E721),
            126 => Ok(Self::E722),
            127 => Ok(Self::E723),

            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "R4000AllegrexM2x2",
            )),
        }
    }

    #[must_use]
    pub const fn count() -> usize {
        Self::COUNT
    }
}

impl TryFrom<u32> for R4000AllegrexM2x2 {
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::try_from_u32(value)
    }
}

impl Default for R4000AllegrexM2x2 {
    fn default() -> Self {
        Self::default()
    }
}

impl Index<R4000AllegrexM2x2> for [RegisterDescriptor] {
    type Output = RegisterDescriptor;
    fn index(&self, index: R4000AllegrexM2x2) -> &Self::Output {
        &self[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_dollar() {
        for x in &R4000ALLEGREX_M2X2 {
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
        for (i, x) in R4000ALLEGREX_M2X2.iter().enumerate() {
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }
    }
}
