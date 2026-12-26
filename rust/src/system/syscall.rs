//! GBA BIOS calls (was libagbsyscall, assembly).
//!
//! Each is the `svc` instruction for one BIOS function; arguments are already
//! in r0-r3 by the C calling convention, so a naked Thumb function holding
//! `svc #n; bx lr` is the whole call. Signatures follow include/gba/syscall.h.

#![allow(unused_variables)]

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn ArcTan2(x: i16, y: i16) -> u16 {
    core::arch::naked_asm!("svc #10", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn BgAffineSet(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
    count: i32,
) {
    core::arch::naked_asm!("svc #14", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn CpuFastSet(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
    control: u32,
) {
    core::arch::naked_asm!("svc #12", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn CpuSet(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
    control: u32,
) {
    core::arch::naked_asm!("svc #11", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn Div(num: i32, denom: i32) -> i32 {
    core::arch::naked_asm!("svc #6", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn LZ77UnCompVram(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
) {
    core::arch::naked_asm!("svc #18", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn LZ77UnCompWram(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
) {
    core::arch::naked_asm!("svc #17", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn MultiBoot(mp: crate::global::Loan<'_, u8>) -> i32 {
    core::arch::naked_asm!("movs r1, #1", "svc #37", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn ObjAffineSet(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
    count: i32,
    offset: i32,
) {
    core::arch::naked_asm!("svc #15", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn RegisterRamReset(reset_flags: u32) {
    core::arch::naked_asm!("svc #1", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn RLUnCompVram(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
) {
    core::arch::naked_asm!("svc #21", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn RLUnCompWram(
    src: crate::global::View<'_, u8>,
    dest: crate::global::Loan<'_, u8>,
) {
    core::arch::naked_asm!("svc #20", "bx lr")
}

/// Sleeps until the next interrupt.
#[cfg(target_arch = "arm")]
#[unsafe(naked)]
pub extern "C" fn Halt() {
    core::arch::naked_asm!("svc #2", "bx lr")
}

/// The BIOS's own table of sound functions; unused by the game.
#[cfg(target_arch = "arm")]
#[unsafe(naked)]
pub extern "C" fn MusicPlayerJumpTableCopy() {
    core::arch::naked_asm!("push {{lr}}", "svc #42", "pop {{r1}}", "bx r1")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn Sqrt(num: u32) -> u16 {
    core::arch::naked_asm!("svc #8", "bx lr")
}

#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn VBlankIntrWait() {
    core::arch::naked_asm!("movs r2, #0", "svc #5", "bx lr")
}

/// `SoftReset(resetFlags)`: interrupts off, a known stack, clear what the
/// flags ask for, and restart through the BIOS.
#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn SoftReset(reset_flags: u32) -> ! {
    core::arch::naked_asm!(
        "ldr r3, =0x04000208", // REG_IME
        "movs r2, #0",
        "strb r2, [r3]",
        "ldr r1, =0x03007f00",
        "mov sp, r1",
        "svc #1", // RegisterRamReset(resetFlags)
        "svc #0", // SoftReset
        ".ltorg",
    )
}

// Host builds (unit tests) have no BIOS; these are never called there.
#[cfg(not(target_arch = "arm"))]
pub use host::*;

#[cfg(not(target_arch = "arm"))]
mod host {

    #[unsafe(no_mangle)]
    pub extern "C" fn ArcTan2(x: i16, y: i16) -> u16 {
        0
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn BgAffineSet(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
        count: i32,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn CpuFastSet(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
        control: u32,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn CpuSet(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
        control: u32,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn Div(num: i32, denom: i32) -> i32 {
        0
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn LZ77UnCompVram(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn LZ77UnCompWram(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn MultiBoot(mp: crate::global::Loan<'_, u8>) -> i32 {
        0
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn ObjAffineSet(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
        count: i32,
        offset: i32,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn RegisterRamReset(reset_flags: u32) {}

    #[unsafe(no_mangle)]
    pub extern "C" fn RLUnCompVram(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn RLUnCompWram(
        src: crate::global::View<'_, u8>,
        dest: crate::global::Loan<'_, u8>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn Sqrt(num: u32) -> u16 {
        0
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn VBlankIntrWait() {}

    #[unsafe(no_mangle)]
    pub extern "C" fn SoftReset(reset_flags: u32) -> ! {
        loop {}
    }
}

/// The BIOS's square root, rounded down.
#[inline(always)]
pub fn sqrt(n: u32) -> u16 {
    Sqrt(n)
}

/// The BIOS's division; by zero it never returns, as in C.
#[inline(always)]
pub fn div(num: i32, denom: i32) -> i32 {
    Div(num, denom)
}

/// Restarts the game.
#[inline(always)]
pub fn soft_reset(flags: u32) -> ! {
    SoftReset(flags)
}
