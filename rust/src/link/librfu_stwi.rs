//! Translated from `src/librfu_stwi.c` by tools/rustport/c2rs.py.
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
    clippy::redundant_locals,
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

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSTWIStatus: crate::global::Slot<STWIStatus> = crate::global::Slot::new();

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
use crate::librfu_intr::IntrSIO32;

// hand-written: tools/rustport/overrides/librfu_stwi/STWI_init_all.rs
// c2rs-uses: IntrSIO32 gSTWIStatus STWI_init_Callback_M STWI_init_Callback_S IntrEnable
/// `STWI_init_all`, with the interrupt handler kept in ROM (see below).
#[unsafe(no_mangle)]
pub fn STWI_init_all(
    interruptStruct: crate::global::Link<u8>,
    interrupt: crate::global::Loan<'_, Option<crate::agb_main::IntrFunc>>,
    copyInterruptToRam: u8,
) {
    unsafe {
        let interruptStruct = interruptStruct;
        let interrupt = interrupt;
        let copyInterruptToRam = copyInterruptToRam;
        if ((copyInterruptToRam) as i32) == 1i32 {
            // The C DMAs 0x960 bytes from IntrSIO32 into block1 and runs the
            // interrupt from there: the size of the original librfu_intr
            // binary, whose functions call each other PC-relatively. The Rust
            // functions are not laid out as one block, so a copy would not
            // run; the handler runs from ROM instead (as in the C's other
            // branch) and block2 still holds the STWIStatus, so the RAM
            // layout is unchanged.
            (interrupt).write(Some(IntrSIO32 as crate::agb_main::IntrFunc));
            ((gSTWIStatus.as_ptr())
                .cast::<u8>()
                .cast::<crate::global::Link<u8>>())
            .write((interruptStruct).wrapping_add(2632));
        } else {
            (interrupt).write(Some(IntrSIO32 as crate::agb_main::IntrFunc));
            ((gSTWIStatus.as_ptr())
                .cast::<u8>()
                .cast::<crate::global::Link<u8>>())
            .write(((interruptStruct).wrapping_add(232)).cast());
        }
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(40)
        .cast::<crate::global::Link<u8>>())
        .write(interruptStruct);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(36)
        .cast::<crate::global::Link<u8>>())
        .write((interruptStruct).wrapping_add(116));
        (((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(20)
        .write_volatile(1u8);
        (((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .cast::<i32>()
        .write_volatile(0i32);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(4))
        .write(0u8);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(5))
        .write(0u8);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(7))
        .write(0u8);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(8))
        .write(0u8);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(9))
        .write(0u8);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(12)
        .cast::<i32>())
        .write(0i32);
        (((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(16)
        .write_volatile(0u8);
        (((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(18)
        .cast::<u16>()
        .write_volatile(0u16);
        ((((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(21))
        .write(0u8);
        (((gSTWIStatus.as_ptr())
            .cast::<u8>()
            .cast::<crate::global::Link<u8>>())
        .read())
        .wrapping_add(44)
        .write_volatile(0u8);
        crate::c::volatile_write((67109172i32) as usize as *mut u16, 256u16);
        crate::c::volatile_write((67109160i32) as usize as *mut u16, 20483u16);
        STWI_init_Callback_M();
        STWI_init_Callback_S();
        {
            let imeTemp: u16 = ((67109384i32) as usize as *mut u16).read_volatile();
            crate::c::volatile_write((67109384i32) as usize as *mut u16, 0u16);
            let __p1 = (67109376i32) as usize as *mut u16;
            crate::c::volatile_write(__p1, ((((__p1).read_volatile()) as i32) | 128i32) as u16);
            crate::c::volatile_write((67109384i32) as usize as *mut u16, imeTemp);
        }
    }
}

pub fn STWI_init_timer(
    interrupt: crate::global::Loan<'_, Option<crate::agb_main::IntrFunc>>,
    timerSelect: i32,
) {
    interrupt.write(Some(STWI_intr_timer));
    crate::gl!((gSTWIStatus.r()).timerSelect = timerSelect as u8);
    {
        let imeTemp: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        crate::global::Link::<u16>::io(0x4000200_).write_volatile(
            crate::global::Link::<u16>::io(0x4000200_).read_volatile()
                | shl_i32(
                    INTR_FLAG_TIMER0,
                    crate::gl!((gSTWIStatus.r()).timerSelect) as u32,
                ) as u16,
        );
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeTemp);
    }
}
pub fn AgbRFU_SoftReset() {
    crate::global::Link::<u16>::io(67109172_).write_volatile(0x8000);
    crate::global::Link::<u16>::io(67109172_).write_volatile(0x80A0);
    let timerL: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (0x4000100 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    let timerH: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (67109122 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    timerH.write_volatile(0);
    timerL.write_volatile(0);
    timerH.write_volatile(131);
    while (timerL).read_volatile() <= 0x11 {
        crate::global::Link::<u16>::io(67109172_).write_volatile(0x80A2);
    }
    timerH.write_volatile(3);
    crate::global::Link::<u16>::io(67109172_).write_volatile(0x80A0);
    crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
    crate::gl!(&(gSTWIStatus.r()).state).write_volatile(0);
    crate::gl!((gSTWIStatus.r()).reqLength = 0);
    crate::gl!((gSTWIStatus.r()).reqNext = 0);
    crate::gl!((gSTWIStatus.r()).reqActiveCommand = 0);
    crate::gl!((gSTWIStatus.r()).ackLength = 0);
    crate::gl!((gSTWIStatus.r()).ackNext = 0);
    crate::gl!((gSTWIStatus.r()).ackActiveCommand = 0);
    crate::gl!((gSTWIStatus.r()).timerState = 0);
    crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(0);
    crate::gl!(&(gSTWIStatus.r()).error).write_volatile(0);
    crate::gl!(&(gSTWIStatus.r()).msMode).write_volatile(AGB_CLK_MASTER);
    crate::gl!((gSTWIStatus.r()).recoveryCount = 0);
    crate::gl!(&(gSTWIStatus.r()).sending).write_volatile(0);
}
pub fn STWI_set_MS_mode(mode: u8) {
    crate::gl!(&(gSTWIStatus.r()).msMode).write_volatile(mode);
}
pub fn STWI_read_status(index: u8) -> u16 {
    match index {
        0 => {
            return crate::gl!(&(gSTWIStatus.r()).error).read_volatile();
        }
        1 => {
            return crate::gl!(&(gSTWIStatus.r()).msMode).read_volatile() as u16;
        }
        2 => {
            return crate::gl!(&(gSTWIStatus.r()).state).read_volatile() as u16;
        }
        3 => {
            return crate::gl!((gSTWIStatus.r()).reqActiveCommand) as u16;
        }
        _ => {
            return 0xFFFF;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn STWI_init_Callback_M() {
    STWI_set_Callback_M(None);
}
pub fn STWI_init_Callback_S() {
    STWI_set_Callback_S(None);
}
pub fn STWI_set_Callback_M(callbackM: Option<fn(u8, u16)>) {
    crate::gl!((gSTWIStatus.r()).callbackM = callbackM);
}
pub fn STWI_set_Callback_S(callbackS: Option<fn(u16)>) {
    crate::gl!((gSTWIStatus.r()).callbackS = callbackS);
}
pub fn STWI_set_Callback_ID(func: Option<fn()>) {
    crate::gl!((gSTWIStatus.r()).callbackID = func);
}
pub fn STWI_poll_CommandEnd() -> u16 {
    while crate::gl!(&(gSTWIStatus.r()).sending).read_volatile() == 1 {}
    crate::gl!(&(gSTWIStatus.r()).error).read_volatile()
}
pub fn STWI_send_ResetREQ() {
    if STWI_init(ID_RESET_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_LinkStatusREQ() {
    if STWI_init(ID_LINK_STATUS_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_VersionStatusREQ() {
    if STWI_init(ID_VERSION_STATUS_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SystemStatusREQ() {
    if STWI_init(ID_SYSTEM_STATUS_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SlotStatusREQ() {
    if STWI_init(ID_SLOT_STATUS_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_ConfigStatusREQ() {
    if STWI_init(ID_CONFIG_STATUS_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_GameConfigREQ(
    mut serial_gname: crate::global::Loan<'_, u8>,
    mut uname: crate::global::Loan<'_, u8>,
) {
    let mut packetBytes: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if STWI_init(ID_GAME_CONFIG_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 6);
        packetBytes = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
        ))
        .cast();
        packetBytes = packetBytes.at(4);
        *packetBytes.cast::<u16>() = *serial_gname.cast::<u16>();
        packetBytes = packetBytes.at(2);
        serial_gname = serial_gname.at(2);
        for i in 0..14i32 {
            *packetBytes = *serial_gname;
            packetBytes = packetBytes.at(1);
            serial_gname = serial_gname.at(1);
        }
        for i in 0..8i32 {
            *packetBytes = *uname;
            packetBytes = packetBytes.at(1);
            uname = uname.at(1);
        }
        STWI_start_Command();
    }
}
pub fn STWI_send_SystemConfigREQ(availSlotFlag: u16, maxMFrame: u8, mcTimer: u8) {
    if STWI_init(ID_SYSTEM_CONFIG_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 1);
        let mut packetBytes: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
        ))
        .cast();
        packetBytes = packetBytes.at(4);
        *({
            let t1 = packetBytes;
            packetBytes = packetBytes.at(1);
            t1
        }) = mcTimer;
        *({
            let t2 = packetBytes;
            packetBytes = packetBytes.at(1);
            t2
        }) = maxMFrame;
        *packetBytes.cast::<u16>() = availSlotFlag;
        STWI_start_Command();
    }
}
pub fn STWI_send_SC_StartREQ() {
    if STWI_init(ID_SC_START_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SC_PollingREQ() {
    if STWI_init(ID_SC_POLL_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SC_EndREQ() {
    if STWI_init(ID_SC_END_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SP_StartREQ() {
    if STWI_init(ID_SP_START_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SP_PollingREQ() {
    if STWI_init(ID_SP_POLL_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_SP_EndREQ() {
    if STWI_init(ID_SP_END_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_CP_StartREQ(unk1: u16) {
    if STWI_init(ID_CP_START_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 1);
        crate::gl!(
            (crate::gl!((gSTWIStatus.r()).txPacket).r())
                .rfuPacket32
                .data[0] = unk1 as u32
        );
        STWI_start_Command();
    }
}
pub fn STWI_send_CP_PollingREQ() {
    if STWI_init(ID_CP_POLL_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_CP_EndREQ() {
    if STWI_init(ID_CP_END_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_DataTxREQ(r#in: crate::global::Link<u8>, size: u8) {
    if STWI_init(ID_DATA_TX_REQ) == 0 {
        let mut reqLength: u8 = size / 4;
        if size as u32 & 3 != 0 {
            reqLength += 1;
        }
        crate::gl!((gSTWIStatus.r()).reqLength = reqLength);
        CpuSet(
            r#in.cast(),
            crate::global::Loan::to(crate::gl!(
                &(crate::gl!((gSTWIStatus.r()).txPacket).r())
                    .rfuPacket32
                    .data[0]
            ))
            .cast(),
            0x04000000 | (crate::gl!((gSTWIStatus.r()).reqLength) as u32 * 4 / 4) & 0x1FFFFF,
        );
        STWI_start_Command();
    }
}
pub fn STWI_send_DataTxAndChangeREQ(r#in: crate::global::Link<u8>, size: u8) {
    if STWI_init(ID_DATA_TX_AND_CHANGE_REQ) == 0 {
        let mut reqLength: u8 = size / 4;
        if size as u32 & 3 != 0 {
            reqLength += 1;
        }
        crate::gl!((gSTWIStatus.r()).reqLength = reqLength);
        CpuSet(
            r#in.cast(),
            crate::global::Loan::to(crate::gl!(
                &(crate::gl!((gSTWIStatus.r()).txPacket).r())
                    .rfuPacket32
                    .data[0]
            ))
            .cast(),
            0x04000000 | (crate::gl!((gSTWIStatus.r()).reqLength) as u32 * 4 / 4) & 0x1FFFFF,
        );
        STWI_start_Command();
    }
}
pub fn STWI_send_DataRxREQ() {
    if STWI_init(ID_DATA_RX_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_MS_ChangeREQ() {
    if STWI_init(ID_MS_CHANGE_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_DataReadyAndChangeREQ(unk: u8) {
    if STWI_init(ID_DATA_READY_AND_CHANGE_REQ) == 0 {
        if unk == 0 {
            crate::gl!((gSTWIStatus.r()).reqLength = 0);
        } else {
            crate::gl!((gSTWIStatus.r()).reqLength = 1);
            let mut packetBytes: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
                &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
            ))
            .cast();
            packetBytes = packetBytes.at(4);
            *({
                let t1 = packetBytes;
                packetBytes = packetBytes.at(1);
                t1
            }) = unk;
            *({
                let t2 = packetBytes;
                packetBytes = packetBytes.at(1);
                t2
            }) = 0;
            *({
                let t3 = packetBytes;
                packetBytes = packetBytes.at(1);
                t3
            }) = 0;
            *packetBytes = 0;
        }
        STWI_start_Command();
    }
}
pub fn STWI_send_DisconnectedAndChangeREQ(unk0: u8, unk1: u8) {
    if STWI_init(ID_DISCONNECTED_AND_CHANGE_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 1);
        let mut packetBytes: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
        ))
        .cast();
        packetBytes = packetBytes.at(4);
        *({
            let t1 = packetBytes;
            packetBytes = packetBytes.at(1);
            t1
        }) = unk0;
        *({
            let t2 = packetBytes;
            packetBytes = packetBytes.at(1);
            t2
        }) = unk1;
        *({
            let t3 = packetBytes;
            packetBytes = packetBytes.at(1);
            t3
        }) = 0;
        *packetBytes = 0;
        STWI_start_Command();
    }
}
pub fn STWI_send_ResumeRetransmitAndChangeREQ() {
    if STWI_init(ID_RESUME_RETRANSMIT_AND_CHANGE_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_DisconnectREQ(unk: u8) {
    if STWI_init(ID_DISCONNECT_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 1);
        crate::gl!(
            (crate::gl!((gSTWIStatus.r()).txPacket).r())
                .rfuPacket32
                .data[0] = unk as u32
        );
        STWI_start_Command();
    }
}
pub fn STWI_send_TestModeREQ(unk0: u8, unk1: u8) {
    if STWI_init(ID_TEST_MODE_REQ) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 1);
        crate::gl!(
            (crate::gl!((gSTWIStatus.r()).txPacket).r())
                .rfuPacket32
                .data[0] = unk0 as u32 | (unk1 as u32) << 8
        );
        STWI_start_Command();
    }
}
pub fn STWI_send_CPR_StartREQ(unk0: u16, unk1: u16, unk2: u8) {
    let mut packetData: crate::global::Loan<'_, u32> = crate::global::Link::NULL;
    let mut arg1: u32 = 0;
    if STWI_init(ID_CPR_START_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 2);
        arg1 = unk1 as u32 | (unk0 as u32) << 16;
        packetData = crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gSTWIStatus.r()).txPacket).r())
                .rfuPacket32
                .data[0]
        ))
        .cast();
        *packetData = arg1;
        *packetData.at(1) = unk2 as u32;
        STWI_start_Command();
    }
}
pub fn STWI_send_CPR_PollingREQ() {
    if STWI_init(ID_CPR_POLL_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_CPR_EndREQ() {
    if STWI_init(ID_CPR_END_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub fn STWI_send_StopModeREQ() {
    if STWI_init(ID_STOP_MODE_REQ as u8) == 0 {
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        STWI_start_Command();
    }
}
pub(crate) extern "C" fn STWI_intr_timer() {
    match crate::gl!((gSTWIStatus.r()).timerState) {
        2 => {
            crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(1);
            STWI_set_timer(50);
        }
        1 | 4 => {
            STWI_stop_timer();
            STWI_restart_Command();
        }
        3 => {
            crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(1);
            STWI_stop_timer();
            STWI_reset_ClockCounter();
            if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
                (crate::gl!((gSTWIStatus.r()).callbackM).unwrap_or_else(|| crate::c::missing()))(
                    ID_CLOCK_SLAVE_MS_CHANGE_ERROR_BY_DMA_REQ as u8,
                    0,
                );
            }
        }
        _ => {}
    }
}
fn STWI_set_timer(count: u8) {
    let timerL: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (0x4000100 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    let timerH: crate::global::Loan<'_, u16> = {
        crate::global::Link::<u16>::io(
            (67109122 + crate::gl!((gSTWIStatus.r()).timerSelect) as i32 * 4) as usize,
        )
    };
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    match count {
        50 => {
            timerL.write_volatile(0xFCCB);
            crate::gl!((gSTWIStatus.r()).timerState = 1);
        }
        80 => {
            timerL.write_volatile(0xFAE0);
            crate::gl!((gSTWIStatus.r()).timerState = 2);
        }
        100 => {
            timerL.write_volatile(0xF996);
            crate::gl!((gSTWIStatus.r()).timerState = 3);
        }
        130 => {
            timerL.write_volatile(0xF7AD);
            crate::gl!((gSTWIStatus.r()).timerState = 4);
        }
        _ => {}
    }
    timerH.write_volatile(195);
    crate::global::Link::<u16>::io(67109378_).write_volatile(shl_i32(
        INTR_FLAG_TIMER0,
        crate::gl!((gSTWIStatus.r()).timerSelect) as u32,
    ) as u16);
    crate::global::Link::<u16>::io(67109384_).write_volatile(1);
}
fn STWI_stop_timer() {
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
fn STWI_init(request: u8) -> u16 {
    if crate::global::Link::<u16>::io(67109384_).read_volatile() == 0 {
        crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_IME_DISABLE);
        if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
            (crate::gl!((gSTWIStatus.r()).callbackM).unwrap_or_else(|| crate::c::missing()))(
                request as u8,
                crate::gl!(&(gSTWIStatus.r()).error).read_volatile(),
            );
        }
        return TRUE as u16;
    } else if crate::gl!(&(gSTWIStatus.r()).sending).read_volatile() == 1 {
        crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_SENDING);
        crate::gl!(&(gSTWIStatus.r()).sending).write_volatile(0);
        if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
            (crate::gl!((gSTWIStatus.r()).callbackM).unwrap_or_else(|| crate::c::missing()))(
                request as u8,
                crate::gl!(&(gSTWIStatus.r()).error).read_volatile(),
            );
        }
        return TRUE as u16;
    } else if crate::gl!(&(gSTWIStatus.r()).msMode).read_volatile() == AGB_CLK_SLAVE {
        crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_CLOCK_SLAVE);
        if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
            (unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, fn(i32, i32, crate::global::Ref<STWIStatus>)>(
                    crate::gl!((gSTWIStatus.r()).callbackM).unwrap_or_else(|| crate::c::missing()),
                )
            })(
                request as i32,
                crate::gl!(&(gSTWIStatus.r()).error).read_volatile() as i32,
                gSTWIStatus.r(),
            );
        }
        return TRUE as u16;
    } else {
        crate::gl!(&(gSTWIStatus.r()).sending).write_volatile(1);
        crate::gl!((gSTWIStatus.r()).reqActiveCommand = request);
        crate::gl!(&(gSTWIStatus.r()).state).write_volatile(0);
        crate::gl!((gSTWIStatus.r()).reqLength = 0);
        crate::gl!((gSTWIStatus.r()).reqNext = 0);
        crate::gl!((gSTWIStatus.r()).ackLength = 0);
        crate::gl!((gSTWIStatus.r()).ackNext = 0);
        crate::gl!((gSTWIStatus.r()).ackActiveCommand = 0);
        crate::gl!((gSTWIStatus.r()).timerState = 0);
        crate::gl!(&(gSTWIStatus.r()).timerActive).write_volatile(0);
        crate::gl!(&(gSTWIStatus.r()).error).write_volatile(0);
        crate::gl!((gSTWIStatus.r()).recoveryCount = 0);
        crate::global::Link::<u16>::io(67109172_).write_volatile(0x100);
        crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
        return FALSE as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn STWI_start_Command() -> i32 {
    *crate::global::Loan::to(crate::gl!(
        &(crate::gl!((gSTWIStatus.r()).txPacket).r()).rfuPacket8.data[0]
    ))
    .cast::<u32>() = 0x99660000
        | (crate::gl!((gSTWIStatus.r()).reqLength) as u32) << 8
        | crate::gl!((gSTWIStatus.r()).reqActiveCommand) as u32;
    crate::global::Link::<u32>::io(67109152_).write_volatile(crate::gl!(
        (crate::gl!((gSTWIStatus.r()).txPacket).r())
            .rfuPacket32
            .command
    ));
    crate::gl!(&(gSTWIStatus.r()).state).write_volatile(0);
    crate::gl!((gSTWIStatus.r()).reqNext = 1);
    let imeTemp: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile()
            | shl_i32(
                INTR_FLAG_TIMER0,
                crate::gl!((gSTWIStatus.r()).timerSelect) as u32,
            ) as u16,
    );
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_SERIAL,
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeTemp);
    crate::global::Link::<u16>::io(67109160_).write_volatile(20611);
    0
}
fn STWI_restart_Command() -> i32 {
    if crate::gl!((gSTWIStatus.r()).recoveryCount) < 2 {
        crate::gl!((gSTWIStatus.r()).recoveryCount += 1);
        STWI_start_Command();
    } else {
        if crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_MS_CHANGE_REQ
            || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_DATA_TX_AND_CHANGE_REQ
            || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_UNK35_REQ
            || crate::gl!((gSTWIStatus.r()).reqActiveCommand) == ID_RESUME_RETRANSMIT_AND_CHANGE_REQ
        {
            crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_CLOCK_DRIFT);
            crate::gl!(&(gSTWIStatus.r()).sending).write_volatile(0);
            if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
                (crate::gl!((gSTWIStatus.r()).callbackM).unwrap_or_else(|| crate::c::missing()))(
                    crate::gl!((gSTWIStatus.r()).reqActiveCommand) as u8,
                    crate::gl!(&(gSTWIStatus.r()).error).read_volatile(),
                );
            }
        } else {
            crate::gl!(&(gSTWIStatus.r()).error).write_volatile(ERR_REQ_CMD_CLOCK_DRIFT);
            crate::gl!(&(gSTWIStatus.r()).sending).write_volatile(0);
            if crate::gl!((gSTWIStatus.r()).callbackM).is_some() {
                (crate::gl!((gSTWIStatus.r()).callbackM).unwrap_or_else(|| crate::c::missing()))(
                    crate::gl!((gSTWIStatus.r()).reqActiveCommand) as u8,
                    crate::gl!(&(gSTWIStatus.r()).error).read_volatile(),
                );
            }
            crate::gl!(&(gSTWIStatus.r()).state).write_volatile(4);
        }
    }
    0
}
fn STWI_reset_ClockCounter() -> i32 {
    crate::gl!(&(gSTWIStatus.r()).state).write_volatile(5);
    crate::gl!((gSTWIStatus.r()).reqLength = 0);
    crate::gl!((gSTWIStatus.r()).reqNext = 0);
    crate::global::Link::<u32>::io(67109152_).write_volatile(0x80000000);
    crate::global::Link::<u16>::io(67109160_).write_volatile(0);
    crate::global::Link::<u16>::io(67109160_).write_volatile(20483);
    crate::global::Link::<u16>::io(67109160_).write_volatile(20610);
    0
}
