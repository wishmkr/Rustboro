//! Translated from `src/ereader_helpers.c` by tools/rustport/c2rs.py.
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
    clippy::if_same_then_else,
    dead_code,
    unused_assignments
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::link::gShouldAdvanceLinkState;
use crate::save::{TryReadSpecialSaveSector, TryWriteSpecialSaveSector};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::CalcByteArraySum;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
// Data tables (translate with cdata.py): sTrainerHillTrainerTemplates_JP

/// `struct SendRecvMgr`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendRecvMgr {
    pub isParent: u8,
    pub state: u8,
    pub xferState: u8,
    pub checksumResult: u8,
    pub cancellationReason: u8,
    pub data: crate::global::Link<u32>,
    pub cursor: i32,
    pub size: i32,
    pub checksum: i32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SendRecvMgr {}

unsafe impl Sync for SendRecvMgr {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<SendRecvMgr>() == 24);
    assert!(offset_of!(SendRecvMgr, isParent) == 0);
    assert!(offset_of!(SendRecvMgr, state) == 1);
    assert!(offset_of!(SendRecvMgr, xferState) == 2);
    assert!(offset_of!(SendRecvMgr, checksumResult) == 3);
    assert!(offset_of!(SendRecvMgr, cancellationReason) == 4);
    assert!(offset_of!(SendRecvMgr, data) == 8);
    assert!(offset_of!(SendRecvMgr, cursor) == 12);
    assert!(offset_of!(SendRecvMgr, size) == 16);
    assert!(offset_of!(SendRecvMgr, checksum) == 20);
};

static sTrainerHillTrainerTemplates_JP: Table<CArray<TrainerHillTrainer, 4>> =
    Table((&raw const crate::data::ereader_helpers::sTrainerHillTrainerTemplates_JP).cast());

pub(crate) static sSendRecvMgr: crate::global::Global<SendRecvMgr> =
    crate::global::Global::new(zeroed());
pub(crate) static sJoyNewOrRepeated: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sJoyNew: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sSendRecvStatus: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sCounter1: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sCounter2: crate::global::Global<u32> = crate::global::Global::new(0);
pub(crate) static sSavedIme: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sSavedIe: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sSavedTm3Cnt: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sSavedSioCnt: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sSavedRCnt: crate::global::Global<u16> = crate::global::Global::new(0);

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `VBlankIntrWait` with this module's view of its types.
#[inline]
fn VBlankIntrWait() {
    unsafe {
        crate::syscall::VBlankIntrWait();
    }
}

fn GetTrainerHillUnkVal() -> u8 {
    ((crate::gl!((crate::save_blocks::save1()).trainerHill.unused) as i32 + 1) % 256) as u8
}
fn ValidateTrainerChecksum(hillTrainer: crate::global::Loan<'_, EReaderTrainerHillTrainer>) -> u32 {
    let checksum: i32 = CalcByteArraySum(hillTrainer.rom().cast(), 624) as i32;
    if checksum as u32 != (*hillTrainer).checksum {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn ValidateTrainerHillData(hillSet: &crate::global::Global<EReaderTrainerHillSet>) -> u8 {
    let numTrainers: i32 = crate::gl!(hillSet.numTrainers) as i32;
    if !(1..=NUM_TRAINER_HILL_TRAINERS).contains(&numTrainers) {
        return FALSE;
    }
    let mut i: u32 = 0;
    while i < numTrainers as u32 {
        if ValidateTrainerChecksum(crate::global::Loan::to(crate::gl!(&hillSet.trainers[i]))) == 0 {
            return FALSE;
        }
        i += 1;
    }
    let checksum: u32 = CalcByteArraySum(
        crate::global::View::of_cell(crate::gl!(&hillSet.trainers[0])).cast(),
        numTrainers as u32 * 628,
    );
    if checksum != crate::gl!(hillSet.checksum) {
        return FALSE;
    }
    TRUE
}
fn ValidateTrainerHillChecksum(hillSet: &crate::global::Global<EReaderTrainerHillSet>) -> u32 {
    let numTrainers: i32 = crate::gl!(hillSet.numTrainers) as i32;
    if !(1..=NUM_TRAINER_HILL_TRAINERS).contains(&numTrainers) {
        return FALSE as u32;
    }
    let checksum: u32 = CalcByteArraySum(
        crate::global::View::of_cell(crate::gl!(&hillSet.trainers[0])).cast(),
        3808,
    );
    if checksum != crate::gl!(hillSet.checksum) {
        return FALSE as u32;
    }
    TRUE as u32
}
fn TryWriteTrainerHill_Internal(
    hillSet: &crate::global::Global<EReaderTrainerHillSet>,
    mut challenge: crate::global::Loan<'_, TrainerHillChallenge>,
) -> u32 {
    memset(challenge.cast(), 0, SECTOR_SIZE);
    (*challenge).numTrainers = crate::gl!(hillSet.numTrainers);
    (*challenge).unused1 = GetTrainerHillUnkVal();
    (*challenge).numFloors = ((crate::gl!(hillSet.numTrainers) as i32 + 1) / 2) as u8;
    let mut i: i32 = 0;
    while i < crate::gl!(hillSet.numTrainers) as i32 {
        if i & 1 == 0 {
            (*challenge).floors[i / 2].trainerNum1 = crate::gl!(hillSet.trainers[i].trainerNum);
            (*challenge).floors[i / 2].map = crate::gl!(hillSet.trainers[i].map);
            (*challenge).floors[i / 2].trainers[0] = crate::gl!(hillSet.trainers[i].trainer);
        } else {
            (*challenge).floors[i / 2].trainerNum2 = crate::gl!(hillSet.trainers[i].trainerNum);
            (*challenge).floors[i / 2].trainers[1] = crate::gl!(hillSet.trainers[i].trainer);
        }
        i += 1;
    }
    if i & 1 != 0 {
        (*challenge).floors[i / 2].trainers[1] = sTrainerHillTrainerTemplates_JP[i / 2];
    }
    (*challenge).checksum = CalcByteArraySum(
        crate::global::Loan::items(&mut (*challenge).floors)
            .cast::<u8>()
            .rom(),
        3808,
    );
    if TryWriteSpecialSaveSector(SECTOR_ID_TRAINER_HILL, challenge.cast()) != SAVE_STATUS_OK as u32
    {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn TryWriteTrainerHill(hillSet: &crate::global::Global<EReaderTrainerHillSet>) -> u32 {
    let buffer: crate::global::Loan<'_, u8> = AllocZeroed(SECTOR_SIZE);
    let result: u32 = TryWriteTrainerHill_Internal(hillSet, buffer.cast());
    Free(buffer.cast());
    result
}
fn TryReadTrainerHill_Internal(
    dest: crate::global::Loan<'_, EReaderTrainerHillSet>,
    buffer: crate::global::Loan<'_, u8>,
) -> u32 {
    if TryReadSpecialSaveSector(SECTOR_ID_TRAINER_HILL, buffer) != SAVE_STATUS_OK as u32 {
        return FALSE as u32;
    }
    crate::c::copy(dest.cast::<u8>(), buffer.cast::<u8>(), 3816);
    if ValidateTrainerHillChecksum(dest.r()) == 0 {
        return FALSE as u32;
    }
    TRUE as u32
}
fn TryReadTrainerHill(hillSet: &crate::global::Global<EReaderTrainerHillSet>) -> u32 {
    let buffer: crate::global::Loan<'_, u8> = crate::global::Link::<u8>::alloc_zeroed(SECTOR_SIZE);
    let result: u32 = TryReadTrainerHill_Internal(crate::global::Loan::to(hillSet), buffer);
    Free(buffer.cast());
    result
}
pub fn ReadTrainerHillAndValidate() -> u32 {
    let hillSet: crate::global::Loan<'_, EReaderTrainerHillSet> = AllocZeroed(SECTOR_SIZE).cast();
    let result: u32 = TryReadTrainerHill(hillSet.r());
    Free(hillSet.cast());
    result
}
pub fn EReader_Send(size: i32, src: crate::global::Link<u8>) -> i32 {
    let mut result: i32 = 0;
    let mut sendStatus: i32 = 0;
    EReaderHelper_SaveRegsState();
    loop {
        GetKeyInput();
        if sJoyNew.get() as i32 & B_BUTTON != 0 {
            gShouldAdvanceLinkState.set(2);
        }
        sendStatus = EReaderHandleTransfer(1, size as u32, src, crate::global::Link::NULL);
        sSendRecvStatus.set(sendStatus as u16);
        if sSendRecvStatus.get() as i32 & EREADER_XFER_MASK == 0
            && sSendRecvStatus.get() as i32 & EREADER_CHECKSUM_OK_MASK != 0
        {
            result = 0;
            break;
        } else if sSendRecvStatus.get() as i32 & EREADER_CANCEL_KEY_MASK != 0 {
            result = 1;
            break;
        } else if sSendRecvStatus.get() as i32 & EREADER_CANCEL_TIMEOUT_MASK != 0 {
            result = 2;
            break;
        } else {
            gShouldAdvanceLinkState.set(0);
            VBlankIntrWait();
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&sSendRecvMgr)).cast(),
                0x5000006,
            );
        }
    }
    EReaderHelper_RestoreRegsState();
    result
}
pub fn EReader_Recv(dest: crate::global::Link<u8>) -> i32 {
    let mut result: i32 = 0;
    let mut recvStatus: i32 = 0;
    EReaderHelper_SaveRegsState();
    loop {
        GetKeyInput();
        if sJoyNew.get() as i32 & B_BUTTON != 0 {
            gShouldAdvanceLinkState.set(2);
        }
        recvStatus = EReaderHandleTransfer(0, 0, crate::global::Link::NULL, dest);
        sSendRecvStatus.set(recvStatus as u16);
        if sSendRecvStatus.get() as i32 & EREADER_XFER_MASK == 0
            && sSendRecvStatus.get() as i32 & EREADER_CHECKSUM_OK_MASK != 0
        {
            result = 0;
            break;
        } else if sSendRecvStatus.get() as i32 & EREADER_CANCEL_KEY_MASK != 0 {
            result = 1;
            break;
        } else if sSendRecvStatus.get() as i32 & EREADER_CANCEL_TIMEOUT_MASK != 0 {
            result = 2;
            break;
        } else {
            gShouldAdvanceLinkState.set(0);
            VBlankIntrWait();
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&sSendRecvMgr)).cast(),
                0x5000006,
            );
        }
    }
    EReaderHelper_RestoreRegsState();
    result
}
fn CloseSerial() {
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_)
        .write_volatile(crate::global::Link::<u16>::io(0x4000200_).read_volatile() & 65343);
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
    crate::global::Link::<u16>::io(67109160_).write_volatile(0);
    crate::global::Link::<u16>::io(67109134_).write_volatile(0);
    crate::global::Link::<u16>::io(67109378_).write_volatile(192);
}
fn OpenSerialMulti() {
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_)
        .write_volatile(crate::global::Link::<u16>::io(0x4000200_).read_volatile() & 65343);
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
    crate::global::Link::<u16>::io(67109172_).write_volatile(0);
    crate::global::Link::<u16>::io(67109160_).write_volatile(SIO_MULTI_MODE);
    crate::global::Link::<u16>::io(67109160_)
        .write_volatile(crate::global::Link::<u16>::io(67109160_).read_volatile() | 16387);
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_SERIAL,
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
    if crate::gl!(sSendRecvMgr.state) == 0 {
        {
            {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&sSendRecvMgr)).cast(),
                    0x5000006,
                );
            }
        }
    }
}
fn OpenSerial32() {
    crate::global::Link::<u16>::io(67109172_).write_volatile(0);
    crate::global::Link::<u16>::io(67109160_).write_volatile(20480);
    crate::global::Link::<u16>::io(67109160_).write_volatile(
        crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_MULTI_SD as u16,
    );
    gShouldAdvanceLinkState.set(0);
    sCounter1.set(0);
    sCounter2.set(0);
}
pub fn EReaderHandleTransfer(
    mode: u8,
    size: u32,
    data: crate::global::Link<u8>,
    recvBuffer: crate::global::Link<u8>,
) -> i32 {
    'l1: {
        let sw1: u8 = crate::gl!(sSendRecvMgr.state);
        let mut fall = false;
        if sw1 == EREADER_XFR_STATE_INIT {
            OpenSerialMulti();
            crate::gl!(sSendRecvMgr.xferState = EREADER_XFER_EXE);
            crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_HANDSHAKE);
            break 'l1;
        }
        if sw1 == EREADER_XFR_STATE_HANDSHAKE {
            if DetermineSendRecvState(mode) != 0 {
                EnableSio();
            }
            if gShouldAdvanceLinkState.get() == 2 {
                crate::gl!(sSendRecvMgr.cancellationReason = EREADER_CANCEL_KEY);
                crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_DONE);
            }
            break 'l1;
        }
        if sw1 == EREADER_XFR_STATE_START {
            fall = true;
            OpenSerial32();
            SetUpTransferManager(size, data, recvBuffer);
            crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_TRANSFER);
        }
        if fall || sw1 == EREADER_XFR_STATE_TRANSFER {
            if gShouldAdvanceLinkState.get() == 2 {
                crate::gl!(sSendRecvMgr.cancellationReason = EREADER_CANCEL_KEY);
                crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_DONE);
            } else {
                sCounter1.set(sCounter1.get() + 1);
                sCounter2.set(sCounter2.get() + 1);
                if crate::gl!(sSendRecvMgr.isParent) == 0 && sCounter2.get() > 60 {
                    crate::gl!(sSendRecvMgr.cancellationReason = EREADER_CANCEL_TIMEOUT);
                    crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_DONE);
                }
                if crate::gl!(sSendRecvMgr.xferState) != EREADER_XFER_CHK {
                    if crate::gl!(sSendRecvMgr.isParent) != 0 && sCounter1.get() > 2 {
                        EnableSio();
                        crate::gl!(sSendRecvMgr.xferState = EREADER_XFER_CHK);
                    } else {
                        EnableSio();
                        crate::gl!(sSendRecvMgr.xferState = EREADER_XFER_CHK);
                    }
                }
            }
            break 'l1;
        }
        if sw1 == EREADER_XFR_STATE_TRANSFER_DONE {
            OpenSerialMulti();
            crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_CHECKSUM);
            break 'l1;
        }
        if sw1 == EREADER_XFR_STATE_CHECKSUM {
            if crate::gl!(sSendRecvMgr.isParent) == TRUE && sCounter1.get() > 2 {
                EnableSio();
            }
            if ({
                sCounter1.set(sCounter1.get() + 1);
                sCounter1.get()
            }) > 60
            {
                crate::gl!(sSendRecvMgr.cancellationReason = EREADER_CANCEL_TIMEOUT);
                crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_DONE);
            }
            break 'l1;
        }
        if sw1 == EREADER_XFR_STATE_DONE {
            if crate::gl!(sSendRecvMgr.xferState) != 0 {
                CloseSerial();
                crate::gl!(sSendRecvMgr.xferState = 0);
            }
            break 'l1;
        }
    }
    (crate::gl!(sSendRecvMgr.xferState) as i32)
        | (crate::gl!(sSendRecvMgr.cancellationReason) as i32) << 2
        | (crate::gl!(sSendRecvMgr.checksumResult) as i32) << 4
}
fn DetermineSendRecvState(mode: u8) -> u16 {
    let mut resp: u16 = 0;
    if unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        (REG_ADDR_SIOCNT as usize as *mut u32).read_volatile()
    } & 12
        == SIO_MULTI_SD as u32
        && mode != 0
    {
        resp = ({
            crate::gl!(sSendRecvMgr.isParent = TRUE);
            crate::gl!(sSendRecvMgr.isParent)
        }) as u16;
    } else {
        resp = ({
            crate::gl!(sSendRecvMgr.isParent = FALSE);
            crate::gl!(sSendRecvMgr.isParent)
        }) as u16;
    }
    resp
}
fn SetUpTransferManager(
    size: u32,
    data: crate::global::Link<u8>,
    recvBuffer: crate::global::Link<u8>,
) {
    if crate::gl!(sSendRecvMgr.isParent) != 0 {
        crate::global::Link::<u16>::io(67109160_).write_volatile(
            crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_38400_BPS,
        );
        crate::gl!(sSendRecvMgr.data = data.cast());
        crate::global::Link::<u32>::io(67109152_).write_volatile(size);
        crate::gl!(sSendRecvMgr.size = (size / 4) as i32 + 1);
        StartTm3();
    } else {
        crate::global::Link::<u16>::io(67109160_)
            .write_volatile(crate::global::Link::<u16>::io(67109160_).read_volatile());
        crate::gl!(sSendRecvMgr.data = recvBuffer.cast());
    }
}
fn StartTm3() {
    crate::global::Link::<u16>::io(67109132_).write_volatile(64935);
    crate::global::Link::<u16>::io(67109134_).write_volatile(TIMER_INTR_ENABLE);
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_TIMER3,
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
}
pub extern "C" fn EReaderHelper_Timer3Callback() {
    DisableTm3();
    EnableSio();
}
pub extern "C" fn EReaderHelper_SerialCallback() {
    let mut cnt1: u16 = 0;
    let mut cnt2: u16 = 0;
    let mut recv32: u32 = 0;
    let mut recv: CArray<u16, 4> = zeroed();
    match crate::gl!(sSendRecvMgr.state) {
        EREADER_XFR_STATE_HANDSHAKE => {
            crate::global::Link::<u16>::io(67109162_).write_volatile(EREADER_HANDSHAKE);
            unsafe {
                /* SAFETY: a pointer the game made itself, as in C. */
                *(recv.as_mut_ptr() as *mut u64) = (67109152_usize as *mut u64).read_volatile()
            };
            cnt1 = 0;
            cnt2 = 0;
            for i in 0..4u16 {
                if recv[i] == EREADER_HANDSHAKE {
                    cnt1 += 1;
                } else if recv[i] != 0xFFFF {
                    cnt2 += 1;
                }
            }
            if cnt1 == 2 && cnt2 == 0 {
                crate::gl!(sSendRecvMgr.state = 2);
            }
        }
        EREADER_XFR_STATE_TRANSFER => {
            recv32 = crate::global::Link::<u32>::io(67109152_).read_volatile();
            if crate::gl!(sSendRecvMgr.cursor) == 0 && crate::gl!(sSendRecvMgr.isParent) == 0 {
                crate::gl!(sSendRecvMgr.size = (recv32 / 4) as i32 + 1);
            }
            if crate::gl!(sSendRecvMgr.isParent) == TRUE {
                if crate::gl!(sSendRecvMgr.cursor) < crate::gl!(sSendRecvMgr.size) {
                    crate::global::Link::<u32>::io(67109152_).write_volatile(
                        *crate::gl!(sSendRecvMgr.data).at(crate::gl!(sSendRecvMgr.cursor)),
                    );
                    crate::gl!(
                        sSendRecvMgr.checksum += *crate::gl!(sSendRecvMgr.data)
                            .at(crate::gl!(sSendRecvMgr.cursor))
                            as i32
                    );
                } else {
                    crate::global::Link::<u32>::io(67109152_)
                        .write_volatile(crate::gl!(sSendRecvMgr.checksum) as u32);
                }
            } else {
                if crate::gl!(sSendRecvMgr.cursor) > 0
                    && crate::gl!(sSendRecvMgr.cursor) < crate::gl!(sSendRecvMgr.size) + 1
                {
                    *crate::gl!(sSendRecvMgr.data).at(crate::gl!(sSendRecvMgr.cursor) - 1) = recv32;
                    crate::gl!(sSendRecvMgr.checksum += recv32 as i32);
                } else if crate::gl!(sSendRecvMgr.cursor) != 0 {
                    if crate::gl!(sSendRecvMgr.checksum) as u32 == recv32 {
                        crate::gl!(sSendRecvMgr.checksumResult = EREADER_CHECKSUM_OK);
                    } else {
                        crate::gl!(sSendRecvMgr.checksumResult = EREADER_CHECKSUM_ERR);
                    }
                }
                sCounter2.set(0);
            }
            if ({
                crate::gl!(sSendRecvMgr.cursor += 1);
                crate::gl!(sSendRecvMgr.cursor)
            }) < crate::gl!(sSendRecvMgr.size) + 2
            {
                if crate::gl!(sSendRecvMgr.isParent) != 0 {
                    crate::global::Link::<u16>::io(67109134_).write_volatile(
                        crate::global::Link::<u16>::io(67109134_).read_volatile() | TIMER_ENABLE,
                    );
                } else {
                    EnableSio();
                }
            } else {
                crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_TRANSFER_DONE);
                sCounter1.set(0);
            }
        }
        EREADER_XFR_STATE_CHECKSUM => {
            if crate::gl!(sSendRecvMgr.isParent) == 0 {
                crate::global::Link::<u16>::io(67109162_)
                    .write_volatile(crate::gl!(sSendRecvMgr.checksumResult) as u16);
            }
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                volatile_write(
                    recv.as_mut_ptr() as *mut u64,
                    (67109152_usize as *mut u64).read_volatile(),
                )
            };
            if recv[1] == 1 || recv[1] == EREADER_CHECKSUM_ERR as u16 {
                if crate::gl!(sSendRecvMgr.isParent) == TRUE {
                    crate::gl!(sSendRecvMgr.checksumResult = recv[1] as u8);
                }
                crate::gl!(sSendRecvMgr.state = EREADER_XFR_STATE_DONE);
            }
        }
        _ => {}
    }
}
fn EnableSio() {
    crate::global::Link::<u16>::io(67109160_)
        .write_volatile(crate::global::Link::<u16>::io(67109160_).read_volatile() | SIO_ENABLE);
}
fn DisableTm3() {
    crate::global::Link::<u16>::io(67109134_)
        .write_volatile(crate::global::Link::<u16>::io(67109134_).read_volatile() & 65407);
    crate::global::Link::<u16>::io(67109132_).write_volatile(0xFDA7);
}
fn GetKeyInput() {
    let rawKeys: i32 = crate::global::Link::<u16>::io(67109168_).read_volatile() as i32 ^ KEYS_MASK;
    sJoyNew.set(rawKeys as u16 & !sJoyNewOrRepeated.get());
    sJoyNewOrRepeated.set(rawKeys as u16);
}
pub fn EReaderHelper_SaveRegsState() {
    sSavedIme.set(crate::global::Link::<u16>::io(67109384_).read_volatile());
    sSavedIe.set(crate::global::Link::<u16>::io(0x4000200_).read_volatile());
    sSavedTm3Cnt.set(crate::global::Link::<u16>::io(67109134_).read_volatile());
    sSavedSioCnt.set(crate::global::Link::<u16>::io(67109160_).read_volatile());
    sSavedRCnt.set(crate::global::Link::<u16>::io(67109172_).read_volatile());
}
pub fn EReaderHelper_RestoreRegsState() {
    crate::global::Link::<u16>::io(67109384_).write_volatile(sSavedIme.get());
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(sSavedIe.get());
    crate::global::Link::<u16>::io(67109134_).write_volatile(sSavedTm3Cnt.get());
    crate::global::Link::<u16>::io(67109160_).write_volatile(sSavedSioCnt.get());
    crate::global::Link::<u16>::io(67109172_).write_volatile(sSavedRCnt.get());
}
pub fn EReaderHelper_ClearSendRecvMgr() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&sSendRecvMgr)).cast(),
                0x5000006,
            );
        }
    }
}
