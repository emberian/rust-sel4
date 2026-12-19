//
// Copyright 2023, Colias Group, LLC
//
// SPDX-License-Identifier: MIT
//

use core::ffi::c_uint;

use sel4_config::{sel4_cfg_enum, sel4_cfg_wrap_match};

use crate::{const_helpers::u32_into_usize, sys};

pub type ObjectTypeArch = ObjectTypeRISCV;

pub type ObjectBlueprintArch = ObjectBlueprintRiscV;

#[sel4_cfg_enum]
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ObjectTypeRISCV {
    _4kPage,
    MegaPage,
    PageTable,
    #[sel4_cfg(any(PT_LEVELS = "3", PT_LEVELS = "4"))]
    GigaPage,
    #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
    VCpu,
    #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
    VSpace,
}

impl ObjectTypeRISCV {
    pub(crate) const fn into_sys(self) -> c_uint {
        sel4_cfg_wrap_match! {
            match self {
                Self::_4kPage => sys::_object::seL4_RISCV_4K_Page,
                Self::MegaPage => sys::_object::seL4_RISCV_Mega_Page,
                #[sel4_cfg(any(PT_LEVELS = "3", PT_LEVELS = "4"))]
                Self::GigaPage => sys::_mode_object::seL4_RISCV_Giga_Page,
                Self::PageTable => sys::_object::seL4_RISCV_PageTableObject,
                #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
                Self::VCpu => sys::_object::seL4_RISCV_VCPUObject,
                #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
                Self::VSpace => sys::_mode_object::seL4_RISCV_VSpaceObject,
            }
        }
    }
}

#[sel4_cfg_enum]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObjectBlueprintRiscV {
    _4kPage,
    MegaPage,
    #[sel4_cfg(any(PT_LEVELS = "3", PT_LEVELS = "4"))]
    GigaPage,
    PageTable,
    /// A vCPU, under the hypervisor extension.
    #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
    VCpu,
    /// A G-stage root translation table (16 KiB for Sv39x4), under the hypervisor extension.
    #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
    VSpace,
}

impl ObjectBlueprintRiscV {
    pub(crate) const fn ty(self) -> ObjectTypeRISCV {
        sel4_cfg_wrap_match! {
            match self {
                Self::_4kPage => ObjectTypeRISCV::_4kPage,
                Self::MegaPage => ObjectTypeRISCV::MegaPage,
                #[sel4_cfg(any(PT_LEVELS = "3", PT_LEVELS = "4"))]
                Self::GigaPage => ObjectTypeRISCV::GigaPage,
                Self::PageTable => ObjectTypeRISCV::PageTable,
                #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
                Self::VCpu => ObjectTypeRISCV::VCpu,
                #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
                Self::VSpace => ObjectTypeRISCV::VSpace,
            }
        }
    }

    pub(crate) const fn physical_size_bits(self) -> usize {
        sel4_cfg_wrap_match! {
            match self {
                Self::_4kPage => u32_into_usize(sys::seL4_PageBits),
                Self::MegaPage => u32_into_usize(sys::seL4_LargePageBits),
                #[sel4_cfg(any(PT_LEVELS = "3", PT_LEVELS = "4"))]
                Self::GigaPage => u32_into_usize(sys::seL4_HugePageBits),
                Self::PageTable => u32_into_usize(sys::seL4_PageTableBits),
                #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
                Self::VCpu => u32_into_usize(sys::seL4_VCPUBits),
                #[sel4_cfg(RISCV_HYPERVISOR_SUPPORT)]
                Self::VSpace => u32_into_usize(sys::seL4_VSpaceBits),
            }
        }
    }
}
