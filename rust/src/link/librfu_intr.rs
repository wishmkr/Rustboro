//! Translated from `src/librfu_intr.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    improper_ctypes_definitions,
    unused_assignments
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::librfu_stwi::gSTWIStatus;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
#[unsafe(no_mangle)]
pub extern "C" fn IntrSIO32() {
    if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 10 {
        if crate::gl!((gSTWIStatus.r()).callbackID).is_some() {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            Callback_Dummy_ID(crate::gl!((gSTWIStatus.r()).callbackID));
        }
    } else {
        if crate::gl!(&(gSTWIStatus.r()).msMode).read_volatile() == AGB_CLK_MASTER {
            sio32intr_clock_master();
        } else {
            sio32intr_clock_slave();
        }
    }
}
#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
fn sio32intr_clock_master() {
    let mut ackLen: u32 = 0;
    STWI_set_timer_in_RAM(80);
    let regSIODATA32: u32 = crate::global::Link::<u32>::io(67109152_).read_volatile();
    if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 0 {
        if regSIODATA32 == 0x80000000 {
            if crate::gl!((gSTWIStatus.r()).reqNext) <= crate::gl!((gSTWIStatus.r()).reqLength) {
                crate::global::Link::<u32>::io(67109152_).write_volatile(
                    *crate::global::Loan::to(crate::gl!(
                        &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
                    ))
                    .cast::<u32>()
                    .at(crate::gl!((gSTWIStatus.r()).reqNext)),
                );
                crate::gl!((gSTWIStatus.r()).reqNext += 1);
            } else {
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(1);
                crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
            }
        } else {
            STWI_stop_timer_in_RAM();
            STWI_set_timer_in_RAM(130);
            return;
        }
    } else if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 1 {
        if regSIODATA32 & 0xFFFF0000 == 0x99660000 {
            crate::gl!((gSTWIStatus.r()).ackNext = 0);
            *(crate::gl!((gSTWIStatus.r()).rxPacket))
                .cast::<u32>()
                .at(crate::gl!((gSTWIStatus.r()).ackNext)) = regSIODATA32;
            crate::gl!((gSTWIStatus.r()).ackNext += 1);
            crate::gl!((gSTWIStatus.r()).ackActiveCommand = regSIODATA32 as u8);
            crate::gl!(
                (gSTWIStatus.r()).ackLength = ({
                    ackLen = regSIODATA32 >> 8;
                    ackLen
                }) as u8
            );
            if ({
                ackLen = crate::gl!((gSTWIStatus.r()).ackLength) as u32;
                ackLen
            }) >= crate::gl!((gSTWIStatus.r()).ackNext) as u32
            {
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(2);
                crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
            } else {
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(3);
            }
        } else {
            STWI_stop_timer_in_RAM();
            STWI_set_timer_in_RAM(130);
            return;
        }
    } else if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 2 {
        *(crate::gl!((gSTWIStatus.r()).rxPacket))
            .cast::<u32>()
            .at(crate::gl!((gSTWIStatus.r()).ackNext)) = regSIODATA32;
        crate::gl!((gSTWIStatus.r()).ackNext += 1);
        if crate::gl!((gSTWIStatus.r()).ackLength) < crate::gl!((gSTWIStatus.r()).ackNext) {
            crate::gl!(&(gSTWIStatus.r()).state).write_volatile(3);
        } else {
            crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
        }
    }
    if handshake_wait(1) == 1 {
        return;
    }
    crate::global::Link::<u16>::io(67109160_).write_volatile(20491);
    if handshake_wait(0) == 1 {
        return;
    }
    STWI_stop_timer_in_RAM();
    if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 3 {
        if crate::gl!((gSTWIStatus.r()).ackActiveCommand) == 167
            || crate::gl!((gSTWIStatus.r()).ackActiveCommand) == 165
            || crate::gl!((gSTWIStatus.r()).ackActiveCommand) == 181
            || crate::gl!((gSTWIStatus.r()).ackActiveCommand) == 183
        {
            crate::gl!(&(gSTWIStatus.r()).msMode).write_volatile(AGB_CLK_SLAVE);
            crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
            crate::global::Link::<u16>::io(67109160_).write_volatile(20482);
            crate::global::Link::<u16>::io(67109160_).write_volatile(20610);
            crate::gl!(&(gSTWIStatus.r()).state).write_volatile(5);
        } else {
            if crate::gl!((gSTWIStatus.r()).ackActiveCommand) == 0xEE {
                crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(4);
                crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_ACK_REJECTION);
            } else {
                crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(4);
            }
        }
        crate::gl!(&(gSTWIStatus.r()).sending).write_volatile(0);
        if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            Callback_Dummy_M(
                crate::gl!((gSTWIStatus.r()).reqActiveCommand),
                crate::gl!(&(gSTWIStatus.r()).error).read_volatile(),
                crate::gl!((gSTWIStatus.r()).callbackM),
            );
        }
    } else {
        crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
        crate::global::Link::<u16>::io(67109160_).write_volatile(20611);
    }
}
#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
fn sio32intr_clock_slave() {
    let mut r0: u32 = 0;
    let mut reqLen: u32 = 0;
    crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(0);
    STWI_set_timer_in_RAM(100);
    if handshake_wait(0) == 1 {
        return;
    }
    crate::global::Link::<u16>::io(67109160_).write_volatile(20490);
    let regSIODATA32: u32 = crate::global::Link::<u32>::io(67109152_).read_volatile();
    if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 5 {
        *(crate::gl!((gSTWIStatus.r()).rxPacket)).cast::<u32>() = regSIODATA32;
        crate::gl!((gSTWIStatus.r()).reqNext = 1);
        r0 = 0x99660000;
        reqLen = regSIODATA32 >> 16;
        if reqLen == r0 >> 16 {
            crate::gl!(
                (gSTWIStatus.r()).reqLength = ({
                    reqLen = regSIODATA32 >> 8;
                    reqLen
                }) as u8
            );
            crate::gl!(
                (gSTWIStatus.r()).reqActiveCommand = ({
                    reqLen = regSIODATA32;
                    reqLen
                }) as u8
            );
            if crate::gl!((gSTWIStatus.r()).reqLength) == 0 {
                if crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_MS_CHANGE_REQ
                    || crate::gl!((gSTWIStatus.r()).reqActiveCommand)
                        == ID_DATA_READY_AND_CHANGE_REQ
                    || crate::gl!((gSTWIStatus.r()).reqActiveCommand)
                        == ID_DISCONNECTED_AND_CHANGE_REQ
                    || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_UNK36_REQ
                {
                    crate::gl!(
                        (gSTWIStatus.r()).ackActiveCommand =
                            crate::gl!((gSTWIStatus.r()).reqActiveCommand) + 0x80
                    );
                    *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>() =
                        0x99660000 + crate::gl!((gSTWIStatus.r()).ackActiveCommand) as u32;
                    crate::gl!((gSTWIStatus.r()).ackLength = 0);
                } else {
                    *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>() = 0x996601EE;
                    if crate::gl!((gSTWIStatus.r()).reqActiveCommand) >= 0x10
                        && crate::gl!((gSTWIStatus.r()).reqActiveCommand) <= 0x3D
                    {
                        *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>().at(1) = 1;
                    } else {
                        *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>().at(1) = 2;
                    }
                    crate::gl!((gSTWIStatus.r()).ackLength = 1);
                    crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_ACK_REJECTION);
                }
                crate::global::Link::<u32>::io(67109152_)
                    .write_volatile(*(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>());
                crate::gl!((gSTWIStatus.r()).ackNext = 1);
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(7);
            } else {
                crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
                crate::gl!((gSTWIStatus.r()).reqNext = 1);
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(6);
            }
        } else {
            STWI_stop_timer_in_RAM();
            STWI_set_timer_in_RAM(100);
            return;
        }
    } else if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 6 {
        *(crate::gl!((gSTWIStatus.r()).rxPacket))
            .cast::<u32>()
            .at(crate::gl!((gSTWIStatus.r()).reqNext)) = regSIODATA32;
        crate::gl!((gSTWIStatus.r()).reqNext += 1);
        if crate::gl!((gSTWIStatus.r()).reqLength) < crate::gl!((gSTWIStatus.r()).reqNext) {
            if crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_DATA_READY_AND_CHANGE_REQ
                || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_DISCONNECTED_AND_CHANGE_REQ
                || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_UNK36_REQ
            {
                crate::gl!(
                    (gSTWIStatus.r()).ackActiveCommand =
                        crate::gl!((gSTWIStatus.r()).reqActiveCommand) + 0x80
                );
                *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>() =
                    0x99660000 | crate::gl!((gSTWIStatus.r()).ackActiveCommand) as u32;
                crate::gl!((gSTWIStatus.r()).ackLength = 0);
            } else {
                *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>() = 0x996601EE;
                if crate::gl!((gSTWIStatus.r()).reqActiveCommand) >= 0x10
                    && crate::gl!((gSTWIStatus.r()).reqActiveCommand) <= 0x3D
                {
                    *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>().at(1) = 1;
                } else {
                    *(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>().at(1) = 2;
                }
                crate::gl!((gSTWIStatus.r()).ackLength = 1);
                crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_ACK_REJECTION);
            }
            crate::global::Link::<u32>::io(67109152_)
                .write_volatile(*(crate::gl!((gSTWIStatus.r()).txPacket)).cast::<u32>());
            crate::gl!((gSTWIStatus.r()).ackNext = 1);
            crate::gl!(&(gSTWIStatus.r()).state).write_volatile(7);
        } else {
            crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
        }
    } else if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 7 {
        if regSIODATA32 == 0x80000000 {
            if crate::gl!((gSTWIStatus.r()).ackLength) < crate::gl!((gSTWIStatus.r()).ackNext) {
                crate::gl!(&(gSTWIStatus.r()).state).write_volatile(8);
            } else {
                crate::global::Link::<u32>::io(67109152_).write_volatile(
                    *(crate::gl!((gSTWIStatus.r()).txPacket))
                        .cast::<u32>()
                        .at(crate::gl!((gSTWIStatus.r()).ackNext)),
                );
                crate::gl!((gSTWIStatus.r()).ackNext += 1);
            }
        } else {
            STWI_stop_timer_in_RAM();
            STWI_set_timer_in_RAM(100);
            return;
        }
    }
    if handshake_wait(1) == 1 {
        return;
    }
    if crate::gl!(&(gSTWIStatus.r()).state).read_volatile() == 8 {
        crate::global::Link::<u16>::io(67109160_).write_volatile(20482);
        STWI_stop_timer_in_RAM();
        if crate::gl!(&(gSTWIStatus.r()).error).read_volatile() == ERR_REQ_CMD_ACK_REJECTION {
            STWI_init_slave();
            if crate::gl!((gSTWIStatus.r()).callbackS).is_some() {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                Callback_Dummy_S(0x1EE, crate::gl!((gSTWIStatus.r()).callbackS));
            }
        } else {
            crate::global::Link::<u32>::io(67109152_).write_volatile(0);
            crate::global::Link::<u16>::io(67109160_).write_volatile(0);
            crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
            crate::gl!(&(gSTWIStatus.r()).msMode).write_volatile(AGB_CLK_MASTER);
            crate::gl!(&(gSTWIStatus.r()).state).write_volatile(0);
            if crate::gl!((gSTWIStatus.r()).callbackS).is_some() {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                Callback_Dummy_S(
                    (crate::gl!((gSTWIStatus.r()).reqLength) as u16) << 8
                        | crate::gl!((gSTWIStatus.r()).reqActiveCommand) as u16,
                    crate::gl!((gSTWIStatus.r()).callbackS),
                );
            }
        }
    } else {
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        if crate::global::Link::<u16>::io(67109122_).read_volatile() as i32 & TIMER_ENABLE as i32
            != 0
        {
            if crate::global::Link::<u16>::io(67109122_).read_volatile() as i32 & 0x03 == TIMER_1CLK
            {
                while crate::global::Link::<u16>::io(0x4000100_).read_volatile() > 0xFF9B {}
            } else {
                while crate::global::Link::<u16>::io(0x4000100_).read_volatile() > 0xFFFE {}
            }
        }
        crate::global::Link::<u16>::io(67109160_).write_volatile(20482);
        crate::global::Link::<u16>::io(67109160_).write_volatile(20610);
        crate::global::Link::<u16>::io(67109384_).write_volatile(1);
    }
}
#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
fn handshake_wait(slot: u16) -> u16 {
    loop {
        if crate::gl!(&(gSTWIStatus.r()).timerActive).read_volatile() as i32 & 0xFF == 1 {
            crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(0);
            return 1;
        }
        if crate::global::Link::<u16>::io(67109160_).read_volatile() as i32 & SIO_MULTI_SI
            == (slot as i32) << 2
        {
            break;
        }
    }
    0
}
#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
fn STWI_set_timer_in_RAM(count: u8) {
    let regTMCNTL: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (0x4000100 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    let regTMCNTH: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (67109122 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    match count {
        50 => {
            regTMCNTL.write_volatile(0xFCCB);
            crate::gl!((gSTWIStatus.r()).timerState = 1);
        }
        80 => {
            regTMCNTL.write_volatile(0xFAE0);
            crate::gl!((gSTWIStatus.r()).timerState = 2);
        }
        100 => {
            regTMCNTL.write_volatile(0xF996);
            crate::gl!((gSTWIStatus.r()).timerState = 3);
        }
        130 => {
            regTMCNTL.write_volatile(0xF7AD);
            crate::gl!((gSTWIStatus.r()).timerState = 4);
        }
        _ => {}
    }
    regTMCNTH.write_volatile(195);
    crate::global::Link::<u16>::io(67109378_).write_volatile(shl_i32(
        INTR_FLAG_TIMER0,
        crate::gl!((gSTWIStatus.r()).timerSelect) as u32,
    ) as u16);
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
}
#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
fn STWI_stop_timer_in_RAM() {
    crate::gl!((gSTWIStatus.r()).timerState = 0);
    unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        volatile_write(
            (0x4000100 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize as *mut u16,
            0,
        )
    };
    unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        volatile_write(
            (67109122 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize as *mut u16,
            0,
        )
    };
}
#[cfg_attr(target_arch = "arm", instruction_set(arm::a32))]
fn STWI_init_slave() {
    crate::gl!(&(gSTWIStatus.r()).state).write_volatile(5);
    crate::gl!(&(gSTWIStatus.r()).msMode).write_volatile(AGB_CLK_SLAVE);
    crate::gl!((gSTWIStatus.r()).reqLength = 0);
    crate::gl!((gSTWIStatus.r()).reqNext = 0);
    crate::gl!((gSTWIStatus.r()).reqActiveCommand = 0);
    crate::gl!((gSTWIStatus.r()).ackLength = 0);
    crate::gl!((gSTWIStatus.r()).ackNext = 0);
    crate::gl!((gSTWIStatus.r()).ackActiveCommand = 0);
    crate::gl!((gSTWIStatus.r()).timerState = 0);
    crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(0);
    crate::gl!(&(gSTWIStatus.r()).error).write_volatile(0);
    crate::gl!((gSTWIStatus.r()).recoveryCount = 0);
    crate::global::Link::<u16>::io(67109160_).write_volatile(20610);
}
// hand-written: tools/rustport/overrides/librfu_intr/Callback_Dummy_M.rs
/// `Callback_Dummy_M`: a naked `bx r2` in C, i.e. a tail call of `callbackM`
/// with this function's own arguments still in r0-r2.
fn Callback_Dummy_M(req_command_id: u8, error: u16, callback_m: Option<fn(u8, u16)>) {
    callback_m.unwrap_or_else(|| crate::c::missing())(req_command_id, error)
}

// hand-written: tools/rustport/overrides/librfu_intr/Callback_Dummy_S.rs
/// `Callback_Dummy_S`: a naked `bx r1`, i.e. `callbackS(reqCommandId)`.
fn Callback_Dummy_S(req_command_id: u16, callback_s: Option<fn(u16)>) {
    callback_s.unwrap_or_else(|| crate::c::missing())(req_command_id)
}

// hand-written: tools/rustport/overrides/librfu_intr/Callback_Dummy_ID.rs
/// `Callback_Dummy_ID`: a naked `bx r0`, i.e. `callbackId()`.
fn Callback_Dummy_ID(callback_id: Option<fn()>) {
    callback_id.unwrap_or_else(|| crate::c::missing())()
}
