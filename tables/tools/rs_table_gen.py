# SPDX-FileCopyrightText: © 2026 Decompollaborate
# SPDX-License-Identifier: MIT

from pathlib import Path
import tomllib
from typing import Self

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


class OpcodeToml(BaseModel):
    model_config = ConfigDict(extra='forbid')

    extension: str
    opcodes: dict[str, list[OpcodeInfo]]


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


def opcodes_process(
    order: list[str],
    groups: dict[str, OpcodeToml],
) -> None:
    opcodes_generate_enum(order, groups)


order, groups = opcodes_parse()
opcodes_process(order, groups)
