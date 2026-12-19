//
// Copyright 2023, Colias Group, LLC
//
// SPDX-License-Identifier: MIT
//

use crate::sys;

/// Corresponds to `seL4_VCPUReg`.
#[repr(u32)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum VCpuReg {
    SSTATUS = sys::seL4_VCPUReg::seL4_VCPUReg_SSTATUS,
    SIE = sys::seL4_VCPUReg::seL4_VCPUReg_SIE,
    STVEC = sys::seL4_VCPUReg::seL4_VCPUReg_STVEC,
    SSCRATCH = sys::seL4_VCPUReg::seL4_VCPUReg_SSCRATCH,
    SEPC = sys::seL4_VCPUReg::seL4_VCPUReg_SEPC,
    SCAUSE = sys::seL4_VCPUReg::seL4_VCPUReg_SCAUSE,
    STVAL = sys::seL4_VCPUReg::seL4_VCPUReg_STVAL,
    SIP = sys::seL4_VCPUReg::seL4_VCPUReg_SIP,
    SATP = sys::seL4_VCPUReg::seL4_VCPUReg_SATP,
    SCOUNTEREN = sys::seL4_VCPUReg::seL4_VCPUReg_SCOUNTEREN,
    SENVCFG = sys::seL4_VCPUReg::seL4_VCPUReg_SENVCFG,
    TIMECMP = sys::seL4_VCPUReg::seL4_VCPUReg_TIMECMP,
    TIMEDELTA = sys::seL4_VCPUReg::seL4_VCPUReg_TIMEDELTA,
    PRIV = sys::seL4_VCPUReg::seL4_VCPUReg_PRIV,
}

impl VCpuReg {
    pub const fn into_sys(self) -> sys::seL4_VCPUReg::Type {
        self as sys::seL4_VCPUReg::Type
    }
}
