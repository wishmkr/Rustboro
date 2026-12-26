//! Translated from `src/siirtc.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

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
// Data tables (translate with cdata.py): AgbLibRtcVersion

const ALARM_PM: u8 = 128;
const CS_HI: u16 = 4;
const DIR_0_OUT: i32 = 1;
const DIR_1_IN: i32 = 0;
const DIR_2_OUT: i32 = 4;
const DIR_ALL_OUT: u16 = 7;
const RD: i32 = 1;
const SCK_HI: u16 = 1;
const SIO_HI: i32 = 2;
const STATUS_24HOUR: u8 = 64;
const STATUS_INTAE: i32 = 32;
const STATUS_INTFE: i32 = 2;
const STATUS_INTME: i32 = 8;
const STATUS_POWER: i32 = 128;
const TEST_MODE: i32 = 128;
const WR: i32 = 0;

pub(crate) static sDummy: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sLocked: crate::global::Global<u8> = crate::global::Global::new(0);

unsafe extern "C" {
    static mut GPIOPortDirection: u16;
}

#[unsafe(no_mangle)]
pub fn SiiRtcUnprotect() {
    EnableGpioPortRead();
    sLocked.set(FALSE);
}
#[unsafe(no_mangle)]
pub fn SiiRtcProtect() {
    DisableGpioPortRead();
    sLocked.set(TRUE);
}
#[unsafe(no_mangle)]
pub fn SiiRtcProbe() -> u8 {
    let mut rtc: SiiRtcInfo = zeroed();
    if SiiRtcGetStatus(crate::global::lend(&mut rtc)) == 0 {
        return 0;
    }
    let mut errorCode: u8 = 0;
    if rtc.status as i32 & 192 == SIIRTCINFO_POWER || rtc.status as i32 & 192 == 0 {
        if SiiRtcReset() == 0 {
            return 0;
        }
        errorCode += 1;
    }
    SiiRtcGetTime(crate::global::Loan::of(&mut rtc));
    if rtc.second as i32 & TEST_MODE != 0 {
        if SiiRtcReset() == 0 {
            return errorCode << 4 & 0xF0;
        }
        errorCode += 1;
    }
    errorCode << 4 | 1
}
#[unsafe(no_mangle)]
pub fn SiiRtcReset() -> u8 {
    let mut rtc: SiiRtcInfo = zeroed();
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(96);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    rtc.status = SIIRTCINFO_24HOUR;
    let result: u8 = SiiRtcSetStatus(crate::global::lend(&mut rtc));
    result
}
#[unsafe(no_mangle)]
pub fn SiiRtcGetStatus(rtc: &crate::global::Global<SiiRtcInfo>) -> u8 {
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(99);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), 5);
    let statusData: u8 = ReadData();
    crate::gl!(
        rtc.status = statusData & 192
            | ((statusData as i32 & STATUS_INTAE) >> 3) as u8
            | ((statusData as i32 & STATUS_INTME) >> 2) as u8
            | ((statusData as i32 & STATUS_INTFE) >> 1) as u8
    );
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
pub fn SiiRtcSetStatus(rtc: &crate::global::Global<SiiRtcInfo>) -> u8 {
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    let statusData: u8 = STATUS_24HOUR
        | (crate::gl!(rtc.status) & SIIRTCINFO_INTAE) << 3
        | (crate::gl!(rtc.status) & 0x02) << 2
        | (crate::gl!(rtc.status) & 0x01) << 1;
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(98);
    WriteData(statusData);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
#[unsafe(no_mangle)]
pub fn SiiRtcGetDateTime(rtc: crate::global::Loan<'_, SiiRtcInfo>) -> u8 {
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(101);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), 5);
    for i in 0..7u8 {
        *rtc.cast::<u8>().at(i as u32) = ReadData();
    }
    *rtc.cast::<u8>().at(4) &= 0x7F;
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
pub fn SiiRtcSetDateTime(rtc: crate::global::Loan<'_, SiiRtcInfo>) -> u8 {
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(100);
    for i in 0..7u8 {
        WriteData(*rtc.cast::<u8>().at(i as u32));
    }
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
pub fn SiiRtcGetTime(rtc: crate::global::Loan<'_, SiiRtcInfo>) -> u8 {
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(103);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), 5);
    for i in 0..3u8 {
        *rtc.cast::<u8>().at(4 + i as u32) = ReadData();
    }
    *rtc.cast::<u8>().at(4) &= 0x7F;
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
pub fn SiiRtcSetTime(rtc: crate::global::Loan<'_, SiiRtcInfo>) -> u8 {
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C6), DIR_ALL_OUT);
    WriteCommand(102);
    for i in 0..3u8 {
        WriteData(*rtc.cast::<u8>().at(4 + i as u32));
    }
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
fn SiiRtcSetAlarm(rtc: &crate::global::Global<SiiRtcInfo>) -> u8 {
    let mut alarmData: CArray<u8, 2> = zeroed();
    if sLocked.get() == TRUE {
        return FALSE;
    }
    sLocked.set(TRUE);
    alarmData[0] = (crate::gl!(rtc.alarmHour) & 0xF) + 10 * (crate::gl!(rtc.alarmHour) >> 4 & 0xF);
    if alarmData[0] < 12 {
        alarmData[0] = crate::gl!(rtc.alarmHour);
    } else {
        alarmData[0] = crate::gl!(rtc.alarmHour) | ALARM_PM;
    }
    alarmData[1] = crate::gl!(rtc.alarmMinute);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
    unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        volatile_write(&raw mut GPIOPortDirection, DIR_ALL_OUT)
    };
    WriteCommand(104);
    for i in 0..2u8 {
        WriteData(alarmData[i]);
    }
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), SCK_HI);
    sLocked.set(FALSE);
    TRUE
}
fn WriteCommand(value: u8) -> i32 {
    let mut temp: u8 = 0;
    for i in 0..8u8 {
        temp = shr_i32(value as i32, 7 - i as u32) as u8 & 1;
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | CS_HI,
        );
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | CS_HI,
        );
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | CS_HI,
        );
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | 1 | CS_HI,
        );
    }
    0
}
fn WriteData(value: u8) -> i32 {
    let mut temp: u8 = 0;
    for i in 0..8u8 {
        temp = shr_i32(value as i32, i as u32) as u8 & 1;
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | CS_HI,
        );
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | CS_HI,
        );
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | CS_HI,
        );
        crate::c::port(
            crate::global::Link::<u16>::bus(0x80000C4),
            (temp as u16) << 1 | 1 | CS_HI,
        );
    }
    0
}
fn ReadData() -> u8 {
    let mut temp: u8 = 0;
    let mut value: u8 = 0;
    for i in 0..8u8 {
        crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), CS_HI);
        crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), CS_HI);
        crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), CS_HI);
        crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), CS_HI);
        crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), CS_HI);
        crate::c::port(crate::global::Link::<u16>::bus(0x80000C4), 5);
        temp = ((unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (0x80000C4_usize as *mut u16).read_volatile()
        } as i32
            & SIO_HI)
            >> 1) as u8;
        value = value >> 1 | temp << 7;
    }
    value
}
fn EnableGpioPortRead() {
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C8), TRUE as u16);
}
fn DisableGpioPortRead() {
    crate::c::port(crate::global::Link::<u16>::bus(0x80000C8), FALSE as u16);
}
