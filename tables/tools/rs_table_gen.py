# SPDX-FileCopyrightText: © 2026 Decompollaborate
# SPDX-License-Identifier: MIT

from pathlib import Path
import tomllib
from typing import Self, TextIO

from pydantic import BaseModel, ConfigDict, model_validator

GENERATED_PATH = Path("src/rabbitizer/src/generated/")
OPCODES_MAIN_TOML = Path("tables/tables/opcodes.toml")

FILE_HEADER = """\
/* SPDX-FileCopyrightText: © 2022-2025 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

"""

class MainToml(BaseModel):
    model_config = ConfigDict(extra='forbid')

    paths: list[Path]


class OpcodeInfoExtra(BaseModel):
    model_config = ConfigDict(extra='forbid')

    instr_type: str | None = None
    instr_suffix: str | None = None
    is_branch: bool = False
    is_branch_likely: bool = False
    is_jump: bool = False
    is_jump_with_address: bool = False
    jumps_to_register: bool = False
    is_trap: bool = False
    causes_exception: bool = False
    causes_unconditional_exception: bool = False
    causes_conditional_exception: bool = False
    causes_returnable_exception: bool = False
    is_float: bool = False
    is_double: bool = False
    modifies_rs: bool = False
    modifies_rt: bool = False
    modifies_rd: bool = False
    reads_rs: bool = False
    reads_rt: bool = False
    reads_rd: bool = False
    reads_hi: bool = False
    reads_lo: bool = False
    modifies_hi: bool = False
    modifies_lo: bool = False
    modifies_fs: bool = False
    modifies_ft: bool = False
    modifies_fd: bool = False
    reads_fs: bool = False
    reads_ft: bool = False
    reads_fd: bool = False
    not_emitted_by_compilers: bool = False
    can_be_hi: bool = False
    can_be_lo: bool = False
    can_be_unsigned_lo: bool = False
    does_link: bool = False
    does_dereference: bool = False
    does_load: bool = False
    does_store: bool = False
    adds_registers: bool = False
    subs_registers: bool = False
    ors_registers: bool = False
    ands_registers: bool = False
    access_type: str | None = None
    does_unsigned_memory_access: bool = False


class OpcodeInfo(BaseModel):
    model_config = ConfigDict(extra='forbid')

    removed: bool = False
    name: str
    identifier_name: str|None = None
    human_name: str|None = None
    case_bits: str
    isa_version: str|None = None
    isa_extension: str|None = None
    extension_gate: str|None = None
    is_pseudo: bool = False
    is_invalid: bool = False
    operands: list[str] | None = None

    extra_fields: OpcodeInfoExtra = OpcodeInfoExtra()

    @model_validator(mode='after')
    def chekc_isa(self) -> Self:
        if self.isa_version is None and self.isa_extension is None:
            raise ValueError("Must define either the isa_version or the isa_extension")
        if self.isa_version is not None and self.isa_extension is not None:
            raise ValueError("Can't define both isa_version and the isa_extension for an opcode")

        return self

    @model_validator(mode='after')
    def check_operands(self) -> Self:
        if self.operands is None and (not self.removed and not self.is_invalid):
            raise ValueError("Missing operands list")

        return self

    def name_as_identifier(self) -> str:
        if self.identifier_name is not None:
            return self.identifier_name
        return self.name.replace(".", "_")

    def cfg_feature(self) -> str | None:
        if self.extension_gate is not None:
            return f"#[cfg(feature = {wrap(self.extension_gate, '"')})]"
        elif self.isa_extension is not None:
            return f"#[cfg(feature = {wrap(self.isa_extension, '"')})]"
        elif self.isa_version is not None and self.isa_version != "MIPS_I":
            return f"#[cfg(feature = {wrap(self.isa_version, '"')})]"
        return None

    def opcodes_emit_array_entry(
        self,
        f: TextIO,
        prefix: str,
        category: str,
    ) -> None:
        if self.removed:
            return

        cfg_feature = self.cfg_feature()
        if cfg_feature is not None:
            f.write(f"    {cfg_feature}\n")

        template = """\
    {{
        table[Opcode::{prefix}_{name_identifier} as usize] = OpcodeDescriptor {{
            {operands}
{extra_fields}            ..OpcodeDescriptor::new(
                Opcode::{prefix}_{name_identifier},
                OpcodeCategory::{opcode_category},
                {case_bits},
                "{name}",
                {isa_version},
                {isa_extension},
            )
        }};
    }}
"""

        name_identifier = self.name_as_identifier()

        if self.operands is not None:
            operand_list = ", ".join(map(lambda x: f"Operand::{x}", self.operands))
            operands = f"operands: Operand::arr{len(self.operands)}({operand_list}),"
        else:
            operands = ""

        extra_fields_dict = self.extra_fields.model_dump(exclude_unset=True)
        extra_fields = ""
        for field_key, field_value in extra_fields_dict.items():
            if field_value is True or field_value is False:
                field_value = str(field_value).lower()
            elif field_key == "instr_type":
                field_value = f"InstrType::{field_value}"
            elif field_key == "access_type":
                field_value = f"Some(AccessType::{field_value})"
            elif field_key == "instr_suffix":
                field_value = f"Some(InstrSuffix::{field_value})"
            extra_fields += f"            {field_key}: {field_value},\n"
        if self.is_pseudo:
            extra_fields += "            is_pseudo: true,\n"
        if self.is_invalid:
            extra_fields += "            is_invalid: true,\n"

        if self.is_invalid:
            opcode_category = category.upper()
        else:
            category_aux = category.upper().replace("COP1_FPU_S", "COP1_FPUS").replace("COP1_FPU_L", "COP1_FPUL").replace("COP1_FPU_W", "COP1_FPUW").replace("COP1_FPU_D", "COP1_FPUD")
            opcode_category = f"{prefix.upper()}_{category_aux}"
        case_bits = self.case_bits
        name = self.name

        if self.isa_extension is not None:
            isa_version = "IsaVersion::EXTENSION"
            isa_extension = f"Some(IsaExtension::{self.isa_extension})"
        else:
            isa_version = f"IsaVersion::{self.isa_version}"
            isa_extension = "None"

        formatted = template.format(
            prefix=prefix,
            operands=operands,
            extra_fields=extra_fields,
            name_identifier=name_identifier,
            opcode_category=opcode_category,
            case_bits=case_bits,
            name=name,
            isa_version=isa_version,
            isa_extension=isa_extension,
        )
        f.write(formatted)


class OpcodeToml(BaseModel):
    model_config = ConfigDict(extra='forbid')

    extension: str
    opcodes: dict[str, list[OpcodeInfo]]



INVALID = OpcodeInfo(
    name="INVALID",
    case_bits="!0",
    isa_version="MIPS_I",
    is_invalid=True,
)


def wrap(val: str, left: str, right: str | None = None) -> str:
    if right is None:
        right = left
    return f'{left}{val}{right}'


def opcodes_parse() -> tuple[list[str], dict[str, OpcodeToml]]:
    opcodes_main_contents = tomllib.load(OPCODES_MAIN_TOML.open("rb"))
    opcodes_main = MainToml.model_validate(opcodes_main_contents)
    # print(opcodes_main)

    order: list[str] = []
    groups: dict[str, OpcodeToml] = {}
    for opcode_subpath in opcodes_main.paths:
        order.append(opcode_subpath.stem)

        opcode_path = OPCODES_MAIN_TOML.parent / opcode_subpath
        # print(opcode_path)
        extension_contents = tomllib.load(opcode_path.open("rb"))
        # print(extension_contents)
        extension = OpcodeToml.model_validate(extension_contents)
        # for x, y in extension.opcodes.items():
        #     print(x, y)
        # print()

        groups[opcode_subpath.stem] = extension

    return order, groups


def opcodes_generate_enum(
    order: list[str],
    groups: dict[str, OpcodeToml],
) -> None:
    out_path = GENERATED_PATH / "enum_opcode.rs"
    with out_path.open("w") as f:
        f.write(FILE_HEADER)
        f.write(
            """\
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
pub enum Opcode {
    ALL_INVALID,
"""
        )
        for prefix in order:
            extension_group = groups[prefix]
            for category, opcode_info_list in extension_group.opcodes.items():
                for info in opcode_info_list:
                    if info.removed:
                        continue

                    cfg_feature = info.cfg_feature()
                    if cfg_feature is not None:
                        f.write(f"    {cfg_feature}\n")
                    f.write(f"    {prefix}_{info.name_as_identifier()},\n")
        f.write(
            """\
}
"""
        )


def opcodes_generate_array(
    order: list[str],
    groups: dict[str, OpcodeToml],
) -> None:
    out_path = GENERATED_PATH / "array_opcodes.rs"
    with out_path.open("w") as f:
        f.write(FILE_HEADER)
        f.write(
            """\
use crate::access_type::AccessType;
use crate::instr::InstrType;
#[cfg(feature = "R5900EE")]
use crate::instr_suffixes::InstrSuffix;
#[cfg(any(
    feature = "RSP",
    feature = "R3000GTE",
    feature = "R4000ALLEGREX",
    feature = "R5900EE",
))]
use crate::isa::IsaExtension;
use crate::isa::IsaVersion;
use crate::opcodes::{Opcode, OpcodeCategory, OpcodeDescriptor, OPCODE_COUNT};
use crate::operands::Operand;

pub static OPCODES: [OpcodeDescriptor; OPCODE_COUNT] = {
    let mut table = [OpcodeDescriptor::default(); OPCODE_COUNT];
"""
        )

        INVALID.opcodes_emit_array_entry(f, "ALL", "CORE_NORMAL")

        for prefix in order:
            extension_group = groups[prefix]
            for category, opcode_info_list in extension_group.opcodes.items():
                for info in opcode_info_list:
                    info.opcodes_emit_array_entry(f, prefix, category)
        f.write(
            """\
    table
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_descriptor_valid() {
        for x in OPCODES {
            x.check_valid_entry();
        }
    }
}
"""
        )


def opcodes_process(
    order: list[str],
    groups: dict[str, OpcodeToml],
) -> None:
    opcodes_generate_enum(order, groups)
    opcodes_generate_array(order, groups)


order, groups = opcodes_parse()
opcodes_process(order, groups)
