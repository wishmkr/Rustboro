//! Translated from `src/librfu_sio32id.c` by tools/rustport/c2rs.py.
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
    unused_variables
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::librfu_stwi::{STWI_set_Callback_ID, gSTWIStatus};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): Sio32ConnectionData Sio32IDLib_Var

/// `struct RfuSIO32Id`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RfuSIO32Id {
    pub MS_mode: u8,
    pub state: u8,
    pub count: u16,
    pub send_id: u16,
    pub recv_id: u16,
    pub unk8: u16,
    pub lastId: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RfuSIO32Id {}

unsafe impl Sync for RfuSIO32Id {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<RfuSIO32Id>() == 12);
    assert!(offset_of!(RfuSIO32Id, MS_mode) == 0);
    assert!(offset_of!(RfuSIO32Id, state) == 1);
    assert!(offset_of!(RfuSIO32Id, count) == 2);
    assert!(offset_of!(RfuSIO32Id, send_id) == 4);
    assert!(offset_of!(RfuSIO32Id, recv_id) == 6);
    assert!(offset_of!(RfuSIO32Id, unk8) == 8);
    assert!(offset_of!(RfuSIO32Id, lastId) == 10);
};

static Sio32ConnectionData: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::librfu_sio32id::Sio32ConnectionData).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRfuSIO32Id: crate::global::Global<RfuSIO32Id> = crate::global::Global::new(zeroed());

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn AgbRFU_checkID(mut maxTries: u8) -> i32 {
    let mut id: i32 = 0;
    if crate::global::Link::<u16>::io(67109384_).read_volatile() == 0 {
        return -1;
    }
    let ieBak: u16 = crate::global::Link::<u16>::io(0x4000200_).read_volatile();
    crate::gl!(&(gSTWIStatus.r()).state).write_volatile(10);
    STWI_set_Callback_ID(Some(Sio32IDIntr));
    Sio32IDInit();
    let regTMCNTL: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (0x4000100 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    maxTries *= 8;
    while ({
        maxTries -= 1;
        maxTries
    }) != 0xFF
    {
        id = Sio32IDMain();
        if id != 0 {
            break;
        }
        regTMCNTL.at(1).write_volatile(0);
        regTMCNTL.write_volatile(0);
        regTMCNTL.at(1).write_volatile(131);
        while (regTMCNTL).read_volatile() < 32 {}
        regTMCNTL.at(1).write_volatile(0);
        regTMCNTL.write_volatile(0);
    }
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(ieBak);
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
    crate::gl!(&(gSTWIStatus.r()).state).write_volatile(0);
    STWI_set_Callback_ID(None);
    id
}
fn Sio32IDInit() {
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile()
            & !(shl_i32(8, crate::gl!((gSTWIStatus.r()).timerSelect) as u32) as u16
                | INTR_FLAG_SERIAL),
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
    crate::global::Link::<u16>::io(67109172_).write_volatile(0);
    crate::global::Link::<u16>::io(67109160_).write_volatile(SIO_32BIT_MODE);
    crate::global::Link::<u16>::io(67109160_)
        .write_volatile(crate::global::Link::<u16>::io(67109160_).read_volatile() | 16512);
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&gRfuSIO32Id)).cast(),
                0x5000003,
            );
        }
    }
    crate::global::Link::<u16>::io(67109378_).write_volatile(INTR_FLAG_SERIAL);
}
fn Sio32IDMain() -> i32 {
    'l1: {
        let sw1: u8 = crate::gl!(gRfuSIO32Id.state);
        let matched = sw1 == 0 || sw1 == 1;
        let mut fall = false;
        if sw1 == 0 {
            crate::gl!(gRfuSIO32Id.MS_mode = AGB_CLK_MASTER);
            crate::global::Link::<u16>::io(67109160_).write_volatile(
                crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_38400_BPS,
            );
            crate::global::Link::<u16>::io(67109384_).write_volatile(0);
            crate::global::Link::<u16>::io(0x4000200_).write_volatile(
                crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_SERIAL,
            );
            crate::global::Link::<u16>::io(67109384_).write_volatile(1);
            crate::gl!(gRfuSIO32Id.state = 1);
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                volatile_write(
                    67109160_usize as *mut u16 as *mut u8,
                    (67109160_usize as *mut u16 as *mut u8).read_volatile() | SIO_ENABLE as u8,
                )
            };
            break 'l1;
        }
        if sw1 == 1 {
            fall = true;
            if crate::gl!(gRfuSIO32Id.lastId) == 0 {
                if crate::gl!(gRfuSIO32Id.MS_mode) == AGB_CLK_MASTER {
                    if crate::gl!(gRfuSIO32Id.count) == 0 {
                        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
                        crate::global::Link::<u16>::io(67109160_).write_volatile(
                            crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_ENABLE,
                        );
                        crate::global::Link::<u16>::io(67109384_).write_volatile(1);
                    }
                } else if crate::gl!(gRfuSIO32Id.send_id) != RFU_ID as u16
                    && crate::gl!(gRfuSIO32Id.count) == 0
                {
                    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
                    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
                        crate::global::Link::<u16>::io(0x4000200_).read_volatile() & 65407,
                    );
                    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
                    crate::global::Link::<u16>::io(67109160_).write_volatile(0);
                    crate::global::Link::<u16>::io(67109160_).write_volatile(SIO_32BIT_MODE);
                    crate::global::Link::<u16>::io(67109378_).write_volatile(INTR_FLAG_SERIAL);
                    crate::global::Link::<u16>::io(67109160_).write_volatile(
                        crate::global::Link::<u16>::io(67109160_).read_volatile() | 16512,
                    );
                    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
                    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
                        crate::global::Link::<u16>::io(0x4000200_).read_volatile()
                            | INTR_FLAG_SERIAL,
                    );
                    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
                }
                break 'l1;
            } else {
                crate::gl!(gRfuSIO32Id.state = 2);
            }
        }
        if fall || !matched {
            return crate::gl!(gRfuSIO32Id.lastId) as i32;
        }
    }
    0
}
pub(crate) fn Sio32IDIntr() {
    let mut regSIODATA32: u32 = crate::global::Link::<u32>::io(67109152_).read_volatile();
    if crate::gl!(gRfuSIO32Id.MS_mode) != AGB_CLK_MASTER {
        crate::global::Link::<u16>::io(67109160_)
            .write_volatile(crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_ENABLE);
    }
    let rfuSIO32IdUnk0_times_16: u32 =
        shl_u32(regSIODATA32, 16 * crate::gl!(gRfuSIO32Id.MS_mode) as u32) >> 16;
    regSIODATA32 = shl_u32(
        regSIODATA32,
        16 * (1 - crate::gl!(gRfuSIO32Id.MS_mode) as u32),
    ) >> 16;
    if crate::gl!(gRfuSIO32Id.lastId) == 0 {
        let mut backup: u16 = rfuSIO32IdUnk0_times_16 as u16;
        if backup == crate::gl!(gRfuSIO32Id.recv_id) {
            if crate::gl!(gRfuSIO32Id.count) < 4 {
                backup = !crate::gl!(gRfuSIO32Id.send_id);
                if crate::gl!(gRfuSIO32Id.recv_id) == backup
                    && regSIODATA32 == !(crate::gl!(gRfuSIO32Id.recv_id) as u32)
                {
                    crate::gl!(gRfuSIO32Id.count += 1);
                }
            } else {
                crate::gl!(gRfuSIO32Id.lastId = regSIODATA32 as u16);
            }
        } else {
            crate::gl!(gRfuSIO32Id.count = 0);
        }
    }
    if crate::gl!(gRfuSIO32Id.count) < 4 {
        crate::gl!(
            gRfuSIO32Id.send_id = unsafe {
                /* SAFETY: a pointer the game made itself, as in C. */
                *Sio32ConnectionData
                    .as_ptr()
                    .cast_mut()
                    .at(crate::gl!(gRfuSIO32Id.count))
            }
        );
    } else {
        crate::gl!(gRfuSIO32Id.send_id = RFU_ID as u16);
    }
    crate::gl!(gRfuSIO32Id.recv_id = !(regSIODATA32 as u16));
    crate::global::Link::<u32>::io(67109152_).write_volatile(
        shl_i32(
            crate::gl!(gRfuSIO32Id.send_id) as i32,
            16 * (1 - crate::gl!(gRfuSIO32Id.MS_mode) as u32),
        ) as u32
            + shl_i32(
                crate::gl!(gRfuSIO32Id.recv_id) as i32,
                16 * crate::gl!(gRfuSIO32Id.MS_mode) as u32,
            ) as u32,
    );
    if crate::gl!(gRfuSIO32Id.MS_mode) == AGB_CLK_MASTER
        && (crate::gl!(gRfuSIO32Id.count) != 0 || regSIODATA32 == 0x494e)
    {
        for delay in 0..600u16 {}
        if crate::gl!(gRfuSIO32Id.lastId) == 0 {
            crate::global::Link::<u16>::io(67109160_).write_volatile(
                crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_ENABLE,
            );
        }
    }
}
