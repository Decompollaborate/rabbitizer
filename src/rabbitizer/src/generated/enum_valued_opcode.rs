/* SPDX-FileCopyrightText: © 2022-2026 Decompollaborate */
/* SPDX-License-Identifier: MIT */

/* Automatically generated. DO NOT MODIFY */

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
#[allow(non_snake_case)]
pub enum ValuedOpcode {
    ALL_INVALID {},
    core_j {
        core_label: Vram,
    },
    core_jal {
        core_label: Vram,
    },
    core_beq {
        core_rs: Gpr,
        core_rt: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_bne {
        core_rs: Gpr,
        core_rt: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_beql {
        core_rs: Gpr,
        core_rt: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bnel {
        core_rs: Gpr,
        core_rt: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_blez {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_blezl {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_bgtz {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bgtzl {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_addi {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    core_addiu {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    core_slti {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    core_sltiu {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    core_andi {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_u16: u16,
    },
    core_ori {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_u16: u16,
    },
    core_xori {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_u16: u16,
    },
    #[cfg(feature = "MIPS_III")]
    core_daddi {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "MIPS_III")]
    core_daddiu {
        core_rt: Gpr,
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    core_lui {
        core_rt: Gpr,
        core_imm_u16: u16,
    },
    #[cfg(feature = "MIPS_III")]
    core_ldl {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_ldr {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lb {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lh {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lwl {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lw {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lbu {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lhu {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_lwr {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_lwu {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_sb {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_sh {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_swl {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_sw {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_sdl {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_sdr {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    core_swr {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_ll {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_IV")]
    core_pref {
        core_hint: u8,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_lld {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_ld {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_sc {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_scd {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_III")]
    core_sd {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_cache {
        core_op: u8,
        core_imm_rs: (i16, Gpr),
    },
    core_lwc1 {
        core_ft: Cop1,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_ldc1 {
        core_ft: Cop1,
        core_imm_rs: (i16, Gpr),
    },
    core_swc1 {
        core_ft: Cop1,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_sdc1 {
        core_ft: Cop1,
        core_imm_rs: (i16, Gpr),
    },
    core_lwc2 {
        core_cop2t: Cop2,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_ldc2 {
        core_cop2t: Cop2,
        core_imm_rs: (i16, Gpr),
    },
    core_swc2 {
        core_cop2t: Cop2,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "MIPS_II")]
    core_sdc2 {
        core_cop2t: Cop2,
        core_imm_rs: (i16, Gpr),
    },
    core_b {
        core_branch_target_label: VramOffset,
    },
    core_beqz {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_bnez {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_beqzl {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bnezl {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_sll {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    core_srl {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    core_sra {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsll {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsrl {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsra {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsll32 {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsrl32 {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsra32 {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsllv {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsrlv {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsrav {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    core_sllv {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    core_srlv {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    core_srav {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    core_mthi {
        core_rs: Gpr,
    },
    core_mtlo {
        core_rs: Gpr,
    },
    core_jr {
        core_rs: Gpr,
    },
    core_jalr {
        core_maybe_rd_rs: (Option<Gpr>, Gpr),
    },
    core_mfhi {
        core_rd: Gpr,
    },
    core_mflo {
        core_rd: Gpr,
    },
    #[cfg(feature = "MIPS_IV")]
    core_movz {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_IV")]
    core_movn {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_div {
        core_maybe_zero_rs: ((), Gpr),
        core_rt: Gpr,
    },
    core_divu {
        core_maybe_zero_rs: ((), Gpr),
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_ddiv {
        core_maybe_zero_rs: ((), Gpr),
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_ddivu {
        core_maybe_zero_rs: ((), Gpr),
        core_rt: Gpr,
    },
    core_add {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_addu {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_sub {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_subu {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_and {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_or {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_xor {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_nor {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_slt {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_sltu {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dadd {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_daddu {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsub {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dsubu {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_syscall {
        core_code_lower: u16,
    },
    core_break {
        core_code: (u16, Option<NonZeroU16>),
    },
    #[cfg(feature = "MIPS_II")]
    core_sync {},
    core_mult {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    core_multu {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dmult {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_III")]
    core_dmultu {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "MIPS_II")]
    core_tge {
        core_rs: Gpr,
        core_rt: Gpr,
        core_code_lower: u16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tgeu {
        core_rs: Gpr,
        core_rt: Gpr,
        core_code_lower: u16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tlt {
        core_rs: Gpr,
        core_rt: Gpr,
        core_code_lower: u16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tltu {
        core_rs: Gpr,
        core_rt: Gpr,
        core_code_lower: u16,
    },
    #[cfg(feature = "MIPS_II")]
    core_teq {
        core_rs: Gpr,
        core_rt: Gpr,
        core_code_lower: u16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tne {
        core_rs: Gpr,
        core_rt: Gpr,
        core_code_lower: u16,
    },
    core_nop {},
    core_not {
        core_rd: Gpr,
        core_rs: Gpr,
    },
    core_neg {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    core_negu {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    core_bltz {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_bgez {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bltzl {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bgezl {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_tgei {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tgeiu {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tlti {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tltiu {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "MIPS_II")]
    core_teqi {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "MIPS_II")]
    core_tnei {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    core_bltzal {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_bgezal {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bltzall {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bgezall {
        core_rs: Gpr,
        core_branch_target_label: VramOffset,
    },
    core_bal {
        core_branch_target_label: VramOffset,
    },
    core_mfc0 {
        core_rt: Gpr,
        core_cop0d: Cop0,
    },
    #[cfg(feature = "MIPS_III")]
    core_dmfc0 {
        core_rt: Gpr,
        core_cop0d: Cop0,
    },
    core_cfc0 {
        core_rt: Gpr,
        core_cop0cd: Cop0Control,
    },
    core_mtc0 {
        core_rt: Gpr,
        core_cop0d: Cop0,
    },
    #[cfg(feature = "MIPS_III")]
    core_dmtc0 {
        core_rt: Gpr,
        core_cop0d: Cop0,
    },
    core_ctc0 {
        core_rt: Gpr,
        core_cop0cd: Cop0Control,
    },
    core_bc0f {
        core_branch_target_label: VramOffset,
    },
    core_bc0t {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bc0fl {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bc0tl {
        core_branch_target_label: VramOffset,
    },
    core_tlbr {},
    core_tlbwi {},
    core_tlbwr {},
    core_tlbp {},
    core_rfe {},
    #[cfg(feature = "MIPS_III")]
    core_eret {},
    core_mfc1 {
        core_rt: Gpr,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_dmfc1 {
        core_rt: Gpr,
        core_fs: Cop1,
    },
    core_mtc1 {
        core_rt: Gpr,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_dmtc1 {
        core_rt: Gpr,
        core_fs: Cop1,
    },
    core_cfc1 {
        core_rt: Gpr,
        core_cop1cs: Cop1Control,
    },
    core_ctc1 {
        core_rt: Gpr,
        core_cop1cs: Cop1Control,
    },
    core_bc1f {
        core_branch_target_label: VramOffset,
    },
    core_bc1t {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bc1fl {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "MIPS_II")]
    core_bc1tl {
        core_branch_target_label: VramOffset,
    },
    core_add_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_sub_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_mul_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_div_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_sqrt_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_abs_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_mov_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_neg_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_round_l_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_trunc_l_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_ceil_l_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_floor_l_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_round_w_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_trunc_w_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_ceil_w_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_floor_w_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_cvt_d_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_cvt_w_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_cvt_l_s {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_c_f_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_un_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_eq_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ueq_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_olt_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ult_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ole_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ule_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_sf_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ngle_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_seq_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ngl_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_lt_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_nge_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_le_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ngt_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_add_d {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_sub_d {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_mul_d {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_div_d {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_sqrt_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_abs_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_mov_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_neg_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_round_l_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_trunc_l_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_ceil_l_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_floor_l_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_round_w_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_trunc_w_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_ceil_w_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_II")]
    core_floor_w_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_cvt_s_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_cvt_w_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_cvt_l_d {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_c_f_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_un_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_eq_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ueq_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_olt_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ult_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ole_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ule_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_df_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ngle_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_seq_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ngl_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_lt_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_nge_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_le_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_c_ngt_d {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    core_cvt_s_w {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_cvt_d_w {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_cvt_s_l {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    #[cfg(feature = "MIPS_III")]
    core_cvt_d_l {
        core_fd: Cop1,
        core_fs: Cop1,
    },
    core_mfc2 {
        core_rt: Gpr,
        core_cop2d: Cop2,
    },
    core_mtc2 {
        core_rt: Gpr,
        core_cop2d: Cop2,
    },
    core_cfc2 {
        core_rt: Gpr,
        core_cop2cd: Cop2Control,
    },
    core_ctc2 {
        core_rt: Gpr,
        core_cop2cd: Cop2Control,
    },
    #[cfg(feature = "RSP")]
    rsp_lbv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset7_rs: (u8, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_lsv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset8_rs: (u8, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_llv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset9_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_ldv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset10_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_lqv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_lrv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_lpv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset10_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_luv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset10_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_lhv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_lfv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_lwv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_ltv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_sbv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset7_rs: (u8, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_ssv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset8_rs: (u8, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_slv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset9_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_sdv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset10_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_sqv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_srv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_spv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset10_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_suv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset10_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_shv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_sfv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_swv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_stv {
        rsp_vt_elementlow: (RspVector, u8),
        rsp_offset11_rs: (u16, Gpr),
    },
    #[cfg(feature = "RSP")]
    rsp_mfc0 {
        core_rt: Gpr,
        rsp_cop0d: RspCop0,
    },
    #[cfg(feature = "RSP")]
    rsp_mtc0 {
        core_rt: Gpr,
        rsp_cop0d: RspCop0,
    },
    #[cfg(feature = "RSP")]
    rsp_mfc2 {
        core_rt: Gpr,
        rsp_vs_index: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_mtc2 {
        core_rt: Gpr,
        rsp_vs_index: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_cfc2 {
        core_rt: Gpr,
        rsp_cop2cd: RspCop2,
    },
    #[cfg(feature = "RSP")]
    rsp_ctc2 {
        core_rt: Gpr,
        rsp_cop2cd: RspCop2,
    },
    #[cfg(feature = "RSP")]
    rsp_vmulf {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmulu {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrndp {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmulq {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmudl {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmudm {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmudn {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmudh {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmacf {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmacu {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrndn {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmacq {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmadl {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmadm {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmadn {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmadh {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vadd {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vsub {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsut {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vabs {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vaddc {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vsubc {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vaddb {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsubb {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vaccb {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsucb {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsad {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsac {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsum {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vsar {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vacc {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vsuc {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vlt {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_veq {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vne {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vge {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vcl {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vch {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vcr {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmrg {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vand {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vnand {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vor {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vnor {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vxor {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vnxor {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_v056 {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_v057 {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrcp {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrcpl {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrcph {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vmov {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrsq {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrsql {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vrsqh {
        rsp_vd_de: (RspVector, u8),
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RSP")]
    rsp_vnop {},
    #[cfg(feature = "RspViceMsp")]
    rsp_vextt {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vextq {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vextn {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_v073 {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vinst {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vinsq {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vinsn {
        rsp_vd: RspVector,
        rsp_vs: RspVector,
        rsp_vt_elementhigh: (RspVector, u8),
    },
    #[cfg(feature = "RspViceMsp")]
    rsp_vnull {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_rtps {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_rtpt {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_dpcl {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_dpcs {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_dpct {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_intpl {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_ncs {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_nct {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_ncds {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_ncdt {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_nccs {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_ncct {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_cdp {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_cc {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_nclip {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_avsz3 {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_avsz4 {},
    #[cfg(feature = "R3000GTE")]
    r3000gte_mvmva {
        r3000gte_sf: u8,
        r3000gte_mx: u8,
        r3000gte_v: u8,
        r3000gte_cv: u8,
        r3000gte_lm: u8,
    },
    #[cfg(feature = "R3000GTE")]
    r3000gte_sqr {
        r3000gte_sf: u8,
    },
    #[cfg(feature = "R3000GTE")]
    r3000gte_op {
        r3000gte_sf: u8,
    },
    #[cfg(feature = "R3000GTE")]
    r3000gte_gpf {
        r3000gte_sf: u8,
    },
    #[cfg(feature = "R3000GTE")]
    r3000gte_gpl {
        r3000gte_sf: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_lv_s {
        r4000allegrex_s_vt_imm: R4000AllegrexS,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_sv_s {
        r4000allegrex_s_vt_imm: R4000AllegrexS,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_lv_q {
        r4000allegrex_q_vt_imm: R4000AllegrexV4D,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_sv_q {
        r4000allegrex_q_vt_imm: R4000AllegrexV4D,
        r4000allegrex_offset14_rs_maybe_wb: (u16, Gpr, bool),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_clz {
        core_rd: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_clo {
        core_rd: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_madd {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_maddu {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_msub {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_msubu {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_movz {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_movn {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_max {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_min {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_srl {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_rotr {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_srlv {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_rotrv {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_sleep {},
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_mfie {
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_mtie {
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_ext {
        core_rt: Gpr,
        core_rs: Gpr,
        r4000allegrex_pos: u8,
        r4000allegrex_size: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_ins {
        core_rt: Gpr,
        core_rs: Gpr,
        r4000allegrex_pos: u8,
        r4000allegrex_size_plus_pos: i8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_wsbh {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_wsbw {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_seb {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_seh {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_bitrev {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_bvf {
        r4000allegrex_imm3: u8,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_bvt {
        r4000allegrex_imm3: u8,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_bvfl {
        r4000allegrex_imm3: u8,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_bvtl {
        r4000allegrex_imm3: u8,
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_mfv {
        core_rt: Gpr,
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_mfvc {
        core_rt: Gpr,
        r4000allegrex_cop2cd: R4000AllegrexVfpuControl,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsync2 {},
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_mtv {
        core_rt: Gpr,
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_mtvc {
        core_rt: Gpr,
        r4000allegrex_cop2cd: R4000AllegrexVfpuControl,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vadd_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vadd_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vadd_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vadd_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsub_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsub_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsub_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsub_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsbn_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdiv_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdiv_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdiv_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdiv_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmul_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmul_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmul_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmul_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdot_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdot_t {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdot_q {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscl_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscl_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscl_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vhdp_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vhdp_t {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vhdp_q {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcrs_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vdet_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmp_s {
        r4000allegrex_vcmp_cond_s_maybe_vs_maybe_vt: (
            R4000AllegrexVCond,
            Option<R4000AllegrexS>,
            Option<R4000AllegrexS>,
        ),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmp_p {
        r4000allegrex_vcmp_cond_p_maybe_vs_maybe_vt: (
            R4000AllegrexVCond,
            Option<R4000AllegrexV2D>,
            Option<R4000AllegrexV2D>,
        ),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmp_t {
        r4000allegrex_vcmp_cond_t_maybe_vs_maybe_vt: (
            R4000AllegrexVCond,
            Option<R4000AllegrexV3D>,
            Option<R4000AllegrexV3D>,
        ),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmp_q {
        r4000allegrex_vcmp_cond_q_maybe_vs_maybe_vt: (
            R4000AllegrexVCond,
            Option<R4000AllegrexV4D>,
            Option<R4000AllegrexV4D>,
        ),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmin_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmin_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmin_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmin_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmax_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmax_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmax_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmax_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscmp_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscmp_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscmp_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vscmp_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsge_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsge_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsge_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsge_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vslt_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vslt_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vslt_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vslt_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vwbn_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_bn: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmov_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmov_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmov_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmov_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vabs_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vabs_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vabs_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vabs_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vneg_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vneg_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vneg_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vneg_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vidt_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vidt_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat0_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat0_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat0_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat0_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat1_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat1_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat1_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsat1_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vzero_s {
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vzero_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vzero_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vzero_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vone_s {
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vone_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vone_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vone_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrcp_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrcp_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrcp_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrcp_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrsq_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrsq_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrsq_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrsq_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsin_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsin_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsin_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsin_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcos_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcos_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcos_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcos_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vexp2_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vexp2_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vexp2_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vexp2_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vlog2_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vlog2_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vlog2_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vlog2_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsqrt_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsqrt_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsqrt_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsqrt_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vasin_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vasin_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vasin_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vasin_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnrcp_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnrcp_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnrcp_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnrcp_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnsin_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnsin_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnsin_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnsin_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrexp2_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrexp2_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrexp2_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrexp2_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrnds_s {
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndi_s {
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndi_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndi_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndi_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf1_s {
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf1_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf1_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf1_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf2_s {
        r4000allegrex_s_vd: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf2_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf2_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrndf2_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2h_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2h_q {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vh2f_s {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vh2f_p {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsbz_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vlgb_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vuc2ifs_s {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vc2i_s {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vus2i_s {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vus2i_p {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vs2i_s {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vs2i_p {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2uc_q {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2c_q {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2us_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2us_q {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2s_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2s_q {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsrt1_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsrt2_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vbfy1_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vbfy1_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vbfy2_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vocp_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vocp_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vocp_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vocp_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsocp_s {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsocp_p {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vfad_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vfad_t {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vfad_q {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vavg_p {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vavg_t {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vavg_q {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsrt3_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsrt4_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsgn_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsgn_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsgn_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsgn_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmfvc {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_cop2cs: R4000AllegrexVfpuControl,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmtvc {
        r4000allegrex_cop2cd: R4000AllegrexVfpuControl,
        r4000allegrex_s_vs: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vt4444_q {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vt5551_q {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vt5650_q {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcst_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_vconstant: R4000AllegrexVConstant,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcst_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_vconstant: R4000AllegrexVConstant,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcst_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_vconstant: R4000AllegrexVConstant,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcst_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_vconstant: R4000AllegrexVConstant,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2in_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2in_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2in_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2in_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iz_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iz_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iz_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iz_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iu_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iu_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iu_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2iu_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2id_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2id_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2id_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vf2id_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2f_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2f_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2f_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vi2f_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_power_of_two: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovt_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovt_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovt_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovt_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovf_s {
        r4000allegrex_s_vd: R4000AllegrexS,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovf_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_p_vs: R4000AllegrexV2D,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovf_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcmovf_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_vfpu_cc_bit: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_lvl_q {
        r4000allegrex_q_vt_imm: R4000AllegrexV4D,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_lvr_q {
        r4000allegrex_q_vt_imm: R4000AllegrexV4D,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vpfxs {
        r4000allegrex_rpx: R4000AllegrexPrefixSrc,
        r4000allegrex_rpy: R4000AllegrexPrefixSrc,
        r4000allegrex_rpz: R4000AllegrexPrefixSrc,
        r4000allegrex_rpw: R4000AllegrexPrefixSrc,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vpfxt {
        r4000allegrex_rpx: R4000AllegrexPrefixSrc,
        r4000allegrex_rpy: R4000AllegrexPrefixSrc,
        r4000allegrex_rpz: R4000AllegrexPrefixSrc,
        r4000allegrex_rpw: R4000AllegrexPrefixSrc,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vpfxd {
        r4000allegrex_wpx: R4000AllegrexPrefixDst,
        r4000allegrex_wpy: R4000AllegrexPrefixDst,
        r4000allegrex_wpz: R4000AllegrexPrefixDst,
        r4000allegrex_wpw: R4000AllegrexPrefixDst,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_viim_s {
        r4000allegrex_s_vt: R4000AllegrexS,
        r4000allegrex_int16: i16,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vfim_s {
        r4000allegrex_s_vt: R4000AllegrexS,
        r4000allegrex_float16: OrderedFloat<f32>,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmmul_p {
        r4000allegrex_mp_vd: R4000AllegrexM2x2,
        r4000allegrex_mp_vs_transpose: R4000AllegrexM2x2,
        r4000allegrex_mp_vt: R4000AllegrexM2x2,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmmul_t {
        r4000allegrex_mt_vd: R4000AllegrexM3x3,
        r4000allegrex_mt_vs_transpose: R4000AllegrexM3x3,
        r4000allegrex_mt_vt: R4000AllegrexM3x3,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmmul_q {
        r4000allegrex_mq_vd: R4000AllegrexM4x4,
        r4000allegrex_mq_vs_transpose: R4000AllegrexM4x4,
        r4000allegrex_mq_vt: R4000AllegrexM4x4,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vhtfm2_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_mp_vs: R4000AllegrexM2x2,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vtfm2_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_mp_vs: R4000AllegrexM2x2,
        r4000allegrex_p_vt: R4000AllegrexV2D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vhtfm3_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_mt_vs: R4000AllegrexM3x3,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vtfm3_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_mt_vs: R4000AllegrexM3x3,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vhtfm4_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_mq_vs: R4000AllegrexM4x4,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vtfm4_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_mq_vs: R4000AllegrexM4x4,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmscl_p {
        r4000allegrex_mp_vd: R4000AllegrexM2x2,
        r4000allegrex_mp_vs: R4000AllegrexM2x2,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmscl_t {
        r4000allegrex_mt_vd: R4000AllegrexM3x3,
        r4000allegrex_mt_vs: R4000AllegrexM3x3,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmscl_q {
        r4000allegrex_mq_vd: R4000AllegrexM4x4,
        r4000allegrex_mq_vs: R4000AllegrexM4x4,
        r4000allegrex_s_vt: R4000AllegrexS,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vcrsp_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_t_vs: R4000AllegrexV3D,
        r4000allegrex_t_vt: R4000AllegrexV3D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vqmul_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_q_vs: R4000AllegrexV4D,
        r4000allegrex_q_vt: R4000AllegrexV4D,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrot_p {
        r4000allegrex_p_vd: R4000AllegrexV2D,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_p_vrot_code: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrot_t {
        r4000allegrex_t_vd: R4000AllegrexV3D,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_t_vrot_code: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vrot_q {
        r4000allegrex_q_vd: R4000AllegrexV4D,
        r4000allegrex_s_vs: R4000AllegrexS,
        r4000allegrex_q_vrot_code: u8,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmmov_p {
        r4000allegrex_mp_vd: R4000AllegrexM2x2,
        r4000allegrex_mp_vs: R4000AllegrexM2x2,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmmov_t {
        r4000allegrex_mt_vd: R4000AllegrexM3x3,
        r4000allegrex_mt_vs: R4000AllegrexM3x3,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmmov_q {
        r4000allegrex_mq_vd: R4000AllegrexM4x4,
        r4000allegrex_mq_vs: R4000AllegrexM4x4,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmidt_p {
        r4000allegrex_mp_vd: R4000AllegrexM2x2,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmidt_t {
        r4000allegrex_mt_vd: R4000AllegrexM3x3,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmidt_q {
        r4000allegrex_mq_vd: R4000AllegrexM4x4,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmzero_p {
        r4000allegrex_mp_vd: R4000AllegrexM2x2,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmzero_t {
        r4000allegrex_mt_vd: R4000AllegrexM3x3,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmzero_q {
        r4000allegrex_mq_vd: R4000AllegrexM4x4,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmone_p {
        r4000allegrex_mp_vd: R4000AllegrexM2x2,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmone_t {
        r4000allegrex_mt_vd: R4000AllegrexM3x3,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vmone_q {
        r4000allegrex_mq_vd: R4000AllegrexM4x4,
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_svl_q {
        r4000allegrex_q_vt_imm: R4000AllegrexV4D,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_svr_q {
        r4000allegrex_q_vt_imm: R4000AllegrexV4D,
        r4000allegrex_offset14_rs: (u16, Gpr),
    },
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vnop {},
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vsync {},
    #[cfg(feature = "R4000ALLEGREX")]
    r4000allegrex_vflush {},
    #[cfg(feature = "R5900EE")]
    r5900ee_lq {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_sq {
        core_rt: Gpr,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_lqc2 {
        r5900ee_vft: R5900EEVF,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_sqc2 {
        r5900ee_vft: R5900EEVF,
        core_imm_rs: (i16, Gpr),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_sync_p {},
    #[cfg(feature = "R5900EE")]
    r5900ee_mult {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mfsa {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mtsa {
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mtsab {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mtsah {
        core_rs: Gpr,
        core_imm_i16: i16,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ei {},
    #[cfg(feature = "R5900EE")]
    r5900ee_di {},
    #[cfg(feature = "R5900EE")]
    r5900ee_c1__sqrt_s {
        core_copraw: u32,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_rsqrt_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_adda_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_suba_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mula_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_madd_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_msub_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_madda_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_msuba_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_max_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_min_s {
        core_fd: Cop1,
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_c_lt_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_c_le_s {
        core_fs: Cop1,
        core_ft: Cop1,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_qmfc2_ni {
        core_rt: Gpr,
        r5900ee_vfs: R5900EEVF,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_cfc2_ni {
        core_rt: Gpr,
        r5900ee_vis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_qmtc2_ni {
        core_rt: Gpr,
        r5900ee_vfs: R5900EEVF,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ctc2_ni {
        core_rt: Gpr,
        r5900ee_vis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_qmfc2_i {
        core_rt: Gpr,
        r5900ee_vfs: R5900EEVF,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_cfc2_i {
        core_rt: Gpr,
        r5900ee_vis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_qmtc2_i {
        core_rt: Gpr,
        r5900ee_vfs: R5900EEVF,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ctc2_i {
        core_rt: Gpr,
        r5900ee_vis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_bc2f {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_bc2t {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_bc2fl {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_bc2tl {
        core_branch_target_label: VramOffset,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddx {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddy {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubx {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsuby {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddx {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddy {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubx {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsuby {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaxx {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaxy {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaxz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaxw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vminix {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vminiy {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vminiz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vminiw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulx {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmuly {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulz {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulw {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulq {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaxi {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmuli {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vminii {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddq {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddq {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddi {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddi {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubq {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubq {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubi {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubi {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vadd {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmadd {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmul {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmax {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsub {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsub {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vopmsub {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmini {
        r5900ee_vfdxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viadd {
        r5900ee_vid: R5900EEVI,
        r5900ee_vis: R5900EEVI,
        r5900ee_vit: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_visub {
        r5900ee_vid: R5900EEVI,
        r5900ee_vis: R5900EEVI,
        r5900ee_vit: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viaddi {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis: R5900EEVI,
        r5900ee_imm5: i8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viand {
        r5900ee_vid: R5900EEVI,
        r5900ee_vis: R5900EEVI,
        r5900ee_vit: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vior {
        r5900ee_vid: R5900EEVI,
        r5900ee_vis: R5900EEVI,
        r5900ee_vit: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vcallms {
        r5900ee_imm15: u16,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vcallmsr {
        r5900ee_vis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddax {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vadday {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddaz {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddaw {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubax {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubay {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubaz {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubaw {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddax {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmadday {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddaz {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddaw {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubax {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubay {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubaz {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubaw {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vitof0 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vitof4 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vitof12 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vitof15 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vftoi0 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vftoi4 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vftoi12 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vftoi15 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulax {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulay {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulaz {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulaw {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulaq {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vabs {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmulai {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vclipw {
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftn: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddaq {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddaq {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vaddai {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmaddai {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubaq {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubaq {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_Q: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsubai {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsubai {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_I: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vadda {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vftxyzw_inv_vfs: (R5900EEVF, R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw_inv_vft: (R5900EEVF, R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmadda {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmula {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsuba {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmsuba {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vftxyzw_inv_vfs: (R5900EEVF, R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw_inv_vft: (R5900EEVF, R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vopmula {
        r5900ee_ACCxyzw: (bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vnop {},
    #[cfg(feature = "R5900EE")]
    r5900ee_vmove {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmr32 {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vlqi {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vis_postincr: (R5900EEVI, ()),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsqi {
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vit_postincr: (R5900EEVI, ()),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vlqd {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vis_predecr: ((), R5900EEVI),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsqd {
        r5900ee_vfsxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vit_predecr: ((), R5900EEVI),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vdiv {
        r5900ee_Q: (),
        r5900ee_vfsl: (R5900EEVF, u8),
        r5900ee_vftm: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vsqrt {
        r5900ee_Q: (),
        r5900ee_vftm: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vrsqrt {
        r5900ee_Q: (),
        r5900ee_vfsl: (R5900EEVF, u8),
        r5900ee_vftm: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vwaitq {},
    #[cfg(feature = "R5900EE")]
    r5900ee_vmtir {
        r5900ee_vit: R5900EEVI,
        r5900ee_vfsl: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vmfir {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_vis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vrnext {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_R: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vrget {
        r5900ee_vftxyzw: (R5900EEVF, bool, bool, bool, bool),
        r5900ee_R: (),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vrinit {
        r5900ee_R: (),
        r5900ee_vfsl: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vrxor {
        r5900ee_R: (),
        r5900ee_vfsl: (R5900EEVF, u8),
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vilwr_w {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vilwr_z {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vilwr_y {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_vilwr_x {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viswr_w {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viswr_z {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viswr_y {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_viswr_x {
        r5900ee_vit: R5900EEVI,
        r5900ee_vis_parenthesis: R5900EEVI,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_madd {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_maddu {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_plzcw {
        core_rd: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mfhi1 {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mthi1 {
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mflo1 {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mtlo1 {
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_mult1 {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_multu1 {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_div1 {
        core_zero: (),
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_divu1 {
        core_zero: (),
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_madd1 {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_maddu1 {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psllh {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psrlh {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psrah {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psllw {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psrlw {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psraw {
        core_rd: Gpr,
        core_rt: Gpr,
        core_sa: u8,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pcgtw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmaxw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pcgth {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmaxh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pcgtb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddsw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubsw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pextlw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ppacw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddsh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubsh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pextlh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ppach {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddsb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubsb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pextlb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ppacb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pext5 {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_ppac5 {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pabsw {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pceqw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pminw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_padsbh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pabsh {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pceqh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pminh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pceqb {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_padduw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubuw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pextuw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_padduh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubuh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pextuh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_paddub {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psubub {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pextub {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_qfsrv {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmaddw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psllvw {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psrlvw {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmsubw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmfhi {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmflo {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pinth {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmultw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pdivw {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pcpyld {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmaddh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_phmadh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pand {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pxor {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmsubh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_phmsbh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pexeh {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_prevh {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmulth {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pdivbw {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pexew {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_prot3w {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmadduw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_psravw {
        core_rd: Gpr,
        core_rt: Gpr,
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmthi {
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmtlo {
        core_rs: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pinteh {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmultuw {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pdivuw {
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pcpyud {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_por {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pnor {
        core_rd: Gpr,
        core_rs: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pexch {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pcpyh {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pexcw {
        core_rd: Gpr,
        core_rt: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmfhl_lw {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmfhl_uw {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmfhl_slw {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmfhl_lh {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmfhl_sh {
        core_rd: Gpr,
    },
    #[cfg(feature = "R5900EE")]
    r5900ee_pmthl_lw {
        core_rs: Gpr,
    },
}

impl ValuedOpcode {
    pub(crate) fn new(instr: &Instruction) -> Self {
        let field = instr.field();
        let opcode = instr.opcode();

        match opcode {
            Opcode::ALL_INVALID => Self::ALL_INVALID {},
            Opcode::core_j => Self::core_j {
                core_label: instr.get_instr_index_as_vram_impl(),
            },
            Opcode::core_jal => Self::core_jal {
                core_label: instr.get_instr_index_as_vram_impl(),
            },
            Opcode::core_beq => Self::core_beq {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bne => Self::core_bne {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_beql => Self::core_beql {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bnel => Self::core_bnel {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_blez => Self::core_blez {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_blezl => Self::core_blezl {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bgtz => Self::core_bgtz {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bgtzl => Self::core_bgtzl {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_addi => Self::core_addi {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            Opcode::core_addiu => Self::core_addiu {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            Opcode::core_slti => Self::core_slti {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            Opcode::core_sltiu => Self::core_sltiu {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            Opcode::core_andi => Self::core_andi {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_u16: field.imm_u16_impl(),
            },
            Opcode::core_ori => Self::core_ori {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_u16: field.imm_u16_impl(),
            },
            Opcode::core_xori => Self::core_xori {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_u16: field.imm_u16_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_daddi => Self::core_daddi {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_daddiu => Self::core_daddiu {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            Opcode::core_lui => Self::core_lui {
                core_rt: field.rt_impl(),
                core_imm_u16: field.imm_u16_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ldl => Self::core_ldl {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ldr => Self::core_ldr {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lb => Self::core_lb {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lh => Self::core_lh {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lwl => Self::core_lwl {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lw => Self::core_lw {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lbu => Self::core_lbu {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lhu => Self::core_lhu {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lwr => Self::core_lwr {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_lwu => Self::core_lwu {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_sb => Self::core_sb {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_sh => Self::core_sh {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_swl => Self::core_swl {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_sw => Self::core_sw {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_sdl => Self::core_sdl {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_sdr => Self::core_sdr {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_swr => Self::core_swr {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_ll => Self::core_ll {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_IV")]
            Opcode::core_pref => Self::core_pref {
                core_hint: field.hint_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_lld => Self::core_lld {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ld => Self::core_ld {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_sc => Self::core_sc {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_scd => Self::core_scd {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_sd => Self::core_sd {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_cache => Self::core_cache {
                core_op: field.op_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lwc1 => Self::core_lwc1 {
                core_ft: field.ft_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_ldc1 => Self::core_ldc1 {
                core_ft: field.ft_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_swc1 => Self::core_swc1 {
                core_ft: field.ft_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_sdc1 => Self::core_sdc1 {
                core_ft: field.ft_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_lwc2 => Self::core_lwc2 {
                core_cop2t: field.cop2t_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_ldc2 => Self::core_ldc2 {
                core_cop2t: field.cop2t_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_swc2 => Self::core_swc2 {
                core_cop2t: field.cop2t_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_sdc2 => Self::core_sdc2 {
                core_cop2t: field.cop2t_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            Opcode::core_b => Self::core_b {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_beqz => Self::core_beqz {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bnez => Self::core_bnez {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_beqzl => Self::core_beqzl {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bnezl => Self::core_bnezl {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_sll => Self::core_sll {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            Opcode::core_srl => Self::core_srl {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            Opcode::core_sra => Self::core_sra {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsll => Self::core_dsll {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsrl => Self::core_dsrl {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsra => Self::core_dsra {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsll32 => Self::core_dsll32 {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsrl32 => Self::core_dsrl32 {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsra32 => Self::core_dsra32 {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsllv => Self::core_dsllv {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsrlv => Self::core_dsrlv {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsrav => Self::core_dsrav {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            Opcode::core_sllv => Self::core_sllv {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            Opcode::core_srlv => Self::core_srlv {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            Opcode::core_srav => Self::core_srav {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            Opcode::core_mthi => Self::core_mthi {
                core_rs: field.rs_impl(),
            },
            Opcode::core_mtlo => Self::core_mtlo {
                core_rs: field.rs_impl(),
            },
            Opcode::core_jr => Self::core_jr {
                core_rs: field.rs_impl(),
            },
            Opcode::core_jalr => {
                let rd = field.rd_impl();
                let reg = if rd.holds_return_address(instr.abi()) {
                    None
                } else {
                    Some(rd)
                };
                Self::core_jalr {
                    core_maybe_rd_rs: (reg, field.rs_impl()),
                }
            }
            Opcode::core_mfhi => Self::core_mfhi {
                core_rd: field.rd_impl(),
            },
            Opcode::core_mflo => Self::core_mflo {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "MIPS_IV")]
            Opcode::core_movz => Self::core_movz {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_IV")]
            Opcode::core_movn => Self::core_movn {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_div => Self::core_div {
                core_maybe_zero_rs: ((), field.rs_impl()),
                core_rt: field.rt_impl(),
            },
            Opcode::core_divu => Self::core_divu {
                core_maybe_zero_rs: ((), field.rs_impl()),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ddiv => Self::core_ddiv {
                core_maybe_zero_rs: ((), field.rs_impl()),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ddivu => Self::core_ddivu {
                core_maybe_zero_rs: ((), field.rs_impl()),
                core_rt: field.rt_impl(),
            },
            Opcode::core_add => Self::core_add {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_addu => Self::core_addu {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_sub => Self::core_sub {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_subu => Self::core_subu {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_and => Self::core_and {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_or => Self::core_or {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_xor => Self::core_xor {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_nor => Self::core_nor {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_slt => Self::core_slt {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_sltu => Self::core_sltu {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dadd => Self::core_dadd {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_daddu => Self::core_daddu {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsub => Self::core_dsub {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dsubu => Self::core_dsubu {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_syscall => Self::core_syscall {
                core_code_lower: field.code_lower_impl(),
            },
            Opcode::core_break => Self::core_break {
                core_code: (
                    field.code_upper_impl(),
                    NonZeroU16::new(field.code_lower_impl()),
                ),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_sync => Self::core_sync {},
            Opcode::core_mult => Self::core_mult {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_multu => Self::core_multu {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dmult => Self::core_dmult {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dmultu => Self::core_dmultu {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tge => Self::core_tge {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_code_lower: field.code_lower_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tgeu => Self::core_tgeu {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_code_lower: field.code_lower_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tlt => Self::core_tlt {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_code_lower: field.code_lower_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tltu => Self::core_tltu {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_code_lower: field.code_lower_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_teq => Self::core_teq {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_code_lower: field.code_lower_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tne => Self::core_tne {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
                core_code_lower: field.code_lower_impl(),
            },
            Opcode::core_nop => Self::core_nop {},
            Opcode::core_not => Self::core_not {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
            },
            Opcode::core_neg => Self::core_neg {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_negu => Self::core_negu {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            Opcode::core_bltz => Self::core_bltz {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bgez => Self::core_bgez {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bltzl => Self::core_bltzl {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bgezl => Self::core_bgezl {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tgei => Self::core_tgei {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tgeiu => Self::core_tgeiu {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tlti => Self::core_tlti {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tltiu => Self::core_tltiu {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_teqi => Self::core_teqi {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_tnei => Self::core_tnei {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            Opcode::core_bltzal => Self::core_bltzal {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bgezal => Self::core_bgezal {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bltzall => Self::core_bltzall {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bgezall => Self::core_bgezall {
                core_rs: field.rs_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bal => Self::core_bal {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_mfc0 => Self::core_mfc0 {
                core_rt: field.rt_impl(),
                core_cop0d: field.cop0d_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dmfc0 => Self::core_dmfc0 {
                core_rt: field.rt_impl(),
                core_cop0d: field.cop0d_impl(),
            },
            Opcode::core_cfc0 => Self::core_cfc0 {
                core_rt: field.rt_impl(),
                core_cop0cd: field.cop0cd_impl(),
            },
            Opcode::core_mtc0 => Self::core_mtc0 {
                core_rt: field.rt_impl(),
                core_cop0d: field.cop0d_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dmtc0 => Self::core_dmtc0 {
                core_rt: field.rt_impl(),
                core_cop0d: field.cop0d_impl(),
            },
            Opcode::core_ctc0 => Self::core_ctc0 {
                core_rt: field.rt_impl(),
                core_cop0cd: field.cop0cd_impl(),
            },
            Opcode::core_bc0f => Self::core_bc0f {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bc0t => Self::core_bc0t {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bc0fl => Self::core_bc0fl {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bc0tl => Self::core_bc0tl {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_tlbr => Self::core_tlbr {},
            Opcode::core_tlbwi => Self::core_tlbwi {},
            Opcode::core_tlbwr => Self::core_tlbwr {},
            Opcode::core_tlbp => Self::core_tlbp {},
            Opcode::core_rfe => Self::core_rfe {},
            #[cfg(feature = "MIPS_III")]
            Opcode::core_eret => Self::core_eret {},
            Opcode::core_mfc1 => Self::core_mfc1 {
                core_rt: field.rt_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dmfc1 => Self::core_dmfc1 {
                core_rt: field.rt_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_mtc1 => Self::core_mtc1 {
                core_rt: field.rt_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_dmtc1 => Self::core_dmtc1 {
                core_rt: field.rt_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_cfc1 => Self::core_cfc1 {
                core_rt: field.rt_impl(),
                core_cop1cs: field.cop1cs_impl(),
            },
            Opcode::core_ctc1 => Self::core_ctc1 {
                core_rt: field.rt_impl(),
                core_cop1cs: field.cop1cs_impl(),
            },
            Opcode::core_bc1f => Self::core_bc1f {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_bc1t => Self::core_bc1t {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bc1fl => Self::core_bc1fl {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_bc1tl => Self::core_bc1tl {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            Opcode::core_add_s => Self::core_add_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_sub_s => Self::core_sub_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_mul_s => Self::core_mul_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_div_s => Self::core_div_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_sqrt_s => Self::core_sqrt_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_abs_s => Self::core_abs_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_mov_s => Self::core_mov_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_neg_s => Self::core_neg_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_round_l_s => Self::core_round_l_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_trunc_l_s => Self::core_trunc_l_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ceil_l_s => Self::core_ceil_l_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_floor_l_s => Self::core_floor_l_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_round_w_s => Self::core_round_w_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_trunc_w_s => Self::core_trunc_w_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_ceil_w_s => Self::core_ceil_w_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_floor_w_s => Self::core_floor_w_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_cvt_d_s => Self::core_cvt_d_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_cvt_w_s => Self::core_cvt_w_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_cvt_l_s => Self::core_cvt_l_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_c_f_s => Self::core_c_f_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_un_s => Self::core_c_un_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_eq_s => Self::core_c_eq_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ueq_s => Self::core_c_ueq_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_olt_s => Self::core_c_olt_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ult_s => Self::core_c_ult_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ole_s => Self::core_c_ole_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ule_s => Self::core_c_ule_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_sf_s => Self::core_c_sf_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ngle_s => Self::core_c_ngle_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_seq_s => Self::core_c_seq_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ngl_s => Self::core_c_ngl_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_lt_s => Self::core_c_lt_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_nge_s => Self::core_c_nge_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_le_s => Self::core_c_le_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ngt_s => Self::core_c_ngt_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_add_d => Self::core_add_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_sub_d => Self::core_sub_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_mul_d => Self::core_mul_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_div_d => Self::core_div_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_sqrt_d => Self::core_sqrt_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_abs_d => Self::core_abs_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_mov_d => Self::core_mov_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_neg_d => Self::core_neg_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_round_l_d => Self::core_round_l_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_trunc_l_d => Self::core_trunc_l_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_ceil_l_d => Self::core_ceil_l_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_floor_l_d => Self::core_floor_l_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_round_w_d => Self::core_round_w_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_trunc_w_d => Self::core_trunc_w_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_ceil_w_d => Self::core_ceil_w_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_II")]
            Opcode::core_floor_w_d => Self::core_floor_w_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_cvt_s_d => Self::core_cvt_s_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_cvt_w_d => Self::core_cvt_w_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_cvt_l_d => Self::core_cvt_l_d {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_c_f_d => Self::core_c_f_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_un_d => Self::core_c_un_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_eq_d => Self::core_c_eq_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ueq_d => Self::core_c_ueq_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_olt_d => Self::core_c_olt_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ult_d => Self::core_c_ult_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ole_d => Self::core_c_ole_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ule_d => Self::core_c_ule_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_df_d => Self::core_c_df_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ngle_d => Self::core_c_ngle_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_seq_d => Self::core_c_seq_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ngl_d => Self::core_c_ngl_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_lt_d => Self::core_c_lt_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_nge_d => Self::core_c_nge_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_le_d => Self::core_c_le_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_c_ngt_d => Self::core_c_ngt_d {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            Opcode::core_cvt_s_w => Self::core_cvt_s_w {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_cvt_d_w => Self::core_cvt_d_w {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_cvt_s_l => Self::core_cvt_s_l {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            #[cfg(feature = "MIPS_III")]
            Opcode::core_cvt_d_l => Self::core_cvt_d_l {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
            },
            Opcode::core_mfc2 => Self::core_mfc2 {
                core_rt: field.rt_impl(),
                core_cop2d: field.cop2d_impl(),
            },
            Opcode::core_mtc2 => Self::core_mtc2 {
                core_rt: field.rt_impl(),
                core_cop2d: field.cop2d_impl(),
            },
            Opcode::core_cfc2 => Self::core_cfc2 {
                core_rt: field.rt_impl(),
                core_cop2cd: field.cop2cd_impl(),
            },
            Opcode::core_ctc2 => Self::core_ctc2 {
                core_rt: field.rt_impl(),
                core_cop2cd: field.cop2cd_impl(),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lbv => Self::rsp_lbv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset7_rs: (field.rsp_offset7_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lsv => Self::rsp_lsv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset8_rs: (field.rsp_offset8_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_llv => Self::rsp_llv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset9_rs: (field.rsp_offset9_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_ldv => Self::rsp_ldv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset10_rs: (field.rsp_offset10_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lqv => Self::rsp_lqv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lrv => Self::rsp_lrv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lpv => Self::rsp_lpv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset10_rs: (field.rsp_offset10_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_luv => Self::rsp_luv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset10_rs: (field.rsp_offset10_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lhv => Self::rsp_lhv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_lfv => Self::rsp_lfv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_lwv => Self::rsp_lwv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_ltv => Self::rsp_ltv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_sbv => Self::rsp_sbv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset7_rs: (field.rsp_offset7_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_ssv => Self::rsp_ssv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset8_rs: (field.rsp_offset8_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_slv => Self::rsp_slv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset9_rs: (field.rsp_offset9_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_sdv => Self::rsp_sdv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset10_rs: (field.rsp_offset10_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_sqv => Self::rsp_sqv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_srv => Self::rsp_srv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_spv => Self::rsp_spv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset10_rs: (field.rsp_offset10_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_suv => Self::rsp_suv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset10_rs: (field.rsp_offset10_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_shv => Self::rsp_shv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_sfv => Self::rsp_sfv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_swv => Self::rsp_swv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_stv => Self::rsp_stv {
                rsp_vt_elementlow: (field.rsp_vt_impl(), field.rsp_elementlow_impl()),
                rsp_offset11_rs: (field.rsp_offset11_impl(), field.rs_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_mfc0 => Self::rsp_mfc0 {
                core_rt: field.rt_impl(),
                rsp_cop0d: field.rsp_cop0d_impl(),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_mtc0 => Self::rsp_mtc0 {
                core_rt: field.rt_impl(),
                rsp_cop0d: field.rsp_cop0d_impl(),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_mfc2 => Self::rsp_mfc2 {
                core_rt: field.rt_impl(),
                rsp_vs_index: (field.rsp_vs_impl(), field.rsp_index_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_mtc2 => Self::rsp_mtc2 {
                core_rt: field.rt_impl(),
                rsp_vs_index: (field.rsp_vs_impl(), field.rsp_index_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_cfc2 => Self::rsp_cfc2 {
                core_rt: field.rt_impl(),
                rsp_cop2cd: field.rsp_cop2cd_impl(),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_ctc2 => Self::rsp_ctc2 {
                core_rt: field.rt_impl(),
                rsp_cop2cd: field.rsp_cop2cd_impl(),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmulf => Self::rsp_vmulf {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmulu => Self::rsp_vmulu {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrndp => Self::rsp_vrndp {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmulq => Self::rsp_vmulq {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmudl => Self::rsp_vmudl {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmudm => Self::rsp_vmudm {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmudn => Self::rsp_vmudn {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmudh => Self::rsp_vmudh {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmacf => Self::rsp_vmacf {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmacu => Self::rsp_vmacu {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrndn => Self::rsp_vrndn {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmacq => Self::rsp_vmacq {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmadl => Self::rsp_vmadl {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmadm => Self::rsp_vmadm {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmadn => Self::rsp_vmadn {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmadh => Self::rsp_vmadh {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vadd => Self::rsp_vadd {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vsub => Self::rsp_vsub {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsut => Self::rsp_vsut {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vabs => Self::rsp_vabs {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vaddc => Self::rsp_vaddc {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vsubc => Self::rsp_vsubc {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vaddb => Self::rsp_vaddb {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsubb => Self::rsp_vsubb {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vaccb => Self::rsp_vaccb {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsucb => Self::rsp_vsucb {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsad => Self::rsp_vsad {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsac => Self::rsp_vsac {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsum => Self::rsp_vsum {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vsar => Self::rsp_vsar {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vacc => Self::rsp_vacc {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vsuc => Self::rsp_vsuc {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vlt => Self::rsp_vlt {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_veq => Self::rsp_veq {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vne => Self::rsp_vne {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vge => Self::rsp_vge {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vcl => Self::rsp_vcl {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vch => Self::rsp_vch {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vcr => Self::rsp_vcr {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmrg => Self::rsp_vmrg {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vand => Self::rsp_vand {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vnand => Self::rsp_vnand {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vor => Self::rsp_vor {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vnor => Self::rsp_vnor {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vxor => Self::rsp_vxor {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vnxor => Self::rsp_vnxor {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_v056 => Self::rsp_v056 {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_v057 => Self::rsp_v057 {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrcp => Self::rsp_vrcp {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrcpl => Self::rsp_vrcpl {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrcph => Self::rsp_vrcph {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vmov => Self::rsp_vmov {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrsq => Self::rsp_vrsq {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrsql => Self::rsp_vrsql {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vrsqh => Self::rsp_vrsqh {
                rsp_vd_de: (field.rsp_vd_impl(), field.rsp_de_impl()),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RSP")]
            Opcode::rsp_vnop => Self::rsp_vnop {},
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vextt => Self::rsp_vextt {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vextq => Self::rsp_vextq {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vextn => Self::rsp_vextn {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_v073 => Self::rsp_v073 {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vinst => Self::rsp_vinst {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vinsq => Self::rsp_vinsq {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vinsn => Self::rsp_vinsn {
                rsp_vd: field.rsp_vd_impl(),
                rsp_vs: field.rsp_vs_impl(),
                rsp_vt_elementhigh: (field.rsp_vt_impl(), field.rsp_elementhigh_impl()),
            },
            #[cfg(feature = "RspViceMsp")]
            Opcode::rsp_vnull => Self::rsp_vnull {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_rtps => Self::r3000gte_rtps {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_rtpt => Self::r3000gte_rtpt {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_dpcl => Self::r3000gte_dpcl {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_dpcs => Self::r3000gte_dpcs {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_dpct => Self::r3000gte_dpct {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_intpl => Self::r3000gte_intpl {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_ncs => Self::r3000gte_ncs {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_nct => Self::r3000gte_nct {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_ncds => Self::r3000gte_ncds {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_ncdt => Self::r3000gte_ncdt {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_nccs => Self::r3000gte_nccs {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_ncct => Self::r3000gte_ncct {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_cdp => Self::r3000gte_cdp {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_cc => Self::r3000gte_cc {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_nclip => Self::r3000gte_nclip {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_avsz3 => Self::r3000gte_avsz3 {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_avsz4 => Self::r3000gte_avsz4 {},
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_mvmva => Self::r3000gte_mvmva {
                r3000gte_sf: field.r3000gte_sf_impl(),
                r3000gte_mx: field.r3000gte_mx_impl(),
                r3000gte_v: field.r3000gte_v_impl(),
                r3000gte_cv: field.r3000gte_cv_impl(),
                r3000gte_lm: field.r3000gte_lm_impl(),
            },
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_sqr => Self::r3000gte_sqr {
                r3000gte_sf: field.r3000gte_sf_impl(),
            },
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_op => Self::r3000gte_op {
                r3000gte_sf: field.r3000gte_sf_impl(),
            },
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_gpf => Self::r3000gte_gpf {
                r3000gte_sf: field.r3000gte_sf_impl(),
            },
            #[cfg(feature = "R3000GTE")]
            Opcode::r3000gte_gpl => Self::r3000gte_gpl {
                r3000gte_sf: field.r3000gte_sf_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_lv_s => Self::r4000allegrex_lv_s {
                r4000allegrex_s_vt_imm: field.r4000allegrex_s_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_sv_s => Self::r4000allegrex_sv_s {
                r4000allegrex_s_vt_imm: field.r4000allegrex_s_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_lv_q => Self::r4000allegrex_lv_q {
                r4000allegrex_q_vt_imm: field.r4000allegrex_q_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_sv_q => Self::r4000allegrex_sv_q {
                r4000allegrex_q_vt_imm: field.r4000allegrex_q_vt_imm_impl(),
                r4000allegrex_offset14_rs_maybe_wb: (
                    field.r4000allegrex_offset14_impl(),
                    field.rs_impl(),
                    field.r4000allegrex_wb_impl(),
                ),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_clz => Self::r4000allegrex_clz {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_clo => Self::r4000allegrex_clo {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_madd => Self::r4000allegrex_madd {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_maddu => Self::r4000allegrex_maddu {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_msub => Self::r4000allegrex_msub {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_msubu => Self::r4000allegrex_msubu {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_movz => Self::r4000allegrex_movz {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_movn => Self::r4000allegrex_movn {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_max => Self::r4000allegrex_max {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_min => Self::r4000allegrex_min {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_srl => Self::r4000allegrex_srl {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_rotr => Self::r4000allegrex_rotr {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_srlv => Self::r4000allegrex_srlv {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_rotrv => Self::r4000allegrex_rotrv {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_sleep => Self::r4000allegrex_sleep {},
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_mfie => Self::r4000allegrex_mfie {
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_mtie => Self::r4000allegrex_mtie {
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_ext => Self::r4000allegrex_ext {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                r4000allegrex_pos: field.r4000allegrex_pos_impl(),
                r4000allegrex_size: field.r4000allegrex_size_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_ins => Self::r4000allegrex_ins {
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
                r4000allegrex_pos: field.r4000allegrex_pos_impl(),
                r4000allegrex_size_plus_pos: field.r4000allegrex_size_plus_pos_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_wsbh => Self::r4000allegrex_wsbh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_wsbw => Self::r4000allegrex_wsbw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_seb => Self::r4000allegrex_seb {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_seh => Self::r4000allegrex_seh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_bitrev => Self::r4000allegrex_bitrev {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_bvf => Self::r4000allegrex_bvf {
                r4000allegrex_imm3: field.r4000allegrex_imm3_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_bvt => Self::r4000allegrex_bvt {
                r4000allegrex_imm3: field.r4000allegrex_imm3_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_bvfl => Self::r4000allegrex_bvfl {
                r4000allegrex_imm3: field.r4000allegrex_imm3_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_bvtl => Self::r4000allegrex_bvtl {
                r4000allegrex_imm3: field.r4000allegrex_imm3_impl(),
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_mfv => Self::r4000allegrex_mfv {
                core_rt: field.rt_impl(),
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_mfvc => Self::r4000allegrex_mfvc {
                core_rt: field.rt_impl(),
                r4000allegrex_cop2cd: field.r4000allegrex_cop2cd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsync2 => Self::r4000allegrex_vsync2 {},
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_mtv => Self::r4000allegrex_mtv {
                core_rt: field.rt_impl(),
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_mtvc => Self::r4000allegrex_mtvc {
                core_rt: field.rt_impl(),
                r4000allegrex_cop2cd: field.r4000allegrex_cop2cd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vadd_s => Self::r4000allegrex_vadd_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vadd_p => Self::r4000allegrex_vadd_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vadd_t => Self::r4000allegrex_vadd_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vadd_q => Self::r4000allegrex_vadd_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsub_s => Self::r4000allegrex_vsub_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsub_p => Self::r4000allegrex_vsub_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsub_t => Self::r4000allegrex_vsub_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsub_q => Self::r4000allegrex_vsub_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsbn_s => Self::r4000allegrex_vsbn_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdiv_s => Self::r4000allegrex_vdiv_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdiv_p => Self::r4000allegrex_vdiv_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdiv_t => Self::r4000allegrex_vdiv_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdiv_q => Self::r4000allegrex_vdiv_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmul_s => Self::r4000allegrex_vmul_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmul_p => Self::r4000allegrex_vmul_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmul_t => Self::r4000allegrex_vmul_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmul_q => Self::r4000allegrex_vmul_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdot_p => Self::r4000allegrex_vdot_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdot_t => Self::r4000allegrex_vdot_t {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdot_q => Self::r4000allegrex_vdot_q {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscl_p => Self::r4000allegrex_vscl_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscl_t => Self::r4000allegrex_vscl_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscl_q => Self::r4000allegrex_vscl_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vhdp_p => Self::r4000allegrex_vhdp_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vhdp_t => Self::r4000allegrex_vhdp_t {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vhdp_q => Self::r4000allegrex_vhdp_q {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcrs_t => Self::r4000allegrex_vcrs_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vdet_p => Self::r4000allegrex_vdet_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmp_s => {
                let (cond, vs, vt) = field.r4000allegrex_vcmp_s_args_impl();
                Self::r4000allegrex_vcmp_s {
                    r4000allegrex_vcmp_cond_s_maybe_vs_maybe_vt: (cond, vs, vt),
                }
            }
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmp_p => {
                let (cond, vs, vt) = field.r4000allegrex_vcmp_p_args_impl();
                Self::r4000allegrex_vcmp_p {
                    r4000allegrex_vcmp_cond_p_maybe_vs_maybe_vt: (cond, vs, vt),
                }
            }
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmp_t => {
                let (cond, vs, vt) = field.r4000allegrex_vcmp_t_args_impl();
                Self::r4000allegrex_vcmp_t {
                    r4000allegrex_vcmp_cond_t_maybe_vs_maybe_vt: (cond, vs, vt),
                }
            }
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmp_q => {
                let (cond, vs, vt) = field.r4000allegrex_vcmp_q_args_impl();
                Self::r4000allegrex_vcmp_q {
                    r4000allegrex_vcmp_cond_q_maybe_vs_maybe_vt: (cond, vs, vt),
                }
            }
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmin_s => Self::r4000allegrex_vmin_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmin_p => Self::r4000allegrex_vmin_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmin_t => Self::r4000allegrex_vmin_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmin_q => Self::r4000allegrex_vmin_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmax_s => Self::r4000allegrex_vmax_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmax_p => Self::r4000allegrex_vmax_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmax_t => Self::r4000allegrex_vmax_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmax_q => Self::r4000allegrex_vmax_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscmp_s => Self::r4000allegrex_vscmp_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscmp_p => Self::r4000allegrex_vscmp_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscmp_t => Self::r4000allegrex_vscmp_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vscmp_q => Self::r4000allegrex_vscmp_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsge_s => Self::r4000allegrex_vsge_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsge_p => Self::r4000allegrex_vsge_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsge_t => Self::r4000allegrex_vsge_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsge_q => Self::r4000allegrex_vsge_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vslt_s => Self::r4000allegrex_vslt_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vslt_p => Self::r4000allegrex_vslt_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vslt_t => Self::r4000allegrex_vslt_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vslt_q => Self::r4000allegrex_vslt_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vwbn_s => Self::r4000allegrex_vwbn_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_bn: field.r4000allegrex_bn_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmov_s => Self::r4000allegrex_vmov_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmov_p => Self::r4000allegrex_vmov_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmov_t => Self::r4000allegrex_vmov_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmov_q => Self::r4000allegrex_vmov_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vabs_s => Self::r4000allegrex_vabs_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vabs_p => Self::r4000allegrex_vabs_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vabs_t => Self::r4000allegrex_vabs_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vabs_q => Self::r4000allegrex_vabs_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vneg_s => Self::r4000allegrex_vneg_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vneg_p => Self::r4000allegrex_vneg_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vneg_t => Self::r4000allegrex_vneg_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vneg_q => Self::r4000allegrex_vneg_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vidt_p => Self::r4000allegrex_vidt_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vidt_q => Self::r4000allegrex_vidt_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat0_s => Self::r4000allegrex_vsat0_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat0_p => Self::r4000allegrex_vsat0_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat0_t => Self::r4000allegrex_vsat0_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat0_q => Self::r4000allegrex_vsat0_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat1_s => Self::r4000allegrex_vsat1_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat1_p => Self::r4000allegrex_vsat1_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat1_t => Self::r4000allegrex_vsat1_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsat1_q => Self::r4000allegrex_vsat1_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vzero_s => Self::r4000allegrex_vzero_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vzero_p => Self::r4000allegrex_vzero_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vzero_t => Self::r4000allegrex_vzero_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vzero_q => Self::r4000allegrex_vzero_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vone_s => Self::r4000allegrex_vone_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vone_p => Self::r4000allegrex_vone_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vone_t => Self::r4000allegrex_vone_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vone_q => Self::r4000allegrex_vone_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrcp_s => Self::r4000allegrex_vrcp_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrcp_p => Self::r4000allegrex_vrcp_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrcp_t => Self::r4000allegrex_vrcp_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrcp_q => Self::r4000allegrex_vrcp_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrsq_s => Self::r4000allegrex_vrsq_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrsq_p => Self::r4000allegrex_vrsq_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrsq_t => Self::r4000allegrex_vrsq_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrsq_q => Self::r4000allegrex_vrsq_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsin_s => Self::r4000allegrex_vsin_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsin_p => Self::r4000allegrex_vsin_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsin_t => Self::r4000allegrex_vsin_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsin_q => Self::r4000allegrex_vsin_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcos_s => Self::r4000allegrex_vcos_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcos_p => Self::r4000allegrex_vcos_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcos_t => Self::r4000allegrex_vcos_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcos_q => Self::r4000allegrex_vcos_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vexp2_s => Self::r4000allegrex_vexp2_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vexp2_p => Self::r4000allegrex_vexp2_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vexp2_t => Self::r4000allegrex_vexp2_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vexp2_q => Self::r4000allegrex_vexp2_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vlog2_s => Self::r4000allegrex_vlog2_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vlog2_p => Self::r4000allegrex_vlog2_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vlog2_t => Self::r4000allegrex_vlog2_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vlog2_q => Self::r4000allegrex_vlog2_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsqrt_s => Self::r4000allegrex_vsqrt_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsqrt_p => Self::r4000allegrex_vsqrt_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsqrt_t => Self::r4000allegrex_vsqrt_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsqrt_q => Self::r4000allegrex_vsqrt_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vasin_s => Self::r4000allegrex_vasin_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vasin_p => Self::r4000allegrex_vasin_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vasin_t => Self::r4000allegrex_vasin_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vasin_q => Self::r4000allegrex_vasin_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnrcp_s => Self::r4000allegrex_vnrcp_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnrcp_p => Self::r4000allegrex_vnrcp_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnrcp_t => Self::r4000allegrex_vnrcp_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnrcp_q => Self::r4000allegrex_vnrcp_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnsin_s => Self::r4000allegrex_vnsin_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnsin_p => Self::r4000allegrex_vnsin_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnsin_t => Self::r4000allegrex_vnsin_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnsin_q => Self::r4000allegrex_vnsin_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrexp2_s => Self::r4000allegrex_vrexp2_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrexp2_p => Self::r4000allegrex_vrexp2_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrexp2_t => Self::r4000allegrex_vrexp2_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrexp2_q => Self::r4000allegrex_vrexp2_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrnds_s => Self::r4000allegrex_vrnds_s {
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndi_s => Self::r4000allegrex_vrndi_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndi_p => Self::r4000allegrex_vrndi_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndi_t => Self::r4000allegrex_vrndi_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndi_q => Self::r4000allegrex_vrndi_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf1_s => Self::r4000allegrex_vrndf1_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf1_p => Self::r4000allegrex_vrndf1_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf1_t => Self::r4000allegrex_vrndf1_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf1_q => Self::r4000allegrex_vrndf1_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf2_s => Self::r4000allegrex_vrndf2_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf2_p => Self::r4000allegrex_vrndf2_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf2_t => Self::r4000allegrex_vrndf2_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrndf2_q => Self::r4000allegrex_vrndf2_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2h_p => Self::r4000allegrex_vf2h_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2h_q => Self::r4000allegrex_vf2h_q {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vh2f_s => Self::r4000allegrex_vh2f_s {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vh2f_p => Self::r4000allegrex_vh2f_p {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsbz_s => Self::r4000allegrex_vsbz_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vlgb_s => Self::r4000allegrex_vlgb_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vuc2ifs_s => Self::r4000allegrex_vuc2ifs_s {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vc2i_s => Self::r4000allegrex_vc2i_s {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vus2i_s => Self::r4000allegrex_vus2i_s {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vus2i_p => Self::r4000allegrex_vus2i_p {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vs2i_s => Self::r4000allegrex_vs2i_s {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vs2i_p => Self::r4000allegrex_vs2i_p {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2uc_q => Self::r4000allegrex_vi2uc_q {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2c_q => Self::r4000allegrex_vi2c_q {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2us_p => Self::r4000allegrex_vi2us_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2us_q => Self::r4000allegrex_vi2us_q {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2s_p => Self::r4000allegrex_vi2s_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2s_q => Self::r4000allegrex_vi2s_q {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsrt1_q => Self::r4000allegrex_vsrt1_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsrt2_q => Self::r4000allegrex_vsrt2_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vbfy1_p => Self::r4000allegrex_vbfy1_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vbfy1_q => Self::r4000allegrex_vbfy1_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vbfy2_q => Self::r4000allegrex_vbfy2_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vocp_s => Self::r4000allegrex_vocp_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vocp_p => Self::r4000allegrex_vocp_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vocp_t => Self::r4000allegrex_vocp_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vocp_q => Self::r4000allegrex_vocp_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsocp_s => Self::r4000allegrex_vsocp_s {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsocp_p => Self::r4000allegrex_vsocp_p {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vfad_p => Self::r4000allegrex_vfad_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vfad_t => Self::r4000allegrex_vfad_t {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vfad_q => Self::r4000allegrex_vfad_q {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vavg_p => Self::r4000allegrex_vavg_p {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vavg_t => Self::r4000allegrex_vavg_t {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vavg_q => Self::r4000allegrex_vavg_q {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsrt3_q => Self::r4000allegrex_vsrt3_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsrt4_q => Self::r4000allegrex_vsrt4_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsgn_s => Self::r4000allegrex_vsgn_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsgn_p => Self::r4000allegrex_vsgn_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsgn_t => Self::r4000allegrex_vsgn_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsgn_q => Self::r4000allegrex_vsgn_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmfvc => Self::r4000allegrex_vmfvc {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_cop2cs: field.r4000allegrex_cop2cs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmtvc => Self::r4000allegrex_vmtvc {
                r4000allegrex_cop2cd: field.r4000allegrex_cop2cd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vt4444_q => Self::r4000allegrex_vt4444_q {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vt5551_q => Self::r4000allegrex_vt5551_q {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vt5650_q => Self::r4000allegrex_vt5650_q {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcst_s => Self::r4000allegrex_vcst_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_vconstant: field.r4000allegrex_vconstant_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcst_p => Self::r4000allegrex_vcst_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_vconstant: field.r4000allegrex_vconstant_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcst_t => Self::r4000allegrex_vcst_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_vconstant: field.r4000allegrex_vconstant_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcst_q => Self::r4000allegrex_vcst_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_vconstant: field.r4000allegrex_vconstant_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2in_s => Self::r4000allegrex_vf2in_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2in_p => Self::r4000allegrex_vf2in_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2in_t => Self::r4000allegrex_vf2in_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2in_q => Self::r4000allegrex_vf2in_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iz_s => Self::r4000allegrex_vf2iz_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iz_p => Self::r4000allegrex_vf2iz_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iz_t => Self::r4000allegrex_vf2iz_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iz_q => Self::r4000allegrex_vf2iz_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iu_s => Self::r4000allegrex_vf2iu_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iu_p => Self::r4000allegrex_vf2iu_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iu_t => Self::r4000allegrex_vf2iu_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2iu_q => Self::r4000allegrex_vf2iu_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2id_s => Self::r4000allegrex_vf2id_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2id_p => Self::r4000allegrex_vf2id_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2id_t => Self::r4000allegrex_vf2id_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vf2id_q => Self::r4000allegrex_vf2id_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2f_s => Self::r4000allegrex_vi2f_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2f_p => Self::r4000allegrex_vi2f_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2f_t => Self::r4000allegrex_vi2f_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vi2f_q => Self::r4000allegrex_vi2f_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_power_of_two: field.r4000allegrex_power_of_two_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovt_s => Self::r4000allegrex_vcmovt_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovt_p => Self::r4000allegrex_vcmovt_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovt_t => Self::r4000allegrex_vcmovt_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovt_q => Self::r4000allegrex_vcmovt_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovf_s => Self::r4000allegrex_vcmovf_s {
                r4000allegrex_s_vd: field.r4000allegrex_s_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovf_p => Self::r4000allegrex_vcmovf_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_p_vs: field.r4000allegrex_p_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovf_t => Self::r4000allegrex_vcmovf_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcmovf_q => Self::r4000allegrex_vcmovf_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_vfpu_cc_bit: field.r4000allegrex_vfpu_cc_bit_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_lvl_q => Self::r4000allegrex_lvl_q {
                r4000allegrex_q_vt_imm: field.r4000allegrex_q_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_lvr_q => Self::r4000allegrex_lvr_q {
                r4000allegrex_q_vt_imm: field.r4000allegrex_q_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vpfxs => Self::r4000allegrex_vpfxs {
                r4000allegrex_rpx: field.r4000allegrex_rpx_impl(),
                r4000allegrex_rpy: field.r4000allegrex_rpy_impl(),
                r4000allegrex_rpz: field.r4000allegrex_rpz_impl(),
                r4000allegrex_rpw: field.r4000allegrex_rpw_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vpfxt => Self::r4000allegrex_vpfxt {
                r4000allegrex_rpx: field.r4000allegrex_rpx_impl(),
                r4000allegrex_rpy: field.r4000allegrex_rpy_impl(),
                r4000allegrex_rpz: field.r4000allegrex_rpz_impl(),
                r4000allegrex_rpw: field.r4000allegrex_rpw_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vpfxd => Self::r4000allegrex_vpfxd {
                r4000allegrex_wpx: field.r4000allegrex_wpx_impl(),
                r4000allegrex_wpy: field.r4000allegrex_wpy_impl(),
                r4000allegrex_wpz: field.r4000allegrex_wpz_impl(),
                r4000allegrex_wpw: field.r4000allegrex_wpw_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_viim_s => Self::r4000allegrex_viim_s {
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
                r4000allegrex_int16: field.r4000allegrex_int16_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vfim_s => Self::r4000allegrex_vfim_s {
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
                r4000allegrex_float16: ordered_float::OrderedFloat(
                    field.r4000allegrex_float16_impl(),
                ),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmmul_p => Self::r4000allegrex_vmmul_p {
                r4000allegrex_mp_vd: field.r4000allegrex_mp_vd_impl(),
                r4000allegrex_mp_vs_transpose: field.r4000allegrex_mp_vs_transpose_impl(),
                r4000allegrex_mp_vt: field.r4000allegrex_mp_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmmul_t => Self::r4000allegrex_vmmul_t {
                r4000allegrex_mt_vd: field.r4000allegrex_mt_vd_impl(),
                r4000allegrex_mt_vs_transpose: field.r4000allegrex_mt_vs_transpose_impl(),
                r4000allegrex_mt_vt: field.r4000allegrex_mt_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmmul_q => Self::r4000allegrex_vmmul_q {
                r4000allegrex_mq_vd: field.r4000allegrex_mq_vd_impl(),
                r4000allegrex_mq_vs_transpose: field.r4000allegrex_mq_vs_transpose_impl(),
                r4000allegrex_mq_vt: field.r4000allegrex_mq_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vhtfm2_p => Self::r4000allegrex_vhtfm2_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_mp_vs: field.r4000allegrex_mp_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vtfm2_p => Self::r4000allegrex_vtfm2_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_mp_vs: field.r4000allegrex_mp_vs_impl(),
                r4000allegrex_p_vt: field.r4000allegrex_p_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vhtfm3_t => Self::r4000allegrex_vhtfm3_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_mt_vs: field.r4000allegrex_mt_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vtfm3_t => Self::r4000allegrex_vtfm3_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_mt_vs: field.r4000allegrex_mt_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vhtfm4_q => Self::r4000allegrex_vhtfm4_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_mq_vs: field.r4000allegrex_mq_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vtfm4_q => Self::r4000allegrex_vtfm4_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_mq_vs: field.r4000allegrex_mq_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmscl_p => Self::r4000allegrex_vmscl_p {
                r4000allegrex_mp_vd: field.r4000allegrex_mp_vd_impl(),
                r4000allegrex_mp_vs: field.r4000allegrex_mp_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmscl_t => Self::r4000allegrex_vmscl_t {
                r4000allegrex_mt_vd: field.r4000allegrex_mt_vd_impl(),
                r4000allegrex_mt_vs: field.r4000allegrex_mt_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmscl_q => Self::r4000allegrex_vmscl_q {
                r4000allegrex_mq_vd: field.r4000allegrex_mq_vd_impl(),
                r4000allegrex_mq_vs: field.r4000allegrex_mq_vs_impl(),
                r4000allegrex_s_vt: field.r4000allegrex_s_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vcrsp_t => Self::r4000allegrex_vcrsp_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_t_vs: field.r4000allegrex_t_vs_impl(),
                r4000allegrex_t_vt: field.r4000allegrex_t_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vqmul_q => Self::r4000allegrex_vqmul_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_q_vs: field.r4000allegrex_q_vs_impl(),
                r4000allegrex_q_vt: field.r4000allegrex_q_vt_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrot_p => Self::r4000allegrex_vrot_p {
                r4000allegrex_p_vd: field.r4000allegrex_p_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_p_vrot_code: field.r4000allegrex_vrot_code_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrot_t => Self::r4000allegrex_vrot_t {
                r4000allegrex_t_vd: field.r4000allegrex_t_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_t_vrot_code: field.r4000allegrex_vrot_code_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vrot_q => Self::r4000allegrex_vrot_q {
                r4000allegrex_q_vd: field.r4000allegrex_q_vd_impl(),
                r4000allegrex_s_vs: field.r4000allegrex_s_vs_impl(),
                r4000allegrex_q_vrot_code: field.r4000allegrex_vrot_code_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmmov_p => Self::r4000allegrex_vmmov_p {
                r4000allegrex_mp_vd: field.r4000allegrex_mp_vd_impl(),
                r4000allegrex_mp_vs: field.r4000allegrex_mp_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmmov_t => Self::r4000allegrex_vmmov_t {
                r4000allegrex_mt_vd: field.r4000allegrex_mt_vd_impl(),
                r4000allegrex_mt_vs: field.r4000allegrex_mt_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmmov_q => Self::r4000allegrex_vmmov_q {
                r4000allegrex_mq_vd: field.r4000allegrex_mq_vd_impl(),
                r4000allegrex_mq_vs: field.r4000allegrex_mq_vs_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmidt_p => Self::r4000allegrex_vmidt_p {
                r4000allegrex_mp_vd: field.r4000allegrex_mp_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmidt_t => Self::r4000allegrex_vmidt_t {
                r4000allegrex_mt_vd: field.r4000allegrex_mt_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmidt_q => Self::r4000allegrex_vmidt_q {
                r4000allegrex_mq_vd: field.r4000allegrex_mq_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmzero_p => Self::r4000allegrex_vmzero_p {
                r4000allegrex_mp_vd: field.r4000allegrex_mp_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmzero_t => Self::r4000allegrex_vmzero_t {
                r4000allegrex_mt_vd: field.r4000allegrex_mt_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmzero_q => Self::r4000allegrex_vmzero_q {
                r4000allegrex_mq_vd: field.r4000allegrex_mq_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmone_p => Self::r4000allegrex_vmone_p {
                r4000allegrex_mp_vd: field.r4000allegrex_mp_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmone_t => Self::r4000allegrex_vmone_t {
                r4000allegrex_mt_vd: field.r4000allegrex_mt_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vmone_q => Self::r4000allegrex_vmone_q {
                r4000allegrex_mq_vd: field.r4000allegrex_mq_vd_impl(),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_svl_q => Self::r4000allegrex_svl_q {
                r4000allegrex_q_vt_imm: field.r4000allegrex_q_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_svr_q => Self::r4000allegrex_svr_q {
                r4000allegrex_q_vt_imm: field.r4000allegrex_q_vt_imm_impl(),
                r4000allegrex_offset14_rs: (field.r4000allegrex_offset14_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vnop => Self::r4000allegrex_vnop {},
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vsync => Self::r4000allegrex_vsync {},
            #[cfg(feature = "R4000ALLEGREX")]
            Opcode::r4000allegrex_vflush => Self::r4000allegrex_vflush {},
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_lq => Self::r5900ee_lq {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_sq => Self::r5900ee_sq {
                core_rt: field.rt_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_lqc2 => Self::r5900ee_lqc2 {
                r5900ee_vft: field.r5900ee_vft_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_sqc2 => Self::r5900ee_sqc2 {
                r5900ee_vft: field.r5900ee_vft_impl(),
                core_imm_rs: (field.imm_i16_impl(), field.rs_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_sync_p => Self::r5900ee_sync_p {},
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mult => Self::r5900ee_mult {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mfsa => Self::r5900ee_mfsa {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mtsa => Self::r5900ee_mtsa {
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mtsab => Self::r5900ee_mtsab {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mtsah => Self::r5900ee_mtsah {
                core_rs: field.rs_impl(),
                core_imm_i16: field.imm_i16_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ei => Self::r5900ee_ei {},
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_di => Self::r5900ee_di {},
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_c1__sqrt_s => Self::r5900ee_c1__sqrt_s {
                core_copraw: instr.word() & utils::bitmask(0, 25),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_rsqrt_s => Self::r5900ee_rsqrt_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_adda_s => Self::r5900ee_adda_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_suba_s => Self::r5900ee_suba_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mula_s => Self::r5900ee_mula_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_madd_s => Self::r5900ee_madd_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_msub_s => Self::r5900ee_msub_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_madda_s => Self::r5900ee_madda_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_msuba_s => Self::r5900ee_msuba_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_max_s => Self::r5900ee_max_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_min_s => Self::r5900ee_min_s {
                core_fd: field.fd_impl(),
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_c_lt_s => Self::r5900ee_c_lt_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_c_le_s => Self::r5900ee_c_le_s {
                core_fs: field.fs_impl(),
                core_ft: field.ft_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_qmfc2_ni => Self::r5900ee_qmfc2_ni {
                core_rt: field.rt_impl(),
                r5900ee_vfs: field.r5900ee_vfs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_cfc2_ni => Self::r5900ee_cfc2_ni {
                core_rt: field.rt_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_qmtc2_ni => Self::r5900ee_qmtc2_ni {
                core_rt: field.rt_impl(),
                r5900ee_vfs: field.r5900ee_vfs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ctc2_ni => Self::r5900ee_ctc2_ni {
                core_rt: field.rt_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_qmfc2_i => Self::r5900ee_qmfc2_i {
                core_rt: field.rt_impl(),
                r5900ee_vfs: field.r5900ee_vfs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_cfc2_i => Self::r5900ee_cfc2_i {
                core_rt: field.rt_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_qmtc2_i => Self::r5900ee_qmtc2_i {
                core_rt: field.rt_impl(),
                r5900ee_vfs: field.r5900ee_vfs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ctc2_i => Self::r5900ee_ctc2_i {
                core_rt: field.rt_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_bc2f => Self::r5900ee_bc2f {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_bc2t => Self::r5900ee_bc2t {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_bc2fl => Self::r5900ee_bc2fl {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_bc2tl => Self::r5900ee_bc2tl {
                core_branch_target_label: instr.get_branch_offset_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddx => Self::r5900ee_vaddx {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddy => Self::r5900ee_vaddy {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddz => Self::r5900ee_vaddz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddw => Self::r5900ee_vaddw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubx => Self::r5900ee_vsubx {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsuby => Self::r5900ee_vsuby {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubz => Self::r5900ee_vsubz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubw => Self::r5900ee_vsubw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddx => Self::r5900ee_vmaddx {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddy => Self::r5900ee_vmaddy {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddz => Self::r5900ee_vmaddz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddw => Self::r5900ee_vmaddw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubx => Self::r5900ee_vmsubx {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsuby => Self::r5900ee_vmsuby {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubz => Self::r5900ee_vmsubz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubw => Self::r5900ee_vmsubw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaxx => Self::r5900ee_vmaxx {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaxy => Self::r5900ee_vmaxy {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaxz => Self::r5900ee_vmaxz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaxw => Self::r5900ee_vmaxw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vminix => Self::r5900ee_vminix {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vminiy => Self::r5900ee_vminiy {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vminiz => Self::r5900ee_vminiz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vminiw => Self::r5900ee_vminiw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulx => Self::r5900ee_vmulx {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmuly => Self::r5900ee_vmuly {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulz => Self::r5900ee_vmulz {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulw => Self::r5900ee_vmulw {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulq => Self::r5900ee_vmulq {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaxi => Self::r5900ee_vmaxi {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmuli => Self::r5900ee_vmuli {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vminii => Self::r5900ee_vminii {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddq => Self::r5900ee_vaddq {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddq => Self::r5900ee_vmaddq {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddi => Self::r5900ee_vaddi {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddi => Self::r5900ee_vmaddi {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubq => Self::r5900ee_vsubq {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubq => Self::r5900ee_vmsubq {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubi => Self::r5900ee_vsubi {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubi => Self::r5900ee_vmsubi {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vadd => Self::r5900ee_vadd {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmadd => Self::r5900ee_vmadd {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmul => Self::r5900ee_vmul {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmax => Self::r5900ee_vmax {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsub => Self::r5900ee_vsub {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsub => Self::r5900ee_vmsub {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vopmsub => Self::r5900ee_vopmsub {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmini => Self::r5900ee_vmini {
                r5900ee_vfdxyzw: (
                    field.r5900ee_vfd_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viadd => Self::r5900ee_viadd {
                r5900ee_vid: field.r5900ee_vid_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
                r5900ee_vit: field.r5900ee_vit_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_visub => Self::r5900ee_visub {
                r5900ee_vid: field.r5900ee_vid_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
                r5900ee_vit: field.r5900ee_vit_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viaddi => Self::r5900ee_viaddi {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
                r5900ee_imm5: field.r5900ee_imm5_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viand => Self::r5900ee_viand {
                r5900ee_vid: field.r5900ee_vid_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
                r5900ee_vit: field.r5900ee_vit_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vior => Self::r5900ee_vior {
                r5900ee_vid: field.r5900ee_vid_impl(),
                r5900ee_vis: field.r5900ee_vis_impl(),
                r5900ee_vit: field.r5900ee_vit_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vcallms => Self::r5900ee_vcallms {
                r5900ee_imm15: field.r5900ee_imm15_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vcallmsr => Self::r5900ee_vcallmsr {
                r5900ee_vis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddax => Self::r5900ee_vaddax {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vadday => Self::r5900ee_vadday {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddaz => Self::r5900ee_vaddaz {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddaw => Self::r5900ee_vaddaw {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubax => Self::r5900ee_vsubax {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubay => Self::r5900ee_vsubay {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubaz => Self::r5900ee_vsubaz {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubaw => Self::r5900ee_vsubaw {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddax => Self::r5900ee_vmaddax {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmadday => Self::r5900ee_vmadday {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddaz => Self::r5900ee_vmaddaz {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddaw => Self::r5900ee_vmaddaw {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubax => Self::r5900ee_vmsubax {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubay => Self::r5900ee_vmsubay {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubaz => Self::r5900ee_vmsubaz {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubaw => Self::r5900ee_vmsubaw {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vitof0 => Self::r5900ee_vitof0 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vitof4 => Self::r5900ee_vitof4 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vitof12 => Self::r5900ee_vitof12 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vitof15 => Self::r5900ee_vitof15 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vftoi0 => Self::r5900ee_vftoi0 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vftoi4 => Self::r5900ee_vftoi4 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vftoi12 => Self::r5900ee_vftoi12 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vftoi15 => Self::r5900ee_vftoi15 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulax => Self::r5900ee_vmulax {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulay => Self::r5900ee_vmulay {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulaz => Self::r5900ee_vmulaz {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulaw => Self::r5900ee_vmulaw {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulaq => Self::r5900ee_vmulaq {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vabs => Self::r5900ee_vabs {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmulai => Self::r5900ee_vmulai {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vclipw => Self::r5900ee_vclipw {
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftn: (field.r5900ee_vft_impl(), field.r5900ee_n_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddaq => Self::r5900ee_vaddaq {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddaq => Self::r5900ee_vmaddaq {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vaddai => Self::r5900ee_vaddai {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmaddai => Self::r5900ee_vmaddai {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubaq => Self::r5900ee_vsubaq {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubaq => Self::r5900ee_vmsubaq {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_Q: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsubai => Self::r5900ee_vsubai {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsubai => Self::r5900ee_vmsubai {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_I: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vadda => Self::r5900ee_vadda {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw_inv_vfs: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw_inv_vft: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmadda => Self::r5900ee_vmadda {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmula => Self::r5900ee_vmula {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsuba => Self::r5900ee_vsuba {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmsuba => Self::r5900ee_vmsuba {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw_inv_vfs: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw_inv_vft: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vopmula => Self::r5900ee_vopmula {
                r5900ee_ACCxyzw: (
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vnop => Self::r5900ee_vnop {},
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmove => Self::r5900ee_vmove {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmr32 => Self::r5900ee_vmr32 {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vlqi => Self::r5900ee_vlqi {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vis_postincr: (field.r5900ee_vis_impl(), ()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsqi => Self::r5900ee_vsqi {
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vit_postincr: (field.r5900ee_vit_impl(), ()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vlqd => Self::r5900ee_vlqd {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vis_predecr: ((), field.r5900ee_vis_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsqd => Self::r5900ee_vsqd {
                r5900ee_vfsxyzw: (
                    field.r5900ee_vfs_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vit_predecr: ((), field.r5900ee_vit_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vdiv => Self::r5900ee_vdiv {
                r5900ee_Q: (),
                r5900ee_vfsl: (field.r5900ee_vfs_impl(), field.r5900ee_l_impl()),
                r5900ee_vftm: (field.r5900ee_vft_impl(), field.r5900ee_m_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vsqrt => Self::r5900ee_vsqrt {
                r5900ee_Q: (),
                r5900ee_vftm: (field.r5900ee_vft_impl(), field.r5900ee_m_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vrsqrt => Self::r5900ee_vrsqrt {
                r5900ee_Q: (),
                r5900ee_vfsl: (field.r5900ee_vfs_impl(), field.r5900ee_l_impl()),
                r5900ee_vftm: (field.r5900ee_vft_impl(), field.r5900ee_m_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vwaitq => Self::r5900ee_vwaitq {},
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmtir => Self::r5900ee_vmtir {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vfsl: (field.r5900ee_vfs_impl(), field.r5900ee_l_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vmfir => Self::r5900ee_vmfir {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_vis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vrnext => Self::r5900ee_vrnext {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_R: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vrget => Self::r5900ee_vrget {
                r5900ee_vftxyzw: (
                    field.r5900ee_vft_impl(),
                    field.r5900ee_xyzw_x_impl(),
                    field.r5900ee_xyzw_y_impl(),
                    field.r5900ee_xyzw_z_impl(),
                    field.r5900ee_xyzw_w_impl(),
                ),
                r5900ee_R: (),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vrinit => Self::r5900ee_vrinit {
                r5900ee_R: (),
                r5900ee_vfsl: (field.r5900ee_vfs_impl(), field.r5900ee_l_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vrxor => Self::r5900ee_vrxor {
                r5900ee_R: (),
                r5900ee_vfsl: (field.r5900ee_vfs_impl(), field.r5900ee_l_impl()),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vilwr_w => Self::r5900ee_vilwr_w {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vilwr_z => Self::r5900ee_vilwr_z {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vilwr_y => Self::r5900ee_vilwr_y {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_vilwr_x => Self::r5900ee_vilwr_x {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viswr_w => Self::r5900ee_viswr_w {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viswr_z => Self::r5900ee_viswr_z {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viswr_y => Self::r5900ee_viswr_y {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_viswr_x => Self::r5900ee_viswr_x {
                r5900ee_vit: field.r5900ee_vit_impl(),
                r5900ee_vis_parenthesis: field.r5900ee_vis_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_madd => Self::r5900ee_madd {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_maddu => Self::r5900ee_maddu {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_plzcw => Self::r5900ee_plzcw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mfhi1 => Self::r5900ee_mfhi1 {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mthi1 => Self::r5900ee_mthi1 {
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mflo1 => Self::r5900ee_mflo1 {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mtlo1 => Self::r5900ee_mtlo1 {
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_mult1 => Self::r5900ee_mult1 {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_multu1 => Self::r5900ee_multu1 {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_div1 => Self::r5900ee_div1 {
                core_zero: (),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_divu1 => Self::r5900ee_divu1 {
                core_zero: (),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_madd1 => Self::r5900ee_madd1 {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_maddu1 => Self::r5900ee_maddu1 {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psllh => Self::r5900ee_psllh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psrlh => Self::r5900ee_psrlh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psrah => Self::r5900ee_psrah {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psllw => Self::r5900ee_psllw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psrlw => Self::r5900ee_psrlw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psraw => Self::r5900ee_psraw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_sa: field.sa_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddw => Self::r5900ee_paddw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubw => Self::r5900ee_psubw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pcgtw => Self::r5900ee_pcgtw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmaxw => Self::r5900ee_pmaxw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddh => Self::r5900ee_paddh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubh => Self::r5900ee_psubh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pcgth => Self::r5900ee_pcgth {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmaxh => Self::r5900ee_pmaxh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddb => Self::r5900ee_paddb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubb => Self::r5900ee_psubb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pcgtb => Self::r5900ee_pcgtb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddsw => Self::r5900ee_paddsw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubsw => Self::r5900ee_psubsw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pextlw => Self::r5900ee_pextlw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ppacw => Self::r5900ee_ppacw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddsh => Self::r5900ee_paddsh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubsh => Self::r5900ee_psubsh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pextlh => Self::r5900ee_pextlh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ppach => Self::r5900ee_ppach {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddsb => Self::r5900ee_paddsb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubsb => Self::r5900ee_psubsb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pextlb => Self::r5900ee_pextlb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ppacb => Self::r5900ee_ppacb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pext5 => Self::r5900ee_pext5 {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_ppac5 => Self::r5900ee_ppac5 {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pabsw => Self::r5900ee_pabsw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pceqw => Self::r5900ee_pceqw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pminw => Self::r5900ee_pminw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_padsbh => Self::r5900ee_padsbh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pabsh => Self::r5900ee_pabsh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pceqh => Self::r5900ee_pceqh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pminh => Self::r5900ee_pminh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pceqb => Self::r5900ee_pceqb {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_padduw => Self::r5900ee_padduw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubuw => Self::r5900ee_psubuw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pextuw => Self::r5900ee_pextuw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_padduh => Self::r5900ee_padduh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubuh => Self::r5900ee_psubuh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pextuh => Self::r5900ee_pextuh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_paddub => Self::r5900ee_paddub {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psubub => Self::r5900ee_psubub {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pextub => Self::r5900ee_pextub {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_qfsrv => Self::r5900ee_qfsrv {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmaddw => Self::r5900ee_pmaddw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psllvw => Self::r5900ee_psllvw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psrlvw => Self::r5900ee_psrlvw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmsubw => Self::r5900ee_pmsubw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmfhi => Self::r5900ee_pmfhi {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmflo => Self::r5900ee_pmflo {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pinth => Self::r5900ee_pinth {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmultw => Self::r5900ee_pmultw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pdivw => Self::r5900ee_pdivw {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pcpyld => Self::r5900ee_pcpyld {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmaddh => Self::r5900ee_pmaddh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_phmadh => Self::r5900ee_phmadh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pand => Self::r5900ee_pand {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pxor => Self::r5900ee_pxor {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmsubh => Self::r5900ee_pmsubh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_phmsbh => Self::r5900ee_phmsbh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pexeh => Self::r5900ee_pexeh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_prevh => Self::r5900ee_prevh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmulth => Self::r5900ee_pmulth {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pdivbw => Self::r5900ee_pdivbw {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pexew => Self::r5900ee_pexew {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_prot3w => Self::r5900ee_prot3w {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmadduw => Self::r5900ee_pmadduw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_psravw => Self::r5900ee_psravw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmthi => Self::r5900ee_pmthi {
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmtlo => Self::r5900ee_pmtlo {
                core_rs: field.rs_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pinteh => Self::r5900ee_pinteh {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmultuw => Self::r5900ee_pmultuw {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pdivuw => Self::r5900ee_pdivuw {
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pcpyud => Self::r5900ee_pcpyud {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_por => Self::r5900ee_por {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pnor => Self::r5900ee_pnor {
                core_rd: field.rd_impl(),
                core_rs: field.rs_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pexch => Self::r5900ee_pexch {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pcpyh => Self::r5900ee_pcpyh {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pexcw => Self::r5900ee_pexcw {
                core_rd: field.rd_impl(),
                core_rt: field.rt_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmfhl_lw => Self::r5900ee_pmfhl_lw {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmfhl_uw => Self::r5900ee_pmfhl_uw {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmfhl_slw => Self::r5900ee_pmfhl_slw {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmfhl_lh => Self::r5900ee_pmfhl_lh {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmfhl_sh => Self::r5900ee_pmfhl_sh {
                core_rd: field.rd_impl(),
            },
            #[cfg(feature = "R5900EE")]
            Opcode::r5900ee_pmthl_lw => Self::r5900ee_pmthl_lw {
                core_rs: field.rs_impl(),
            },
        }
    }
}

impl Opcode {
    #[must_use]
    pub const fn from_valued_opcode(value: ValuedOpcode) -> Self {
        match value {
            ValuedOpcode::ALL_INVALID { .. } => Self::ALL_INVALID,
            ValuedOpcode::core_j { .. } => Self::core_j,
            ValuedOpcode::core_jal { .. } => Self::core_jal,
            ValuedOpcode::core_beq { .. } => Self::core_beq,
            ValuedOpcode::core_bne { .. } => Self::core_bne,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_beql { .. } => Self::core_beql,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bnel { .. } => Self::core_bnel,
            ValuedOpcode::core_blez { .. } => Self::core_blez,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_blezl { .. } => Self::core_blezl,
            ValuedOpcode::core_bgtz { .. } => Self::core_bgtz,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bgtzl { .. } => Self::core_bgtzl,
            ValuedOpcode::core_addi { .. } => Self::core_addi,
            ValuedOpcode::core_addiu { .. } => Self::core_addiu,
            ValuedOpcode::core_slti { .. } => Self::core_slti,
            ValuedOpcode::core_sltiu { .. } => Self::core_sltiu,
            ValuedOpcode::core_andi { .. } => Self::core_andi,
            ValuedOpcode::core_ori { .. } => Self::core_ori,
            ValuedOpcode::core_xori { .. } => Self::core_xori,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_daddi { .. } => Self::core_daddi,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_daddiu { .. } => Self::core_daddiu,
            ValuedOpcode::core_lui { .. } => Self::core_lui,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ldl { .. } => Self::core_ldl,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ldr { .. } => Self::core_ldr,
            ValuedOpcode::core_lb { .. } => Self::core_lb,
            ValuedOpcode::core_lh { .. } => Self::core_lh,
            ValuedOpcode::core_lwl { .. } => Self::core_lwl,
            ValuedOpcode::core_lw { .. } => Self::core_lw,
            ValuedOpcode::core_lbu { .. } => Self::core_lbu,
            ValuedOpcode::core_lhu { .. } => Self::core_lhu,
            ValuedOpcode::core_lwr { .. } => Self::core_lwr,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_lwu { .. } => Self::core_lwu,
            ValuedOpcode::core_sb { .. } => Self::core_sb,
            ValuedOpcode::core_sh { .. } => Self::core_sh,
            ValuedOpcode::core_swl { .. } => Self::core_swl,
            ValuedOpcode::core_sw { .. } => Self::core_sw,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_sdl { .. } => Self::core_sdl,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_sdr { .. } => Self::core_sdr,
            ValuedOpcode::core_swr { .. } => Self::core_swr,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_ll { .. } => Self::core_ll,
            #[cfg(feature = "MIPS_IV")]
            ValuedOpcode::core_pref { .. } => Self::core_pref,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_lld { .. } => Self::core_lld,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ld { .. } => Self::core_ld,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_sc { .. } => Self::core_sc,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_scd { .. } => Self::core_scd,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_sd { .. } => Self::core_sd,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_cache { .. } => Self::core_cache,
            ValuedOpcode::core_lwc1 { .. } => Self::core_lwc1,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_ldc1 { .. } => Self::core_ldc1,
            ValuedOpcode::core_swc1 { .. } => Self::core_swc1,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_sdc1 { .. } => Self::core_sdc1,
            ValuedOpcode::core_lwc2 { .. } => Self::core_lwc2,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_ldc2 { .. } => Self::core_ldc2,
            ValuedOpcode::core_swc2 { .. } => Self::core_swc2,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_sdc2 { .. } => Self::core_sdc2,
            ValuedOpcode::core_b { .. } => Self::core_b,
            ValuedOpcode::core_beqz { .. } => Self::core_beqz,
            ValuedOpcode::core_bnez { .. } => Self::core_bnez,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_beqzl { .. } => Self::core_beqzl,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bnezl { .. } => Self::core_bnezl,
            ValuedOpcode::core_sll { .. } => Self::core_sll,
            ValuedOpcode::core_srl { .. } => Self::core_srl,
            ValuedOpcode::core_sra { .. } => Self::core_sra,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsll { .. } => Self::core_dsll,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsrl { .. } => Self::core_dsrl,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsra { .. } => Self::core_dsra,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsll32 { .. } => Self::core_dsll32,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsrl32 { .. } => Self::core_dsrl32,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsra32 { .. } => Self::core_dsra32,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsllv { .. } => Self::core_dsllv,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsrlv { .. } => Self::core_dsrlv,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsrav { .. } => Self::core_dsrav,
            ValuedOpcode::core_sllv { .. } => Self::core_sllv,
            ValuedOpcode::core_srlv { .. } => Self::core_srlv,
            ValuedOpcode::core_srav { .. } => Self::core_srav,
            ValuedOpcode::core_mthi { .. } => Self::core_mthi,
            ValuedOpcode::core_mtlo { .. } => Self::core_mtlo,
            ValuedOpcode::core_jr { .. } => Self::core_jr,
            ValuedOpcode::core_jalr { .. } => Self::core_jalr,
            ValuedOpcode::core_mfhi { .. } => Self::core_mfhi,
            ValuedOpcode::core_mflo { .. } => Self::core_mflo,
            #[cfg(feature = "MIPS_IV")]
            ValuedOpcode::core_movz { .. } => Self::core_movz,
            #[cfg(feature = "MIPS_IV")]
            ValuedOpcode::core_movn { .. } => Self::core_movn,
            ValuedOpcode::core_div { .. } => Self::core_div,
            ValuedOpcode::core_divu { .. } => Self::core_divu,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ddiv { .. } => Self::core_ddiv,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ddivu { .. } => Self::core_ddivu,
            ValuedOpcode::core_add { .. } => Self::core_add,
            ValuedOpcode::core_addu { .. } => Self::core_addu,
            ValuedOpcode::core_sub { .. } => Self::core_sub,
            ValuedOpcode::core_subu { .. } => Self::core_subu,
            ValuedOpcode::core_and { .. } => Self::core_and,
            ValuedOpcode::core_or { .. } => Self::core_or,
            ValuedOpcode::core_xor { .. } => Self::core_xor,
            ValuedOpcode::core_nor { .. } => Self::core_nor,
            ValuedOpcode::core_slt { .. } => Self::core_slt,
            ValuedOpcode::core_sltu { .. } => Self::core_sltu,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dadd { .. } => Self::core_dadd,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_daddu { .. } => Self::core_daddu,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsub { .. } => Self::core_dsub,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dsubu { .. } => Self::core_dsubu,
            ValuedOpcode::core_syscall { .. } => Self::core_syscall,
            ValuedOpcode::core_break { .. } => Self::core_break,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_sync { .. } => Self::core_sync,
            ValuedOpcode::core_mult { .. } => Self::core_mult,
            ValuedOpcode::core_multu { .. } => Self::core_multu,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dmult { .. } => Self::core_dmult,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dmultu { .. } => Self::core_dmultu,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tge { .. } => Self::core_tge,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tgeu { .. } => Self::core_tgeu,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tlt { .. } => Self::core_tlt,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tltu { .. } => Self::core_tltu,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_teq { .. } => Self::core_teq,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tne { .. } => Self::core_tne,
            ValuedOpcode::core_nop { .. } => Self::core_nop,
            ValuedOpcode::core_not { .. } => Self::core_not,
            ValuedOpcode::core_neg { .. } => Self::core_neg,
            ValuedOpcode::core_negu { .. } => Self::core_negu,
            ValuedOpcode::core_bltz { .. } => Self::core_bltz,
            ValuedOpcode::core_bgez { .. } => Self::core_bgez,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bltzl { .. } => Self::core_bltzl,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bgezl { .. } => Self::core_bgezl,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tgei { .. } => Self::core_tgei,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tgeiu { .. } => Self::core_tgeiu,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tlti { .. } => Self::core_tlti,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tltiu { .. } => Self::core_tltiu,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_teqi { .. } => Self::core_teqi,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_tnei { .. } => Self::core_tnei,
            ValuedOpcode::core_bltzal { .. } => Self::core_bltzal,
            ValuedOpcode::core_bgezal { .. } => Self::core_bgezal,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bltzall { .. } => Self::core_bltzall,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bgezall { .. } => Self::core_bgezall,
            ValuedOpcode::core_bal { .. } => Self::core_bal,
            ValuedOpcode::core_mfc0 { .. } => Self::core_mfc0,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dmfc0 { .. } => Self::core_dmfc0,
            ValuedOpcode::core_cfc0 { .. } => Self::core_cfc0,
            ValuedOpcode::core_mtc0 { .. } => Self::core_mtc0,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dmtc0 { .. } => Self::core_dmtc0,
            ValuedOpcode::core_ctc0 { .. } => Self::core_ctc0,
            ValuedOpcode::core_bc0f { .. } => Self::core_bc0f,
            ValuedOpcode::core_bc0t { .. } => Self::core_bc0t,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bc0fl { .. } => Self::core_bc0fl,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bc0tl { .. } => Self::core_bc0tl,
            ValuedOpcode::core_tlbr { .. } => Self::core_tlbr,
            ValuedOpcode::core_tlbwi { .. } => Self::core_tlbwi,
            ValuedOpcode::core_tlbwr { .. } => Self::core_tlbwr,
            ValuedOpcode::core_tlbp { .. } => Self::core_tlbp,
            ValuedOpcode::core_rfe { .. } => Self::core_rfe,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_eret { .. } => Self::core_eret,
            ValuedOpcode::core_mfc1 { .. } => Self::core_mfc1,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dmfc1 { .. } => Self::core_dmfc1,
            ValuedOpcode::core_mtc1 { .. } => Self::core_mtc1,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_dmtc1 { .. } => Self::core_dmtc1,
            ValuedOpcode::core_cfc1 { .. } => Self::core_cfc1,
            ValuedOpcode::core_ctc1 { .. } => Self::core_ctc1,
            ValuedOpcode::core_bc1f { .. } => Self::core_bc1f,
            ValuedOpcode::core_bc1t { .. } => Self::core_bc1t,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bc1fl { .. } => Self::core_bc1fl,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_bc1tl { .. } => Self::core_bc1tl,
            ValuedOpcode::core_add_s { .. } => Self::core_add_s,
            ValuedOpcode::core_sub_s { .. } => Self::core_sub_s,
            ValuedOpcode::core_mul_s { .. } => Self::core_mul_s,
            ValuedOpcode::core_div_s { .. } => Self::core_div_s,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_sqrt_s { .. } => Self::core_sqrt_s,
            ValuedOpcode::core_abs_s { .. } => Self::core_abs_s,
            ValuedOpcode::core_mov_s { .. } => Self::core_mov_s,
            ValuedOpcode::core_neg_s { .. } => Self::core_neg_s,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_round_l_s { .. } => Self::core_round_l_s,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_trunc_l_s { .. } => Self::core_trunc_l_s,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ceil_l_s { .. } => Self::core_ceil_l_s,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_floor_l_s { .. } => Self::core_floor_l_s,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_round_w_s { .. } => Self::core_round_w_s,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_trunc_w_s { .. } => Self::core_trunc_w_s,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_ceil_w_s { .. } => Self::core_ceil_w_s,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_floor_w_s { .. } => Self::core_floor_w_s,
            ValuedOpcode::core_cvt_d_s { .. } => Self::core_cvt_d_s,
            ValuedOpcode::core_cvt_w_s { .. } => Self::core_cvt_w_s,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_cvt_l_s { .. } => Self::core_cvt_l_s,
            ValuedOpcode::core_c_f_s { .. } => Self::core_c_f_s,
            ValuedOpcode::core_c_un_s { .. } => Self::core_c_un_s,
            ValuedOpcode::core_c_eq_s { .. } => Self::core_c_eq_s,
            ValuedOpcode::core_c_ueq_s { .. } => Self::core_c_ueq_s,
            ValuedOpcode::core_c_olt_s { .. } => Self::core_c_olt_s,
            ValuedOpcode::core_c_ult_s { .. } => Self::core_c_ult_s,
            ValuedOpcode::core_c_ole_s { .. } => Self::core_c_ole_s,
            ValuedOpcode::core_c_ule_s { .. } => Self::core_c_ule_s,
            ValuedOpcode::core_c_sf_s { .. } => Self::core_c_sf_s,
            ValuedOpcode::core_c_ngle_s { .. } => Self::core_c_ngle_s,
            ValuedOpcode::core_c_seq_s { .. } => Self::core_c_seq_s,
            ValuedOpcode::core_c_ngl_s { .. } => Self::core_c_ngl_s,
            ValuedOpcode::core_c_lt_s { .. } => Self::core_c_lt_s,
            ValuedOpcode::core_c_nge_s { .. } => Self::core_c_nge_s,
            ValuedOpcode::core_c_le_s { .. } => Self::core_c_le_s,
            ValuedOpcode::core_c_ngt_s { .. } => Self::core_c_ngt_s,
            ValuedOpcode::core_add_d { .. } => Self::core_add_d,
            ValuedOpcode::core_sub_d { .. } => Self::core_sub_d,
            ValuedOpcode::core_mul_d { .. } => Self::core_mul_d,
            ValuedOpcode::core_div_d { .. } => Self::core_div_d,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_sqrt_d { .. } => Self::core_sqrt_d,
            ValuedOpcode::core_abs_d { .. } => Self::core_abs_d,
            ValuedOpcode::core_mov_d { .. } => Self::core_mov_d,
            ValuedOpcode::core_neg_d { .. } => Self::core_neg_d,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_round_l_d { .. } => Self::core_round_l_d,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_trunc_l_d { .. } => Self::core_trunc_l_d,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_ceil_l_d { .. } => Self::core_ceil_l_d,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_floor_l_d { .. } => Self::core_floor_l_d,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_round_w_d { .. } => Self::core_round_w_d,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_trunc_w_d { .. } => Self::core_trunc_w_d,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_ceil_w_d { .. } => Self::core_ceil_w_d,
            #[cfg(feature = "MIPS_II")]
            ValuedOpcode::core_floor_w_d { .. } => Self::core_floor_w_d,
            ValuedOpcode::core_cvt_s_d { .. } => Self::core_cvt_s_d,
            ValuedOpcode::core_cvt_w_d { .. } => Self::core_cvt_w_d,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_cvt_l_d { .. } => Self::core_cvt_l_d,
            ValuedOpcode::core_c_f_d { .. } => Self::core_c_f_d,
            ValuedOpcode::core_c_un_d { .. } => Self::core_c_un_d,
            ValuedOpcode::core_c_eq_d { .. } => Self::core_c_eq_d,
            ValuedOpcode::core_c_ueq_d { .. } => Self::core_c_ueq_d,
            ValuedOpcode::core_c_olt_d { .. } => Self::core_c_olt_d,
            ValuedOpcode::core_c_ult_d { .. } => Self::core_c_ult_d,
            ValuedOpcode::core_c_ole_d { .. } => Self::core_c_ole_d,
            ValuedOpcode::core_c_ule_d { .. } => Self::core_c_ule_d,
            ValuedOpcode::core_c_df_d { .. } => Self::core_c_df_d,
            ValuedOpcode::core_c_ngle_d { .. } => Self::core_c_ngle_d,
            ValuedOpcode::core_c_seq_d { .. } => Self::core_c_seq_d,
            ValuedOpcode::core_c_ngl_d { .. } => Self::core_c_ngl_d,
            ValuedOpcode::core_c_lt_d { .. } => Self::core_c_lt_d,
            ValuedOpcode::core_c_nge_d { .. } => Self::core_c_nge_d,
            ValuedOpcode::core_c_le_d { .. } => Self::core_c_le_d,
            ValuedOpcode::core_c_ngt_d { .. } => Self::core_c_ngt_d,
            ValuedOpcode::core_cvt_s_w { .. } => Self::core_cvt_s_w,
            ValuedOpcode::core_cvt_d_w { .. } => Self::core_cvt_d_w,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_cvt_s_l { .. } => Self::core_cvt_s_l,
            #[cfg(feature = "MIPS_III")]
            ValuedOpcode::core_cvt_d_l { .. } => Self::core_cvt_d_l,
            ValuedOpcode::core_mfc2 { .. } => Self::core_mfc2,
            ValuedOpcode::core_mtc2 { .. } => Self::core_mtc2,
            ValuedOpcode::core_cfc2 { .. } => Self::core_cfc2,
            ValuedOpcode::core_ctc2 { .. } => Self::core_ctc2,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lbv { .. } => Self::rsp_lbv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lsv { .. } => Self::rsp_lsv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_llv { .. } => Self::rsp_llv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_ldv { .. } => Self::rsp_ldv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lqv { .. } => Self::rsp_lqv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lrv { .. } => Self::rsp_lrv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lpv { .. } => Self::rsp_lpv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_luv { .. } => Self::rsp_luv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lhv { .. } => Self::rsp_lhv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_lfv { .. } => Self::rsp_lfv,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_lwv { .. } => Self::rsp_lwv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_ltv { .. } => Self::rsp_ltv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_sbv { .. } => Self::rsp_sbv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_ssv { .. } => Self::rsp_ssv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_slv { .. } => Self::rsp_slv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_sdv { .. } => Self::rsp_sdv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_sqv { .. } => Self::rsp_sqv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_srv { .. } => Self::rsp_srv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_spv { .. } => Self::rsp_spv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_suv { .. } => Self::rsp_suv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_shv { .. } => Self::rsp_shv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_sfv { .. } => Self::rsp_sfv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_swv { .. } => Self::rsp_swv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_stv { .. } => Self::rsp_stv,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_mfc0 { .. } => Self::rsp_mfc0,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_mtc0 { .. } => Self::rsp_mtc0,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_mfc2 { .. } => Self::rsp_mfc2,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_mtc2 { .. } => Self::rsp_mtc2,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_cfc2 { .. } => Self::rsp_cfc2,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_ctc2 { .. } => Self::rsp_ctc2,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmulf { .. } => Self::rsp_vmulf,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmulu { .. } => Self::rsp_vmulu,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrndp { .. } => Self::rsp_vrndp,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmulq { .. } => Self::rsp_vmulq,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmudl { .. } => Self::rsp_vmudl,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmudm { .. } => Self::rsp_vmudm,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmudn { .. } => Self::rsp_vmudn,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmudh { .. } => Self::rsp_vmudh,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmacf { .. } => Self::rsp_vmacf,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmacu { .. } => Self::rsp_vmacu,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrndn { .. } => Self::rsp_vrndn,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmacq { .. } => Self::rsp_vmacq,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmadl { .. } => Self::rsp_vmadl,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmadm { .. } => Self::rsp_vmadm,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmadn { .. } => Self::rsp_vmadn,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmadh { .. } => Self::rsp_vmadh,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vadd { .. } => Self::rsp_vadd,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vsub { .. } => Self::rsp_vsub,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsut { .. } => Self::rsp_vsut,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vabs { .. } => Self::rsp_vabs,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vaddc { .. } => Self::rsp_vaddc,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vsubc { .. } => Self::rsp_vsubc,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vaddb { .. } => Self::rsp_vaddb,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsubb { .. } => Self::rsp_vsubb,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vaccb { .. } => Self::rsp_vaccb,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsucb { .. } => Self::rsp_vsucb,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsad { .. } => Self::rsp_vsad,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsac { .. } => Self::rsp_vsac,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsum { .. } => Self::rsp_vsum,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vsar { .. } => Self::rsp_vsar,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vacc { .. } => Self::rsp_vacc,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vsuc { .. } => Self::rsp_vsuc,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vlt { .. } => Self::rsp_vlt,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_veq { .. } => Self::rsp_veq,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vne { .. } => Self::rsp_vne,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vge { .. } => Self::rsp_vge,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vcl { .. } => Self::rsp_vcl,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vch { .. } => Self::rsp_vch,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vcr { .. } => Self::rsp_vcr,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmrg { .. } => Self::rsp_vmrg,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vand { .. } => Self::rsp_vand,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vnand { .. } => Self::rsp_vnand,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vor { .. } => Self::rsp_vor,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vnor { .. } => Self::rsp_vnor,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vxor { .. } => Self::rsp_vxor,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vnxor { .. } => Self::rsp_vnxor,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_v056 { .. } => Self::rsp_v056,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_v057 { .. } => Self::rsp_v057,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrcp { .. } => Self::rsp_vrcp,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrcpl { .. } => Self::rsp_vrcpl,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrcph { .. } => Self::rsp_vrcph,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vmov { .. } => Self::rsp_vmov,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrsq { .. } => Self::rsp_vrsq,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrsql { .. } => Self::rsp_vrsql,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vrsqh { .. } => Self::rsp_vrsqh,
            #[cfg(feature = "RSP")]
            ValuedOpcode::rsp_vnop { .. } => Self::rsp_vnop,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vextt { .. } => Self::rsp_vextt,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vextq { .. } => Self::rsp_vextq,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vextn { .. } => Self::rsp_vextn,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_v073 { .. } => Self::rsp_v073,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vinst { .. } => Self::rsp_vinst,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vinsq { .. } => Self::rsp_vinsq,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vinsn { .. } => Self::rsp_vinsn,
            #[cfg(feature = "RspViceMsp")]
            ValuedOpcode::rsp_vnull { .. } => Self::rsp_vnull,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_rtps { .. } => Self::r3000gte_rtps,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_rtpt { .. } => Self::r3000gte_rtpt,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_dpcl { .. } => Self::r3000gte_dpcl,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_dpcs { .. } => Self::r3000gte_dpcs,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_dpct { .. } => Self::r3000gte_dpct,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_intpl { .. } => Self::r3000gte_intpl,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_ncs { .. } => Self::r3000gte_ncs,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_nct { .. } => Self::r3000gte_nct,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_ncds { .. } => Self::r3000gte_ncds,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_ncdt { .. } => Self::r3000gte_ncdt,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_nccs { .. } => Self::r3000gte_nccs,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_ncct { .. } => Self::r3000gte_ncct,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_cdp { .. } => Self::r3000gte_cdp,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_cc { .. } => Self::r3000gte_cc,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_nclip { .. } => Self::r3000gte_nclip,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_avsz3 { .. } => Self::r3000gte_avsz3,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_avsz4 { .. } => Self::r3000gte_avsz4,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_mvmva { .. } => Self::r3000gte_mvmva,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_sqr { .. } => Self::r3000gte_sqr,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_op { .. } => Self::r3000gte_op,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_gpf { .. } => Self::r3000gte_gpf,
            #[cfg(feature = "R3000GTE")]
            ValuedOpcode::r3000gte_gpl { .. } => Self::r3000gte_gpl,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_lv_s { .. } => Self::r4000allegrex_lv_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_sv_s { .. } => Self::r4000allegrex_sv_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_lv_q { .. } => Self::r4000allegrex_lv_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_sv_q { .. } => Self::r4000allegrex_sv_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_clz { .. } => Self::r4000allegrex_clz,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_clo { .. } => Self::r4000allegrex_clo,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_madd { .. } => Self::r4000allegrex_madd,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_maddu { .. } => Self::r4000allegrex_maddu,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_msub { .. } => Self::r4000allegrex_msub,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_msubu { .. } => Self::r4000allegrex_msubu,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_movz { .. } => Self::r4000allegrex_movz,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_movn { .. } => Self::r4000allegrex_movn,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_max { .. } => Self::r4000allegrex_max,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_min { .. } => Self::r4000allegrex_min,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_srl { .. } => Self::r4000allegrex_srl,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_rotr { .. } => Self::r4000allegrex_rotr,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_srlv { .. } => Self::r4000allegrex_srlv,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_rotrv { .. } => Self::r4000allegrex_rotrv,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_sleep { .. } => Self::r4000allegrex_sleep,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_mfie { .. } => Self::r4000allegrex_mfie,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_mtie { .. } => Self::r4000allegrex_mtie,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_ext { .. } => Self::r4000allegrex_ext,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_ins { .. } => Self::r4000allegrex_ins,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_wsbh { .. } => Self::r4000allegrex_wsbh,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_wsbw { .. } => Self::r4000allegrex_wsbw,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_seb { .. } => Self::r4000allegrex_seb,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_seh { .. } => Self::r4000allegrex_seh,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_bitrev { .. } => Self::r4000allegrex_bitrev,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_bvf { .. } => Self::r4000allegrex_bvf,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_bvt { .. } => Self::r4000allegrex_bvt,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_bvfl { .. } => Self::r4000allegrex_bvfl,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_bvtl { .. } => Self::r4000allegrex_bvtl,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_mfv { .. } => Self::r4000allegrex_mfv,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_mfvc { .. } => Self::r4000allegrex_mfvc,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsync2 { .. } => Self::r4000allegrex_vsync2,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_mtv { .. } => Self::r4000allegrex_mtv,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_mtvc { .. } => Self::r4000allegrex_mtvc,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vadd_s { .. } => Self::r4000allegrex_vadd_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vadd_p { .. } => Self::r4000allegrex_vadd_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vadd_t { .. } => Self::r4000allegrex_vadd_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vadd_q { .. } => Self::r4000allegrex_vadd_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsub_s { .. } => Self::r4000allegrex_vsub_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsub_p { .. } => Self::r4000allegrex_vsub_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsub_t { .. } => Self::r4000allegrex_vsub_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsub_q { .. } => Self::r4000allegrex_vsub_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsbn_s { .. } => Self::r4000allegrex_vsbn_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdiv_s { .. } => Self::r4000allegrex_vdiv_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdiv_p { .. } => Self::r4000allegrex_vdiv_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdiv_t { .. } => Self::r4000allegrex_vdiv_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdiv_q { .. } => Self::r4000allegrex_vdiv_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmul_s { .. } => Self::r4000allegrex_vmul_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmul_p { .. } => Self::r4000allegrex_vmul_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmul_t { .. } => Self::r4000allegrex_vmul_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmul_q { .. } => Self::r4000allegrex_vmul_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdot_p { .. } => Self::r4000allegrex_vdot_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdot_t { .. } => Self::r4000allegrex_vdot_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdot_q { .. } => Self::r4000allegrex_vdot_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscl_p { .. } => Self::r4000allegrex_vscl_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscl_t { .. } => Self::r4000allegrex_vscl_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscl_q { .. } => Self::r4000allegrex_vscl_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vhdp_p { .. } => Self::r4000allegrex_vhdp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vhdp_t { .. } => Self::r4000allegrex_vhdp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vhdp_q { .. } => Self::r4000allegrex_vhdp_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcrs_t { .. } => Self::r4000allegrex_vcrs_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vdet_p { .. } => Self::r4000allegrex_vdet_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmp_s { .. } => Self::r4000allegrex_vcmp_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmp_p { .. } => Self::r4000allegrex_vcmp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmp_t { .. } => Self::r4000allegrex_vcmp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmp_q { .. } => Self::r4000allegrex_vcmp_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmin_s { .. } => Self::r4000allegrex_vmin_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmin_p { .. } => Self::r4000allegrex_vmin_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmin_t { .. } => Self::r4000allegrex_vmin_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmin_q { .. } => Self::r4000allegrex_vmin_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmax_s { .. } => Self::r4000allegrex_vmax_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmax_p { .. } => Self::r4000allegrex_vmax_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmax_t { .. } => Self::r4000allegrex_vmax_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmax_q { .. } => Self::r4000allegrex_vmax_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscmp_s { .. } => Self::r4000allegrex_vscmp_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscmp_p { .. } => Self::r4000allegrex_vscmp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscmp_t { .. } => Self::r4000allegrex_vscmp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vscmp_q { .. } => Self::r4000allegrex_vscmp_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsge_s { .. } => Self::r4000allegrex_vsge_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsge_p { .. } => Self::r4000allegrex_vsge_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsge_t { .. } => Self::r4000allegrex_vsge_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsge_q { .. } => Self::r4000allegrex_vsge_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vslt_s { .. } => Self::r4000allegrex_vslt_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vslt_p { .. } => Self::r4000allegrex_vslt_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vslt_t { .. } => Self::r4000allegrex_vslt_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vslt_q { .. } => Self::r4000allegrex_vslt_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vwbn_s { .. } => Self::r4000allegrex_vwbn_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmov_s { .. } => Self::r4000allegrex_vmov_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmov_p { .. } => Self::r4000allegrex_vmov_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmov_t { .. } => Self::r4000allegrex_vmov_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmov_q { .. } => Self::r4000allegrex_vmov_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vabs_s { .. } => Self::r4000allegrex_vabs_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vabs_p { .. } => Self::r4000allegrex_vabs_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vabs_t { .. } => Self::r4000allegrex_vabs_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vabs_q { .. } => Self::r4000allegrex_vabs_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vneg_s { .. } => Self::r4000allegrex_vneg_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vneg_p { .. } => Self::r4000allegrex_vneg_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vneg_t { .. } => Self::r4000allegrex_vneg_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vneg_q { .. } => Self::r4000allegrex_vneg_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vidt_p { .. } => Self::r4000allegrex_vidt_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vidt_q { .. } => Self::r4000allegrex_vidt_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat0_s { .. } => Self::r4000allegrex_vsat0_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat0_p { .. } => Self::r4000allegrex_vsat0_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat0_t { .. } => Self::r4000allegrex_vsat0_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat0_q { .. } => Self::r4000allegrex_vsat0_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat1_s { .. } => Self::r4000allegrex_vsat1_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat1_p { .. } => Self::r4000allegrex_vsat1_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat1_t { .. } => Self::r4000allegrex_vsat1_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsat1_q { .. } => Self::r4000allegrex_vsat1_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vzero_s { .. } => Self::r4000allegrex_vzero_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vzero_p { .. } => Self::r4000allegrex_vzero_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vzero_t { .. } => Self::r4000allegrex_vzero_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vzero_q { .. } => Self::r4000allegrex_vzero_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vone_s { .. } => Self::r4000allegrex_vone_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vone_p { .. } => Self::r4000allegrex_vone_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vone_t { .. } => Self::r4000allegrex_vone_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vone_q { .. } => Self::r4000allegrex_vone_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrcp_s { .. } => Self::r4000allegrex_vrcp_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrcp_p { .. } => Self::r4000allegrex_vrcp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrcp_t { .. } => Self::r4000allegrex_vrcp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrcp_q { .. } => Self::r4000allegrex_vrcp_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrsq_s { .. } => Self::r4000allegrex_vrsq_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrsq_p { .. } => Self::r4000allegrex_vrsq_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrsq_t { .. } => Self::r4000allegrex_vrsq_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrsq_q { .. } => Self::r4000allegrex_vrsq_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsin_s { .. } => Self::r4000allegrex_vsin_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsin_p { .. } => Self::r4000allegrex_vsin_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsin_t { .. } => Self::r4000allegrex_vsin_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsin_q { .. } => Self::r4000allegrex_vsin_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcos_s { .. } => Self::r4000allegrex_vcos_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcos_p { .. } => Self::r4000allegrex_vcos_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcos_t { .. } => Self::r4000allegrex_vcos_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcos_q { .. } => Self::r4000allegrex_vcos_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vexp2_s { .. } => Self::r4000allegrex_vexp2_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vexp2_p { .. } => Self::r4000allegrex_vexp2_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vexp2_t { .. } => Self::r4000allegrex_vexp2_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vexp2_q { .. } => Self::r4000allegrex_vexp2_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vlog2_s { .. } => Self::r4000allegrex_vlog2_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vlog2_p { .. } => Self::r4000allegrex_vlog2_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vlog2_t { .. } => Self::r4000allegrex_vlog2_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vlog2_q { .. } => Self::r4000allegrex_vlog2_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsqrt_s { .. } => Self::r4000allegrex_vsqrt_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsqrt_p { .. } => Self::r4000allegrex_vsqrt_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsqrt_t { .. } => Self::r4000allegrex_vsqrt_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsqrt_q { .. } => Self::r4000allegrex_vsqrt_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vasin_s { .. } => Self::r4000allegrex_vasin_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vasin_p { .. } => Self::r4000allegrex_vasin_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vasin_t { .. } => Self::r4000allegrex_vasin_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vasin_q { .. } => Self::r4000allegrex_vasin_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnrcp_s { .. } => Self::r4000allegrex_vnrcp_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnrcp_p { .. } => Self::r4000allegrex_vnrcp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnrcp_t { .. } => Self::r4000allegrex_vnrcp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnrcp_q { .. } => Self::r4000allegrex_vnrcp_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnsin_s { .. } => Self::r4000allegrex_vnsin_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnsin_p { .. } => Self::r4000allegrex_vnsin_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnsin_t { .. } => Self::r4000allegrex_vnsin_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnsin_q { .. } => Self::r4000allegrex_vnsin_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrexp2_s { .. } => Self::r4000allegrex_vrexp2_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrexp2_p { .. } => Self::r4000allegrex_vrexp2_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrexp2_t { .. } => Self::r4000allegrex_vrexp2_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrexp2_q { .. } => Self::r4000allegrex_vrexp2_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrnds_s { .. } => Self::r4000allegrex_vrnds_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndi_s { .. } => Self::r4000allegrex_vrndi_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndi_p { .. } => Self::r4000allegrex_vrndi_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndi_t { .. } => Self::r4000allegrex_vrndi_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndi_q { .. } => Self::r4000allegrex_vrndi_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf1_s { .. } => Self::r4000allegrex_vrndf1_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf1_p { .. } => Self::r4000allegrex_vrndf1_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf1_t { .. } => Self::r4000allegrex_vrndf1_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf1_q { .. } => Self::r4000allegrex_vrndf1_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf2_s { .. } => Self::r4000allegrex_vrndf2_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf2_p { .. } => Self::r4000allegrex_vrndf2_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf2_t { .. } => Self::r4000allegrex_vrndf2_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrndf2_q { .. } => Self::r4000allegrex_vrndf2_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2h_p { .. } => Self::r4000allegrex_vf2h_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2h_q { .. } => Self::r4000allegrex_vf2h_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vh2f_s { .. } => Self::r4000allegrex_vh2f_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vh2f_p { .. } => Self::r4000allegrex_vh2f_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsbz_s { .. } => Self::r4000allegrex_vsbz_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vlgb_s { .. } => Self::r4000allegrex_vlgb_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vuc2ifs_s { .. } => Self::r4000allegrex_vuc2ifs_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vc2i_s { .. } => Self::r4000allegrex_vc2i_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vus2i_s { .. } => Self::r4000allegrex_vus2i_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vus2i_p { .. } => Self::r4000allegrex_vus2i_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vs2i_s { .. } => Self::r4000allegrex_vs2i_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vs2i_p { .. } => Self::r4000allegrex_vs2i_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2uc_q { .. } => Self::r4000allegrex_vi2uc_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2c_q { .. } => Self::r4000allegrex_vi2c_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2us_p { .. } => Self::r4000allegrex_vi2us_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2us_q { .. } => Self::r4000allegrex_vi2us_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2s_p { .. } => Self::r4000allegrex_vi2s_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2s_q { .. } => Self::r4000allegrex_vi2s_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsrt1_q { .. } => Self::r4000allegrex_vsrt1_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsrt2_q { .. } => Self::r4000allegrex_vsrt2_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vbfy1_p { .. } => Self::r4000allegrex_vbfy1_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vbfy1_q { .. } => Self::r4000allegrex_vbfy1_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vbfy2_q { .. } => Self::r4000allegrex_vbfy2_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vocp_s { .. } => Self::r4000allegrex_vocp_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vocp_p { .. } => Self::r4000allegrex_vocp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vocp_t { .. } => Self::r4000allegrex_vocp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vocp_q { .. } => Self::r4000allegrex_vocp_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsocp_s { .. } => Self::r4000allegrex_vsocp_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsocp_p { .. } => Self::r4000allegrex_vsocp_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vfad_p { .. } => Self::r4000allegrex_vfad_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vfad_t { .. } => Self::r4000allegrex_vfad_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vfad_q { .. } => Self::r4000allegrex_vfad_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vavg_p { .. } => Self::r4000allegrex_vavg_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vavg_t { .. } => Self::r4000allegrex_vavg_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vavg_q { .. } => Self::r4000allegrex_vavg_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsrt3_q { .. } => Self::r4000allegrex_vsrt3_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsrt4_q { .. } => Self::r4000allegrex_vsrt4_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsgn_s { .. } => Self::r4000allegrex_vsgn_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsgn_p { .. } => Self::r4000allegrex_vsgn_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsgn_t { .. } => Self::r4000allegrex_vsgn_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsgn_q { .. } => Self::r4000allegrex_vsgn_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmfvc { .. } => Self::r4000allegrex_vmfvc,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmtvc { .. } => Self::r4000allegrex_vmtvc,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vt4444_q { .. } => Self::r4000allegrex_vt4444_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vt5551_q { .. } => Self::r4000allegrex_vt5551_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vt5650_q { .. } => Self::r4000allegrex_vt5650_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcst_s { .. } => Self::r4000allegrex_vcst_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcst_p { .. } => Self::r4000allegrex_vcst_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcst_t { .. } => Self::r4000allegrex_vcst_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcst_q { .. } => Self::r4000allegrex_vcst_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2in_s { .. } => Self::r4000allegrex_vf2in_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2in_p { .. } => Self::r4000allegrex_vf2in_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2in_t { .. } => Self::r4000allegrex_vf2in_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2in_q { .. } => Self::r4000allegrex_vf2in_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iz_s { .. } => Self::r4000allegrex_vf2iz_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iz_p { .. } => Self::r4000allegrex_vf2iz_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iz_t { .. } => Self::r4000allegrex_vf2iz_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iz_q { .. } => Self::r4000allegrex_vf2iz_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iu_s { .. } => Self::r4000allegrex_vf2iu_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iu_p { .. } => Self::r4000allegrex_vf2iu_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iu_t { .. } => Self::r4000allegrex_vf2iu_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2iu_q { .. } => Self::r4000allegrex_vf2iu_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2id_s { .. } => Self::r4000allegrex_vf2id_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2id_p { .. } => Self::r4000allegrex_vf2id_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2id_t { .. } => Self::r4000allegrex_vf2id_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vf2id_q { .. } => Self::r4000allegrex_vf2id_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2f_s { .. } => Self::r4000allegrex_vi2f_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2f_p { .. } => Self::r4000allegrex_vi2f_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2f_t { .. } => Self::r4000allegrex_vi2f_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vi2f_q { .. } => Self::r4000allegrex_vi2f_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovt_s { .. } => Self::r4000allegrex_vcmovt_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovt_p { .. } => Self::r4000allegrex_vcmovt_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovt_t { .. } => Self::r4000allegrex_vcmovt_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovt_q { .. } => Self::r4000allegrex_vcmovt_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovf_s { .. } => Self::r4000allegrex_vcmovf_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovf_p { .. } => Self::r4000allegrex_vcmovf_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovf_t { .. } => Self::r4000allegrex_vcmovf_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcmovf_q { .. } => Self::r4000allegrex_vcmovf_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_lvl_q { .. } => Self::r4000allegrex_lvl_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_lvr_q { .. } => Self::r4000allegrex_lvr_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vpfxs { .. } => Self::r4000allegrex_vpfxs,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vpfxt { .. } => Self::r4000allegrex_vpfxt,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vpfxd { .. } => Self::r4000allegrex_vpfxd,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_viim_s { .. } => Self::r4000allegrex_viim_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vfim_s { .. } => Self::r4000allegrex_vfim_s,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmmul_p { .. } => Self::r4000allegrex_vmmul_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmmul_t { .. } => Self::r4000allegrex_vmmul_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmmul_q { .. } => Self::r4000allegrex_vmmul_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vhtfm2_p { .. } => Self::r4000allegrex_vhtfm2_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vtfm2_p { .. } => Self::r4000allegrex_vtfm2_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vhtfm3_t { .. } => Self::r4000allegrex_vhtfm3_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vtfm3_t { .. } => Self::r4000allegrex_vtfm3_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vhtfm4_q { .. } => Self::r4000allegrex_vhtfm4_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vtfm4_q { .. } => Self::r4000allegrex_vtfm4_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmscl_p { .. } => Self::r4000allegrex_vmscl_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmscl_t { .. } => Self::r4000allegrex_vmscl_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmscl_q { .. } => Self::r4000allegrex_vmscl_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vcrsp_t { .. } => Self::r4000allegrex_vcrsp_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vqmul_q { .. } => Self::r4000allegrex_vqmul_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrot_p { .. } => Self::r4000allegrex_vrot_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrot_t { .. } => Self::r4000allegrex_vrot_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vrot_q { .. } => Self::r4000allegrex_vrot_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmmov_p { .. } => Self::r4000allegrex_vmmov_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmmov_t { .. } => Self::r4000allegrex_vmmov_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmmov_q { .. } => Self::r4000allegrex_vmmov_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmidt_p { .. } => Self::r4000allegrex_vmidt_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmidt_t { .. } => Self::r4000allegrex_vmidt_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmidt_q { .. } => Self::r4000allegrex_vmidt_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmzero_p { .. } => Self::r4000allegrex_vmzero_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmzero_t { .. } => Self::r4000allegrex_vmzero_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmzero_q { .. } => Self::r4000allegrex_vmzero_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmone_p { .. } => Self::r4000allegrex_vmone_p,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmone_t { .. } => Self::r4000allegrex_vmone_t,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vmone_q { .. } => Self::r4000allegrex_vmone_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_svl_q { .. } => Self::r4000allegrex_svl_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_svr_q { .. } => Self::r4000allegrex_svr_q,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vnop { .. } => Self::r4000allegrex_vnop,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vsync { .. } => Self::r4000allegrex_vsync,
            #[cfg(feature = "R4000ALLEGREX")]
            ValuedOpcode::r4000allegrex_vflush { .. } => Self::r4000allegrex_vflush,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_lq { .. } => Self::r5900ee_lq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_sq { .. } => Self::r5900ee_sq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_lqc2 { .. } => Self::r5900ee_lqc2,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_sqc2 { .. } => Self::r5900ee_sqc2,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_sync_p { .. } => Self::r5900ee_sync_p,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mult { .. } => Self::r5900ee_mult,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mfsa { .. } => Self::r5900ee_mfsa,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mtsa { .. } => Self::r5900ee_mtsa,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mtsab { .. } => Self::r5900ee_mtsab,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mtsah { .. } => Self::r5900ee_mtsah,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ei { .. } => Self::r5900ee_ei,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_di { .. } => Self::r5900ee_di,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_c1__sqrt_s { .. } => Self::r5900ee_c1__sqrt_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_rsqrt_s { .. } => Self::r5900ee_rsqrt_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_adda_s { .. } => Self::r5900ee_adda_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_suba_s { .. } => Self::r5900ee_suba_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mula_s { .. } => Self::r5900ee_mula_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_madd_s { .. } => Self::r5900ee_madd_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_msub_s { .. } => Self::r5900ee_msub_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_madda_s { .. } => Self::r5900ee_madda_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_msuba_s { .. } => Self::r5900ee_msuba_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_max_s { .. } => Self::r5900ee_max_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_min_s { .. } => Self::r5900ee_min_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_c_lt_s { .. } => Self::r5900ee_c_lt_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_c_le_s { .. } => Self::r5900ee_c_le_s,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_qmfc2_ni { .. } => Self::r5900ee_qmfc2_ni,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_cfc2_ni { .. } => Self::r5900ee_cfc2_ni,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_qmtc2_ni { .. } => Self::r5900ee_qmtc2_ni,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ctc2_ni { .. } => Self::r5900ee_ctc2_ni,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_qmfc2_i { .. } => Self::r5900ee_qmfc2_i,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_cfc2_i { .. } => Self::r5900ee_cfc2_i,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_qmtc2_i { .. } => Self::r5900ee_qmtc2_i,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ctc2_i { .. } => Self::r5900ee_ctc2_i,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_bc2f { .. } => Self::r5900ee_bc2f,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_bc2t { .. } => Self::r5900ee_bc2t,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_bc2fl { .. } => Self::r5900ee_bc2fl,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_bc2tl { .. } => Self::r5900ee_bc2tl,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddx { .. } => Self::r5900ee_vaddx,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddy { .. } => Self::r5900ee_vaddy,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddz { .. } => Self::r5900ee_vaddz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddw { .. } => Self::r5900ee_vaddw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubx { .. } => Self::r5900ee_vsubx,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsuby { .. } => Self::r5900ee_vsuby,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubz { .. } => Self::r5900ee_vsubz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubw { .. } => Self::r5900ee_vsubw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddx { .. } => Self::r5900ee_vmaddx,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddy { .. } => Self::r5900ee_vmaddy,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddz { .. } => Self::r5900ee_vmaddz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddw { .. } => Self::r5900ee_vmaddw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubx { .. } => Self::r5900ee_vmsubx,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsuby { .. } => Self::r5900ee_vmsuby,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubz { .. } => Self::r5900ee_vmsubz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubw { .. } => Self::r5900ee_vmsubw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaxx { .. } => Self::r5900ee_vmaxx,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaxy { .. } => Self::r5900ee_vmaxy,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaxz { .. } => Self::r5900ee_vmaxz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaxw { .. } => Self::r5900ee_vmaxw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vminix { .. } => Self::r5900ee_vminix,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vminiy { .. } => Self::r5900ee_vminiy,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vminiz { .. } => Self::r5900ee_vminiz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vminiw { .. } => Self::r5900ee_vminiw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulx { .. } => Self::r5900ee_vmulx,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmuly { .. } => Self::r5900ee_vmuly,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulz { .. } => Self::r5900ee_vmulz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulw { .. } => Self::r5900ee_vmulw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulq { .. } => Self::r5900ee_vmulq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaxi { .. } => Self::r5900ee_vmaxi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmuli { .. } => Self::r5900ee_vmuli,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vminii { .. } => Self::r5900ee_vminii,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddq { .. } => Self::r5900ee_vaddq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddq { .. } => Self::r5900ee_vmaddq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddi { .. } => Self::r5900ee_vaddi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddi { .. } => Self::r5900ee_vmaddi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubq { .. } => Self::r5900ee_vsubq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubq { .. } => Self::r5900ee_vmsubq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubi { .. } => Self::r5900ee_vsubi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubi { .. } => Self::r5900ee_vmsubi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vadd { .. } => Self::r5900ee_vadd,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmadd { .. } => Self::r5900ee_vmadd,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmul { .. } => Self::r5900ee_vmul,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmax { .. } => Self::r5900ee_vmax,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsub { .. } => Self::r5900ee_vsub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsub { .. } => Self::r5900ee_vmsub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vopmsub { .. } => Self::r5900ee_vopmsub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmini { .. } => Self::r5900ee_vmini,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viadd { .. } => Self::r5900ee_viadd,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_visub { .. } => Self::r5900ee_visub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viaddi { .. } => Self::r5900ee_viaddi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viand { .. } => Self::r5900ee_viand,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vior { .. } => Self::r5900ee_vior,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vcallms { .. } => Self::r5900ee_vcallms,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vcallmsr { .. } => Self::r5900ee_vcallmsr,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddax { .. } => Self::r5900ee_vaddax,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vadday { .. } => Self::r5900ee_vadday,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddaz { .. } => Self::r5900ee_vaddaz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddaw { .. } => Self::r5900ee_vaddaw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubax { .. } => Self::r5900ee_vsubax,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubay { .. } => Self::r5900ee_vsubay,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubaz { .. } => Self::r5900ee_vsubaz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubaw { .. } => Self::r5900ee_vsubaw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddax { .. } => Self::r5900ee_vmaddax,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmadday { .. } => Self::r5900ee_vmadday,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddaz { .. } => Self::r5900ee_vmaddaz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddaw { .. } => Self::r5900ee_vmaddaw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubax { .. } => Self::r5900ee_vmsubax,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubay { .. } => Self::r5900ee_vmsubay,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubaz { .. } => Self::r5900ee_vmsubaz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubaw { .. } => Self::r5900ee_vmsubaw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vitof0 { .. } => Self::r5900ee_vitof0,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vitof4 { .. } => Self::r5900ee_vitof4,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vitof12 { .. } => Self::r5900ee_vitof12,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vitof15 { .. } => Self::r5900ee_vitof15,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vftoi0 { .. } => Self::r5900ee_vftoi0,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vftoi4 { .. } => Self::r5900ee_vftoi4,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vftoi12 { .. } => Self::r5900ee_vftoi12,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vftoi15 { .. } => Self::r5900ee_vftoi15,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulax { .. } => Self::r5900ee_vmulax,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulay { .. } => Self::r5900ee_vmulay,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulaz { .. } => Self::r5900ee_vmulaz,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulaw { .. } => Self::r5900ee_vmulaw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulaq { .. } => Self::r5900ee_vmulaq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vabs { .. } => Self::r5900ee_vabs,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmulai { .. } => Self::r5900ee_vmulai,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vclipw { .. } => Self::r5900ee_vclipw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddaq { .. } => Self::r5900ee_vaddaq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddaq { .. } => Self::r5900ee_vmaddaq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vaddai { .. } => Self::r5900ee_vaddai,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmaddai { .. } => Self::r5900ee_vmaddai,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubaq { .. } => Self::r5900ee_vsubaq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubaq { .. } => Self::r5900ee_vmsubaq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsubai { .. } => Self::r5900ee_vsubai,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsubai { .. } => Self::r5900ee_vmsubai,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vadda { .. } => Self::r5900ee_vadda,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmadda { .. } => Self::r5900ee_vmadda,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmula { .. } => Self::r5900ee_vmula,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsuba { .. } => Self::r5900ee_vsuba,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmsuba { .. } => Self::r5900ee_vmsuba,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vopmula { .. } => Self::r5900ee_vopmula,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vnop { .. } => Self::r5900ee_vnop,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmove { .. } => Self::r5900ee_vmove,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmr32 { .. } => Self::r5900ee_vmr32,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vlqi { .. } => Self::r5900ee_vlqi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsqi { .. } => Self::r5900ee_vsqi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vlqd { .. } => Self::r5900ee_vlqd,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsqd { .. } => Self::r5900ee_vsqd,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vdiv { .. } => Self::r5900ee_vdiv,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vsqrt { .. } => Self::r5900ee_vsqrt,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vrsqrt { .. } => Self::r5900ee_vrsqrt,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vwaitq { .. } => Self::r5900ee_vwaitq,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmtir { .. } => Self::r5900ee_vmtir,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vmfir { .. } => Self::r5900ee_vmfir,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vrnext { .. } => Self::r5900ee_vrnext,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vrget { .. } => Self::r5900ee_vrget,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vrinit { .. } => Self::r5900ee_vrinit,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vrxor { .. } => Self::r5900ee_vrxor,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vilwr_w { .. } => Self::r5900ee_vilwr_w,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vilwr_z { .. } => Self::r5900ee_vilwr_z,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vilwr_y { .. } => Self::r5900ee_vilwr_y,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_vilwr_x { .. } => Self::r5900ee_vilwr_x,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viswr_w { .. } => Self::r5900ee_viswr_w,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viswr_z { .. } => Self::r5900ee_viswr_z,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viswr_y { .. } => Self::r5900ee_viswr_y,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_viswr_x { .. } => Self::r5900ee_viswr_x,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_madd { .. } => Self::r5900ee_madd,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_maddu { .. } => Self::r5900ee_maddu,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_plzcw { .. } => Self::r5900ee_plzcw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mfhi1 { .. } => Self::r5900ee_mfhi1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mthi1 { .. } => Self::r5900ee_mthi1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mflo1 { .. } => Self::r5900ee_mflo1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mtlo1 { .. } => Self::r5900ee_mtlo1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_mult1 { .. } => Self::r5900ee_mult1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_multu1 { .. } => Self::r5900ee_multu1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_div1 { .. } => Self::r5900ee_div1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_divu1 { .. } => Self::r5900ee_divu1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_madd1 { .. } => Self::r5900ee_madd1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_maddu1 { .. } => Self::r5900ee_maddu1,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psllh { .. } => Self::r5900ee_psllh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psrlh { .. } => Self::r5900ee_psrlh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psrah { .. } => Self::r5900ee_psrah,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psllw { .. } => Self::r5900ee_psllw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psrlw { .. } => Self::r5900ee_psrlw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psraw { .. } => Self::r5900ee_psraw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddw { .. } => Self::r5900ee_paddw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubw { .. } => Self::r5900ee_psubw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pcgtw { .. } => Self::r5900ee_pcgtw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmaxw { .. } => Self::r5900ee_pmaxw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddh { .. } => Self::r5900ee_paddh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubh { .. } => Self::r5900ee_psubh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pcgth { .. } => Self::r5900ee_pcgth,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmaxh { .. } => Self::r5900ee_pmaxh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddb { .. } => Self::r5900ee_paddb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubb { .. } => Self::r5900ee_psubb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pcgtb { .. } => Self::r5900ee_pcgtb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddsw { .. } => Self::r5900ee_paddsw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubsw { .. } => Self::r5900ee_psubsw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pextlw { .. } => Self::r5900ee_pextlw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ppacw { .. } => Self::r5900ee_ppacw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddsh { .. } => Self::r5900ee_paddsh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubsh { .. } => Self::r5900ee_psubsh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pextlh { .. } => Self::r5900ee_pextlh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ppach { .. } => Self::r5900ee_ppach,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddsb { .. } => Self::r5900ee_paddsb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubsb { .. } => Self::r5900ee_psubsb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pextlb { .. } => Self::r5900ee_pextlb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ppacb { .. } => Self::r5900ee_ppacb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pext5 { .. } => Self::r5900ee_pext5,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_ppac5 { .. } => Self::r5900ee_ppac5,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pabsw { .. } => Self::r5900ee_pabsw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pceqw { .. } => Self::r5900ee_pceqw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pminw { .. } => Self::r5900ee_pminw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_padsbh { .. } => Self::r5900ee_padsbh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pabsh { .. } => Self::r5900ee_pabsh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pceqh { .. } => Self::r5900ee_pceqh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pminh { .. } => Self::r5900ee_pminh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pceqb { .. } => Self::r5900ee_pceqb,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_padduw { .. } => Self::r5900ee_padduw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubuw { .. } => Self::r5900ee_psubuw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pextuw { .. } => Self::r5900ee_pextuw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_padduh { .. } => Self::r5900ee_padduh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubuh { .. } => Self::r5900ee_psubuh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pextuh { .. } => Self::r5900ee_pextuh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_paddub { .. } => Self::r5900ee_paddub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psubub { .. } => Self::r5900ee_psubub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pextub { .. } => Self::r5900ee_pextub,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_qfsrv { .. } => Self::r5900ee_qfsrv,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmaddw { .. } => Self::r5900ee_pmaddw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psllvw { .. } => Self::r5900ee_psllvw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psrlvw { .. } => Self::r5900ee_psrlvw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmsubw { .. } => Self::r5900ee_pmsubw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmfhi { .. } => Self::r5900ee_pmfhi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmflo { .. } => Self::r5900ee_pmflo,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pinth { .. } => Self::r5900ee_pinth,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmultw { .. } => Self::r5900ee_pmultw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pdivw { .. } => Self::r5900ee_pdivw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pcpyld { .. } => Self::r5900ee_pcpyld,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmaddh { .. } => Self::r5900ee_pmaddh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_phmadh { .. } => Self::r5900ee_phmadh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pand { .. } => Self::r5900ee_pand,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pxor { .. } => Self::r5900ee_pxor,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmsubh { .. } => Self::r5900ee_pmsubh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_phmsbh { .. } => Self::r5900ee_phmsbh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pexeh { .. } => Self::r5900ee_pexeh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_prevh { .. } => Self::r5900ee_prevh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmulth { .. } => Self::r5900ee_pmulth,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pdivbw { .. } => Self::r5900ee_pdivbw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pexew { .. } => Self::r5900ee_pexew,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_prot3w { .. } => Self::r5900ee_prot3w,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmadduw { .. } => Self::r5900ee_pmadduw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_psravw { .. } => Self::r5900ee_psravw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmthi { .. } => Self::r5900ee_pmthi,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmtlo { .. } => Self::r5900ee_pmtlo,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pinteh { .. } => Self::r5900ee_pinteh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmultuw { .. } => Self::r5900ee_pmultuw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pdivuw { .. } => Self::r5900ee_pdivuw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pcpyud { .. } => Self::r5900ee_pcpyud,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_por { .. } => Self::r5900ee_por,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pnor { .. } => Self::r5900ee_pnor,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pexch { .. } => Self::r5900ee_pexch,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pcpyh { .. } => Self::r5900ee_pcpyh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pexcw { .. } => Self::r5900ee_pexcw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmfhl_lw { .. } => Self::r5900ee_pmfhl_lw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmfhl_uw { .. } => Self::r5900ee_pmfhl_uw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmfhl_slw { .. } => Self::r5900ee_pmfhl_slw,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmfhl_lh { .. } => Self::r5900ee_pmfhl_lh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmfhl_sh { .. } => Self::r5900ee_pmfhl_sh,
            #[cfg(feature = "R5900EE")]
            ValuedOpcode::r5900ee_pmthl_lw { .. } => Self::r5900ee_pmthl_lw,
        }
    }
}
