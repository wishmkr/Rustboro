//! Translated from `src/agb_flash_1m.c` by tools/rustport/c2rs.py.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    static_mut_refs,
    unsafe_op_in_unsafe_fn,
    clashing_extern_declarations,
    unpredictable_function_pointer_comparisons,
    dangerous_implicit_autorefs,
    overflowing_literals,
    unused_assignments
)]

use crate::agb_flash::{
    EraseFlashChip, EraseFlashSector, PollFlashStatus, ProgramFlashByte, ProgramFlashSector,
    ReadFlashId, StartFlashTimer, StopFlashTimer, WaitForFlashWrite, gFlash, gFlashMaxTime,
    gFlashTimeoutFlag,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): AgbLibFlashVersion sSetupInfos

static sSetupInfos: Table<CArray<crate::global::Link<FlashSetupInfo>, 3>> =
    Table::of(&crate::data::agb_flash_1m::sSetupInfos);

#[unsafe(no_mangle)]
pub fn IdentifyFlash() -> u16 {
    crate::global::Link::<u16>::io(67109380_)
        .write_volatile(crate::global::Link::<u16>::io(67109380_).read_volatile() & 65532 | 3);
    let flashId: u16 = ReadFlashId();
    let mut setupInfo = crate::global::Link::first(&sSetupInfos);
    let mut result: u16 = 1;
    loop {
        if { crate::gl!(((*setupInfo).r()).r#type.ids).joined() as u8 } == 0 {
            break;
        }
        if flashId == { crate::gl!(((*setupInfo).r()).r#type.ids).joined() } {
            result = 0;
            break;
        }
        setupInfo = setupInfo.at(1);
    }
    crate::gl!(ProgramFlashByte = { crate::gl!(((*setupInfo).r()).programFlashByte) });
    crate::gl!(ProgramFlashSector = { crate::gl!(((*setupInfo).r()).programFlashSector) });
    crate::gl!(EraseFlashChip = { crate::gl!(((*setupInfo).r()).eraseFlashChip) });
    crate::gl!(EraseFlashSector = { crate::gl!(((*setupInfo).r()).eraseFlashSector) });
    crate::gl!(WaitForFlashWrite = { crate::gl!(((*setupInfo).r()).WaitForFlashWrite) });
    crate::gl!(gFlashMaxTime = { crate::gl!(((*setupInfo).r()).maxTime) });
    gFlash.follow(crate::global::Loan::to(crate::gl!(
        &((*setupInfo).r()).r#type
    )));
    result
}
pub fn WaitForFlashWrite_Common(phase: u8, addr: crate::global::Loan<'_, u8>, lastData: u8) -> u16 {
    let mut result: u16 = 0;
    let mut status: u8 = 0;
    StartFlashTimer(phase);
    while ({
        status = PollFlashStatus.get().unwrap_or_else(|| crate::c::missing())(addr);
        status
    }) != lastData
    {
        if status as i32 & 0x20 != 0 {
            if PollFlashStatus.get().unwrap_or_else(|| crate::c::missing())(addr) == lastData {
                break;
            }
            crate::c::port(crate::global::Link::<u8>::bus(0xE000000).at(21845), 0xF0);
            result = phase as u16 | 0xA000;
            break;
        }
        if gFlashTimeoutFlag.get() != 0 {
            if PollFlashStatus.get().unwrap_or_else(|| crate::c::missing())(addr) == lastData {
                break;
            }
            crate::c::port(crate::global::Link::<u8>::bus(0xE000000).at(21845), 0xF0);
            result = phase as u16 | 0xC000;
            break;
        }
    }
    StopFlashTimer();
    result
}
