# SPDX-FileCopyrightText: © 2026 Decompollaborate
# SPDX-License-Identifier: MIT

# /// script
# requires-python = ">=3.12"
# dependencies = [
#     "pydantic>=2,<3",
# ]
# ///

from __future__ import annotations

import shutil
import subprocess
import tomllib
from collections.abc import Callable, Generator
from pathlib import Path
from typing import Any, Self

from pydantic import BaseModel, ConfigDict, model_validator

GENERATED_PATH = Path("src/rabbitizer/src/generated/")
TABLES_PATH = Path("tables/tables/")
DATA_TOML_PATH = TABLES_PATH / "data.toml"

FILE_HEADER = """\
/* SPDX-FileCopyrightText: © 2022-2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

"""

PYO3_INCLUDE = """\
#[cfg(feature = "pyo3")]
use pyo3::prelude::*;
"""

ENUM_DERIVE = "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]"


class OpcodeRedirects(BaseModel):
    model_config = ConfigDict(extra="forbid")

    case_bits: str
    extension: str
    category: str


class CategoryMetadataExtra(BaseModel):
    model_config = ConfigDict(extra="forbid")

    handwritten_category: bool = False


class CategoryMetadata(BaseModel):
    model_config = ConfigDict(extra="forbid")

    category: str
    opcode_category: str
    mask: str
    extra_masks: list[str] = []
    trailing_bits: int
    redirects: list[OpcodeRedirects]

    extra_fields: CategoryMetadataExtra = CategoryMetadataExtra()

    def emit_enum_entry(self, isa_extension: str | None) -> str:
        cfg = cfg_feature(
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )
        return cfg_expr(f"{self.opcode_category},", cfg, "    ")

    def emit_array_entry(self, isa_extension: str | None) -> str:
        extra_fields_dict = self.extra_fields.model_dump(exclude_unset=True)

        extra_fields = ""
        for field_key, field_value in extra_fields_dict.items():
            field_value = rustify_value(field_key, field_value)
            extra_fields += f"            {field_key}: {field_value},\n"

        out = f"""OpcodeCategoryDescriptor {{
            {extra_fields}\
            ..OpcodeCategoryDescriptor::new(
                OpcodeCategory::{self.opcode_category},
                "{self.opcode_category}",
                EncodedFieldMask::{self.mask},
                0x{self.trailing_bits:X},
            )
        }}
"""
        return emit_array_entry(
            "OpcodeCategory",
            self.opcode_category,
            out,
            None,
            isa_extension,
            None,
        )

    def emit_extension_decoder_method(
        self,
        extension: str,
        category: str,
        opcodes: list[OpcodeInfo],
    ) -> str:
        extra_masks = ""
        for extra_mask in self.extra_masks:
            extra_masks += f"mandatory_bits = mandatory_bits.union(EncodedFieldMask::{extra_mask}.mask_value(word));\n"

        match_body = ""

        has_pseudos = False
        has_fallback_case = False
        has_opcodes = bool(len(opcodes))
        has_redirections = bool(len(self.redirects))
        has_extension_gate = False
        is_base_isa = False
        has_mips_i = False
        for info in opcodes:
            if info.extension_gate is not None:
                has_extension_gate = True

            if info.is_pseudo:
                has_pseudos = True
                continue

            if info.case_bits == "_":
                has_fallback_case = True

            if info.isa_version is not None:
                is_base_isa = True
            if info.isa_version == "MIPS_I":
                has_mips_i = True

            entry = info.emit_decoder_case_entry(extension)
            match_body += entry

        match_body += "\n"

        for redi in self.redirects:
            if redi.case_bits == "_":
                has_fallback_case = True

            entry = f"""\
                {redi.case_bits} => {{
                return Self::decode_isa_extension_{redi.extension}_{redi.category}(
                    word,
                    mandatory_bits,
                    flags,
                    isa_version,
                )
            }}
"""
            match_body += entry

        if not has_fallback_case:
            match_body += """\
            _ => Opcode::ALL_INVALID,
"""

        maybe_unused_args = ""
        if has_redirections or has_pseudos:
            maybe_unused_args += """        flags: &DecodingFlags,\n"""
        else:
            maybe_unused_args += """        _flags: &DecodingFlags,\n"""
        avoid_unused_warning = ""
        if has_redirections or has_pseudos or is_base_isa:
            maybe_unused_args += """        isa_version: IsaVersion,\n"""
            if not has_mips_i and extension == "core":
                avoid_unused_warning = (
                    "        let _avoid_unused_warning = isa_version;\n"
                )
        else:
            maybe_unused_args += """        _isa_version: IsaVersion,\n"""

        let_gated_behind = ""
        opcode_fixup = ""
        opcode_object = ""
        let_opcode_match = ""
        unused_opcode_category = "_"

        if has_opcodes or not has_fallback_case:
            if has_pseudos:
                opcode_fixup = f"\n        let opcode = Self::fixups_decode_isa_extension_{extension}_{category}(word, opcode, flags, isa_version);\n"

            if has_extension_gate:
                gated_behind = "gated_behind"
                let_gated_behind = """\
        #[allow(unused_mut)]
        let mut gated_behind = None;
"""
            else:
                gated_behind = "gated_behind: None"

            unused_opcode_category = ""
            let_opcode_match = "let opcode = "
            opcode_object = f"""
        Self {{
            opcode,
            opcode_category,
            mandatory_bits,
            {gated_behind},
        }}
"""
            # HACK
            if extension == "r5900ee" and category == "special":
                opcode_object += "        .fixups_decode_isa_extension_r5900ee_special(word, flags, isa_version)"

        out = f"""\
    #[must_use]
    pub(crate) const fn decode_isa_extension_{extension}_{category}(
        word: u32,
        mut mandatory_bits: EncodedFieldMask,
{maybe_unused_args}
    ) -> Self {{
        let mask = EncodedFieldMask::{self.mask};
        let {unused_opcode_category}opcode_category = OpcodeCategory::{self.opcode_category};
{avoid_unused_warning}\
{let_gated_behind}\
        mandatory_bits = mandatory_bits.union(mask.mask_value(word));
{extra_masks}

        {let_opcode_match}match mask.get_shifted(word) {{
{match_body}
        }};
{opcode_fixup}
{opcode_object}
    }}
"""
        return out


class OpcodeInfoExtra(BaseModel):
    model_config = ConfigDict(extra="forbid")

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
    model_config = ConfigDict(extra="forbid")

    removed: bool = False
    name: str
    identifier_name: str | None = None
    human_name: str | None = None
    case_bits: str
    isa_version: str | None = None
    extension_gate: str | None = None
    is_pseudo: bool = False
    is_invalid: bool = False
    operands: list[str] | None = None

    extra_fields: OpcodeInfoExtra = OpcodeInfoExtra()

    @model_validator(mode="after")
    def check_operands(self) -> Self:
        if self.operands is None and (not self.removed and not self.is_invalid):
            raise ValueError("Missing operands list")
        if self.operands is not None:
            for operand in self.operands:
                if operand == "":
                    raise ValueError(
                        f"Opcode '{self.name}' has empty string on operand list"
                    )

        return self

    @model_validator(mode="after")
    def validate_removed(self) -> Self:
        # Removed must has pretty much nothing
        if self.removed:
            raw = self.model_dump(exclude_unset=True)
            if self.identifier_name is not None:
                raise ValueError("Invalid field 'identifier_name' for removed Opcode")
            if self.human_name is not None:
                raise ValueError("Invalid field 'human_name' for removed Opcode")
            if self.isa_version is not None:
                raise ValueError("Invalid field 'isa_version' for removed Opcode")
            if "is_pseudo" in raw:
                raise ValueError("Invalid field 'is_pseudo' for removed Opcode")
            if "is_invalid" in raw:
                raise ValueError("Invalid field 'is_invalid' for removed Opcode")
            if self.operands is not None:
                raise ValueError("Invalid field 'operands' for removed Opcode")
            if "extra_fields" in raw:
                raise ValueError("Invalid field 'extra_fields' for removed Opcode")

        return self

    def name_as_identifier(self) -> str:
        if self.identifier_name is not None:
            return self.identifier_name
        return self.name.replace(".", "_")

    def emit_enum_entry(self, extension: str, isa_extension: str | None) -> str:
        if self.removed:
            return ""
        cfg = cfg_feature(
            isa_version=self.isa_version,
            isa_extension=isa_extension,
            extension_gate=self.extension_gate,
        )
        return cfg_expr(f"{extension}_{self.name_as_identifier()},", cfg, "    ")

    def emit_array_entry(
        self,
        prefix: str,
        isa_extension: str | None,
        category: str,
    ) -> str:
        if self.removed:
            return ""

        template = """OpcodeDescriptor {{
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
"""

        name_identifier = self.name_as_identifier()

        if self.operands is not None:
            operand_list = ", ".join(f"Operand::{x}" for x in self.operands)
            operands = f"operands: Operand::arr{len(self.operands)}({operand_list}),"
        else:
            operands = ""

        extra_fields_dict = self.extra_fields.model_dump(exclude_unset=True)
        extra_fields = ""
        for field_key, field_value in extra_fields_dict.items():
            field_value = rustify_value(field_key, field_value)
            extra_fields += f"            {field_key}: {field_value},\n"
        if self.is_pseudo:
            extra_fields += "            is_pseudo: true,\n"
        if self.is_invalid:
            extra_fields += "            is_invalid: true,\n"

        if self.is_invalid:
            opcode_category = category.upper()
        else:
            # HACK
            category_aux = (
                category.upper()
                .replace("COP1_FPU_S", "COP1_FPUS")
                .replace("COP1_FPU_L", "COP1_FPUL")
                .replace("COP1_FPU_W", "COP1_FPUW")
                .replace("COP1_FPU_D", "COP1_FPUD")
            )
            opcode_category = f"{prefix.upper()}_{category_aux}"
        case_bits = self.case_bits

        if isa_extension is not None:
            isa_version_expr = "IsaVersion::EXTENSION"
            isa_extension_expr = f"Some(IsaExtension::{isa_extension})"
        else:
            isa_version_expr = f"IsaVersion::{self.isa_version}"
            isa_extension_expr = "None"

        out = template.format(
            prefix=prefix,
            operands=operands,
            extra_fields=extra_fields,
            name_identifier=name_identifier,
            opcode_category=opcode_category,
            case_bits=case_bits,
            name=self.name,
            isa_version=isa_version_expr,
            isa_extension=isa_extension_expr,
        )
        return emit_array_entry(
            "Opcode",
            f"{prefix}_{name_identifier}",
            out,
            self.isa_version,
            isa_extension,
            self.extension_gate,
        )

    def emit_decoder_case_entry(self, extension: str) -> str:
        if self.removed:
            return f"            {self.case_bits} => Opcode::ALL_INVALID,\n"

        name_identifier = self.name_as_identifier()
        if self.isa_version is not None:
            isa_check = (
                f"if isa_version as u32 >= IsaVersion::{self.isa_version} as u32 "
            )
        else:
            isa_check = ""

        opcode_identifier = f"Opcode::{extension}_{name_identifier}"
        if self.extension_gate is not None:
            case_body = f"""{{
                gated_behind = Some(OpcodeValidityGate::{self.extension_gate});
                {opcode_identifier}
            }}\
"""
        else:
            case_body = f"{opcode_identifier},"

        cfg = cfg_feature(
            isa_version=self.isa_version,
            isa_extension=None,
            extension_gate=self.extension_gate,
        )
        out = f"{self.case_bits} {isa_check}=> {case_body}"
        return cfg_expr(out, cfg, "            ")

    def emit_valued_opcode_enum_entry(
        self,
        extension: str,
        isa_extension: str | None,
        all_operands: Operands,
    ) -> str:
        if self.removed:
            return ""

        operands_body = ""
        if self.operands is not None:
            for operand_name in self.operands:
                operand = all_operands.get_by_name(operand_name)

                if len(operand.value_types) == 1:
                    op_type = operand.value_types[0].typ
                else:
                    op_type = "(" + ", ".join(x.typ for x in operand.value_types) + ")"
                operands_body += f"{operand_name}: {op_type}, "

        cfg = cfg_feature(
            isa_version=self.isa_version,
            isa_extension=isa_extension,
            extension_gate=self.extension_gate,
        )

        return cfg_expr(
            f"{extension}_{self.name_as_identifier()} {{ {operands_body} }},",
            cfg,
            "    ",
        )

    def emit_valued_opcode_new_match_entry(
        self,
        extension: str,
        isa_extension: str | None,
        all_operands: Operands,
    ) -> str:
        if self.removed:
            return ""

        identifier = f"{extension}_{self.name_as_identifier()}"

        conv_expr_prev = ""

        operands_body = ""
        if self.operands is not None:
            for operand_name in self.operands:
                operand = all_operands.get_by_name(operand_name)
                conv_expr_prev += operand.conv_expr_prev or ""

                if len(operand.value_types) == 1:
                    op_type = operand.value_types[0].conv_expr
                else:
                    op_type = (
                        "(" + ", ".join(x.conv_expr for x in operand.value_types) + ")"
                    )
                operands_body += f"{operand_name}: {op_type}, "

        out = f"Opcode::{identifier} => {{ {conv_expr_prev} Self::{identifier} {{ {operands_body} }} }},"

        cfg = cfg_feature(
            isa_version=self.isa_version,
            isa_extension=isa_extension,
            extension_gate=self.extension_gate,
        )
        return cfg_expr(out, cfg, "            ")

    def emit_valued_opcode_conversion_match_entry(
        self,
        extension: str,
        isa_extension: str | None,
    ) -> str:
        if self.removed:
            return ""

        identifier = f"{extension}_{self.name_as_identifier()}"
        out = f"ValuedOpcode::{identifier}{{..}} => Self::{identifier},"

        cfg = cfg_feature(
            isa_version=self.isa_version,
            isa_extension=isa_extension,
            extension_gate=self.extension_gate,
        )
        return cfg_expr(out, cfg, "            ")


class OpcodeToml(BaseModel):
    model_config = ConfigDict(extra="forbid")

    extension: str
    isa_extension: str | None = None
    categories: list[str]
    metadata: dict[str, CategoryMetadata]
    opcodes: dict[str, list[OpcodeInfo]]

    @staticmethod
    def parse_from_file(extension: str) -> OpcodeToml:
        p = TABLES_PATH / f"opcodes/{extension}.toml"
        with p.open("rb") as f:
            data_contents = tomllib.load(f)

        out = OpcodeToml.model_validate(data_contents)
        for cat in out.categories:
            # An extension may not have opcodes for a given category when it is
            # only used for redirections.
            if cat not in out.opcodes:
                out.opcodes[cat] = []
        return out

    def iter(self) -> Generator[tuple[str, CategoryMetadata, list[OpcodeInfo]]]:
        for cat in self.categories:
            metadata = self.metadata[cat]
            opcodes = self.opcodes[cat]
            yield (cat, metadata, opcodes)

    def get_metadata(self, category: str) -> CategoryMetadata:
        for cat, metadata in self.metadata.items():
            if cat == category:
                return metadata
        raise ValueError(f"Category '{category}' not found")


class Opcodes(BaseModel):
    model_config = ConfigDict(extra="forbid")

    extensions: list[str]
    by_extension: dict[str, OpcodeToml]

    @staticmethod
    def parse_from_file(extensions: list[str]) -> Opcodes:
        by_extension: dict[str, OpcodeToml] = {}

        for extension in extensions:
            by_extension[extension] = OpcodeToml.parse_from_file(extension)

        return Opcodes(extensions=extensions, by_extension=by_extension)

    def iter(self) -> Generator[tuple[str, OpcodeToml]]:
        for extension in self.extensions:
            extension_opcodes = self.by_extension[extension]
            yield (extension, extension_opcodes)

    def iter_opcodes(
        self,
    ) -> Generator[tuple[OpcodeInfo, tuple[CategoryMetadata, str, str, str | None]]]:
        extension, extension_opcodes = next(self.iter())
        category, metadata, opcodes = next(extension_opcodes.iter())
        yield OPCODE_INVALID, (metadata, "ALL", "CORE_NORMAL", None)

        for extension, extension_opcodes in self.iter():
            for category, metadata, opcodes in extension_opcodes.iter():
                for opcode in opcodes:
                    yield (
                        opcode,
                        (
                            metadata,
                            extension,
                            category,
                            extension_opcodes.isa_extension,
                        ),
                    )

    def iter_metadata(self) -> Generator[tuple[CategoryMetadata, str | None]]:
        for extension, extension_opcodes in self.iter():
            for category, metadata, opcodes in extension_opcodes.iter():
                yield metadata, extension_opcodes.isa_extension

    def process(
        self,
        isas: tuple[list[str], list[str]],
        all_operands: Operands,
    ) -> None:
        print("Opcode generation")
        print()

        print("Generating Opcode enum")
        self._generate_enum(isas)
        print("Generating Opcode arrays")
        self._generate_array()
        print("Generating Opcode decoders")
        self._generate_decoders()
        print("Generating OpcodeCategory enum and arrays")
        self._categories_generate_all(isas)
        print("Generating ValuedOpcode")
        self._generate_valued_opcodes(all_operands)

        print()
        print("Opcode generation: Done")
        print()

    def _generate_enum(
        self,
        isas: tuple[list[str], list[str]],
    ) -> None:
        out_path = GENERATED_PATH / "enum_opcode.rs"

        def enum_entry(
            opcode: OpcodeInfo,
            info: tuple[CategoryMetadata, str, str, str | None],
        ) -> str:
            _metadata, extension, _category, isa_extension = info
            return opcode.emit_enum_entry(extension, isa_extension)

        def count_entry(
            opcode: OpcodeInfo,
            info: tuple[CategoryMetadata, str, str, str | None],
        ) -> tuple[str | None, int]:
            _metadata, _extension, _category, isa_extension = info
            if opcode.removed:
                return None, 0
            if opcode.extension_gate is not None:
                return opcode.extension_gate, 1
            if isa_extension is not None:
                return isa_extension, 1
            return opcode.isa_version, 1

        full = emit_enum_type_and_impl(
            "Opcode",
            isas,
            self.iter_opcodes(),
            enum_entry,
            count_entry,
        )

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(full)

    def _generate_array(self) -> None:
        out_path = GENERATED_PATH / "array_opcodes.rs"

        array_body = ""
        for opcode, (
            _metadata,
            extension,
            category,
            isa_extension,
        ) in self.iter_opcodes():
            array_body += opcode.emit_array_entry(
                extension,
                isa_extension,
                category,
            )
        array_full = emit_array(
            "OPCODES",
            "OpcodeDescriptor",
            "Opcode",
            array_body,
        )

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
use crate::opcodes::{Opcode, OpcodeCategory, OpcodeDescriptor};
use crate::operands::Operand;

"""
            )

            f.write(array_full)
            f.write("\n")

            f.write(
                """\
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

    def _generate_decoders(self) -> None:
        for extension, extension_opcodes in self.iter():
            out_path = GENERATED_PATH / f"code_decode_isa_extension_{extension}.rs"

            extension_gate = next(
                (
                    op.extension_gate
                    for opcodes in extension_opcodes.opcodes.values()
                    for op in opcodes
                    if op.extension_gate is not None
                ),
                None,
            )
            gate_include = ""
            if extension_gate is not None:
                gate_include = f"""\
#[cfg(feature = "{extension_gate}")]
use crate::opcodes::OpcodeValidityGate;
"""
            impl_block = ""

            for category, metadata, opcodes in extension_opcodes.iter():
                impl_block += metadata.emit_extension_decoder_method(
                    extension,
                    category,
                    opcodes,
                )

            with out_path.open("w") as f:
                f.write(FILE_HEADER)
                f.write(
                    f"""\
use crate::encoded_field_mask::EncodedFieldMask;
use crate::isa::IsaVersion;
use crate::opcodes::{{DecodingFlags, Opcode, OpcodeCategory, OpcodeDecoder}};
{gate_include}\

"""
                )

                f.write(
                    f"""\
impl OpcodeDecoder {{
{impl_block}\
}}
"""
                )

    def _categories_generate_all(
        self,
        isas: tuple[list[str], list[str]],
    ) -> None:
        out_path = GENERATED_PATH / "enum_opcode_category.rs"

        enum_full = self._emit_categories_generate_enum(isas)
        array_full = self._emit_categories_generate_array()

        mod_tests = """\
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
"""
        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(
                """\
use crate::encoded_field_mask::EncodedFieldMask;
use crate::opcodes::OpcodeCategoryDescriptor;

"""
            )

            f.write(enum_full)
            f.write("\n")
            f.write(array_full)
            f.write(mod_tests)

    def _emit_categories_generate_enum(
        self,
        isas: tuple[list[str], list[str]],
    ) -> str:
        def enum_entry(metadata: CategoryMetadata, isa_extension: str | None) -> str:
            return metadata.emit_enum_entry(isa_extension)

        def count_entry(
            metadata: CategoryMetadata,
            isa_extension: str | None,
        ) -> tuple[str | None, int]:
            if isa_extension is not None:
                return isa_extension, 1
            return None, 1

        return emit_enum_type_and_impl(
            "OpcodeCategory",
            isas,
            self.iter_metadata(),
            enum_entry,
            count_entry,
        )

    def _emit_categories_generate_array(self) -> str:
        array_body = ""
        for metadata, isa_extension in self.iter_metadata():
            array_body += metadata.emit_array_entry(isa_extension)

        return emit_array(
            "OPCODE_CATEGORIES",
            "OpcodeCategoryDescriptor",
            "OpcodeCategory",
            array_body,
        )

    def _generate_valued_opcodes(self, all_operands: Operands) -> None:
        out_path = GENERATED_PATH / "enum_valued_opcode.rs"

        enum_body = ""
        match_new_body = ""
        match_body = ""
        for opcode, (
            metadata,
            extension,
            category,
            isa_extension,
        ) in self.iter_opcodes():
            enum_body += opcode.emit_valued_opcode_enum_entry(
                extension,
                isa_extension,
                all_operands,
            )
            match_new_body += opcode.emit_valued_opcode_new_match_entry(
                extension,
                isa_extension,
                all_operands,
            )
            match_body += opcode.emit_valued_opcode_conversion_match_entry(
                extension,
                isa_extension,
            )

        enum_full = emit_enum_type("ValuedOpcode", enum_body, non_snake_case=True)

        impl_block = f"""\
impl ValuedOpcode {{
    pub(crate) fn new(instr: &Instruction) -> Self {{
        let field = instr.field();
        let opcode = instr.opcode();

        match opcode {{
{match_new_body}\
        }}
    }}
}}

impl Opcode {{
    #[must_use]
    pub const fn from_valued_opcode(value: ValuedOpcode) -> Self {{
        match value {{
{match_body}\
        }}
    }}
}}
"""

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(
                """\
use core::num::NonZeroU16;

use address_space::{Vram, VramOffset};
#[cfg(feature = "R4000ALLEGREX")]
use ordered_float::OrderedFloat;

use crate::instr::Instruction;
use crate::opcodes::Opcode;
use crate::registers::*;
use crate::registers_meta::Register;
#[cfg(feature = "R5900EE")]
use crate::utils;

"""
            )
            f.write(enum_full)
            f.write("\n")
            f.write(impl_block)


class OperandValueType(BaseModel):
    model_config = ConfigDict(extra="forbid")

    typ: str
    conv_expr: str


class OperandInfo(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    masks: list[str]
    value_types: list[OperandValueType]
    conv_expr_prev: str | None = None
    composed: bool = False

    @model_validator(mode="after")
    def check_value_types(self) -> Self:
        for t in self.value_types:
            if t == "":
                raise ValueError(
                    f"Operand '{self.name}' has empty string on operand list"
                )
        return self

    def identifier_name(self, extension: str) -> str:
        return f"{extension}_{self.name}"

    def union_masks(self) -> str:
        if len(self.masks) <= 0:
            return "EncodedFieldMask::empty()"

        first, *rest = self.masks

        mask = f"EncodedFieldMask::{first}"
        for m in rest:
            mask += f".union(EncodedFieldMask::{m})"

        return mask

    def emit_enum_entry(self, extension: str, isa_extension: str | None) -> str:
        cfg = cfg_feature(
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )
        return cfg_expr(f"{self.identifier_name(extension)},", cfg, "    ")

    def emit_array_entry(self, extension: str, isa_extension: str | None) -> str:
        mask = self.union_masks()

        identifier = self.identifier_name(extension)
        out = f"OperandDescriptor::new({wrap(identifier, '"')}, {mask})"
        return emit_array_entry(
            "Operand",
            identifier,
            out,
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )

    def emit_display_match_entry(
        self,
        extension: str,
        isa_extension: str | None,
    ) -> str:
        identifier = self.identifier_name(extension)
        out = f"            Operand::{identifier} => OperandDisplay::display_{identifier}(self, f),"

        cfg = cfg_feature(
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )
        return cfg_expr(out, cfg, "            ")

    def emit_valued_operand_enum_entry(
        self,
        extension: str,
        isa_extension: str | None,
    ) -> str:
        value_types = ", ".join(x.typ for x in self.value_types)
        identifier = self.identifier_name(extension)

        cfg = cfg_feature(
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )
        return cfg_expr(f"{identifier}({value_types}),", cfg, "    ")

    def emit_valued_operand_new_match_entry(
        self,
        extension: str,
        isa_extension: str | None,
    ) -> str:
        identifier = self.identifier_name(extension)

        block = ""
        if self.conv_expr_prev is not None:
            block += self.conv_expr_prev
        args = ", ".join(x.conv_expr for x in self.value_types)
        block += f" Self::{identifier}({args})"
        out = f"Operand::{identifier} => {{ {block} }},"

        cfg = cfg_feature(
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )
        return cfg_expr(out, cfg, "            ")

    def emit_valued_operand_conversion_match_entry(
        self,
        extension: str,
        isa_extension: str | None,
    ) -> str:
        identifier = self.identifier_name(extension)
        out = f"ValuedOperand::{identifier}(..) => Self::{identifier},"

        cfg = cfg_feature(
            isa_version=None,
            isa_extension=isa_extension,
            extension_gate=None,
        )
        return cfg_expr(out, cfg, "            ")


class OperandToml(BaseModel):
    model_config = ConfigDict(extra="forbid")

    extension: str
    isa_extension: str | None = None
    operands: list[OperandInfo]

    @staticmethod
    def parse_from_file(extension: str) -> OperandToml:
        p = TABLES_PATH / f"operands/{extension}.toml"
        with p.open("rb") as f:
            data_contents = tomllib.load(f)

        out = OperandToml.model_validate(data_contents)

        return out


class Operands(BaseModel):
    model_config = ConfigDict(extra="forbid")

    extensions: list[str]
    by_extension: dict[str, OperandToml]

    @staticmethod
    def parse_from_file(extensions: list[str]) -> Operands:
        by_extension: dict[str, OperandToml] = {}

        for extension in extensions:
            by_extension[extension] = OperandToml.parse_from_file(extension)

        return Operands(extensions=extensions, by_extension=by_extension)

    def iter(self) -> Generator[tuple[str, OperandToml]]:
        for extension in self.extensions:
            operands = self.by_extension[extension]
            yield (extension, operands)

    def iter_operands(
        self,
    ) -> Generator[tuple[OperandInfo, tuple[str, str | None]]]:
        yield OPERAND_INVALID, ("ALL", None)

        for extension, operands in self.iter():
            isa_extension = operands.isa_extension
            for operand in operands.operands:
                yield operand, (extension, isa_extension)

    def get_by_name(self, name: str) -> OperandInfo:
        for extension, operands in self.iter():
            for operand in operands.operands:
                if name == operand.identifier_name(operands.extension):
                    return operand

        raise RuntimeError(f"Operand '{name}' not found")

    def process(
        self,
        isas: tuple[list[str], list[str]],
    ) -> None:
        print("Operand generation")
        print()

        print("Generating Opcode enum")
        self._generate_file(isas)

        print()
        print("Operand generation: Done")
        print()

    def _generate_file(
        self,
        isas: tuple[list[str], list[str]],
    ) -> None:
        out_path = GENERATED_PATH / "enum_operand.rs"

        operand_enum = self._emit_operand_enum(isas)
        operand_array = self._emit_operand_array()
        operand_display_method = self._emit_operand_display_method()
        valued_operand_enum = self._emit_valued_operand_enum()
        impl_block = self._emit_impl_block()
        test_block = self._emit_test_block()

        with out_path.open("w") as f:
            f.write(FILE_HEADER)

            f.write(
                """\
use core::{fmt, num::NonZeroU16};

use address_space::{Vram, VramOffset};
#[cfg(feature = "R4000ALLEGREX")]
use ordered_float::OrderedFloat;

use crate::encoded_field_mask::EncodedFieldMask;
use crate::instr::Instruction;
use crate::operands::{OperandDescriptor, OperandDisplay};
use crate::registers::*;
use crate::registers_meta::Register;
use crate::utils;

"""
            )

            f.write(
                f"""\
{operand_enum}
{operand_array}
{operand_display_method}
{valued_operand_enum}
{impl_block}
{test_block}\
"""
            )

    def _emit_operand_enum(
        self,
        isas: tuple[list[str], list[str]],
    ) -> str:
        def enum_entry(operand: OperandInfo, info: tuple[str, str | None]) -> str:
            extension, isa_extension = info
            return operand.emit_enum_entry(extension, isa_extension)

        def count_entry(
            operand: OperandInfo,
            info: tuple[str, str | None],
        ) -> tuple[str | None, int]:
            _extension, isa_extension = info
            if isa_extension is not None:
                return isa_extension, 1
            return None, 1

        return emit_enum_type_and_impl(
            "Operand",
            isas,
            self.iter_operands(),
            enum_entry,
            count_entry,
        )

    def _emit_operand_array(self) -> str:
        array_body = ""
        for operand, (extension, isa_extension) in self.iter_operands():
            array_body += operand.emit_array_entry(extension, isa_extension)

        return emit_array("OPERANDS", "OperandDescriptor", "Operand", array_body)

    def _emit_operand_display_method(self) -> str:
        match_body = ""
        for operand, (extension, isa_extension) in self.iter_operands():
            match_body += operand.emit_display_match_entry(extension, isa_extension)

        out = f"""\
impl<T> OperandDisplay<'_, '_, T>
where
    T: fmt::Display,
{{
    pub(crate) fn display_this_operand(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {{
        match self.operand() {{
{match_body}\
        }}
    }}
}}
"""
        return out

    def _emit_valued_operand_enum(self) -> str:
        enum_body = ""

        for operand, (extension, isa_extension) in self.iter_operands():
            enum_body += operand.emit_valued_operand_enum_entry(
                extension,
                isa_extension,
            )
        return emit_enum_type("ValuedOperand", enum_body)

    def _emit_impl_block(self) -> str:
        match_new_body = ""
        match_body = ""

        for operand, (extension, isa_extension) in self.iter_operands():
            match_new_body += operand.emit_valued_operand_new_match_entry(
                extension,
                isa_extension,
            )
            match_body += operand.emit_valued_operand_conversion_match_entry(
                extension,
                isa_extension,
            )

        out = f"""\
impl ValuedOperand {{
    #[must_use]
    pub(crate) fn new(operand: Operand, instr: &Instruction) -> Self {{
        let field = instr.field();

        match operand {{
{match_new_body}\
        }}
    }}
}}

impl Operand {{
    #[must_use]
    pub const fn from_valued_operand(value: ValuedOperand) -> Self {{
        match value {{
{match_body}\
        }}
    }}
}}
"""
        return out

    def _emit_test_block(self) -> str:
        return """\
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_descriptor_valid() {
        for x in OPERANDS {
            x.check_valid_entry();
        }
    }
}
"""


class RegisterInfoExtra(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str | None = None
    name_numeric: str | None = None
    name_o32: str | None = None
    name_o64: str | None = None
    name_n32: str | None = None
    name_n64: str | None = None
    name_eabi32: str | None = None
    name_eabi64: str | None = None

    is_clobbered_by_func_call: bool = False
    is_reserved: bool = False
    is_kernel: bool = False
    is_zero: bool = False
    is_assembler_temp: bool = False
    holds_return_value: bool = False
    holds_return_address: bool = False
    is_stack_pointer: bool = False
    is_global_pointer: bool = False
    is_saved: bool = False
    is_temp: bool = False
    is_arg: bool = False
    either_arg_or_temp: bool = False


class RegisterInfo(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    value: int
    dollar: bool = True
    extra_fields: RegisterInfoExtra = RegisterInfoExtra()

    def identifier_name(self) -> str:
        if self.name[0] in "0123456789":
            return f"r{self.name}"
        return self.name

    def dollar_name(self) -> str:
        if self.dollar:
            return f"${self.name}"
        return self.name


class RegisterToml(BaseModel):
    model_config = ConfigDict(extra="forbid")

    enum_name: str
    float: bool = False
    offset: int | None = None
    registers: list[RegisterInfo]

    @staticmethod
    def parse_from_file(typ: str) -> RegisterToml:
        p = TABLES_PATH / f"registers/{typ}.toml"
        with p.open("rb") as f:
            data_contents = tomllib.load(f)
        return RegisterToml.model_validate(data_contents)

    def _generate_file(self, group_name: str) -> None:
        out_path = GENERATED_PATH / f"enum_register_{group_name}.rs"

        count = len(self.registers)

        enum_name = self.enum_name
        array_name = group_name.upper()

        def enum_body_mapper(reg_info: RegisterInfo) -> str:
            if self.offset is not None:
                value_str = f"{reg_info.value} - {self.offset}"
            else:
                value_str = reg_info.value

            return f"    {reg_info.identifier_name()} = {value_str},\n"

        enum_body = "".join(map(enum_body_mapper, self.registers))
        enum_full = emit_enum_type(enum_name, enum_body)

        def array_body_mapper(reg_info: RegisterInfo) -> str:
            if reg_info.dollar:
                has_dollar = "true"
            else:
                has_dollar = "false"

            if self.float:
                name_numeric = f'"$f{reg_info.value}"'
            else:
                name_numeric = f'"${reg_info.value}"'

            if self.offset is not None:
                raw_value = f"{reg_info.value} - {self.offset}"
            else:
                raw_value = f"{reg_info.value}"

            extra_fields_dict = reg_info.extra_fields.model_dump(exclude_unset=True)

            extra_fields = ""
            for field_key, field_value in extra_fields_dict.items():
                field_value = rustify_value(field_key, field_value)
                extra_fields += f"        {field_key}: {field_value},\n"

            out = f"""RegisterDescriptor {{ {extra_fields} ..RegisterDescriptor::new("{reg_info.dollar_name()}", {raw_value}, {name_numeric}, {has_dollar}) }} """
            return emit_array_entry(
                enum_name,
                reg_info.identifier_name(),
                out,
                None,
                None,
                None,
            )

        array_body = "".join(map(array_body_mapper, self.registers))
        array_full = emit_array(
            array_name,
            "RegisterDescriptor",
            enum_name,
            array_body,
        )

        def try_from_body_mapper(reg_info: RegisterInfo) -> str:
            out = f"            {reg_info.value} => Ok(Self::{reg_info.identifier_name()}),\n"
            return out

        try_from_body = "".join(map(try_from_body_mapper, self.registers))

        if self.offset is not None:
            offset_value = f" + {self.offset}"
        else:
            offset_value = ""

        impl_block = f"""\
impl {enum_name} {{
    pub const COUNT: usize = {count};

    pub const fn try_from_u32(value: u32) -> Result<Self, IntRegisterConversionError> {{
        match value{offset_value} {{
{try_from_body}
            x => Err(IntRegisterConversionError::new_out_of_range(
                x,
                Self::COUNT as _,
                "{enum_name}",
            )),
        }}
    }}

    #[must_use]
    pub const fn count() -> usize {{
        Self::COUNT
    }}
}}
    """

        traits = f"""\
impl TryFrom<u32> for {enum_name} {{
    type Error = IntRegisterConversionError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {{
        Self::try_from_u32(value)
    }}
}}

impl Default for {enum_name} {{
    fn default() -> Self {{
        Self::default()
    }}
}}

impl Index<{enum_name}> for [RegisterDescriptor] {{
    type Output = RegisterDescriptor;
    fn index(&self, index: {enum_name}) -> &Self::Output {{
        &self[index as usize]
    }}
}}
    """

        tests = f"""\
#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn check_dollar() {{
        for x in &{array_name} {{
            if x.has_dollar {{
                assert!(
                    x.name.starts_with('$'),
                    "Register {{}} is missing dollar sign",
                    x.name
                );
                assert!(
                    x.name_o32.is_none_or(|x| x.starts_with('$')),
                    "Register {{:?}} is missing dollar sign",
                    x.name_o32
                );
                assert!(
                    x.name_o64.is_none_or(|x| x.starts_with('$')),
                    "Register {{:?}} is missing dollar sign",
                    x.name_o64
                );
                assert!(
                    x.name_n32.is_none_or(|x| x.starts_with('$')),
                    "Register {{:?}} is missing dollar sign",
                    x.name_n32
                );
                assert!(
                    x.name_n64.is_none_or(|x| x.starts_with('$')),
                    "Register {{:?}} is missing dollar sign",
                    x.name_n64
                );
                assert!(
                    x.name_eabi32.is_none_or(|x| x.starts_with('$')),
                    "Register {{:?}} is missing dollar sign",
                    x.name_eabi32
                );
                assert!(
                    x.name_eabi64.is_none_or(|x| x.starts_with('$')),
                    "Register {{:?}} is missing dollar sign",
                    x.name_eabi64
                );
            }} else {{
                assert!(
                    !x.name.starts_with('$'),
                    "Register {{}} has dollar sign when it shouldn't",
                    x.name
                );
                assert!(
                    x.name_o32.is_none_or(|x| !x.starts_with('$')),
                    "Register {{:?}} has dollar sign when it shouldn't",
                    x.name_o32
                );
                assert!(
                    x.name_o64.is_none_or(|x| !x.starts_with('$')),
                    "Register {{:?}} has dollar sign when it shouldn't",
                    x.name_o64
                );
                assert!(
                    x.name_n32.is_none_or(|x| !x.starts_with('$')),
                    "Register {{:?}} has dollar sign when it shouldn't",
                    x.name_n32
                );
                assert!(
                    x.name_n64.is_none_or(|x| !x.starts_with('$')),
                    "Register {{:?}} has dollar sign when it shouldn't",
                    x.name_n64
                );
                assert!(
                    x.name_eabi32.is_none_or(|x| !x.starts_with('$')),
                    "Register {{:?}} has dollar sign when it shouldn't",
                    x.name_eabi32
                );
                assert!(
                    x.name_eabi64.is_none_or(|x| !x.starts_with('$')),
                    "Register {{:?}} has dollar sign when it shouldn't",
                    x.name_eabi64
                );
            }}
        }}
    }}
    #[test]
    fn check_descriptor_valid() {{
        for (i, x) in {array_name}.iter().enumerate() {{
            assert!(x.value as usize == i, "Broken register index?");
            x.check_valid_entry();
        }}
    }}
}}
    """

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(
                """\
use crate::register_descriptors::RegisterDescriptor;
use crate::registers_meta::IntRegisterConversionError;
use core::ops::Index;

    """
            )
            f.write(
                f"""\
{enum_full}
{array_full}
{impl_block}
{traits}
{tests}
"""
            )


class Registers(BaseModel):
    model_config = ConfigDict(extra="forbid")

    types: list[str]
    by_type: dict[str, RegisterToml]

    @staticmethod
    def parse_from_file(types: list[str]) -> Registers:
        by_type: dict[str, RegisterToml] = {}

        for typ in types:
            by_type[typ] = RegisterToml.parse_from_file(typ)

        return Registers(types=types, by_type=by_type)

    def process(self) -> None:
        for group_name, registers in self.by_type.items():
            registers._generate_file(group_name)


class AccessTypeExtra(BaseModel):
    model_config = ConfigDict(extra="forbid")

    min_size: int
    min_alignment: int | None = None
    is_unaligned: bool = False


class AccessType(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    isa_version: str | None = None
    isa_extension: str | None = None
    extra_fields: AccessTypeExtra


class InstrSuffix(BaseModel):
    model_config = ConfigDict(extra="forbid")

    prefix: str
    name: str
    isa_extension: str


class DataTableRaw(BaseModel):
    model_config = ConfigDict(extra="forbid")

    abis: list[str]
    isa_versions: list[str]
    isa_extensions: list[str]
    access_types: list[AccessType]
    instr_suffixes: list[InstrSuffix]
    register_types: list[str]

    @staticmethod
    def parse_from_file() -> DataTableRaw:
        with DATA_TOML_PATH.open("rb") as f:
            data_contents = tomllib.load(f)
        out = DataTableRaw.model_validate(data_contents)

        return out


class DataTable(BaseModel):
    model_config = ConfigDict(extra="forbid")

    abis: list[str]
    isa_versions: list[str]
    isa_extensions: list[str]
    access_types: list[AccessType]
    instr_suffixes: list[InstrSuffix]
    opcodes: Opcodes
    operands: Operands
    registers: Registers

    @staticmethod
    def parse_from_file() -> DataTable:
        raw = DataTableRaw.parse_from_file()
        raw_dict = raw.model_dump(exclude_unset=True)
        del raw_dict["register_types"]

        # `core` is special. It isn't a real extension, just the way we refer
        # to the built-in instructions.
        extensions = ["core", *(x.lower() for x in raw.isa_extensions)]

        opcodes = Opcodes.parse_from_file(extensions)
        operands = Operands.parse_from_file(extensions)
        registers = Registers.parse_from_file(raw.register_types)
        raw_dict = {
            **raw_dict,
            "opcodes": opcodes.model_dump(exclude_unset=True),
            "operands": operands.model_dump(exclude_unset=True),
            "registers": registers.model_dump(exclude_unset=True),
        }

        out = DataTable.model_validate(raw_dict)

        return out

    def process(self) -> None:
        shutil.rmtree(GENERATED_PATH)
        GENERATED_PATH.mkdir(parents=True, exist_ok=True)

        isas = (self.isa_versions, self.isa_extensions)

        self._write_file_abis()
        self._write_file_isa_version()
        self._write_file_isa_extension()
        self._write_file_access_type(isas)
        self._write_file_instr_suffix(isas)
        self.opcodes.process(isas, self.operands)
        self.operands.process(isas)
        self.registers.process()

    def _write_file_abis(self) -> None:
        out_path = GENERATED_PATH / "enum_abi.rs"

        enum_body = "".join(f"    {x},\n" for x in self.abis)
        enum_full = emit_enum_type("Abi", enum_body, pyo3=True)

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(PYO3_INCLUDE)
            f.write(enum_full)

    def _write_file_isa_version(self) -> None:
        out_path = GENERATED_PATH / "enum_isa_version.rs"

        def enum_body_mapper(isa: str) -> str:
            cfg = cfg_feature(isa_version=isa, isa_extension=None, extension_gate=None)
            return cfg_expr(f"{isa},", cfg, "    ")

        enum_body = "".join(map(enum_body_mapper, self.isa_versions))
        enum_body += "    #[doc(hidden)]\n    EXTENSION,"
        enum_full = emit_enum_type("IsaVersion", enum_body, pyo3=True, serde=True)

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(PYO3_INCLUDE)
            f.write(enum_full)

    def _write_file_isa_extension(self) -> None:
        out_path = GENERATED_PATH / "enum_isa_extension.rs"

        def enum_body_mapper(ext: str) -> str:
            cfg = cfg_feature(isa_version=None, isa_extension=ext, extension_gate=None)
            return cfg_expr(f"{ext},", cfg, "    ")

        enum_body = "".join(map(enum_body_mapper, self.isa_extensions))
        enum_full = emit_enum_type("IsaExtension", enum_body, pyo3=True, serde=True)

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(PYO3_INCLUDE)
            f.write(enum_full)

    def _write_file_access_type(
        self,
        isas: tuple[list[str], list[str]],
    ) -> None:
        out_path = GENERATED_PATH / "enum_access_type.rs"

        def enum_entry(acc: AccessType, _: None) -> str:
            cfg = cfg_feature(
                isa_version=acc.isa_version,
                isa_extension=acc.isa_extension,
                extension_gate=None,
            )
            return cfg_expr(f"{acc.name},", cfg, "    ")

        def conut_entry(acc: AccessType, _: None) -> tuple[str | None, int]:
            if acc.isa_extension is not None:
                return acc.isa_extension, 1
            if acc.isa_version is not None:
                return acc.isa_version, 1
            return None, 1

        def array_body_mapper(acc: AccessType) -> str:
            extra_fields_dict = acc.extra_fields.model_dump(exclude_unset=True)

            extra_fields = ""
            for field_key, field_value in extra_fields_dict.items():
                field_value = rustify_value(field_key, field_value)
                extra_fields += f"            {field_key}: {field_value},\n"

            out = f"""AccessTypeDescriptor {{\n{extra_fields}..AccessTypeDescriptor::new("{acc.name}")}}"""
            return emit_array_entry(
                "AccessType",
                acc.name,
                out,
                acc.isa_version,
                acc.isa_extension,
                None,
            )

        enum_full = emit_enum_type_and_impl(
            "AccessType",
            isas,
            ((acc, None) for acc in self.access_types),
            enum_entry,
            conut_entry,
        )

        array_body = "".join(map(array_body_mapper, self.access_types))
        array_full = emit_array(
            "ACCESS_TYPES",
            "AccessTypeDescriptor",
            "AccessType",
            array_body,
        )

        test_mod = """\
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_descriptor_valid() {
        for x in ACCESS_TYPES {
            x.check_valid_entry();
        }
    }
}
"""

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(
                """\
use crate::access_type_descriptor::AccessTypeDescriptor;

"""
            )

            f.write(enum_full)
            f.write("\n")
            f.write(array_full)
            f.write("\n")

            f.write(test_mod)

    def _write_file_instr_suffix(self, isas: tuple[list[str], list[str]]) -> None:
        out_path = GENERATED_PATH / "enum_instr_suffix.rs"

        def enum_entry(acc: InstrSuffix, _: None) -> str:
            cfg = cfg_feature(
                isa_version=None,
                isa_extension=acc.isa_extension,
                extension_gate=None,
            )
            return cfg_expr(f"{acc.prefix}_{acc.name},", cfg, "    ")

        def count_entry(acc: InstrSuffix, _: None) -> tuple[str | None, int]:
            if acc.isa_extension is not None:
                return acc.isa_extension, 1
            return None, 1

        def array_body_mapper(acc: InstrSuffix) -> str:
            out = f"""InstrSuffixDescriptor::new("{acc.name}")"""
            return emit_array_entry(
                "InstrSuffix",
                f"{acc.prefix}_{acc.name}",
                out,
                None,
                acc.isa_extension,
                None,
            )

        def display_body_mapper(acc: InstrSuffix) -> str:
            out = f"InstrSuffix::{acc.prefix}_{acc.name} => InstrSuffixDisplay::display_{acc.prefix}_{acc.name}(self, _f),"

            cfg = cfg_feature(
                isa_version=None,
                isa_extension=acc.isa_extension,
                extension_gate=None,
            )
            return cfg_expr(out, cfg, "            ")

        enum_full = emit_enum_type_and_impl(
            "InstrSuffix",
            isas,
            ((suf, None) for suf in self.instr_suffixes),
            enum_entry,
            count_entry,
        )

        array_body = "".join(map(array_body_mapper, self.instr_suffixes))
        array_full = emit_array(
            "INSTR_SUFFIXES",
            "InstrSuffixDescriptor",
            "InstrSuffix",
            array_body,
            unused_mut=True,
        )

        display_body = "".join(map(display_body_mapper, self.instr_suffixes))

        test_mod = """\
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_descriptor_valid() {
        for x in INSTR_SUFFIXES {
            x.check_valid_entry();
        }
    }
}
"""

        with out_path.open("w") as f:
            f.write(FILE_HEADER)
            f.write(
                """\
use core::fmt;

use crate::instr_suffixes::{InstrSuffixDescriptor, InstrSuffixDisplay};

"""
            )

            f.write(enum_full)
            f.write("\n")

            f.write(array_full)
            f.write("\n")

            f.write(
                f"""\
impl InstrSuffixDisplay<'_, '_> {{
    pub(crate) fn display_this_suffix(
        &self,
        _f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {{
        #[allow(unreachable_code)]
        match self.instr_suffix() {{
{display_body}\
        }}
    }}
}}
"""
            )

            f.write(test_mod)


OPCODE_INVALID = OpcodeInfo(
    name="INVALID",
    case_bits="!0",
    isa_version="MIPS_I",
    is_invalid=True,
)

OPERAND_INVALID = OperandInfo(
    name="EMPTY",
    masks=[],
    value_types=[],
)


def wrap(val: str, left: str, right: str | None = None) -> str:
    if right is None:
        right = left
    return f"{left}{val}{right}"


def rustify_value(field_key: str, field_value: Any) -> str:
    if field_value is True or field_value is False:
        field_value = str(field_value).lower()
    elif field_key == "instr_type":
        field_value = f"InstrType::{field_value}"
    elif field_key == "access_type":
        field_value = f"Some(AccessType::{field_value})"
    elif field_key == "instr_suffix":
        field_value = f"Some(InstrSuffix::{field_value})"
    elif field_key in {"name_numeric", "name"}:
        field_value = wrap(field_value, '"')
    elif field_key in {
        "name_o32",
        "name_o64",
        "name_n32",
        "name_n64",
        "name_eabi32",
        "name_eabi64",
    }:
        field_value = f"Some({wrap(field_value, '"')})"
    elif field_key in {
        "min_size",
        "min_alignment",
    }:
        field_value = f"Some({field_value})"
    elif not isinstance(field_value, str):
        raise RuntimeError(
            f"Unexpected type '{type(field_value)}' (value {field_value}) for key '{field_key}'"
        )

    return field_value


def cfg_feature(
    *,
    isa_version: str | None,
    isa_extension: str | None,
    extension_gate: str | None,
) -> str | None:
    if extension_gate is not None:
        return f"#[cfg(feature = {wrap(extension_gate, '"')})]"
    elif isa_extension is not None:
        return f"#[cfg(feature = {wrap(isa_extension, '"')})]"
    elif isa_version is not None and isa_version != "MIPS_I":
        return f"#[cfg(feature = {wrap(isa_version, '"')})]"
    return None


def cfg_expr(
    expr: str,
    cfg: str | None,
    tabs: str,
) -> str:
    out = ""
    if cfg is not None:
        out += f"{tabs}{cfg}\n"
    return f"{out}{tabs}{expr}\n"


def emit_enum_type(
    enum_name: str,
    enum_body: str,
    *,
    non_snake_case: bool = False,
    pyo3: bool = False,
    serde: bool = False,
) -> str:
    extra_attr = ""
    if non_snake_case:
        extra_attr += "#[allow(non_snake_case)]\n"
    if pyo3:
        extra_attr += """#[cfg_attr(feature = "pyo3", pyclass(module = "rabbitizer", eq, from_py_object))]\n"""
    if serde:
        extra_attr += """#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]\n"""

    out = f"""\
{ENUM_DERIVE}
#[allow(non_camel_case_types)]
{extra_attr}\
pub enum {enum_name} {{
{enum_body}\
}}
"""
    return out


def emit_enum_type_and_impl[T, I](
    enum_name: str,
    isas: tuple[list[str], list[str]],
    gen: Generator[tuple[T, I]],
    enum_entry: Callable[[T, I], str],
    count_entry: Callable[[T, I], tuple[str | None, int]],
    *,
    non_snake_case: bool = False,
    pyo3: bool = False,
    serde: bool = False,
) -> str:
    enum_body = ""
    counts_per_feature: dict[str | None, int] = {}

    for t, i in gen:
        enum_body += enum_entry(t, i)
        isa_gate, count = count_entry(t, i)
        if isa_gate not in counts_per_feature:
            counts_per_feature[isa_gate] = 0
        counts_per_feature[isa_gate] += count

    enum_full = emit_enum_type(
        enum_name,
        enum_body,
        non_snake_case=non_snake_case,
        pyo3=pyo3,
        serde=serde,
    )

    base_amount = counts_per_feature.get(None, 0) + counts_per_feature.get("MIPS_I", 0)
    count_body = f"{{\n    let mut count = {base_amount};\n\n"

    processed_gates: set[str | None] = {None}
    for isa_gates in isas:
        for isa_gate in isa_gates:
            processed_gates.add(isa_gate)
            if "MIPS_I" == isa_gate:
                continue
            count = counts_per_feature.get(isa_gate, 0)
            count_body += f'if cfg!(feature = "{isa_gate}") {{ count += {count}; }}\n'
        count_body += "\n"

    for isa_gate, count in counts_per_feature.items():
        if isa_gate not in processed_gates:
            count_body += f'if cfg!(feature = "{isa_gate}") {{ count += {count}; }}'

    count_body += "\n\n count }"

    enum_impl = f"""\
impl {enum_name} {{
    pub const COUNT: usize = {count_body};
}}
"""

    return f"{enum_full}\n{enum_impl}"


def emit_array(
    array_name: str,
    array_type: str,
    base_type: str,
    array_body: str,
    *,
    unused_mut: bool = False,
) -> str:
    table_attr = ""
    if unused_mut:
        table_attr += "    #[allow(unused_mut)]\n"

    # Can't use `_` in `let table = [Type; _];` due to the MSRV
    out = f"""\
pub static {array_name}: [{array_type}; {base_type}::COUNT] = {{
{table_attr}\
    let mut table = [{array_type}::default(); {base_type}::COUNT];

{array_body}\

    table
}};
"""
    return out


def emit_array_entry(
    enum_type: str,
    enum_variant: str,
    value: str,
    isa_version: str | None,
    isa_extension: str | None,
    extension_gate: str | None,
) -> str:
    cfg = cfg_feature(
        isa_version=isa_version,
        isa_extension=isa_extension,
        extension_gate=extension_gate,
    )
    out = f"{{ table[{enum_type}::{enum_variant} as usize] = {value}; }} "
    return cfg_expr(out, cfg, "    ")


def main():
    DataTable.parse_from_file().process()

    print("Formatting...")
    subprocess.run(["cargo", "fmt"], check=True)


if __name__ == "__main__":
    main()
