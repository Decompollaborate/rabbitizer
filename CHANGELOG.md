# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Add `BIT_WIDTH` and `BYTE_WIDTH` associated constants for `Instruction`.
- Add `COUNT` associated constant for every register type.
- Add `Opcode::COUNT`, `Operand::COUNT`, `OpcodeCategory::COUNT`,
  `AccessType::COUNT` and `InstrSuffix::COUNT`.

### Removed

- Remove `OPCODE_CATEGORY_COUNT` in favor of `OpcodeCategory::COUNT`.

## [2.0.0-alpha.9] - 2026-05-19

### Added

- Re-export the `address_space` crate.
- Support for ALLEGREX `lvl.q` and `lvr.q` instructions.
  - Due to poor compiler support (the instructions were removed in an early
    errata), this instruction is disassembled as `.word`s data instead of
    the proper instructions by default.
  - For discussion see <https://github.com/Decompollaborate/rabbitizer/issues/85>

### Changed

- Use the `address_space` crate to handle `Vram` addresses instead of using our
  own type.
  - The `address_space::Vram` and `address_space::VramOffset` types are
    reexported for simplicity.

### Removed

- Delete `Vram` and `VramOffset` types.
  - They have been replaced with the types from the `address_space` crate.

### Fixed

- Fix a panic when trying to decode an invalid RSP `mfc0` instruction.
  - Specifically `4019ACC2`.

## [2.0.0-alpha.8] - 2026-04-09

### Added

- Add missing support for dynamic suffixed instructions (R5900EE) for both
  decoding and encoding.
- Add `Instruction::mnemonic_display`.
  - The recommended way to display the `mnemonic`/`opcode` of an instruction.
  - Use this function instead of `Instruction.opcode().name()`, since this
    function can display additional data like the dynamic suffix.
- Add `Opcode::instr_suffix()` and `OpcodeDescriptor::instr_suffix()`.
- The encoder now returns the str of each encoded instruction.
- Add support for the inverted register order used by the ProDG SN AS (`-snas`
  flag) for some specific R5900EE VU instructions (`vadda` and `vmsuba`).
  - This is disabled by default.
  - Can be enabled by changing the `r5900ee_prodg_sn_as_inverted_regs` setting
    from `InstructionDisplayFlags`.

### Changed

- Renamed `InstrSuffix::R5900EE_xyzw` to `InstrSuffix::r5900ee_xyzw`.

### Fix

- Fix R5900EE instructions not emitting their corresponding dynamic suffix.
  - Previously the instruction dynamic suffix implementation was completely
    missing, so instructions like `vadda.xyz` would get disassembled as `vadda`.

## [2.0.0-alpha.7] - 2025-09-20

### Fix

- Remove the extra "garbage" argument from the R3000GTE `dpct` instruction.

## [2.0.0-alpha.6] - 2025-09-18 [YANKED]

### Fix

- Fix issue with previous release.

## [2.0.0-alpha.5] - 2025-09-18 [YANKED]

### Added

- Add `all_isas` cargo feature. Enables all base ISAs.

### Changed

- Move `r4000allegrex_vcmp*` functions from `Instruction` to `InstrField`.
- Updated definitions on `gte_macros.s` to a less hardcoded approach.
- The R3000GTE instruction `dpct` now has an argument to reflect the garbage
  bits that are sometimes encoded in this instruction.
  - The files on `docs/r3000gte` have been updated to account for this issue.

## [2.0.0-alpha.4] - 2025-07-26

### Added

- Add prebuilt binaries for `rab-disasmdis` on Github releases.
- Add `field()` method to `Instruction`. Allows accessing the fields of the
  given instruction.
- New experimental `encoder` API: Allows encoding a text assembly instruction
  into its corresponding hex representation, similar to how an assembler works.
  - The supported syntax for instructions is somewhat limited, it only supports
    a single syntax per instruction and relocs are not supported.
- First public release of `rab-disasmdis-web`.
  - Disassemble MIPS instructions directly in your browser, using the power of
    rabbitizer.
  - Includes an encoder mode too.
  - Visit <https://decompollaborate.github.io/rabbitizer> to see it in action.

### Changed

- Moved all `field_` methods of `Instruction` to a dedicated struct returned
  by the `field()` method of `Instruction`.
- Mark the `_unchecked` variants of `InstrField` as `unsafe`.
- Rename `immediate_base` to `immediate_rs`.
- R3000GTE-specific instructions are now lowercase.
- Change `Operand::core_immediate` into two different operands:
  `Operand::core_imm_i16` and `Operand::core_imm_u16`. They now encode the
  signedness of the immediate instead of relying in the opcode.
- Renamed a few `Operand`s:
  - `core_immediate_rs` -> `core_imm_rs`.
  - `r5900ee_immediate5` -> `r5900ee_imm5`.
  - `r5900ee_immediate15` -> `r5900ee_imm15`.

### Removed

- `OpcodeDescriptor::is_unsigned` and family. This information is now encoded
  into the immediate operand instead (`core_imm_i16` / `core_imm_u16`).
- `Instruction::get_processed_immediate`. Use either `InstrField::imm_i16()` or
  `InstrField::imm_u16()` instead.
- `IU16` enum.

## [2.0.0-alpha.3] - 2025-05-23

### Added

- First public release of `rab-disasmdis`.
  - Disassemble MIPS instructions directly in your terminal, using the power of
    rabbitizer.

## [2.0.0-alpha.2] - 2025-05-23

### Added

- Add support for a few missing R5900EE instructions.
  - `cfc2.i`, `ctc2.i`, `qmfc2.i` and `qmtc2.i`.
- Add more opcode properties.
  - `adds_registers`
  - `subs_registers`
  - `ors_registers`
  - `ands_registers`
- Add `AccessType.is_unaligned`.
- `Instruction.clear_operand` and `Instruction.clear_operand_self`. Allows
  clearing by setting to zero a field of an instruction by using the given
  operand.
- Implementations for `ValuedOperand`: `Hash`, `Eq` and `Ord`.
  - Thanks to @ethteck (PR #80)

### Changed

- Change some R5900EE opcodes to use their suffix.
  - Specifically `cfc2`, `ctc2`, `qmfc2` and `qmtc2` are changed to `cfc2.ni`,
    `ctc2.ni`, `qmfc2.ni` and `qmtc2.ni`.
- Change `AccessType` `UNALIGNED_WORD` to
  `UNALIGNED_WORD_LEFT`/`UNALIGNED_WORD_RIGHT` pairs.
- Change `AccessType` `UNALIGNED_DOUBLEWORD` to
  `UNALIGNED_DOUBLEWORD_LEFT`/`UNALIGNED_DOUBLEWORD_RIGHT` pairs.

### Removed

- Remove `maybe_is_move` opcode property.

## [2.0.0-alpha.1] - 2025-04-02

### Changed

- rabbitizer has been fully rewritten in Rust.
- The API has changed and now every function and method are `snake_case`.
- Some old subsystems were renamed to a more fitting name.
- ISA version can now be selected at decoding time. There's no longer the need
  to have to deal with MIPS II and up instruction when decoding a MIPS I binary.
- And many others!

### Removed

- API/Bindings for Python 3, C and C++.
  - These bindings are planned for a future release.
- `RegistersTracker` and family of analyzis structs.

## [1.12.0] - 2024-07-21

### Added

- `RegistersTracker.getJrRegData`.
  - Does what the old `RegistersTracker.getJrInfo` method does, but it returns
    an actual object instead of an nullable tuple and offers extra information.
- `RegistersTracker.processBranch`.
  - Allows tracking which registers has been used to decide branching.

### Deprecated

- `RegistersTracker.getJrInfo`.
  - Use `RegistersTracker.getJrRegData` instead.

## [1.11.2] - 2024-07-16

### Added

- Implement the `rfe` ("Restore From Exception") instruction.

### Fixed

- Fix `pmfhl`, `pmthl`, `vilwr` and `viswr` missing the `.fmt` specifier.

## [1.11.1] - 2024-07-12

### Added

- `Instruction.isFunctionCall`: Checks if the given instruciton is a function
  call.
  - If `config.toolchainTweaks_treatJAsUnconditionalBranch` is turned off then
    `j` instructions will be considered as function calls too. Useful for tail
    call optimizations.

### Fixed

- Fix registers not being cleared after a `j` tail call, which was messing with
  the pointer pairing logic.

## [1.11.0] - 2024-05-22

### Added

- New global configuration:
  - `misc_expandJalr`: If `True` then `jalr` instructions will be always emitted
    with two operands. Otherwise the `rd` register will be omitted if it is
    `$ra` and will be used explicitly if it isn't `$ra`. Defaults to `False`.

### Fixed

- Fix crash in Rust bindings for to Rust 1.78.
  - This happens because `slice.get_unchecked` now performs OoB checks in debug
    builds, which is is triggered when trying to dereference unsized C arrays.
- Fix heap corruption in Rust bindings (#62)
  - The C API was returning string sizes without accounting for the null
    terminator, which produced issues on the Rust size which was not manually
    including it.

## [1.10.0] - 2024-04-22

### Added

- Add PSP's ALLEGREX instruction set support.
- The global `regNames.r4000AllegrexVfpuControlNamedRegisters` option controls
  if named registers should be used for the VFPU control registers of the R4000
  ALLEGREX.
- `Utils.floatRepr_32From16` function.
  - Converts a half float to a single precision float.
  - Both the argument and the return value correspond to their hex
    representation instead of an actual float.

### Changed

- Cleanups in tests code.

### Fixed

- Fix typo on C++ bindings.
  - The registers getters of the R5900 instruction class was checking for the
    wrong operands.

## [1.9.5] - 2024-04-03

### Changed

- Consider r5900's `paddub` as a possible move instruction.
- Internal rework to avoid allocating memory when calculating required buffer
  size for disassembly.
  - This is part of the `RabbitizerInstruction_getSizeForBuffer` function.
  - This change may help recent Windows specific issues.

## [1.9.4] - 2024-03-18

### Changed

- Always use named registers for R5900's VU instructions.

## [1.9.3] - 2024-03-17

### Fixed

- Fix the disassembly of `pref`.
- Fix typo on `c.seq.d`.
  - Was typed as `c.deq.d`.

## [1.9.2] - 2024-03-10

### Fixed

- Fix possible stack overflow if `immOverride` is larger than 255 bytes.

## [1.9.1] - 2024-02-18

### Fixed

- Fix PyPI releases being broken due to a GHA update.

## [1.9.0] - 2024-02-18

### Added

- Implement `neg` pseudo.

### Changed

- `Instruction.getProcessedImmediate` now raises an exception if the
  instruction does not contain an immediate field.
- `Instruction.getInstrIndexAsVram` now raises an exception if the
  instruction does not contain an jump label field.
- `Instruction.getBranchOffset` now raises an exception if the
  instruction does not contain an branch label field.
- Extend Python's `Instruction` documentation.
  - Thanks to @Dragorn421 (PR #53)

### Deprecated

- `Instruction.isImplemented`: Use `Instruction.isValid` instead.

## [1.8.3] - 2024-01-28

### Fixed

- Fix Windows issue where jumptables where not properly identified.
  - Caused because of an issue on `RegistersTracker.getJrInfo` not using the
    correct type width for the return value on the Python binding.

## [1.8.2] - 2024-01-28

### Fixed

- Fix Windows issue on which symbols were not properly being paired.
  - This was caused because of a misuse of the type widths on the Python
    binding.

## [1.8.1] - 2023-12-25

### Changed

- Minor cleanups on Rust code.
- Enabled `-Werror=type-limits` in the Makefile.

### Fixed

- `getBranchVramGeneric` returns an unsigned type instead of a signed one.

## [1.8.0] - 2023-11-12

### Added

- Add `flag_r5900DisasmAsData` member to the `Instruction` class.
  - This flag allows to fine-tune R5900 instruction set that are affected by
    the global `gnuMode` option.
    - Currently these instructions are: `trunc.w.s`, `cvt.w.s`, `vclipw` and
      `vsqrt`.
  - `TrinaryValue.TRUE` forces the instruction to be disassembled as data.
  - `TrinaryValue.FALSE` bypasses the global checks for disassembling a word
    as data. A word will still be disassembled as data if it can't be decoded.
  - `TrinaryValue.NONE` leaves this decision to the global settings.
- Add `flag_r5900UseDollar` member to the `Instruction` class.
  - `TrinaryValue.TRUE` forces the use of dollar signs ($) on R5900's VU
    instructions.
  - `TrinaryValue.FALSE` forces disassembling to not use of dollar signs ($) on
    R5900's VU instructions.
  - `TrinaryValue.NONE` leaves this decision to the global settings.

## [1.7.10] - 2023-09-24

### Added

- Add Python binding for `rabbitizer.__version_info__`
- Add Python binding for `rabbitizer.__version__`
- Add Python binding for `rabbitizer.__author__`
- Add `CHANGELOG.md`
- Add markdown linter to CI

### Fixed

- Fix passing `None` to third argument of `RegistersTracker.processLui` on the
  Python bindings
- Fix passing `None` to first argument of `RegistersTracker` on the Python bindings

## [1.7.9] - 2023-09-18

### Changed

- Don't attempt disassembling R5900's `vclipw` / `vsqrt` in gnu mode (#44)
  - Thanks @ethteck

## [1.7.8] - 2023-09-13

### Changed

- Consider `syscall` as an instruction that isn't emited by compilers
- Add `$` to special PS2 regs (#41)
  - Thanks @ethteck
- The `treatJAsUnconditionalBranch` option is no longer deprecated

### Fixed

- Fix size calculation required for the buffer of the disassembled instruction
  for a few edge cases
- Properly implement r5900's `vcallms` operands

## [1.7.7] - 2023-08-27

### Changed

- Reimplement hash function for Enum type.

### Fixed

- Fix type hints for Enum type missing the hash function.

## [1.7.6] - 2023-08-22

### Fixed

- Fix syscall having two arguments instead of just one

## [1.7.5] - 2023-08-08

### Changed

- Catch more errors and raise Python exceptions on them in the instruction
  disassembly binding

### Fixed

- Fix bug where the buffer size for a decoded instruction would be computed
  wrongly if the passed `extraLJust` parameter plus the global `opcodeLJust`
  option resulted in a negative value.

## [1.7.4] - 2023-06-13

### Added

- Provide macros to allow using gte instructions in both assembly and C. Those
  are provided under the [`docs/r3000gte`](./docs/r3000gte/) folder of the repository

### Fixed

- Fix R5900 vf registers not using the `$vf` prefix in numeric register mode.

## [1.7.3] - 2023-06-10

### Fixed

- Fix Rust release

## [1.7.2] - 2023-05-04

### Added

- Add `InstrIdType`
- Add `clippy` rust linter and fix the new warnings

### Changed

- Move all the tables and templates into the `tables/` folder
- Format and cleanup rust code

## [1.7.1] - 2023-05-02

### Changed

- General cleanups in the codebase. Not actual features or fixes were made

## [1.7.0] - 2023-04-30

### Added

- Support for R3000 GTE instructions (a.k.a. the PS1 specific instructions)
  - PR #31
- Add CI for checking the repo is always formatted
- Add CI for checking the tables have been regenerated

### Changed

- Only run the CI that builds the python bindings for every machine on new releases.
  - This action was by far the slowest, so this should speed up PRs
- Other Github Actions cleanups

## [1.6.2] - 2023-04-27

### Fixed

- Fix `getInstrIndexAsVram` taking the upper 8 bits instead of 4 bits for the
  vram calculation

## [1.6.1] - 2023-04-18

### Added

- Expose `fs`, `ft` and `fd` registers to Python bindings.
- Add enums for `RegCop1O32`, `RegCop1N32` and `RegCop1N64` registers for
  Python bindings

### Fixed

- Fix `Instruction`'s `vram` parameter not initialized if it was not passed to
  the constructor on the Python binding.

## [1.6.0] - 2023-04-17

### Added

- Adds `gnuMode` to the configuration.
  - Toggles various tweaks to allow building and matching with GNU `as`, which
    original compiler will not like.
  - Enabled by default.
  - Turning this mode off makes the `div $0,` pseudo instruction to not be used

### Changed

- Removed special treatment for R5900's `trunc.w.s`.
  - `cvt.w.s` and `trunc.w.s` will be decoded as-is when `gnuMode` is turned off.
  - If `gnuMode` is turned on this instruction those two instructions are
    decoded as `.word`s
- R5900's special operands `I`, `Q`, `R` and `ACC` will not longer be decoded
  with a `$` prefix
- All autogenerated files are added the `linguist-generated` attribute.

## [1.5.11] - 2023-04-02

- Fake version bump to convince CI to build binaries for Python 3.11
- Updates some Github Actions to newer versions

## [1.5.10] - 2023-02-23

### Added

- Add a unit test to ensure every bindings use the same version number
  - This is enforced in CI

## [1.5.9] - 2023-02-23

### Added

- Implement `mfc2`, `mtc2`, `cfc2` and `ctc2`
- Document C api usage

### Changed

- Expand list of instructions not emitted by C compilers

### Fixed

- Fix "emitted" typo

## [1.5.8] - 2022-12-20

### Added

- New `modifiesF*` and `readsF*`properties in the InstructionDescriptor

### Changed

- Column limit for C files has been changed to 120

### Fixed

- Fix source distribution of Python package

## [1.5.7] - 2022-12-20

### Fixed

- Fix a Rust binding not taking `&`

## [1.5.6] - 2022-12-19

### Added

- Introduce `RegisterDescriptor`
- `outputsToGprZero` method

### Removed

- `jalr_rd` has been removed. Its old conditional behavior is now handled with
  the new `cpu_maybe_rd_rs` operand

### Fixed

- Fix some typos in Rust bindings

## [1.5.5] - 2022-12-19

### Changed

- Change the global option `treatJAsUnconditionalBranch`'s default to `true`
- Cleanup Rust bindings to reduce useless indirections

### Fixed

- Actually package the C files in the Rust crate

## [1.5.4] - 2022-12-18

### Fixed

- Why Are We Still Here? Just To Suffer[?](https://knowyourmeme.com/memes/why-are-we-still-here-just-to-suffer)
  - Try to fix Rust bindings packaging

## [1.5.3] - 2022-12-18

### Fixed

- Trying to fix crate publishing, again again

## [1.5.2] - 2022-12-18

### Fixed

- Try to fix automatic Rust crate publishing again

## [1.5.1] - 2022-12-18

### Fixed

- Attempt to fix Rust crate publishing

## [1.5.0] - 2022-12-18

1.5.0: Rust bindings

### Added

- Adds Rust bindings
- The table-macro-hell has been changed a little to include pre-processed
  versions of all the tables in the repository. This change should be more
  friendly to IDEs

## [1.4.0] - 2022-12-16

### Added

- New methods to know if an instruction reads the value of a GPR: `.readsRs`,
  `.readsRd` and `.readsRt`
- Descriptor logic errors are now checked in CI

### Changed

- A lot of descriptor information where corrected

### Deprecated

- Deprecate `isJrRa()`, prefer new `isReturn()` method
- Deprecate `isJrNotRa()`, prefer new `isJumptableJump()` method

### Removed

- 3 non-existent RSP instructions where removed (`rsp_cache`, `rsp_lwc1` and
  `rsp_swc1`)
- Remove `setup.cfg` and move all the info to `pyproject.toml`

## [1.3.3] - 2022-11-30

### Fixed

- Fix RSP's jalr being marked as invalid
  - Thanks to @Mr-Wiseguy for noticing

## [1.3.2] - 2022-11-30

### Changed

- Check for `_INVALID` unique ids in `isValid`

### Fixed

- Fixed RSP using CPU cop0 .inc file instead of RSP cop0 and cop2 files (#13)
  - Thanks to @Mr-Wiseguy

## [1.3.1] - 2022-10-16

### Changed

- Removes signedness from `AccessType`

## [1.3.0] - 2022-10-15

### Added

- Adds C++ bindings
- New functions/methods:
  - `Instruction#getBranchOffsetGeneric()`: Like
    `Instruction#getGenericBranchOffset()`, but does not require the
    `currentVram` parameter
  - `Instruction#getBranchVramGeneric()`
  - `Instruction#getDestinationGpr()`
  - `Instruction#hasOperandAlias()`
  - `Instruction#isJumpWithAddress()`
  - `Instruction#readsHI()`
  - `Instruction#readsLO()`
  - `Instruction#modifiesHI()`
  - `Instruction#modifiesLO()`
  - `Instruction#getAccessType()`
  - `InstrCategory#fromStr()`
- New enums:
  - `OperandType`
  - `AccessType`

### Deprecated

- Deprecated functions/methods:
  - `Instruction#getImmediate()`: Use `Instruction#getProcessedImmediate()` instead
  - `Instruction#getGenericBranchOffset()`: Use
    `Instruction#getBranchOffsetGeneric()` instead
  - `Instruction#mapInstrToType()`: Use `Instruction#getAccessType()` instead
  - `Instruction#isUnknownType()`
  - `Instruction#isJType()`: Use `Instruction#isJumpWithAddress()` instead
  - `Instruction#isIType()`: Use
    `Instruction#hasOperandAlias(OperandType.cpu_immediate)` instead
  - `Instruction#isRType()`
  - `Instruction#isRegimmType()`

### Fixed

- Fix missing operands on some trap instructions
- Fix buffer size calculation for disassembly

## [1.2.2] - 2022-10-09

1.2.2: `bal` and proper `\\` escape

### Added

- Add `bal` support

### Changed

- Use special notation for branches which should produce matching instructions
  even when no `immOverride` was passed
- Escape `\` -> `\\` on `RabbitizerUtils_escapeString`
- Add `extern "C"` in every header

## [1.2.1] - 2022-09-26

1.2.1: Static library building in the Makefile

### Added

- Makefile now creates a `librabbitizer.a` file by default.
- Makefile can also build a `librabbitizer.so` with `make dynamic`
- New `include/rabbitizer.h` header which includes every other header
- Added a version header

## [1.2.0] - 2022-09-17

1.2.0: `%got` compatibility

### Added

- New methods in `RegistersTracker` to support tracking `%got` accesses
  - `processGpLoad`, which works similar to `processLui`
  - `preprocessLoAndGetInfo`, which replaces the now deprecated `getLuiOffsetForLo`

### Changed

- Move operand types to the table format. Operands were also renamed to a more
  concise name.

### Fixed

- Fix the wrong returned value on `Utils.From2Complement` when `bits` equals 32.

### Deprecated

- `RegistersTracker.getLuiOffsetForLo`. Use
  `RegistersTracker.preprocessLoAndGetInfo` instead.

## [1.1.0] - 2022-08-27

1.1.0: RSP and R5900 support

### Added

- Add proper instruction decoding for N64's RSP
- Add support for decoding the R5900 processor (PS2's Emotion Engine processor)

### Changed

- Cleanup internal instruction tables format

## [1.0.1] - 2022-07-12

### Added

- New function `Utils.escapeString`: Escapes escape characters.

### Changed

- Allow taking `None` in `Abi.fromStr`: returns `o32` in that case.
- Many cleanups and formats

## [1.0.0] - 2022-07-07

### Added

- New classes:
  - `RegistersTracker`: Intended to facilitate tracking the state of the general
    purpose registers.
- New enums:
  - `RegGprO32` and `RegGprN32`
- New configurations:
  - `misc_omit0XOnSmallImm`: If `True` then the leading `0x` of immediates in
    the [-9, 9] range is omitted. Defaults to `False`.
  - `misc_upperCaseImm`: If `True` then immediates are outputted in uppercase.
    Defaults to `True`.
- Many code cleanups

### Changed

- `Instruction` changes:
  - Constructor can accept `vram` and `category` parameters.
  - `isHiPair` renamed to `canBeHi`.
  - `isLoPair` renamed to `canBeLo`.
  - Added `doesLoad`, `doesStore`, `maybeIsMove`, `isPseudo` and
    `architectureVersion` to `InstrDescriptor`.
  - Python API: `Instruction#rs`, `Instruction#rt` and ``Instruction#rd` now
    return an enum gpr type and will raise an exception if the instruction does
    not reference the corresponding register.
  - New methods: `getOpcodeName`, `getProcessedImmediate`, `hasDelaySlot` and `isValid`.
  - Added `__reduce__` method to allow pickling the object.

## [0.1.0] - 2022-06-10

- First version

[unreleased]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.9...🦀

[2.0.0-alpha.9]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.8...2.0.0-alpha.9
[2.0.0-alpha.8]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.7...2.0.0-alpha.8
[2.0.0-alpha.7]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.6...2.0.0-alpha.7
[2.0.0-alpha.6]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.5...2.0.0-alpha.6
[2.0.0-alpha.5]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.4...2.0.0-alpha.5
[2.0.0-alpha.4]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.3...2.0.0-alpha.4
[2.0.0-alpha.3]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.2...2.0.0-alpha.3
[2.0.0-alpha.2]: https://github.com/Decompollaborate/rabbitizer/compare/2.0.0-alpha.1...2.0.0-alpha.2
[2.0.0-alpha.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.12.0...2.0.0-alpha.1
[1.12.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.11.2...1.12.0
[1.11.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.11.1...1.11.2
[1.11.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.11.0...1.11.1
[1.11.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.10.0...1.11.0
[1.10.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.9.5...1.10.0
[1.9.5]: https://github.com/Decompollaborate/rabbitizer/compare/1.9.4...1.9.5
[1.9.4]: https://github.com/Decompollaborate/rabbitizer/compare/1.9.3...1.9.4
[1.9.3]: https://github.com/Decompollaborate/rabbitizer/compare/1.9.2...1.9.3
[1.9.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.9.1...1.9.2
[1.9.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.9.0...1.9.1
[1.9.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.8.3...1.9.0
[1.8.3]: https://github.com/Decompollaborate/rabbitizer/compare/1.8.2...1.8.3
[1.8.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.8.1...1.8.2
[1.8.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.8.0...1.8.1
[1.8.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.10...1.8.0
[1.7.10]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.9...1.7.10
[1.7.9]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.8...1.7.9
[1.7.8]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.7...1.7.8
[1.7.7]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.6...1.7.7
[1.7.6]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.5...1.7.6
[1.7.5]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.4...1.7.5
[1.7.4]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.3...1.7.4
[1.7.3]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.2...1.7.3
[1.7.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.1...1.7.2
[1.7.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.7.0...1.7.1
[1.7.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.6.2...1.7.0
[1.6.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.6.1...1.6.2
[1.6.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.6.0...1.6.1
[1.6.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.11...1.6.0
[1.5.11]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.10...1.5.11
[1.5.10]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.9...1.5.10
[1.5.9]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.8...1.5.9
[1.5.8]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.7...1.5.8
[1.5.7]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.6...1.5.7
[1.5.6]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.5...1.5.6
[1.5.5]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.4...1.5.5
[1.5.4]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.3...1.5.4
[1.5.3]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.2...1.5.3
[1.5.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.1...1.5.2
[1.5.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.5.0...1.5.1
[1.5.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.4.0...1.5.0
[1.4.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.3.3...1.4.0
[1.3.3]: https://github.com/Decompollaborate/rabbitizer/compare/1.3.2...1.3.3
[1.3.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.3.1...1.3.2
[1.3.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.3.0...1.3.1
[1.3.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.2.2...1.3.0
[1.2.2]: https://github.com/Decompollaborate/rabbitizer/compare/1.2.1...1.2.2
[1.2.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.2.0...1.2.1
[1.2.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.1.0...1.2.0
[1.1.0]: https://github.com/Decompollaborate/rabbitizer/compare/1.0.1...1.1.0
[1.0.1]: https://github.com/Decompollaborate/rabbitizer/compare/1.0.0...1.0.1
[1.0.0]: https://github.com/Decompollaborate/rabbitizer/compare/0.1.0...1.0.0
[0.1.0]: https://github.com/Decompollaborate/rabbitizer/releases/tag/0.1.0
