//! Translated from `src/librfu_rfu.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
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
use crate::librfu_sio32id::AgbRFU_checkID;
use crate::librfu_stwi::{
    AgbRFU_SoftReset, STWI_init_timer, STWI_poll_CommandEnd, STWI_read_status, STWI_send_CP_EndREQ,
    STWI_send_CP_PollingREQ, STWI_send_CP_StartREQ, STWI_send_CPR_EndREQ, STWI_send_CPR_PollingREQ,
    STWI_send_CPR_StartREQ, STWI_send_DataRxREQ, STWI_send_DataTxAndChangeREQ, STWI_send_DataTxREQ,
    STWI_send_DisconnectREQ, STWI_send_GameConfigREQ, STWI_send_LinkStatusREQ,
    STWI_send_MS_ChangeREQ, STWI_send_ResetREQ, STWI_send_ResumeRetransmitAndChangeREQ,
    STWI_send_SC_EndREQ, STWI_send_SC_PollingREQ, STWI_send_SC_StartREQ, STWI_send_SP_EndREQ,
    STWI_send_SP_PollingREQ, STWI_send_SP_StartREQ, STWI_send_SlotStatusREQ, STWI_send_StopModeREQ,
    STWI_send_SystemConfigREQ, STWI_send_SystemStatusREQ, STWI_send_TestModeREQ,
    STWI_set_Callback_M, STWI_set_Callback_S, gSTWIStatus,
};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `STWI_init_all` with this module's view of its types.
#[inline]
fn STWI_init_all(
    a0: crate::global::Link<RfuIntrStruct>,
    a1: *mut Option<crate::agb_main::IntrFunc>,
    a2: u8,
) {
    crate::librfu_stwi::STWI_init_all(a0.cast(), a1 as _, a2);
}
// Data tables (translate with cdata.py): llsf_struct version_string str_checkMbootLL

/// `struct LLSFStruct`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct LLSFStruct {
    pub frameSize: u8,
    pub recvFirstShift: u8,
    pub connSlotFlagShift: u8,
    pub slotStateShift: u8,
    pub ackShift: u8,
    pub phaseShift: u8,
    pub nShift: u8,
    pub recvFirstMask: u8,
    pub connSlotFlagMask: u8,
    pub slotStateMask: u8,
    pub ackMask: u8,
    pub phaseMask: u8,
    pub nMask: u8,
    pub framesMask: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for LLSFStruct {}

unsafe impl Sync for LLSFStruct {}

/// `struct RfuLocalStruct`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RfuLocalStruct {
    pub recvFirst: u8,
    pub connSlotFlag: u8,
    pub slotState: u8,
    pub ack: u8,
    pub phase: u8,
    pub n: u8,
    pub frame: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RfuLocalStruct {}

unsafe impl Sync for RfuLocalStruct {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<LLSFStruct>() == 16);
    assert!(offset_of!(LLSFStruct, frameSize) == 0);
    assert!(offset_of!(LLSFStruct, recvFirstShift) == 1);
    assert!(offset_of!(LLSFStruct, connSlotFlagShift) == 2);
    assert!(offset_of!(LLSFStruct, slotStateShift) == 3);
    assert!(offset_of!(LLSFStruct, ackShift) == 4);
    assert!(offset_of!(LLSFStruct, phaseShift) == 5);
    assert!(offset_of!(LLSFStruct, nShift) == 6);
    assert!(offset_of!(LLSFStruct, recvFirstMask) == 7);
    assert!(offset_of!(LLSFStruct, connSlotFlagMask) == 8);
    assert!(offset_of!(LLSFStruct, slotStateMask) == 9);
    assert!(offset_of!(LLSFStruct, ackMask) == 10);
    assert!(offset_of!(LLSFStruct, phaseMask) == 11);
    assert!(offset_of!(LLSFStruct, nMask) == 12);
    assert!(offset_of!(LLSFStruct, framesMask) == 14);
    assert!(size_of::<RfuLocalStruct>() == 8);
    assert!(offset_of!(RfuLocalStruct, recvFirst) == 0);
    assert!(offset_of!(RfuLocalStruct, connSlotFlag) == 1);
    assert!(offset_of!(RfuLocalStruct, slotState) == 2);
    assert!(offset_of!(RfuLocalStruct, ack) == 3);
    assert!(offset_of!(RfuLocalStruct, phase) == 4);
    assert!(offset_of!(RfuLocalStruct, n) == 5);
    assert!(offset_of!(RfuLocalStruct, frame) == 6);
};

static llsf_struct: Table<CArray<LLSFStruct, 2>> =
    Table((&raw const crate::data::librfu_rfu::llsf_struct).cast());
static str_checkMbootLL: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::librfu_rfu::str_checkMbootLL).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRfuSlotStatusUNI: crate::global::Global<
    CArray<crate::global::Link<RfuSlotStatusUNI>, 4>,
> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRfuSlotStatusNI: crate::global::Global<
    CArray<crate::global::Link<RfuSlotStatusNI>, 4>,
> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRfuLinkStatus: crate::global::Slot<RfuLinkStatus> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRfuStatic: crate::global::Slot<RfuStatic> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRfuFixed: crate::global::Slot<RfuFixed> = crate::global::Slot::new();

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `Div` with this module's view of its types.
#[inline]
fn Div(a0: i32, a1: i32) -> i32 {
    crate::syscall::div(a0, a1)
}

pub unsafe fn rfu_initializeAPI(
    APIBuffer: crate::global::Link<u32>,
    buffByteSize: u16,
    sioIntrTable_p: *mut Option<crate::agb_main::IntrFunc>,
    copyInterruptToRam: u8,
) -> u16 {
    let mut buffByteSizeMax: u16 = 0;
    if APIBuffer.addr() as u32 & 0xF000000 == EWRAM_START && copyInterruptToRam != 0 {
        return ERR_RFU_API_BUFF_ADR;
    }
    if APIBuffer.addr() as u32 & 3 != 0 {
        return ERR_RFU_API_BUFF_ADR;
    }
    if copyInterruptToRam != 0 {
        buffByteSizeMax = RFU_API_BUFF_SIZE_RAM;
        if buffByteSize < buffByteSizeMax {
            return ERR_RFU_API_BUFF_SIZE;
        }
    }
    if copyInterruptToRam == 0 {
        buffByteSizeMax = RFU_API_BUFF_SIZE_ROM;
        if buffByteSize < buffByteSizeMax {
            return ERR_RFU_API_BUFF_SIZE;
        }
    }
    gRfuLinkStatus.point_to(APIBuffer.ptr().cast() as *mut RfuLinkStatus);
    gRfuStatic
        .point_to((APIBuffer.ptr().cast() as *mut u8).at(180) as *mut c_void as *mut RfuStatic);
    gRfuFixed.point_to((APIBuffer.ptr().cast() as *mut u8).at(220) as *mut c_void as *mut RfuFixed);
    crate::gl!(gRfuSlotStatusNI[0] = APIBuffer.cast::<u8>().at(444).cast());
    crate::gl!(gRfuSlotStatusUNI[0] = APIBuffer.cast::<u8>().at(892).cast());
    let mut i: u16 = 1;
    while i < RFU_CHILD_MAX as u16 {
        crate::gl!(gRfuSlotStatusNI[i] = crate::gl!(gRfuSlotStatusNI[i as i32 - 1]).at(1));
        crate::gl!(gRfuSlotStatusUNI[i] = crate::gl!(gRfuSlotStatusUNI[i as i32 - 1]).at(1));
        i += 1;
    }
    crate::gl!(
        (gRfuFixed.r()).STWIBuffer = crate::gl!(gRfuSlotStatusUNI[3])
            .at(1)
            .cast::<RfuIntrStruct>()
    );
    STWI_init_all(
        {
            crate::gl!(gRfuSlotStatusUNI[3])
                .at(1)
                .cast::<RfuIntrStruct>()
        },
        sioIntrTable_p,
        copyInterruptToRam,
    );
    rfu_STC_clearAPIVariables();
    for i in 0..(RFU_CHILD_MAX as u16) {
        (*crate::gl!(gRfuSlotStatusNI[i])).recvBuffer = crate::global::Link::NULL;
        (*crate::gl!(gRfuSlotStatusNI[i])).recvBufferSize = 0;
        (*crate::gl!(gRfuSlotStatusUNI[i])).recvBuffer = crate::global::Link::NULL;
        (*crate::gl!(gRfuSlotStatusUNI[i])).recvBufferSize = 0;
    }
    {
        let mut _src: crate::global::Loan<'_, u16> = unsafe {
            crate::global::Link::new(
                (core::mem::transmute::<_, usize>(Some(
                    rfu_STC_fastCopy as fn(*mut *mut u8, *mut *mut u8, i32),
                )) as u32
                    & 0xfffffffe) as usize as *mut u16,
            )
        };
        let mut _dst: crate::global::Loan<'_, u16> =
            crate::global::Loan::to(crate::gl!(&(gRfuFixed.r()).fastCopyBuffer[0])).cast();
        buffByteSizeMax = 48;
        while ({
            let t1 = buffByteSizeMax;
            buffByteSizeMax -= 1;
            t1
        }) != 0
        {
            *({
                let t2 = _dst;
                _dst = _dst.at(1);
                t2
            }) = *({
                let t4 = _src;
                _src = _src.at(1);
                t4
            });
        }
    }
    crate::gl!(
        (gRfuFixed.r()).fastCopyPtr =
            core::mem::transmute::<_, Option<fn(*mut *mut u8, *mut *mut u8, i32)>>(
                (crate::gl!(&raw(gRfuFixed.r()).fastCopyBuffer[0]) as *mut c_void as *mut u8).at(1)
                    as *mut c_void,
            )
    );
    0
}
fn rfu_STC_clearAPIVariables() {
    let IMEBackup: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    let mut flags: u8 = 0;
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    flags = crate::gl!((gRfuStatic.r()).flags);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                gRfuStatic.link().cast(),
                0x1000014,
            );
        }
    }
    crate::gl!((gRfuStatic.r()).flags = flags & 8);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                gRfuLinkStatus.link().cast(),
                0x100005a,
            );
        }
    }
    crate::gl!((gRfuLinkStatus.r()).watchInterval = 4);
    crate::gl!((gRfuStatic.r()).nowWatchInterval = 0);
    crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_NEUTRAL);
    rfu_clearAllSlot();
    crate::gl!((gRfuStatic.r()).SCStartFlag = 0);
    for i in 0..RFU_CHILD_MAX {
        crate::gl!((gRfuStatic.r()).cidBak[i] = 0);
    }
    crate::global::Link::<u16>::io(67109384_).write_volatile(IMEBackup);
}
pub fn rfu_REQ_PARENT_resumeRetransmitAndChange() {
    STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
    STWI_send_ResumeRetransmitAndChangeREQ();
}
pub fn rfu_UNI_PARENT_getDRAC_ACK(mut ackFlag: crate::global::Loan<'_, u8>) -> u16 {
    *ackFlag = 0;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) != MODE_PARENT {
        return ERR_MODE_NOT_PARENT;
    }
    let buf: crate::global::Loan<'_, u8> = rfu_getSTWIRecvBuffer();
    match *buf {
        40 | 54 => {
            if *buf.at(1) == 0 {
                *ackFlag = crate::gl!((gRfuLinkStatus.r()).connSlotFlag);
            } else {
                *ackFlag = *buf.at(4);
            }
            return 0;
        }
        _ => {
            return ERR_REQ_CMD_ID;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub unsafe fn rfu_setTimerInterrupt(
    timerNo: u8,
    timerIntrTable_p: *mut Option<crate::agb_main::IntrFunc>,
) {
    STWI_init_timer(timerIntrTable_p, timerNo as i32);
}
pub fn rfu_getSTWIRecvBuffer() -> crate::global::Link<u8> {
    crate::gl!((gRfuFixed.r()).STWIBuffer).cast()
}
pub fn rfu_setMSCCallback(callback: Option<fn(u16)>) {
    STWI_set_Callback_S(callback);
}
pub fn rfu_setREQCallback(callback: Option<fn(u16, u16)>) {
    crate::gl!((gRfuFixed.r()).reqCallback = callback);
    rfu_enableREQCallback(callback.is_some() as u8);
}
fn rfu_enableREQCallback(enable: u8) {
    if enable != 0 {
        crate::gl!((gRfuStatic.r()).flags |= 8);
    } else {
        crate::gl!((gRfuStatic.r()).flags &= 0xF7);
    }
}
pub(crate) fn rfu_STC_REQ_callback(reqCommand: u8, reqResult: u16) {
    STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
    crate::gl!((gRfuStatic.r()).reqResult = reqResult);
    if crate::gl!((gRfuStatic.r()).flags) as i32 & 8 != 0 {
        crate::gl!((gRfuFixed.r()).reqCallback).unwrap_or_else(|| crate::c::missing())(
            reqCommand as u16,
            reqResult,
        );
    }
}
pub(crate) fn rfu_CB_defaultCallback(reqCommand: u8, reqResult: u16) {
    let mut bmSlotFlags: i32 = 0;
    if reqCommand == ID_CLOCK_SLAVE_MS_CHANGE_ERROR_BY_DMA_REQ {
        if crate::gl!((gRfuStatic.r()).flags) as i32 & 8 != 0 {
            crate::gl!((gRfuFixed.r()).reqCallback).unwrap_or_else(|| crate::c::missing())(
                reqCommand as u16,
                reqResult,
            );
        }
        bmSlotFlags = crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32
            | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32;
        for i in 0..RFU_CHILD_MAX {
            if shr_i32(bmSlotFlags, i as u32) & 1 != 0 {
                rfu_STC_removeLinkData(i, 1);
            }
        }
        crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_NEUTRAL);
    }
}
#[unsafe(no_mangle)]
pub fn rfu_waitREQComplete() -> u16 {
    STWI_poll_CommandEnd();
    crate::gl!((gRfuStatic.r()).reqResult)
}
pub fn rfu_REQ_RFUStatus() {
    STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
    STWI_send_SystemStatusREQ();
}
pub fn rfu_getRFUStatus(mut rfuState: crate::global::Loan<'_, u8>) -> u16 {
    if crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[0]
    ) != 0x93
    {
        return ERR_REQ_CMD_ID;
    }
    if STWI_poll_CommandEnd() == 0 {
        *rfuState = crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[7]
        );
    } else {
        *rfuState = 0xFF;
    }
    0
}
pub fn rfu_MBOOT_CHILD_inheritanceLinkStatus() -> u16 {
    let mut s1: crate::global::Loan<'_, u8> = { crate::global::Link::first(&*str_checkMbootLL) };
    let mut s2: crate::global::Loan<'_, u8> = {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(50331888_usize as *mut u8)
        }
    };
    while *s1 != 0 {
        if *({
            let t2 = s1;
            s1 = s1.at(1);
            t2
        }) != *({
            let t4 = s2;
            s2 = s2.at(1);
            t4
        }) {
            return 1;
        }
    }
    let mut mb_buff_iwram_p: crate::global::Loan<'_, u16> = {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(IWRAM_START as usize as *mut u16)
        }
    };
    let mut checksum: u16 = 0;
    for i in 0..90u8 {
        checksum += *({
            let t6 = mb_buff_iwram_p;
            mb_buff_iwram_p = mb_buff_iwram_p.at(1);
            t6
        });
    }
    if checksum
        != unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *(50331898_usize as *mut u16)
        }
    {
        return 1;
    }
    CpuSet(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((IWRAM_START as usize as *mut u16 as *mut c_void).cast())
            }
        },
        gRfuLinkStatus.link().cast(),
        90,
    );
    crate::gl!((gRfuStatic.r()).flags |= 0x80);
    0
}
#[unsafe(no_mangle)]
pub fn rfu_REQ_stopMode() {
    let mut timerReg: crate::global::Loan<'_, u32> = crate::global::Link::NULL;
    if crate::global::Link::<u16>::io(67109384_).read_volatile() == 0 {
        rfu_STC_REQ_callback(ID_STOP_MODE_REQ as u8, 6);
        crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_IME_DISABLE);
    } else {
        AgbRFU_SoftReset();
        rfu_STC_clearAPIVariables();
        if AgbRFU_checkID(8) == RFU_ID as i32 {
            timerReg = {
                crate::global::Link::<u32>::io(
                    (0x4000100 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
                )
            };
            timerReg.write_volatile(0);
            timerReg.write_volatile(0x830000);
            while (timerReg).read_volatile() << 16 < 0x1060000 {}
            timerReg.write_volatile(0);
            STWI_set_Callback_M(Some(rfu_CB_stopMode));
            STWI_send_StopModeREQ();
        } else {
            crate::global::Link::<u16>::io(67109160_).write_volatile(SIO_MULTI_MODE);
            rfu_STC_REQ_callback(ID_STOP_MODE_REQ as u8, 0);
        }
    }
}
pub(crate) fn rfu_CB_stopMode(reqCommand: u8, reqResult: u16) {
    if reqResult == 0 {
        crate::global::Link::<u16>::io(67109160_).write_volatile(SIO_MULTI_MODE);
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_REQBN_softReset_and_checkID() -> u32 {
    let mut id: u32 = 0;
    if crate::global::Link::<u16>::io(67109384_).read_volatile() == 0 {
        return ERR_ID_CHECK_IME_DISABLE;
    }
    AgbRFU_SoftReset();
    rfu_STC_clearAPIVariables();
    if ({
        id = AgbRFU_checkID(30) as u32;
        id
    }) == 0
    {
        crate::global::Link::<u16>::io(67109160_).write_volatile(SIO_MULTI_MODE);
    }
    id
}
pub fn rfu_REQ_reset() {
    STWI_set_Callback_M(Some(rfu_CB_reset));
    STWI_send_ResetREQ();
}
pub(crate) fn rfu_CB_reset(reqCommand: u8, reqResult: u16) {
    if reqResult == 0 {
        rfu_STC_clearAPIVariables();
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_REQ_configSystem(availSlotFlag: u16, maxMFrame: u8, mcTimer: u8) {
    STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
    STWI_send_SystemConfigREQ(availSlotFlag & AVAIL_SLOT1 | 0x3C, maxMFrame, mcTimer);
    if mcTimer == 0 {
        crate::gl!((gRfuStatic.r()).linkEmergencyLimit = 1);
    } else {
        let IMEBackup: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        crate::gl!((gRfuStatic.r()).linkEmergencyLimit = Div(600, mcTimer as i32) as u16);
        crate::global::Link::<u16>::io(67109384_).write_volatile(IMEBackup);
    }
}
pub fn rfu_REQ_configGameData(
    mbootFlag: u8,
    serialNo: u16,
    mut gname: crate::global::Loan<'_, u8>,
    uname: crate::global::Loan<'_, u8>,
) {
    let mut packet: CArray<u8, 16> = zeroed();
    let mut gnameBackup: crate::global::Loan<'_, u8> = gname;
    packet[0] = serialNo as u8;
    packet[1] = (serialNo >> 8) as u8;
    if mbootFlag != 0 {
        packet[1] = (serialNo >> 8) as u8 | 0x80;
    }
    for i in 2..15u8 {
        packet[i] = *({
            let t2 = gname;
            gname = gname.at(1);
            t2
        });
    }
    let mut check_sum: u8 = 0;
    let mut unameBackup: crate::global::Loan<'_, u8> = uname;
    for i in 0..8u8 {
        check_sum += *({
            let t4 = unameBackup;
            unameBackup = unameBackup.at(1);
            t4
        });
        check_sum += *({
            let t6 = gnameBackup;
            gnameBackup = gnameBackup.at(1);
            t6
        });
    }
    packet[15] = !check_sum;
    if mbootFlag != 0 {
        packet[14] = 0;
    }
    STWI_set_Callback_M(Some(rfu_CB_configGameData));
    STWI_send_GameConfigREQ(crate::global::Loan::items(&mut packet), uname);
}
pub(crate) fn rfu_CB_configGameData(reqCommand: u8, reqResult: u16) {
    let mut serialNo: i32 = 0;
    let mut gname_uname_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut packet_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if reqResult == 0 {
        packet_p = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
        ))
        .cast();
        serialNo = ({
            crate::gl!((gRfuLinkStatus.r()).my.serialNo = *packet_p.at(4) as u16);
            crate::gl!((gRfuLinkStatus.r()).my.serialNo)
        }) as i32;
        crate::gl!(
            (gRfuLinkStatus.r()).my.serialNo = (*packet_p.at(5) as u16) << 8 | serialNo as u16
        );
        gname_uname_p = packet_p.at(6);
        if crate::gl!((gRfuLinkStatus.r()).my.serialNo) as i32 & 0x8000 != 0 {
            crate::gl!((gRfuLinkStatus.r()).my.serialNo ^= 0x8000);
            crate::gl!((gRfuLinkStatus.r()).my.mbootFlag = 1);
        } else {
            crate::gl!((gRfuLinkStatus.r()).my.mbootFlag = 0);
        }
        for i in 0..(RFU_GAME_NAME_LENGTH as u8) {
            crate::gl!(
                (gRfuLinkStatus.r()).my.gname[i] = *({
                    let t2 = gname_uname_p;
                    gname_uname_p = gname_uname_p.at(1);
                    t2
                })
            );
        }
        gname_uname_p = gname_uname_p.at(1);
        for i in 0..8u8 {
            crate::gl!(
                (gRfuLinkStatus.r()).my.uname[i] = *({
                    let t4 = gname_uname_p;
                    gname_uname_p = gname_uname_p.at(1);
                    t4
                })
            );
        }
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_REQ_startSearchChild() {
    for i in 0..(RFU_CHILD_MAX as u16) {
        crate::gl!((gRfuStatic.r()).lsFixedCount[i] = 0);
    }
    STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
    STWI_send_SystemStatusREQ();
    let result: u16 = STWI_poll_CommandEnd();
    if result == 0 {
        if crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[7]
        ) == 0
        {
            rfu_STC_clearLinkStatus(MODE_PARENT);
        }
    } else {
        rfu_STC_REQ_callback(ID_SC_START_REQ, result);
    }
    STWI_set_Callback_M(Some(rfu_CB_startSearchChild));
    STWI_send_SC_StartREQ();
}
pub(crate) fn rfu_CB_startSearchChild(reqCommand: u8, reqResult: u16) {
    if reqResult == 0 {
        crate::gl!((gRfuStatic.r()).SCStartFlag = 1);
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
fn rfu_STC_clearLinkStatus(parentChild: u8) {
    rfu_clearAllSlot();
    if parentChild != MODE_CHILD {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[0])).cast(),
                    0x1000040,
                );
            }
        }
        crate::gl!((gRfuLinkStatus.r()).findParentCount = 0);
    }
    for i in 0..RFU_CHILD_MAX {
        crate::gl!((gRfuLinkStatus.r()).strength[i] = 0);
    }
    crate::gl!((gRfuLinkStatus.r()).connCount = 0);
    crate::gl!((gRfuLinkStatus.r()).connSlotFlag = 0);
    crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag = 0);
    crate::gl!((gRfuLinkStatus.r()).getNameFlag = 0);
}
pub fn rfu_REQ_pollSearchChild() {
    STWI_set_Callback_M(Some(rfu_CB_pollAndEndSearchChild));
    STWI_send_SC_PollingREQ();
}
pub fn rfu_REQ_endSearchChild() {
    STWI_set_Callback_M(Some(rfu_CB_pollAndEndSearchChild));
    STWI_send_SC_EndREQ();
}
pub(crate) fn rfu_CB_pollAndEndSearchChild(reqCommand: u8, reqResult: u16) {
    if reqResult == 0 {
        rfu_STC_readChildList();
    }
    if reqCommand == ID_SC_POLL_REQ {
        if crate::gl!((gRfuLinkStatus.r()).my.id) == 0 {
            STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
            STWI_send_SystemStatusREQ();
            if STWI_poll_CommandEnd() == 0 {
                crate::gl!(
                    (gRfuLinkStatus.r()).my.id = *crate::global::Loan::to(crate::gl!(
                        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                            .rxPacketAlloc
                            .rfuPacket32
                            .data[0]
                    ))
                    .cast::<u16>()
                );
            }
        }
    } else if reqCommand == ID_SC_END_REQ {
        if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_NEUTRAL {
            crate::gl!((gRfuLinkStatus.r()).my.id = 0);
        }
        crate::gl!((gRfuStatic.r()).SCStartFlag = 0);
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
fn rfu_STC_readChildList() {
    let mut numSlots: u8 = crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[1]
    );
    let mut bm_slot_id: u8 = 0;
    let mut data_p: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[4]
    ))
    .cast();
    while numSlots != 0 {
        bm_slot_id = *data_p.at(2);
        if bm_slot_id < RFU_CHILD_MAX
            && shr_i32(
                crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32,
                bm_slot_id as u32,
            ) & 1
                == 0
            && shr_i32(
                crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32,
                bm_slot_id as u32,
            ) & 1
                == 0
        {
            crate::gl!((gRfuStatic.r()).lsFixedCount[bm_slot_id] = 0xF0);
            crate::gl!((gRfuLinkStatus.r()).strength[bm_slot_id] = 16);
            crate::gl!((gRfuLinkStatus.r()).connSlotFlag |= shl_i32(1, bm_slot_id as u32) as u8);
            crate::gl!((gRfuLinkStatus.r()).connCount += 1);
            crate::gl!((gRfuLinkStatus.r()).partner[bm_slot_id].id = *data_p.cast::<u16>());
            crate::gl!((gRfuLinkStatus.r()).partner[bm_slot_id].slot = bm_slot_id);
            crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_PARENT);
            crate::gl!((gRfuStatic.r()).flags &= 0x7F);
            crate::gl!(
                (gRfuStatic.r()).cidBak[bm_slot_id] =
                    crate::gl!((gRfuLinkStatus.r()).partner[bm_slot_id].id)
            );
        }
        numSlots -= 1;
        data_p = data_p.at(4);
    }
}
pub fn rfu_REQ_startSearchParent() {
    STWI_set_Callback_M(Some(rfu_CB_startSearchParent));
    STWI_send_SP_StartREQ();
}
pub(crate) fn rfu_CB_startSearchParent(reqCommand: u8, reqResult: u16) {
    if reqResult == 0 {
        rfu_STC_clearLinkStatus(MODE_CHILD);
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_REQ_pollSearchParent() {
    STWI_set_Callback_M(Some(rfu_CB_pollSearchParent));
    STWI_send_SP_PollingREQ();
}
pub(crate) fn rfu_CB_pollSearchParent(reqCommand: u8, reqResult: u16) {
    if reqResult == 0 {
        rfu_STC_readParentCandidateList();
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_REQ_endSearchParent() {
    STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
    STWI_send_SP_EndREQ();
}
fn rfu_STC_readParentCandidateList() {
    let mut check_sum: u8 = 0;
    let mut my_check_sum: u8 = 0;
    let mut j: u8 = 0;
    let mut uname_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut target: &crate::global::Global<RfuTgtData> = crate::global::nothing();
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[0])).cast(),
                0x1000040,
            );
        }
    }
    let mut packet_p: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[0]
    ))
    .cast();
    let mut numSlots: u8 = *packet_p.at(1);
    packet_p = packet_p.at(4);
    crate::gl!((gRfuLinkStatus.r()).findParentCount = 0);
    let mut i: u8 = 0;
    while i < RFU_CHILD_MAX && numSlots != 0 {
        numSlots -= 7;
        uname_p = packet_p.at(6);
        packet_p = packet_p.at(19);
        check_sum = !*packet_p;
        packet_p = packet_p.at(1);
        my_check_sum = 0;
        j = 0;
        while j < 8 {
            my_check_sum += *({
                let t2 = packet_p;
                packet_p = packet_p.at(1);
                t2
            });
            my_check_sum += *({
                let t4 = uname_p;
                uname_p = uname_p.at(1);
                t4
            });
            j += 1;
        }
        if my_check_sum == check_sum {
            packet_p = packet_p.at(-28);
            target = crate::gl!(
                &(gRfuLinkStatus.r()).partner[crate::gl!((gRfuLinkStatus.r()).findParentCount)]
            );
            crate::gl!(target.id = *packet_p.cast::<u16>());
            packet_p = packet_p.at(2);
            crate::gl!(target.slot = *packet_p);
            packet_p = packet_p.at(2);
            crate::gl!(target.serialNo = *packet_p.cast::<u16>() & 0x7FFF);
            if *packet_p.cast::<u16>() as i32 & 0x8000 != 0 {
                crate::gl!(target.mbootFlag = 1);
            } else {
                crate::gl!(target.mbootFlag = 0);
            }
            packet_p = packet_p.at(2);
            for j in 0..(RFU_GAME_NAME_LENGTH as u8) {
                crate::gl!(
                    target.gname[j] = *({
                        let t6 = packet_p;
                        packet_p = packet_p.at(1);
                        t6
                    })
                );
            }
            packet_p = packet_p.at(1);
            for j in 0..8u8 {
                crate::gl!(
                    target.uname[j] = *({
                        let t8 = packet_p;
                        packet_p = packet_p.at(1);
                        t8
                    })
                );
            }
            crate::gl!((gRfuLinkStatus.r()).findParentCount += 1);
        }
        i += 1;
    }
}
pub fn rfu_REQ_startConnectParent(pid: u16) {
    let mut result: u16 = 0;
    let mut i: u8 = 0;
    while i < RFU_CHILD_MAX && crate::gl!((gRfuLinkStatus.r()).partner[i].id) != pid {
        i += 1;
    }
    if i == RFU_CHILD_MAX {
        result = ERR_PID_NOT_FOUND;
    }
    if result == 0 {
        crate::gl!((gRfuStatic.r()).tryPid = pid);
        STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
        STWI_send_CP_StartREQ(pid);
    } else {
        rfu_STC_REQ_callback(ID_CP_START_REQ, result);
    }
}
pub fn rfu_REQ_pollConnectParent() {
    STWI_set_Callback_M(Some(rfu_CB_pollConnectParent));
    STWI_send_CP_PollingREQ();
}
pub(crate) fn rfu_CB_pollConnectParent(reqCommand: u8, reqResult: u16) {
    let mut id: u16 = 0;
    let mut slot: u8 = 0;
    let mut bm_slot_flag: u8 = 0;
    let mut i: u8 = 0;
    let mut target_p: crate::global::Loan<'_, RfuTgtData> = crate::global::Link::NULL;
    let mut target_local: RfuTgtData = zeroed();
    if reqResult == 0 {
        id = crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket32
                .data[0]
        ) as u16;
        slot = crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[6]
        );
        if crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[7]
        ) == 0
        {
            bm_slot_flag = shl_i32(1, slot as u32) as u8;
            if bm_slot_flag as i32 & crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32 == 0 {
                crate::gl!((gRfuLinkStatus.r()).connSlotFlag |= bm_slot_flag);
                crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag &= !bm_slot_flag);
                crate::gl!((gRfuLinkStatus.r()).my.id = id);
                crate::gl!((gRfuLinkStatus.r()).connCount += 1);
                crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_CHILD);
                crate::gl!((gRfuStatic.r()).flags |= 0x80);
                i = 0;
                while i < RFU_CHILD_MAX {
                    if crate::gl!((gRfuLinkStatus.r()).partner[i].id)
                        == crate::gl!((gRfuStatic.r()).tryPid)
                    {
                        if crate::gl!((gRfuLinkStatus.r()).findParentCount) != 0 {
                            target_p = unsafe {
                                /* SAFETY: a local, which `0` doesn't keep. */
                                crate::global::Link::new((&raw mut target_local))
                            };
                            CpuSet(
                                crate::global::Loan::to(crate::gl!(
                                    &(gRfuLinkStatus.r()).partner[i]
                                ))
                                .cast(),
                                unsafe {
                                    /* SAFETY: a local, which `CpuSet` doesn't keep. */
                                    crate::global::Link::new(
                                        (&raw mut target_local as *mut c_void).cast(),
                                    )
                                },
                                16,
                            );
                            {
                                {
                                    let mut tmp: u16 = 0;
                                    crate::store!(tmp, 0);
                                    CpuSet(
                                        crate::global::Loan::of(&mut tmp).cast(),
                                        crate::global::Loan::to(crate::gl!(
                                            &(gRfuLinkStatus.r()).partner[0]
                                        ))
                                        .cast(),
                                        0x1000040,
                                    );
                                }
                            }
                            crate::gl!((gRfuLinkStatus.r()).findParentCount = 0);
                        } else {
                            target_p = crate::global::Loan::to(crate::gl!(
                                &(gRfuLinkStatus.r()).partner[i]
                            ))
                            .cast();
                        }
                        break;
                    }
                    i += 1;
                }
                if i < RFU_CHILD_MAX {
                    CpuSet(
                        target_p.cast(),
                        crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[slot]))
                            .cast(),
                        16,
                    );
                    crate::gl!((gRfuLinkStatus.r()).partner[slot].slot = slot);
                }
            }
        }
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_getConnectParentStatus(
    mut status: crate::global::Loan<'_, u8>,
    mut connectSlotNo: crate::global::Loan<'_, u8>,
) -> u16 {
    *status = 0xFF;
    let mut packet_p: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[0]
    ))
    .cast();
    if *packet_p == 0xa0 || *packet_p == 0xa1 {
        packet_p = packet_p.at(6);
        *connectSlotNo = *packet_p;
        *status = *packet_p.at(1);
        return 0;
    }
    ERR_REQ_CMD_ID
}
pub fn rfu_REQ_endConnectParent() {
    STWI_set_Callback_M(Some(rfu_CB_pollConnectParent));
    STWI_send_CP_EndREQ();
    if crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[6]
    ) < 4
    {
        crate::gl!(
            (gRfuStatic.r()).linkEmergencyFlag[crate::gl!(
                (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                    .rxPacketAlloc
                    .rfuPacket8
                    .data[6]
            )] = 0
        );
    }
}
pub fn rfu_syncVBlank() -> u16 {
    let mut bmSlotFlag: i32 = 0;
    rfu_NI_checkCommFailCounter();
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_NEUTRAL {
        return 0;
    }
    if crate::gl!((gRfuStatic.r()).nowWatchInterval) != 0 {
        crate::gl!((gRfuStatic.r()).nowWatchInterval -= 1);
    }
    let masterSlave: u8 = rfu_getMasterSlave();
    if crate::gl!((gRfuStatic.r()).flags) as i32 & 2 == 0 {
        if masterSlave == AGB_CLK_SLAVE {
            crate::gl!((gRfuStatic.r()).flags |= 4);
            crate::gl!((gRfuStatic.r()).watchdogTimer = 360);
        }
    } else if masterSlave != AGB_CLK_SLAVE {
        crate::gl!((gRfuStatic.r()).flags &= 0xFB);
    }
    if masterSlave != AGB_CLK_SLAVE {
        crate::gl!((gRfuStatic.r()).flags &= 0xFD);
    } else {
        crate::gl!((gRfuStatic.r()).flags |= 2);
    }
    if crate::gl!((gRfuStatic.r()).flags) as i32 & 4 == 0 {
        return 0;
    }
    if crate::gl!((gRfuStatic.r()).watchdogTimer) == 0 {
        crate::gl!((gRfuStatic.r()).flags &= 0xFB);
        bmSlotFlag = crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32
            | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32;
        for i in 0..RFU_CHILD_MAX {
            if shr_i32(bmSlotFlag, i as u32) & 1 != 0 {
                rfu_STC_removeLinkData(i, 1);
            }
        }
        crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_NEUTRAL);
        return 1;
    }
    crate::gl!((gRfuStatic.r()).watchdogTimer -= 1);
    0
}
pub fn rfu_REQBN_watchLink(
    reqCommandId: u16,
    mut bmLinkLossSlot: crate::global::Loan<'_, u8>,
    mut linkLossReason: crate::global::Loan<'_, u8>,
    mut parentBmLinkRecoverySlot: crate::global::Loan<'_, u8>,
) -> u16 {
    let mut reasonMaybe: u8 = 0;
    let mut i: u8 = 0;
    let mut packet_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut to_req_disconnect: u8 = 0;
    let mut newLinkLossFlag: u8 = 0;
    let mut num_packets: u8 = 0;
    let mut connSlotFlag: u8 = 0;
    let mut to_disconnect: u8 = 0;
    *bmLinkLossSlot = 0;
    *linkLossReason = REASON_DISCONNECTED;
    *parentBmLinkRecoverySlot = 0;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_NEUTRAL
        || crate::gl!(&(gSTWIStatus.r()).msMode).read_volatile() == 0
    {
        return 0;
    }
    if crate::gl!((gRfuStatic.r()).flags) as i32 & 4 != 0 {
        crate::gl!((gRfuStatic.r()).watchdogTimer = 360);
    }
    if crate::gl!((gRfuStatic.r()).nowWatchInterval) == 0 {
        crate::gl!((gRfuStatic.r()).nowWatchInterval = 4);
        reasonMaybe = 1;
    }
    if reqCommandId as u8 == ID_DISCONNECTED_AND_CHANGE_REQ {
        let packet_p_2: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[0]
        ))
        .cast();
        *bmLinkLossSlot = *packet_p_2.at(4);
        *linkLossReason = *packet_p_2.at(5);
        if *linkLossReason == REASON_LINK_LOSS {
            *bmLinkLossSlot = crate::gl!((gRfuLinkStatus.r()).connSlotFlag);
        }
        reasonMaybe = 2;
    } else {
        if reqCommandId == 0x0136 {
            newLinkLossFlag = crate::gl!(
                (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                    .rxPacketAlloc
                    .rfuPacket8
                    .data[5]
            );
            newLinkLossFlag ^= crate::gl!((gRfuLinkStatus.r()).connSlotFlag);
            *bmLinkLossSlot = newLinkLossFlag & crate::gl!((gRfuLinkStatus.r()).connSlotFlag);
            *linkLossReason = REASON_LINK_LOSS;
            for i in 0..RFU_CHILD_MAX {
                if shr_i32(*bmLinkLossSlot as i32, i as u32) & 1 != 0 {
                    crate::gl!((gRfuLinkStatus.r()).strength[i] = 0);
                    rfu_STC_removeLinkData(i, 0);
                }
            }
        }
        if reasonMaybe == 0 {
            return 0;
        }
    }
    let stwiCommand: i32 = crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket32
            .command
    ) as i32;
    let stwiParam: i32 = crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket32
            .data[0]
    ) as i32;
    STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
    STWI_send_LinkStatusREQ();
    let reqResult: u8 = STWI_poll_CommandEnd() as u8;
    if reqResult == 0 {
        packet_p = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[4]
        ))
        .cast();
        for i in 0..RFU_CHILD_MAX {
            crate::gl!(
                (gRfuLinkStatus.r()).strength[i] = *({
                    let t2 = packet_p;
                    packet_p = packet_p.at(1);
                    t2
                })
            );
        }
        to_req_disconnect = 0;
        i = 0;
    } else {
        rfu_STC_REQ_callback(ID_LINK_STATUS_REQ, reqResult as u16);
        return reqResult as u16;
    }
    while i < RFU_CHILD_MAX {
        if crate::gl!((gRfuStatic.r()).lsFixedCount[i]) != 0 {
            crate::gl!((gRfuStatic.r()).lsFixedCount[i] -= 4);
            if crate::gl!((gRfuLinkStatus.r()).strength[i]) <= 15 {
                crate::gl!((gRfuLinkStatus.r()).strength[i] = 16);
            }
        }
        newLinkLossFlag = shl_i32(1, i as u32) as u8;
        if reqResult == 0 {
            if reasonMaybe == 1
                && crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32 & newLinkLossFlag as i32
                    != 0
            {
                if crate::gl!((gRfuLinkStatus.r()).strength[i]) == 0 {
                    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
                        crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i] += 1);
                        if crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i]) > 3 {
                            *bmLinkLossSlot |= newLinkLossFlag;
                            *linkLossReason = REASON_LINK_LOSS;
                        }
                    } else {
                        STWI_send_SystemStatusREQ();
                        if STWI_poll_CommandEnd() == 0 {
                            if crate::gl!(
                                (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                                    .rxPacketAlloc
                                    .rfuPacket8
                                    .data[7]
                            ) == 0
                            {
                                *bmLinkLossSlot |= newLinkLossFlag;
                                *linkLossReason = REASON_LINK_LOSS;
                            } else {
                                if ({
                                    crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i] += 1);
                                    crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i])
                                }) as u16
                                    > crate::gl!((gRfuStatic.r()).linkEmergencyLimit)
                                {
                                    crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i] = 0);
                                    STWI_send_DisconnectREQ(crate::gl!(
                                        (gRfuLinkStatus.r()).connSlotFlag
                                    ));
                                    STWI_poll_CommandEnd();
                                    *bmLinkLossSlot |= newLinkLossFlag;
                                    *linkLossReason = REASON_LINK_LOSS;
                                }
                            }
                        }
                    }
                } else {
                    crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i] = 0);
                }
            }
            if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT
                && crate::gl!((gRfuLinkStatus.r()).strength[i]) != 0
            {
                if newLinkLossFlag as i32 & crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32
                    != 0
                {
                    if crate::gl!((gRfuLinkStatus.r()).strength[i]) > 10 {
                        *parentBmLinkRecoverySlot |= newLinkLossFlag;
                        crate::gl!((gRfuLinkStatus.r()).connSlotFlag |= newLinkLossFlag);
                        crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag &= !newLinkLossFlag);
                        crate::gl!((gRfuLinkStatus.r()).connCount += 1);
                        crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i] = 0);
                    } else {
                        crate::gl!((gRfuLinkStatus.r()).strength[i] = 0);
                    }
                } else {
                    if (crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32
                        | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32)
                        & newLinkLossFlag as i32
                        == 0
                    {
                        STWI_send_SlotStatusREQ();
                        STWI_poll_CommandEnd();
                        packet_p = crate::global::Loan::to(crate::gl!(
                            &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                                .rxPacketAlloc
                                .rfuPacket8
                                .data[0]
                        ))
                        .cast();
                        num_packets = *packet_p.at(1) - 1;
                        packet_p = packet_p.at(8);
                        while num_packets != 0 {
                            let cid: u16 = *packet_p.cast::<u16>();
                            if *packet_p.at(2) == i && cid == crate::gl!((gRfuStatic.r()).cidBak[i])
                            {
                                to_req_disconnect |= shl_i32(1, i as u32) as u8;
                                break;
                            }
                            packet_p = packet_p.at(4);
                            num_packets -= 1;
                        }
                    }
                }
            }
        }
        connSlotFlag = crate::gl!((gRfuLinkStatus.r()).connSlotFlag);
        to_disconnect = *bmLinkLossSlot;
        to_disconnect &= connSlotFlag;
        if newLinkLossFlag as i32 & to_disconnect as i32 != 0 {
            rfu_STC_removeLinkData(i, 0);
        }
        i += 1;
    }
    if to_req_disconnect != 0 {
        STWI_send_DisconnectREQ(to_req_disconnect);
        STWI_poll_CommandEnd();
    }
    *crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[0]
    ))
    .cast::<u32>() = stwiCommand as u32;
    crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket32
            .data[0] = stwiParam as u32
    );
    0
}
fn rfu_STC_removeLinkData(bmConnectedPartnerId: u8, bmDisconnect: u8) {
    let bmLinkLossFlag: u8 = shl_i32(1, bmConnectedPartnerId as u32) as u8;
    let mut bmLinkRetainedFlag: i32 = 0;
    crate::gl!((gRfuStatic.r()).lsFixedCount[bmConnectedPartnerId] = 0);
    if crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32 & bmLinkLossFlag as i32 != 0
        && crate::gl!((gRfuLinkStatus.r()).connCount) != 0
    {
        crate::gl!((gRfuLinkStatus.r()).connCount -= 1);
    }
    crate::gl!(
        (gRfuLinkStatus.r()).connSlotFlag &= ({
            bmLinkRetainedFlag = !(bmLinkLossFlag as i32);
            bmLinkRetainedFlag
        }) as u8
    );
    crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag |= bmLinkLossFlag);
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == 0x00
        && crate::gl!((gRfuLinkStatus.r()).connSlotFlag) == 0
    {
        crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_NEUTRAL);
    }
    if bmDisconnect != 0 {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(
                        &(gRfuLinkStatus.r()).partner[bmConnectedPartnerId]
                    ))
                    .cast(),
                    0x1000010,
                );
            }
        }
        crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag &= bmLinkRetainedFlag as u8);
        crate::gl!((gRfuLinkStatus.r()).getNameFlag &= bmLinkRetainedFlag as u8);
        crate::gl!((gRfuLinkStatus.r()).strength[bmConnectedPartnerId] = 0);
    }
}
pub fn rfu_REQ_disconnect(bmDisconnectSlot: u8) {
    let mut result: u16 = 0;
    if (crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32
        | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32)
        & bmDisconnectSlot as i32
        != 0
    {
        crate::gl!((gRfuStatic.r()).recoveryBmSlot = bmDisconnectSlot);
        if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_NEUTRAL
            && crate::gl!((gRfuStatic.r()).flags) as i32 & 0x80 != 0
        {
            if crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32 & bmDisconnectSlot as i32
                != 0
            {
                rfu_CB_disconnect(48, 0);
            }
        } else if crate::gl!((gRfuStatic.r()).SCStartFlag) != 0
            && ({
                STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
                STWI_send_SC_EndREQ();
                ({
                    result = STWI_poll_CommandEnd();
                    result
                }) != 0
            })
        {
            rfu_STC_REQ_callback(ID_SC_END_REQ, result);
        } else {
            STWI_set_Callback_M(Some(rfu_CB_disconnect));
            STWI_send_DisconnectREQ(bmDisconnectSlot);
        }
    }
}
pub(crate) fn rfu_CB_disconnect(reqCommand: u8, mut reqResult: u16) {
    let mut bm_slot_flag: u8 = 0;
    if reqResult == 3 && crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_CHILD {
        STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
        STWI_send_SystemStatusREQ();
        if STWI_poll_CommandEnd() == 0
            && crate::gl!(
                (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                    .rxPacketAlloc
                    .rfuPacket8
                    .data[7]
            ) == 0
        {
            reqResult = 0;
        }
    }
    crate::gl!(
        (gRfuStatic.r()).recoveryBmSlot &= crate::gl!((gRfuLinkStatus.r()).connSlotFlag)
            | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag)
    );
    crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[8] = crate::gl!((gRfuStatic.r()).recoveryBmSlot)
    );
    if reqResult == 0 {
        for i in 0..RFU_CHILD_MAX {
            bm_slot_flag = shl_i32(1, i as u32) as u8;
            if bm_slot_flag as i32 & crate::gl!((gRfuStatic.r()).recoveryBmSlot) as i32 != 0 {
                rfu_STC_removeLinkData(i, 1);
            }
        }
    }
    if crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32
        | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32
        == 0
    {
        crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_NEUTRAL);
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
    if crate::gl!((gRfuStatic.r()).SCStartFlag) != 0 {
        STWI_set_Callback_M(Some(rfu_CB_defaultCallback));
        STWI_send_SC_StartREQ();
        reqResult = STWI_poll_CommandEnd();
        if reqResult != 0 {
            rfu_STC_REQ_callback(ID_SC_START_REQ, reqResult);
        }
    }
}
pub fn rfu_REQ_CHILD_startConnectRecovery(bmRecoverySlot: u8) {
    crate::gl!((gRfuStatic.r()).recoveryBmSlot = bmRecoverySlot);
    let mut i: u8 = 0;
    while i < RFU_CHILD_MAX && shr_i32(bmRecoverySlot as i32, i as u32) & 1 == 0 {
        i += 1;
    }
    STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
    STWI_send_CPR_StartREQ(
        crate::gl!((gRfuLinkStatus.r()).partner[i].id),
        crate::gl!((gRfuLinkStatus.r()).my.id),
        bmRecoverySlot,
    );
}
pub fn rfu_REQ_CHILD_pollConnectRecovery() {
    STWI_set_Callback_M(Some(rfu_CB_CHILD_pollConnectRecovery));
    STWI_send_CPR_PollingREQ();
}
pub(crate) fn rfu_CB_CHILD_pollConnectRecovery(reqCommand: u8, reqResult: u16) {
    let mut bm_slot_flag: u8 = 0;
    let mut rfuLinkStatus: &crate::global::Global<RfuLinkStatus> = crate::global::nothing();
    if reqResult == 0
        && crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[4]
        ) == 0
        && crate::gl!((gRfuStatic.r()).recoveryBmSlot) != 0
    {
        crate::gl!((gRfuLinkStatus.r()).parentChild = MODE_CHILD);
        for i in 0..RFU_CHILD_MAX {
            bm_slot_flag = shl_i32(1, i as u32) as u8;
            rfuLinkStatus = gRfuLinkStatus.r();
            if crate::gl!((gRfuStatic.r()).recoveryBmSlot) as i32
                & bm_slot_flag as i32
                & crate::gl!(rfuLinkStatus.linkLossSlotFlag) as i32
                != 0
            {
                crate::gl!((gRfuLinkStatus.r()).connSlotFlag |= bm_slot_flag);
                crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag &= !bm_slot_flag);
                crate::gl!((gRfuLinkStatus.r()).connCount += 1);
                crate::gl!((gRfuStatic.r()).linkEmergencyFlag[i] = 0);
            }
        }
        crate::gl!((gRfuStatic.r()).recoveryBmSlot = 0);
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
pub fn rfu_CHILD_getConnectRecoveryStatus(mut status: crate::global::Loan<'_, u8>) -> u16 {
    *status = 0xFF;
    if crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[0]
    ) == 0xB3
        || crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[0]
        ) == 0xB4
    {
        *status = crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[4]
        );
        return 0;
    }
    ERR_REQ_CMD_ID
}
pub fn rfu_REQ_CHILD_endConnectRecovery() {
    STWI_set_Callback_M(Some(rfu_CB_CHILD_pollConnectRecovery));
    STWI_send_CPR_EndREQ();
}
// hand-written: tools/rustport/overrides/librfu_rfu/rfu_STC_fastCopy.rs
/// `rfu_STC_fastCopy`. rfu_initializeAPI copies this function's code (0x60
/// bytes) into gRfuFixed->fastCopyBuffer and calls the copy, so it must not
/// call anything: the volatile reads keep the loop from becoming a memcpy
/// call. rustcheck.sh checks its size and that it makes no calls.
#[unsafe(no_mangle)]
fn rfu_STC_fastCopy(src_p: *mut *mut u8, dst_p: *mut *mut u8, size: i32) {
    {
        let mut src = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            src_p.read()
        };
        let mut dst = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            dst_p.read()
        };
        let mut i = size - 1;
        while i != -1 {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                dst.write_volatile(src.read_volatile())
            };
            dst = unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                dst.add(1)
            };
            src = unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                src.add(1)
            };
            i -= 1;
        }
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            src_p.write(src)
        };
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            dst_p.write(dst)
        };
    }
}

pub fn rfu_REQ_changeMasterSlave() {
    if STWI_read_status(1) == 1 {
        STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
        STWI_send_MS_ChangeREQ();
    } else {
        rfu_STC_REQ_callback(ID_MS_CHANGE_REQ, 0);
    }
}
pub fn rfu_getMasterSlave() -> u8 {
    let mut masterSlave: u8 = STWI_read_status(1) as u8;
    if masterSlave == AGB_CLK_MASTER
        && crate::gl!(&(gSTWIStatus.r()).sending).read_volatile() != 0
        && (crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_MS_CHANGE_REQ
            || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_DATA_TX_AND_CHANGE_REQ
            || crate::gl!((gSTWIStatus.r()).reqActiveCommand)
                == ID_RESUME_RETRANSMIT_AND_CHANGE_REQ)
    {
        masterSlave = AGB_CLK_SLAVE;
    }
    masterSlave
}
pub fn rfu_clearAllSlot() {
    let IMEBackup: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    for i in 0..(RFU_CHILD_MAX as u16) {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::gl!(gRfuSlotStatusNI[i]).cast()
                    },
                    0x1000034,
                );
            }
        }
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::gl!(gRfuSlotStatusUNI[i]).cast()
                    },
                    0x100000a,
                );
            }
        }
        crate::gl!((gRfuLinkStatus.r()).remainLLFrameSizeChild[i] = 16);
    }
    crate::gl!((gRfuLinkStatus.r()).remainLLFrameSizeParent = LLF_P_SIZE);
    crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag = 0);
    crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag = 0);
    crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag = 0);
    crate::gl!((gRfuStatic.r()).recvRenewalFlag = 0);
    crate::global::Link::<u16>::io(67109384_).write_volatile(IMEBackup);
}
fn rfu_STC_releaseFrame(bm_slot_id: u8, send_recv: u8, NI_comm: &crate::global::Global<NIComm>) {
    if crate::gl!((gRfuStatic.r()).flags) as i32 & 0x80 == 0 {
        if send_recv == 0 {
            crate::gl!(
                (gRfuLinkStatus.r()).remainLLFrameSizeParent +=
                    crate::gl!(NI_comm.payloadSize) as u8
            );
        }
        crate::gl!((gRfuLinkStatus.r()).remainLLFrameSizeParent += 3);
    } else {
        if send_recv == 0 {
            crate::gl!(
                (gRfuLinkStatus.r()).remainLLFrameSizeChild[bm_slot_id] +=
                    crate::gl!(NI_comm.payloadSize) as u8
            );
        }
        crate::gl!((gRfuLinkStatus.r()).remainLLFrameSizeChild[bm_slot_id] += 2);
    }
}
pub fn rfu_clearSlot(connTypeFlag: u8, slotStatusIndex: u8) -> u16 {
    let mut NI_comm: crate::global::Loan<'_, NIComm> = crate::global::Link::NULL;
    if slotStatusIndex >= RFU_CHILD_MAX {
        return ERR_SLOT_NO;
    }
    if connTypeFlag as i32 & 15 == 0 {
        return ERR_COMM_TYPE;
    }
    let imeBak: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    if connTypeFlag as i32 & 12 != 0 {
        for send_recv in 0..2u16 {
            NI_comm = crate::global::Link::NULL;
            if send_recv == 0 {
                if connTypeFlag as i32 & TYPE_NI_SEND as i32 != 0 {
                    NI_comm = {
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                (&raw mut (*crate::gl!(gRfuSlotStatusNI[slotStatusIndex])).send),
                            )
                        }
                    };
                    crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag &= !(*NI_comm).bmSlotOrg);
                }
            } else {
                if connTypeFlag as i32 & TYPE_NI_RECV as i32 != 0 {
                    NI_comm = {
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                (&raw mut (*crate::gl!(gRfuSlotStatusNI[slotStatusIndex])).recv),
                            )
                        }
                    };
                    crate::gl!(
                        (gRfuLinkStatus.r()).recvSlotNIFlag &=
                            !(shl_i32(1, slotStatusIndex as u32) as u8)
                    );
                }
            }
            if !NI_comm.is_null() {
                if (*NI_comm).state as i32 & SLOT_BUSY_FLAG != 0 {
                    rfu_STC_releaseFrame(slotStatusIndex, send_recv as u8, NI_comm.r());
                    for i in 0..(RFU_CHILD_MAX as u16) {
                        if shr_i32((*NI_comm).bmSlotOrg as i32, i as u32) & 1 != 0 {
                            (*NI_comm).failCounter = 0;
                        }
                    }
                }
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        CpuSet(
                            crate::global::Loan::of(&mut tmp).cast(),
                            NI_comm.cast(),
                            0x100001a,
                        );
                    }
                }
            }
        }
    }
    if connTypeFlag as i32 & TYPE_UNI_SEND != 0 {
        let slotStatusUNI: &crate::global::Global<RfuSlotStatusUNI> =
            crate::gl!(gRfuSlotStatusUNI[slotStatusIndex]).r();
        if crate::gl!(slotStatusUNI.send.state) as i32 & SLOT_BUSY_FLAG != 0 {
            if crate::gl!((gRfuStatic.r()).flags) as i32 & 0x80 == 0 {
                crate::gl!(
                    (gRfuLinkStatus.r()).remainLLFrameSizeParent +=
                        3 + crate::gl!(slotStatusUNI.send.payloadSize) as u8
                );
            } else {
                crate::gl!(
                    (gRfuLinkStatus.r()).remainLLFrameSizeChild[slotStatusIndex] +=
                        2 + crate::gl!(slotStatusUNI.send.payloadSize) as u8
                );
            }
            crate::gl!(
                (gRfuLinkStatus.r()).sendSlotUNIFlag &= !crate::gl!(slotStatusUNI.send.bmSlot)
            );
        }
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&slotStatusUNI.send)).cast(),
                    0x1000006,
                );
            }
        }
    }
    if connTypeFlag as i32 & TYPE_UNI_RECV != 0 {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    {
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                (&raw mut (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex])).recv
                                    as *mut c_void)
                                    .cast(),
                            )
                        }
                    },
                    0x1000004,
                );
            }
        }
    }
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    0
}
pub fn rfu_setRecvBuffer(
    connType: u8,
    slotNo: u8,
    buffer: crate::global::Link<u8>,
    buffSize: u32,
) -> u16 {
    if slotNo >= RFU_CHILD_MAX {
        return ERR_SLOT_NO;
    }
    if connType as i32 & TYPE_NI as i32 != 0 {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusNI[slotNo])).recvBuffer = buffer.cast();
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusNI[slotNo])).recvBufferSize = buffSize;
    } else if connType as i32 & TYPE_UNI as i32 == 0 {
        return ERR_COMM_TYPE;
    } else {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusUNI[slotNo])).recvBuffer = buffer.cast();
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusUNI[slotNo])).recvBufferSize = buffSize;
    }
    0
}
pub fn rfu_NI_setSendData(
    bmSendSlot: u8,
    subFrameSize: u8,
    src: crate::global::Link<u8>,
    size: u32,
) -> u16 {
    rfu_STC_setSendData_org(32, bmSendSlot, subFrameSize, src, size)
}
pub fn rfu_UNI_setSendData(bmSendSlot: u8, src: crate::global::Link<u8>, size: u8) -> u16 {
    let mut subFrameSize: u8 = 0;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        subFrameSize = size + 3;
    } else {
        subFrameSize = size + 2;
    }
    rfu_STC_setSendData_org(16, bmSendSlot, subFrameSize, src, 0)
}
pub fn rfu_NI_CHILD_setSendGameName(slotNo: u8, subFrameSize: u8) -> u16 {
    rfu_STC_setSendData_org(
        64,
        shl_i32(1, slotNo as u32) as u8,
        subFrameSize,
        crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).my.serialNo)).cast(),
        26,
    )
}
fn rfu_STC_setSendData_org(
    ni_or_uni: u8,
    bmSendSlot: u8,
    subFrameSize: u8,
    src: crate::global::Link<u8>,
    dataSize: u32,
) -> u16 {
    let mut sendSlotFlag: u8 = 0;
    let mut frameSize: u8 = 0;
    let mut llFrameSize_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut slotStatus_UNI: &crate::global::Global<RfuSlotStatusUNI> = crate::global::nothing();
    let mut slotStatus_NI: &crate::global::Global<RfuSlotStatusNI> = crate::global::nothing();
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_NEUTRAL {
        return ERR_MODE_NOT_CONNECTED;
    }
    if bmSendSlot as i32 & 0xF == 0 {
        return ERR_SLOT_NO;
    }
    if (crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32
        | crate::gl!((gRfuLinkStatus.r()).linkLossSlotFlag) as i32)
        & bmSendSlot as i32
        != bmSendSlot as i32
    {
        return ERR_SLOT_NOT_CONNECTED;
    }
    if ni_or_uni as i32 & 0x10 != 0 {
        sendSlotFlag = crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag);
    } else {
        sendSlotFlag = crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag);
    }
    if sendSlotFlag as i32 & bmSendSlot as i32 != 0 {
        return ERR_SLOT_BUSY;
    }
    let mut bm_slot_id: u8 = 0;
    while bm_slot_id < RFU_CHILD_MAX && shr_i32(bmSendSlot as i32, bm_slot_id as u32) & 1 == 0 {
        bm_slot_id += 1;
    }
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        llFrameSize_p =
            crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).remainLLFrameSizeParent))
                .cast();
    } else if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_CHILD {
        llFrameSize_p = crate::global::Loan::to(crate::gl!(
            &(gRfuLinkStatus.r()).remainLLFrameSizeChild[bm_slot_id]
        ))
        .cast();
    }
    frameSize = llsf_struct[crate::gl!((gRfuLinkStatus.r()).parentChild)].frameSize;
    if !llFrameSize_p.is_null() && subFrameSize > *llFrameSize_p || subFrameSize <= frameSize {
        return ERR_SUBFRAME_SIZE;
    }
    let imeBak: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    let sending: u8 = ni_or_uni & 0x20;
    if sending != 0 || ni_or_uni == 0x40 {
        slotStatus_NI = crate::gl!(gRfuSlotStatusNI[bm_slot_id]).r();
        crate::gl!(slotStatus_NI.send.errorCode = 0);
        crate::gl!(
            slotStatus_NI.send.now_p[0] =
                crate::global::Loan::to(crate::gl!(&slotStatus_NI.send.dataType)).cast()
        );
        crate::gl!(slotStatus_NI.send.remainSize = 7);
        crate::gl!(slotStatus_NI.send.bmSlotOrg = bmSendSlot);
        crate::gl!(slotStatus_NI.send.bmSlot = bmSendSlot);
        crate::gl!(slotStatus_NI.send.payloadSize = subFrameSize as u16 - frameSize as u16);
        if sending != 0 {
            crate::gl!(slotStatus_NI.send.dataType = 0);
        } else {
            crate::gl!(slotStatus_NI.send.dataType = 1);
        }
        crate::gl!(slotStatus_NI.send.dataSize = dataSize);
        crate::gl!(slotStatus_NI.send.src = src.cast());
        crate::gl!(slotStatus_NI.send.ack = 0);
        crate::gl!(slotStatus_NI.send.phase = 0);
        for i in 0..WINDOW_COUNT {
            crate::gl!(slotStatus_NI.send.recvAckFlag[i] = 0);
            crate::gl!(slotStatus_NI.send.n[i] = 1);
        }
        for bm_slot_id in 0..RFU_CHILD_MAX {
            if shr_i32(bmSendSlot as i32, bm_slot_id as u32) & 1 != 0 {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusNI[bm_slot_id])).send.failCounter = 0;
            }
        }
        crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag |= bmSendSlot);
        if !llFrameSize_p.is_null() {
            *llFrameSize_p -= subFrameSize;
        }
        crate::gl!(slotStatus_NI.send.state = SLOT_STATE_SEND_START);
    } else if ni_or_uni as i32 & 0x10 != 0 {
        slotStatus_UNI = crate::gl!(gRfuSlotStatusUNI[bm_slot_id]).r();
        crate::gl!(slotStatus_UNI.send.bmSlot = bmSendSlot);
        crate::gl!(slotStatus_UNI.send.src = src.cast());
        crate::gl!(slotStatus_UNI.send.payloadSize = subFrameSize as u16 - frameSize as u16);
        if !llFrameSize_p.is_null() {
            *llFrameSize_p -= subFrameSize;
        }
        crate::gl!(slotStatus_UNI.send.state = SLOT_STATE_SEND_UNI);
        crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag |= bmSendSlot);
    }
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    0
}
pub fn rfu_changeSendTarget(mut connType: u8, slotStatusIndex: u8, bmNewTgtSlot: u8) -> u16 {
    let mut slotStatusNI: &crate::global::Global<RfuSlotStatusNI> = crate::global::nothing();
    let mut imeBak: u16 = 0;
    if slotStatusIndex >= RFU_CHILD_MAX {
        return ERR_SLOT_NO;
    }
    if connType == 0x20 {
        slotStatusNI = crate::gl!(gRfuSlotStatusNI[slotStatusIndex]).r();
        if crate::gl!(slotStatusNI.send.state) as i32 & SLOT_BUSY_FLAG != 0
            && crate::gl!(slotStatusNI.send.state) as i32 & SLOT_SEND_FLAG != 0
        {
            connType = bmNewTgtSlot ^ crate::gl!(slotStatusNI.send.bmSlot);
            if connType as i32 & bmNewTgtSlot as i32 == 0 {
                if connType != 0 {
                    imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
                    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
                    for i in 0..RFU_CHILD_MAX {
                        if shr_i32(connType as i32, i as u32) & 1 != 0 {
                            /* SAFETY: a pointer the game made itself, as in C. */
                            (*crate::gl!(gRfuSlotStatusNI[i])).send.failCounter = 0;
                        }
                    }
                    crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag &= !connType);
                    crate::gl!(slotStatusNI.send.bmSlot = bmNewTgtSlot);
                    if crate::gl!(slotStatusNI.send.bmSlot) == 0 {
                        rfu_STC_releaseFrame(slotStatusIndex, 0, crate::gl!(&slotStatusNI.send));
                        crate::gl!(slotStatusNI.send.state = SLOT_STATE_SEND_FAILED);
                    }
                    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
                }
            } else {
                return ERR_SLOT_TARGET;
            }
        } else {
            return ERR_SLOT_NOT_SENDING;
        }
    } else {
        if connType == 16 {
            if {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex])).send.state
            } != SLOT_STATE_SEND_UNI
            {
                return ERR_SLOT_NOT_SENDING;
            }
            let mut bmSlot: i32 = 0;
            for i in 0..RFU_CHILD_MAX {
                if i != slotStatusIndex {
                    bmSlot |= {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        (*crate::gl!(gRfuSlotStatusUNI[i])).send.bmSlot
                    } as i32;
                }
            }
            if bmNewTgtSlot as i32 & bmSlot != 0 {
                return ERR_SLOT_TARGET;
            }
            imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
            crate::global::Link::<u16>::io(67109384_).write_volatile(0);
            crate::gl!(
                (gRfuLinkStatus.r()).sendSlotUNIFlag &= {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    !(*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex]))
                        .send
                        .bmSlot
                }
            );
            crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag |= bmNewTgtSlot);
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex]))
                .send
                .bmSlot = bmNewTgtSlot;
            crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
        } else {
            return ERR_COMM_TYPE;
        }
    }
    0
}
pub fn rfu_NI_stopReceivingData(slotStatusIndex: u8) -> u16 {
    if slotStatusIndex >= RFU_CHILD_MAX {
        return ERR_SLOT_NO;
    }
    let NI_comm: &crate::global::Global<NIComm> = crate::global::cell({
        /* SAFETY: a pointer the game made itself, as in C. */
        &raw mut (*crate::gl!(gRfuSlotStatusNI[slotStatusIndex])).recv
    });
    let imeBak: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    if crate::gl!(NI_comm.state) as i32 & SLOT_BUSY_FLAG != 0 {
        if crate::gl!(NI_comm.state) == SLOT_STATE_RECV_LAST {
            crate::gl!(NI_comm.state = SLOT_STATE_RECV_SUCCESS_AND_SENDSIDE_UNKNOWN);
        } else {
            crate::gl!(NI_comm.state = SLOT_STATE_RECV_FAILED);
        }
        crate::gl!(
            (gRfuLinkStatus.r()).recvSlotNIFlag &= !(shl_i32(1, slotStatusIndex as u32) as u8)
        );
        rfu_STC_releaseFrame(slotStatusIndex, 1, NI_comm);
    }
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    0
}
pub fn rfu_UNI_changeAndReadySendData(
    slotStatusIndex: u8,
    src: crate::global::Link<u8>,
    size: u8,
) -> u16 {
    let mut frame_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut frameEnd: u8 = 0;
    if slotStatusIndex >= RFU_CHILD_MAX {
        return ERR_SLOT_NO;
    }
    let UNI_send: &crate::global::Global<UNISend> = crate::global::cell({
        /* SAFETY: a pointer the game made itself, as in C. */
        &raw mut (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex])).send
    });
    if crate::gl!(UNI_send.state) != SLOT_STATE_SEND_UNI {
        return ERR_SLOT_NOT_SENDING;
    }
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        frame_p =
            crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).remainLLFrameSizeParent))
                .cast();
        frameEnd = crate::gl!((gRfuLinkStatus.r()).remainLLFrameSizeParent)
            + crate::gl!(UNI_send.payloadSize) as u8;
    } else {
        frame_p = crate::global::Loan::to(crate::gl!(
            &(gRfuLinkStatus.r()).remainLLFrameSizeChild[slotStatusIndex]
        ))
        .cast();
        frameEnd = crate::gl!((gRfuLinkStatus.r()).remainLLFrameSizeChild[slotStatusIndex])
            + crate::gl!(UNI_send.payloadSize) as u8;
    }
    if frameEnd < size {
        return ERR_SUBFRAME_SIZE;
    }
    let imeBak: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::gl!(UNI_send.src = src.cast());
    *frame_p = frameEnd - size;
    crate::gl!(UNI_send.payloadSize = size as u16);
    crate::gl!(UNI_send.dataReadyFlag = 1);
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    0
}
pub fn rfu_UNI_readySendData(slotStatusIndex: u8) {
    if slotStatusIndex < RFU_CHILD_MAX && {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex])).send.state
    } == SLOT_STATE_SEND_UNI
    {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex]))
            .send
            .dataReadyFlag = 1;
    }
}
pub fn rfu_UNI_clearRecvNewDataFlag(slotStatusIndex: u8) {
    if slotStatusIndex < RFU_CHILD_MAX {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusUNI[slotStatusIndex]))
            .recv
            .newDataFlag = 0;
    }
}
pub fn rfu_REQ_sendData(clockChangeFlag: u8) {
    if crate::gl!((gRfuLinkStatus.r()).parentChild) != MODE_NEUTRAL {
        if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT
            && crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag) as i32
                | crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag) as i32
                | crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag) as i32
                == 0
        {
            if crate::gl!((gRfuStatic.r()).commExistFlag) != 0 {
                crate::gl!((gRfuStatic.r()).emberCount = 16);
                crate::gl!((gRfuStatic.r()).nullFrameCount = 0);
            }
            if crate::gl!((gRfuStatic.r()).emberCount) != 0 {
                crate::gl!((gRfuStatic.r()).emberCount -= 1);
            } else {
                crate::gl!((gRfuStatic.r()).nullFrameCount += 1);
            }
            if crate::gl!((gRfuStatic.r()).emberCount) != 0
                || crate::gl!((gRfuStatic.r()).nullFrameCount) as i32 & 0xF == 0
            {
                crate::gl!((gRfuFixed.r()).LLFBuffer[0] = 1);
                crate::gl!((gRfuFixed.r()).LLFBuffer[4] = 0xFF);
                STWI_set_Callback_M(Some(rfu_CB_sendData3));
                if clockChangeFlag == 0 {
                    STWI_send_DataTxREQ(
                        crate::global::Loan::to(crate::gl!(&(gRfuFixed.r()).LLFBuffer[0])).cast(),
                        1,
                    );
                } else {
                    STWI_send_DataTxAndChangeREQ(
                        crate::global::Loan::to(crate::gl!(&(gRfuFixed.r()).LLFBuffer[0])).cast(),
                        1,
                    );
                }
                return;
            }
        } else {
            if crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).read_volatile() == 0 {
                rfu_constructSendLLFrame();
            }
            if crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).read_volatile() != 0 {
                STWI_set_Callback_M(Some(rfu_CB_sendData));
                if clockChangeFlag != 0 {
                    STWI_send_DataTxAndChangeREQ(
                        crate::global::Loan::to(crate::gl!(&(gRfuFixed.r()).LLFBuffer[0])).cast(),
                        crate::gl!((gRfuStatic.r()).totalPacketSize) as u8 + 4,
                    );
                    return;
                }
                STWI_send_DataTxREQ(
                    crate::global::Loan::to(crate::gl!(&(gRfuFixed.r()).LLFBuffer[0])).cast(),
                    crate::gl!((gRfuStatic.r()).totalPacketSize) as u8 + 4,
                );
            }
        }
        if clockChangeFlag != 0 {
            if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
                if crate::gl!((gSTWIStatus.r()).callbackS).is_some() {
                    crate::gl!((gSTWIStatus.r()).callbackS).unwrap_or_else(|| crate::c::missing())(
                        39,
                    );
                }
            } else {
                STWI_set_Callback_M(Some(rfu_CB_sendData2));
                STWI_send_MS_ChangeREQ();
            }
        }
    }
}
pub(crate) fn rfu_CB_sendData(reqCommand: u8, reqResult: u16) {
    let mut NI_comm: &crate::global::Global<NIComm> = crate::global::nothing();
    if reqResult == 0 {
        for i in 0..RFU_CHILD_MAX {
            if {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusUNI[i])).send.dataReadyFlag
            } != 0
            {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusUNI[i])).send.dataReadyFlag = 0;
            }
            NI_comm = crate::global::cell({
                /* SAFETY: a pointer the game made itself, as in C. */
                &raw mut (*crate::gl!(gRfuSlotStatusNI[i])).send
            });
            if crate::gl!(NI_comm.state) == SLOT_STATE_SEND_NULL {
                rfu_STC_releaseFrame(i, 0, NI_comm);
                crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag &= !crate::gl!(NI_comm.bmSlot));
                if crate::gl!(NI_comm.dataType) == 1 {
                    crate::gl!((gRfuLinkStatus.r()).getNameFlag |= shl_i32(1, i as u32) as u8);
                }
                crate::gl!(NI_comm.state = SLOT_STATE_SEND_SUCCESS);
            }
        }
    }
    crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).write_volatile(0);
    rfu_STC_REQ_callback(ID_DATA_TX_REQ, reqResult);
}
pub(crate) fn rfu_CB_sendData2(reqCommand: u8, reqResult: u16) {
    rfu_STC_REQ_callback(ID_DATA_TX_REQ, reqResult);
}
pub(crate) fn rfu_CB_sendData3(reqCommand: u8, reqResult: u16) {
    if reqResult != 0 {
        rfu_STC_REQ_callback(ID_DATA_TX_REQ, reqResult);
    } else if reqCommand == ID_CLOCK_SLAVE_MS_CHANGE_ERROR_BY_DMA_REQ {
        rfu_STC_REQ_callback(ID_CLOCK_SLAVE_MS_CHANGE_ERROR_BY_DMA_REQ, 0);
    }
}
fn rfu_constructSendLLFrame() {
    let mut pakcketSize: u32 = 0;
    let mut currSize: u32 = 0;
    let mut llf_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) != MODE_NEUTRAL
        && crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag) as i32
            | crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag) as i32
            | crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag) as i32
            != 0
    {
        crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).write_volatile(0);
        pakcketSize = 0;
        llf_p = crate::global::Loan::to(crate::gl!(&(gRfuFixed.r()).LLFBuffer[1])).cast();
        for i in 0..RFU_CHILD_MAX {
            currSize = 0;
            if {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusNI[i])).send.state
            } as i32
                & SLOT_BUSY_FLAG
                != 0
            {
                currSize = unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    rfu_STC_NI_constructLLSF(
                        i,
                        (&raw mut llf_p).cast(),
                        crate::global::cell(&raw mut (*crate::gl!(gRfuSlotStatusNI[i])).send),
                    )
                } as u32;
            }
            if {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusNI[i])).recv.state
            } as i32
                & SLOT_BUSY_FLAG
                != 0
            {
                currSize += unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    rfu_STC_NI_constructLLSF(
                        i,
                        (&raw mut llf_p).cast(),
                        crate::global::cell(&raw mut (*crate::gl!(gRfuSlotStatusNI[i])).recv),
                    )
                } as u32;
            }
            if {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusUNI[i])).send.state
            } == SLOT_STATE_SEND_UNI
            {
                currSize += unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    rfu_STC_UNI_constructLLSF(i, (&raw mut llf_p).cast())
                } as u32;
            }
            if currSize != 0 {
                if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
                    pakcketSize += currSize;
                } else {
                    pakcketSize |= shl_u32(currSize, 5 * i as u32 + 8);
                }
            }
        }
        if pakcketSize != 0 {
            while llf_p.addr() as u32 & 3 != 0 {
                *({
                    let t1 = llf_p;
                    llf_p = llf_p.at(1);
                    t1
                }) = 0;
            }
            crate::gl!((gRfuFixed.r()).LLFBuffer[0] = pakcketSize);
            if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_CHILD {
                let maxSize: crate::global::Loan<'_, u8> = llf_p.at(-108);
                pakcketSize = maxSize.addr().wrapping_sub(unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    (gRfuFixed.as_ptr() as *mut *mut u8).read_volatile()
                } as usize) as i32 as u32;
            }
        }
        crate::gl!((gRfuStatic.r()).totalPacketSize = pakcketSize);
    }
}
unsafe fn rfu_STC_NI_constructLLSF(
    bm_slot_id: u8,
    dest_pp: *mut *mut u8,
    NI_comm: &crate::global::Global<NIComm>,
) -> u16 {
    let mut size: u16 = 0;
    let llsf: &crate::global::Global<LLSFStruct> = crate::global::cell(
        (&raw const llsf_struct[crate::gl!((gRfuLinkStatus.r()).parentChild)]).cast_mut(),
    );
    if crate::gl!(NI_comm.state) == SLOT_STATE_SENDING {
        while crate::gl!(NI_comm.now_p[crate::gl!(NI_comm.phase)]) >= {
            crate::gl!(NI_comm.src).at(crate::gl!(NI_comm.dataSize))
        } {
            crate::gl!(NI_comm.phase += 1);
            if crate::gl!(NI_comm.phase) == 4 {
                crate::gl!(NI_comm.phase = 0);
            }
        }
    }
    if crate::gl!(NI_comm.state) as i32 & SLOT_RECV_FLAG != 0 {
        size = 0;
    } else if crate::gl!(NI_comm.state) == SLOT_STATE_SENDING {
        if crate::gl!(NI_comm.now_p[crate::gl!(NI_comm.phase)]).at(crate::gl!(NI_comm.payloadSize))
            > { crate::gl!(NI_comm.src).at(crate::gl!(NI_comm.dataSize)) }
        {
            size = (crate::gl!(NI_comm.src)
                .at(crate::gl!(NI_comm.dataSize))
                .addr())
            .wrapping_sub(crate::gl!(NI_comm.now_p[crate::gl!(NI_comm.phase)]).addr())
                as i32 as u16;
        } else {
            size = crate::gl!(NI_comm.payloadSize);
        }
    } else {
        if crate::gl!(NI_comm.remainSize) >= crate::gl!(NI_comm.payloadSize) as u32 {
            size = crate::gl!(NI_comm.payloadSize);
        } else {
            size = crate::gl!(NI_comm.remainSize) as u16;
        }
    }
    let mut frame: u32 = shl_i32(
        crate::gl!(NI_comm.state) as i32 & 0xF,
        crate::gl!(llsf.slotStateShift) as u32,
    ) as u32
        | shl_i32(
            crate::gl!(NI_comm.ack) as i32,
            crate::gl!(llsf.ackShift) as u32,
        ) as u32
        | shl_i32(
            crate::gl!(NI_comm.phase) as i32,
            crate::gl!(llsf.phaseShift) as u32,
        ) as u32
        | shl_i32(
            crate::gl!(NI_comm.n[crate::gl!(NI_comm.phase)]) as i32,
            crate::gl!(llsf.nShift) as u32,
        ) as u32
        | size as u32;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        frame |= (crate::gl!(NI_comm.bmSlot) as u32) << 18;
    }
    let mut frame8_p: crate::global::Loan<'_, u8> = crate::global::Loan::of(&mut frame).cast();
    for i in 0..crate::gl!(llsf.frameSize) {
        *({
            let t1 = *dest_pp;
            *dest_pp = (*dest_pp).at(1);
            t1
        }) = *({
            let t3 = frame8_p;
            frame8_p = frame8_p.at(1);
            t3
        });
    }
    if size != 0 {
        let mut src: crate::global::Loan<'_, u8> =
            crate::gl!(NI_comm.now_p[crate::gl!(NI_comm.phase)]).cast();
        crate::gl!((gRfuFixed.r()).fastCopyPtr).unwrap_or_else(|| crate::c::missing())(
            (&raw mut src).cast(),
            dest_pp,
            size as i32,
        );
    }
    if crate::gl!(NI_comm.state) == SLOT_STATE_SENDING {
        crate::gl!(NI_comm.phase += 1);
        if crate::gl!(NI_comm.phase) == 4 {
            crate::gl!(NI_comm.phase = 0);
        }
    }
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).write_volatile(1);
    } else {
        crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).write_volatile(
            crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).read_volatile()
                | shl_i32(1, bm_slot_id as u32) as u8,
        );
    }
    size + crate::gl!(llsf.frameSize) as u16
}
unsafe fn rfu_STC_UNI_constructLLSF(bm_slot_id: u8, dest_p: *mut *mut u8) -> u16 {
    let UNI_send: &crate::global::Global<UNISend> =
        crate::global::cell(&raw mut (*crate::gl!(gRfuSlotStatusUNI[bm_slot_id])).send);
    if crate::gl!(UNI_send.dataReadyFlag) == 0 || crate::gl!(UNI_send.bmSlot) == 0 {
        return 0;
    }
    let llsf: &crate::global::Global<LLSFStruct> = crate::global::cell(
        (&raw const llsf_struct[crate::gl!((gRfuLinkStatus.r()).parentChild)]).cast_mut(),
    );
    let mut frame: u32 = shl_i32(
        crate::gl!(UNI_send.state) as i32 & 0xF,
        crate::gl!(llsf.slotStateShift) as u32,
    ) as u32
        | crate::gl!(UNI_send.payloadSize) as u32;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        frame |= (crate::gl!(UNI_send.bmSlot) as u32) << 18;
    }
    let mut frame8_p: crate::global::Loan<'_, u8> = crate::global::Loan::of(&mut frame).cast();
    for i in 0..crate::gl!(llsf.frameSize) {
        *({
            let t1 = *dest_p;
            *dest_p = (*dest_p).at(1);
            t1
        }) = *({
            let t3 = frame8_p;
            frame8_p = frame8_p.at(1);
            t3
        });
    }
    let mut src_p: crate::global::Loan<'_, u8> = crate::gl!(UNI_send.src).cast();
    crate::gl!((gRfuFixed.r()).fastCopyPtr).unwrap_or_else(|| crate::c::missing())(
        (&raw mut src_p).cast(),
        dest_p,
        crate::gl!(UNI_send.payloadSize) as i32,
    );
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).write_volatile(16);
    } else {
        crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).write_volatile(
            crate::gl!(&(gRfuLinkStatus.r()).LLFReadyFlag).read_volatile()
                | shl_i32(16, bm_slot_id as u32) as u8,
        );
    }
    crate::gl!(llsf.frameSize) as u16 + crate::gl!(UNI_send.payloadSize)
}
pub fn rfu_REQ_recvData() {
    if crate::gl!((gRfuLinkStatus.r()).parentChild) != MODE_NEUTRAL {
        crate::gl!(
            (gRfuStatic.r()).commExistFlag = crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag)
                | crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag)
                | crate::gl!((gRfuLinkStatus.r()).sendSlotUNIFlag)
        );
        crate::gl!((gRfuStatic.r()).recvErrorFlag = 0);
        STWI_set_Callback_M(Some(rfu_CB_recvData));
        STWI_send_DataRxREQ();
    }
}
pub(crate) fn rfu_CB_recvData(reqCommand: u8, mut reqResult: u16) {
    let mut slotStatusNI: &crate::global::Global<RfuSlotStatusNI> = crate::global::nothing();
    let mut NI_comm: &crate::global::Global<NIComm> = crate::global::nothing();
    if reqResult == 0
        && crate::gl!(
            (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
                .rxPacketAlloc
                .rfuPacket8
                .data[1]
        ) != 0
    {
        crate::gl!((gRfuStatic.r()).NIEndRecvFlag = 0);
        if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
            rfu_STC_PARENT_analyzeRecvPacket();
        } else {
            rfu_STC_CHILD_analyzeRecvPacket();
        }
        for i in 0..RFU_CHILD_MAX {
            slotStatusNI = crate::gl!(gRfuSlotStatusNI[i]).r();
            if crate::gl!(slotStatusNI.recv.state) == SLOT_STATE_RECV_LAST
                && shr_i32(crate::gl!((gRfuStatic.r()).NIEndRecvFlag) as i32, i as u32) & 1 == 0
            {
                NI_comm = crate::gl!(&slotStatusNI.recv);
                if crate::gl!(NI_comm.dataType) == 1 {
                    crate::gl!((gRfuLinkStatus.r()).getNameFlag |= shl_i32(1, i as u32) as u8);
                }
                rfu_STC_releaseFrame(i, 1, NI_comm);
                crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag &= !crate::gl!(NI_comm.bmSlot));
                crate::gl!(slotStatusNI.recv.state = SLOT_STATE_RECV_SUCCESS);
            }
        }
        if crate::gl!((gRfuStatic.r()).recvErrorFlag) != 0 {
            reqResult = crate::gl!((gRfuStatic.r()).recvErrorFlag) as u16 | ERR_DATA_RECV;
        }
    }
    rfu_STC_REQ_callback(reqCommand, reqResult);
}
fn rfu_STC_PARENT_analyzeRecvPacket() {
    let mut frame_counts: CArray<u8, 4> = zeroed();
    let mut frames32: u32 = crate::gl!(
        (crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket32
            .data[0]
    ) >> 8;
    let mut bm_slot_id: u8 = 0;
    while bm_slot_id < RFU_CHILD_MAX {
        frame_counts[bm_slot_id] = frames32 as u8 & 0x1F;
        frames32 >>= 5;
        if frame_counts[bm_slot_id] == 0 {
            crate::gl!((gRfuStatic.r()).NIEndRecvFlag |= shl_i32(1, bm_slot_id as u32) as u8);
        }
        bm_slot_id += 1;
    }
    let mut packet_p: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[8]
    ))
    .cast();
    for bm_slot_id in 0..RFU_CHILD_MAX {
        if frame_counts[bm_slot_id] != 0 {
            let mut frames_p: crate::global::Loan<'_, u8> =
                crate::global::Loan::items(&mut frame_counts).at(bm_slot_id);
            loop {
                let analyzed_frames: u8 =
                    rfu_STC_analyzeLLSF(bm_slot_id, packet_p, *frames_p as u16) as u8;
                packet_p = packet_p.at(analyzed_frames);
                *frames_p -= analyzed_frames;
                if !(*frames_p as i32 & 0x80 == 0 && *frames_p != 0) {
                    break;
                }
            }
        }
    }
}
fn rfu_STC_CHILD_analyzeRecvPacket() {
    let mut analyzed_frames: u16 = 0;
    let mut frames_remaining: u16 = *crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[4]
    ))
    .cast::<u16>()
        & 0x7F;
    let mut packet_p: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gRfuFixed.r()).STWIBuffer).r())
            .rxPacketAlloc
            .rfuPacket8
            .data[8]
    ))
    .cast();
    if frames_remaining == 0 {
        crate::gl!((gRfuStatic.r()).NIEndRecvFlag = 15);
    }
    loop {
        if frames_remaining == 0 {
            break;
        }
        analyzed_frames = rfu_STC_analyzeLLSF(0, packet_p, frames_remaining);
        packet_p = packet_p.at(analyzed_frames);
        frames_remaining -= analyzed_frames;
        if frames_remaining as i32 & 0x8000 != 0 {
            break;
        }
    }
}
fn rfu_STC_analyzeLLSF(slot_id: u8, mut src: crate::global::Loan<'_, u8>, last_frame: u16) -> u16 {
    let mut llsf_NI: RfuLocalStruct = zeroed();
    let llsf_p: &crate::global::Global<LLSFStruct> = crate::global::cell(
        (&raw const llsf_struct
            [!(crate::gl!((gRfuLinkStatus.r()).parentChild) as i32) & MODE_PARENT as i32])
            .cast_mut(),
    );
    if last_frame < crate::gl!(llsf_p.frameSize) as u16 {
        return last_frame;
    }
    let mut frames: u32 = 0;
    let mut i: u8 = 0;
    while i < crate::gl!(llsf_p.frameSize) {
        frames |= shl_i32(
            *({
                let t2 = src;
                src = src.at(1);
                t2
            }) as i32,
            8 * i as u32,
        ) as u32;
        i += 1;
    }
    llsf_NI.recvFirst = shr_u32(frames, crate::gl!(llsf_p.recvFirstShift) as u32) as u8
        & crate::gl!(llsf_p.recvFirstMask);
    llsf_NI.connSlotFlag = shr_u32(frames, crate::gl!(llsf_p.connSlotFlagShift) as u32) as u8
        & crate::gl!(llsf_p.connSlotFlagMask);
    llsf_NI.slotState = shr_u32(frames, crate::gl!(llsf_p.slotStateShift) as u32) as u8
        & crate::gl!(llsf_p.slotStateMask);
    llsf_NI.ack =
        shr_u32(frames, crate::gl!(llsf_p.ackShift) as u32) as u8 & crate::gl!(llsf_p.ackMask);
    llsf_NI.phase =
        shr_u32(frames, crate::gl!(llsf_p.phaseShift) as u32) as u8 & crate::gl!(llsf_p.phaseMask);
    llsf_NI.n = shr_u32(frames, crate::gl!(llsf_p.nShift) as u32) as u8 & crate::gl!(llsf_p.nMask);
    llsf_NI.frame = frames as u16 & crate::gl!(llsf_p.framesMask) & frames as u16;
    let retVal: u16 = llsf_NI.frame + crate::gl!(llsf_p.frameSize) as u16;
    if llsf_NI.recvFirst == 0 {
        if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
            if shr_i32(
                crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32,
                slot_id as u32,
            ) & 1
                != 0
            {
                if llsf_NI.slotState == LCOM_UNI {
                    rfu_STC_UNI_receive(slot_id, crate::global::lend(&mut llsf_NI), src);
                } else if llsf_NI.ack == 0 {
                    rfu_STC_NI_receive_Receiver(slot_id, crate::global::lend(&mut llsf_NI), src);
                } else {
                    i = 0;
                    while i < RFU_CHILD_MAX {
                        if shr_i32(
                            {
                                /* SAFETY: a pointer the game made itself, as in C. */
                                (*crate::gl!(gRfuSlotStatusNI[i])).send.bmSlot
                            } as i32,
                            slot_id as u32,
                        ) & 1
                            != 0
                            && shr_i32(
                                crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag) as i32,
                                slot_id as u32,
                            ) & 1
                                != 0
                        {
                            break;
                        }
                        i += 1;
                    }
                    if i < RFU_CHILD_MAX {
                        rfu_STC_NI_receive_Sender(
                            i,
                            slot_id,
                            crate::global::lend(&mut llsf_NI),
                            src,
                        );
                    }
                }
            }
        } else {
            let conSlots: i32 =
                crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as i32 & llsf_NI.connSlotFlag as i32;
            if conSlots != 0 {
                for i in 0..RFU_CHILD_MAX {
                    if shr_i32(conSlots, i as u32) & 1 != 0 {
                        if llsf_NI.slotState == LCOM_UNI {
                            rfu_STC_UNI_receive(i, crate::global::lend(&mut llsf_NI), src);
                        } else if llsf_NI.ack == 0 {
                            rfu_STC_NI_receive_Receiver(i, crate::global::lend(&mut llsf_NI), src);
                        } else if shr_i32(
                            crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag) as i32,
                            i as u32,
                        ) & 1
                            != 0
                        {
                            rfu_STC_NI_receive_Sender(i, i, crate::global::lend(&mut llsf_NI), src);
                        }
                    }
                }
            }
        }
    }
    retVal
}
fn rfu_STC_UNI_receive(
    bm_slot_id: u8,
    llsf_NI: &crate::global::Global<RfuLocalStruct>,
    mut src: crate::global::Loan<'_, u8>,
) {
    let mut dest: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut size: u32 = 0;
    let slotStatusUNI: &crate::global::Global<RfuSlotStatusUNI> =
        crate::gl!(gRfuSlotStatusUNI[bm_slot_id]).r();
    let UNI_recv: &crate::global::Global<UNIRecv> = crate::gl!(&slotStatusUNI.recv);
    crate::gl!(UNI_recv.errorCode = 0);
    'force_tail_merge: {
        if {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!(gRfuSlotStatusUNI[bm_slot_id])).recvBufferSize
        } < crate::gl!(llsf_NI.frame) as u32
        {
            crate::gl!(slotStatusUNI.recv.state = SLOT_STATE_RECV_IGNORE);
            crate::gl!(UNI_recv.errorCode = ERR_RECV_BUFF_OVER);
        } else {
            if crate::gl!(UNI_recv.dataBlockFlag) != 0 {
                if crate::gl!(UNI_recv.newDataFlag) != 0 {
                    crate::gl!(UNI_recv.errorCode = ERR_RECV_UNK);
                    break 'force_tail_merge;
                }
            } else {
                if crate::gl!(UNI_recv.newDataFlag) != 0 {
                    crate::gl!(UNI_recv.errorCode = ERR_RECV_DATA_OVERWRITED);
                }
            }
            crate::gl!(UNI_recv.state = SLOT_STATE_RECEIVING);
            size = ({
                crate::gl!(UNI_recv.dataSize = crate::gl!(llsf_NI.frame));
                crate::gl!(UNI_recv.dataSize)
            }) as u32;
            dest = {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusUNI[bm_slot_id]))
                    .recvBuffer
                    .cast()
            };
            crate::gl!((gRfuFixed.r()).fastCopyPtr).unwrap_or_else(|| crate::c::missing())(
                (&raw mut src).cast(),
                (&raw mut dest).cast(),
                size as i32,
            );
            crate::gl!(UNI_recv.newDataFlag = 1);
            crate::gl!(UNI_recv.state = 0);
        }
    }
    if crate::gl!(UNI_recv.errorCode) != 0 {
        crate::gl!((gRfuStatic.r()).recvErrorFlag |= shl_i32(16, bm_slot_id as u32) as u8);
    }
}
fn rfu_STC_NI_receive_Sender(
    NI_slot: u8,
    bm_flag: u8,
    llsf_NI: &crate::global::Global<RfuLocalStruct>,
    data_p: crate::global::Loan<'_, u8>,
) {
    let NI_comm: &crate::global::Global<NIComm> = crate::global::cell({
        /* SAFETY: a pointer the game made itself, as in C. */
        &raw mut (*crate::gl!(gRfuSlotStatusNI[NI_slot])).send
    });
    let state: u16 = crate::gl!(NI_comm.state);
    let n: u8 = crate::gl!(NI_comm.n[crate::gl!(llsf_NI.phase)]);
    let mut imeBak: u16 = 0;
    if (crate::gl!(llsf_NI.slotState) == LCOM_NI && state == SLOT_STATE_SENDING
        || crate::gl!(llsf_NI.slotState) == LCOM_NI_START && state == SLOT_STATE_SEND_START
        || crate::gl!(llsf_NI.slotState) == LCOM_NI_END && state == SLOT_STATE_SEND_LAST)
        && crate::gl!(NI_comm.n[crate::gl!(llsf_NI.phase)]) == crate::gl!(llsf_NI.n)
    {
        crate::gl!(
            NI_comm.recvAckFlag[crate::gl!(llsf_NI.phase)] |= shl_i32(1, bm_flag as u32) as u8
        );
    }
    if crate::gl!(NI_comm.recvAckFlag[crate::gl!(llsf_NI.phase)]) as i32
        & crate::gl!(NI_comm.bmSlot) as i32
        == crate::gl!(NI_comm.bmSlot) as i32
    {
        crate::gl!(
            NI_comm.n[crate::gl!(llsf_NI.phase)] =
                (crate::gl!(NI_comm.n[crate::gl!(llsf_NI.phase)]) + 1) & 3
        );
        crate::gl!(NI_comm.recvAckFlag[crate::gl!(llsf_NI.phase)] = 0);
        if crate::gl!(NI_comm.state) as i32 + 32735 <= 1 {
            if crate::gl!(NI_comm.state) == SLOT_STATE_SEND_START {
                crate::gl!(
                    NI_comm.now_p[crate::gl!(llsf_NI.phase)] =
                        crate::gl!(NI_comm.now_p[crate::gl!(llsf_NI.phase)])
                            .at(crate::gl!(NI_comm.payloadSize))
                );
            } else {
                crate::gl!(
                    NI_comm.now_p[crate::gl!(llsf_NI.phase)] = crate::gl!(
                        NI_comm.now_p[crate::gl!(llsf_NI.phase)]
                    )
                    .at((crate::gl!(NI_comm.payloadSize) as i32) << 2)
                );
            }
            crate::gl!(NI_comm.remainSize -= crate::gl!(NI_comm.payloadSize) as u32);
            match crate::gl!(NI_comm.remainSize) {
                1..=0x7fffffff => {}
                _ => {
                    crate::gl!(NI_comm.phase = 0);
                    if crate::gl!(NI_comm.state) == SLOT_STATE_SEND_START {
                        for i in 0..WINDOW_COUNT {
                            crate::gl!(NI_comm.n[i] = 1);
                            crate::gl!(
                                NI_comm.now_p[i] = {
                                    (crate::gl!(NI_comm.src)
                                        .at(crate::gl!(NI_comm.payloadSize) as i32 * i as i32))
                                    .cast()
                                }
                            );
                        }
                        crate::gl!(NI_comm.remainSize = crate::gl!(NI_comm.dataSize));
                        crate::gl!(NI_comm.state = SLOT_STATE_SENDING);
                    } else {
                        crate::gl!(NI_comm.n[0] = 0);
                        crate::gl!(NI_comm.remainSize = 0);
                        crate::gl!(NI_comm.state = SLOT_STATE_SEND_LAST);
                    }
                }
            }
        } else if crate::gl!(NI_comm.state) == SLOT_STATE_SEND_LAST {
            crate::gl!(NI_comm.state = SLOT_STATE_SEND_NULL);
        }
    }
    if crate::gl!(NI_comm.state) != state
        || crate::gl!(NI_comm.n[crate::gl!(llsf_NI.phase)]) != n
        || shr_i32(
            crate::gl!(NI_comm.recvAckFlag[crate::gl!(llsf_NI.phase)]) as i32,
            bm_flag as u32,
        ) & 1
            != 0
    {
        imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        crate::gl!((gRfuStatic.r()).recvRenewalFlag |= shl_i32(16, bm_flag as u32) as u8);
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!(gRfuSlotStatusNI[bm_flag])).send.failCounter = 0;
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    }
}
fn rfu_STC_NI_receive_Receiver(
    bm_slot_id: u8,
    llsf_NI: &crate::global::Global<RfuLocalStruct>,
    mut data_p: crate::global::Loan<'_, u8>,
) {
    let mut imeBak: u16 = 0;
    let mut state_check: u32 = 0;
    let slotStatus_NI: &crate::global::Global<RfuSlotStatusNI> =
        crate::gl!(gRfuSlotStatusNI[bm_slot_id]).r();
    let recvSlot: &crate::global::Global<NIComm> = crate::gl!(&slotStatus_NI.recv);
    let state: u16 = crate::gl!(slotStatus_NI.recv.state);
    let n: u8 = crate::gl!(slotStatus_NI.recv.n[crate::gl!(llsf_NI.phase)]);
    if crate::gl!(llsf_NI.slotState) == LCOM_NI_END {
        crate::gl!((gRfuStatic.r()).NIEndRecvFlag |= shl_i32(1, bm_slot_id as u32) as u8);
        if crate::gl!(slotStatus_NI.recv.state) == SLOT_STATE_RECEIVING {
            crate::gl!(slotStatus_NI.recv.phase = 0);
            crate::gl!(slotStatus_NI.recv.n[0] = 0);
            crate::gl!(slotStatus_NI.recv.state = SLOT_STATE_RECV_LAST);
        }
    } else if crate::gl!(llsf_NI.slotState) == LCOM_NI {
        if state == SLOT_STATE_RECV_START && crate::gl!(recvSlot.remainSize) == 0 {
            rfu_STC_NI_initSlot_asRecvDataEntity(bm_slot_id, recvSlot);
        }
        if crate::gl!(recvSlot.state) == SLOT_STATE_RECEIVING {
            state_check = 1;
        }
    } else if crate::gl!(llsf_NI.slotState) == LCOM_NI_START {
        if state == SLOT_STATE_RECV_START {
            state_check = 1;
        } else {
            rfu_STC_NI_initSlot_asRecvControllData(bm_slot_id, recvSlot);
            if crate::gl!(slotStatus_NI.recv.state) != SLOT_STATE_RECV_START {
                return;
            }
            state_check = 1;
        }
    }
    if state_check != 0
        && crate::gl!(llsf_NI.n) as i32
            == (crate::gl!(recvSlot.n[crate::gl!(llsf_NI.phase)]) as i32 + 1) & 3
    {
        crate::gl!((gRfuFixed.r()).fastCopyPtr).unwrap_or_else(|| crate::c::missing())(
            (&raw mut data_p).cast(),
            crate::gl!(&raw recvSlot.now_p[crate::gl!(llsf_NI.phase)]).cast(),
            crate::gl!(llsf_NI.frame) as i32,
        );
        if crate::gl!(recvSlot.state) == SLOT_STATE_RECEIVING {
            crate::gl!(
                recvSlot.now_p[crate::gl!(llsf_NI.phase)] =
                    crate::gl!(recvSlot.now_p[crate::gl!(llsf_NI.phase)])
                        .at(3 * crate::gl!(recvSlot.payloadSize) as i32)
            );
        }
        crate::gl!(recvSlot.remainSize -= crate::gl!(llsf_NI.frame) as u32);
        crate::gl!(recvSlot.n[crate::gl!(llsf_NI.phase)] = crate::gl!(llsf_NI.n));
    }
    if crate::gl!(recvSlot.errorCode) == 0 {
        crate::gl!(recvSlot.phase = crate::gl!(llsf_NI.phase));
        if crate::gl!(recvSlot.state) != state
            || crate::gl!(recvSlot.n[crate::gl!(llsf_NI.phase)]) != n
            || crate::gl!(recvSlot.n[crate::gl!(llsf_NI.phase)]) == crate::gl!(llsf_NI.n)
        {
            imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
            crate::global::Link::<u16>::io(67109384_).write_volatile(0);
            crate::gl!((gRfuStatic.r()).recvRenewalFlag |= shl_i32(1, bm_slot_id as u32) as u8);
            crate::gl!(recvSlot.failCounter = 0);
            crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
        }
    }
}
fn rfu_STC_NI_initSlot_asRecvControllData(bm_slot_id: u8, NI_comm: crate::global::Ref<NIComm>) {
    let mut llFrameSize_p: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut llFrameSize: u32 = 0;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        llFrameSize = 3;
        llFrameSize_p =
            crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).remainLLFrameSizeParent))
                .cast();
    } else {
        llFrameSize = 2;
        llFrameSize_p = crate::global::Loan::to(crate::gl!(
            &(gRfuLinkStatus.r()).remainLLFrameSizeChild[bm_slot_id]
        ))
        .cast();
    }
    let bm_slot_flag: u8 = shl_i32(1, bm_slot_id as u32) as u8;
    if crate::gl!(NI_comm.state) == 0 {
        if (*llFrameSize_p as u32) < llFrameSize {
            crate::gl!(NI_comm.state = SLOT_STATE_RECV_IGNORE);
            crate::gl!(NI_comm.errorCode = ERR_RECV_REPLY_SUBFRAME_SIZE);
            crate::gl!((gRfuStatic.r()).recvErrorFlag |= bm_slot_flag);
        } else {
            crate::gl!(NI_comm.errorCode = 0);
            *llFrameSize_p -= llFrameSize as u8;
            crate::gl!(
                NI_comm.now_p[0] = crate::global::Loan::to(crate::gl!(&NI_comm.dataType)).cast()
            );
            crate::gl!(NI_comm.remainSize = 7);
            crate::gl!(NI_comm.ack = 1);
            crate::gl!(NI_comm.payloadSize = 0);
            crate::gl!(NI_comm.bmSlot = bm_slot_flag);
            crate::gl!(NI_comm.state = SLOT_STATE_RECV_START);
            crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag |= bm_slot_flag);
        }
    }
}
fn rfu_STC_NI_initSlot_asRecvDataEntity(bm_slot_id: u8, NI_comm: &crate::global::Global<NIComm>) {
    let mut bm_slot_flag: u8 = 0;
    if crate::gl!(NI_comm.dataType) == 1 {
        crate::gl!(
            NI_comm.now_p[0] = crate::global::Loan::to(crate::gl!(
                &(gRfuLinkStatus.r()).partner[bm_slot_id].serialNo
            ))
            .cast()
        );
    } else {
        if crate::gl!(NI_comm.dataSize) > {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!(gRfuSlotStatusNI[bm_slot_id])).recvBufferSize
        } {
            bm_slot_flag = shl_i32(1, bm_slot_id as u32) as u8;
            crate::gl!((gRfuStatic.r()).recvErrorFlag |= bm_slot_flag);
            crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag &= !bm_slot_flag);
            crate::gl!(NI_comm.errorCode = ERR_RECV_BUFF_OVER);
            crate::gl!(NI_comm.state = SLOT_STATE_RECV_FAILED);
            rfu_STC_releaseFrame(bm_slot_id, 1, NI_comm);
            return;
        }
        crate::gl!(
            NI_comm.now_p[0] = {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusNI[bm_slot_id]))
                    .recvBuffer
                    .cast()
            }
        );
    }
    for win_id in 0..WINDOW_COUNT {
        crate::gl!(NI_comm.n[win_id] = 0);
        crate::gl!(
            NI_comm.now_p[win_id] = crate::gl!(NI_comm.now_p[0])
                .at(crate::gl!(NI_comm.payloadSize) as i32 * win_id as i32)
        );
    }
    crate::gl!(NI_comm.remainSize = crate::gl!(NI_comm.dataSize));
    crate::gl!(NI_comm.state = SLOT_STATE_RECEIVING);
}
fn rfu_NI_checkCommFailCounter() {
    let mut imeBak: u16 = 0;
    let mut recvRenewalFlag: u32 = 0;
    let mut bm_slot_flag: u8 = 0;
    if crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag) as i32
        | crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag) as i32
        != 0
    {
        imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        recvRenewalFlag = (crate::gl!((gRfuStatic.r()).recvRenewalFlag) >> 4) as u32;
        for bm_slot_id in 0..RFU_CHILD_MAX {
            bm_slot_flag = shl_i32(1, bm_slot_id as u32) as u8;
            if crate::gl!((gRfuLinkStatus.r()).sendSlotNIFlag) as i32 & bm_slot_flag as i32 != 0
                && crate::gl!((gRfuStatic.r()).recvRenewalFlag) as i32 & bm_slot_flag as i32 == 0
            {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusNI[bm_slot_id])).send.failCounter += 1;
            }
            if crate::gl!((gRfuLinkStatus.r()).recvSlotNIFlag) as i32 & bm_slot_flag as i32 != 0
                && recvRenewalFlag & bm_slot_flag as u32 == 0
            {
                /* SAFETY: a pointer the game made itself, as in C. */
                (*crate::gl!(gRfuSlotStatusNI[bm_slot_id])).recv.failCounter += 1;
            }
        }
        crate::gl!((gRfuStatic.r()).recvRenewalFlag = 0);
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    }
}
pub fn rfu_REQ_noise() {
    STWI_set_Callback_M(Some(rfu_STC_REQ_callback));
    STWI_send_TestModeREQ(1, 0);
}
