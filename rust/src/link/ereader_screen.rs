//! Translated from `src/ereader_screen.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::RestoreSerialTimer3IntrHandlers;
use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ereader_helpers::{
    EReaderHandleTransfer, EReaderHelper_ClearSendRecvMgr, EReaderHelper_RestoreRegsState,
    EReaderHelper_SaveRegsState, EReaderHelper_SerialCallback, EReaderHelper_Timer3Callback,
    TryWriteTrainerHill, ValidateTrainerHillData,
};
use crate::link::{
    CheckShouldAdvanceLinkState, CloseLink, GetBlockReceivedStatus, GetLinkPlayerCount_2,
    HasLinkErrorOccurred, IsLinkConnectionEstablished, IsLinkMaster,
    IsLinkPlayerDataExchangeComplete, OpenLink, ResetBlockReceivedFlags,
    SetCloseLinkCallbackAndType, SetSuppressLinkErrorMessage, gLink, gLinkType,
    gReceivedRemoteLinkPlayers, gShouldAdvanceLinkState,
};
use crate::mystery_gift_menu::{
    MG_AddMessageTextPrinter, MainCB_FreeAllBuffersAndReturnToInitTitleScreen,
    PrintMysteryGiftMenuMessage,
};
use crate::sound::{IsFanfareTaskInactive, PlayFanfare, PlaySE};
use crate::task::DestroyTask;
use crate::task::gTasks;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}

/// `struct EReaderData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EReaderData {
    pub status: u16,
    pub size: u32,
    pub data: crate::global::Link<u32>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for EReaderData {}

unsafe impl Sync for EReaderData {}

/// `struct EReaderTaskData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EReaderTaskData {
    pub timer: u16,
    pub unused1: u16,
    pub unused2: u16,
    pub unused3: u16,
    pub state: u8,
    pub textState: u8,
    pub unused4: u8,
    pub unused5: u8,
    pub unused6: u8,
    pub unused7: u8,
    pub status: u8,
    pub unusedBuffer: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for EReaderTaskData {}

unsafe impl Sync for EReaderTaskData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<EReaderData>() == 12);
    assert!(offset_of!(EReaderData, status) == 0);
    assert!(offset_of!(EReaderData, size) == 4);
    assert!(offset_of!(EReaderData, data) == 8);
    assert!(size_of::<EReaderTaskData>() == 20);
    assert!(offset_of!(EReaderTaskData, timer) == 0);
    assert!(offset_of!(EReaderTaskData, unused1) == 2);
    assert!(offset_of!(EReaderTaskData, unused2) == 4);
    assert!(offset_of!(EReaderTaskData, unused3) == 6);
    assert!(offset_of!(EReaderTaskData, state) == 8);
    assert!(offset_of!(EReaderTaskData, textState) == 9);
    assert!(offset_of!(EReaderTaskData, unused4) == 10);
    assert!(offset_of!(EReaderTaskData, unused5) == 11);
    assert!(offset_of!(EReaderTaskData, unused6) == 12);
    assert!(offset_of!(EReaderTaskData, unused7) == 13);
    assert!(offset_of!(EReaderTaskData, status) == 14);
    assert!(offset_of!(EReaderTaskData, unusedBuffer) == 16);
};

const ER_STATE_CANCELED_CARD_READ: u8 = 23;
const ER_STATE_CONNECTING: u8 = 8;
const ER_STATE_END: u8 = 26;
const ER_STATE_INCORRECT_LINK: u8 = 7;
const ER_STATE_INIT_LINK: u8 = 1;
const ER_STATE_INIT_LINK_CHECK: u8 = 3;
const ER_STATE_INIT_LINK_WAIT: u8 = 2;
const ER_STATE_LINK_ERROR: u8 = 20;
const ER_STATE_LINK_ERROR_TRY_AGAIN: u8 = 21;
const ER_STATE_LOAD_CARD: u8 = 13;
const ER_STATE_LOAD_CARD_START: u8 = 12;
const ER_STATE_MSG_SELECT_CONNECT: u8 = 4;
const ER_STATE_MSG_SELECT_CONNECT_WAIT: u8 = 5;
const ER_STATE_SAVE: u8 = 17;
const ER_STATE_SAVE_FAILED: u8 = 22;
const ER_STATE_START: u8 = 0;
const ER_STATE_SUCCESS_END: u8 = 19;
const ER_STATE_SUCCESS_MSG: u8 = 18;
const ER_STATE_TRANSFER: u8 = 9;
const ER_STATE_TRANSFER_END: u8 = 10;
const ER_STATE_TRANSFER_SUCCESS: u8 = 11;
const ER_STATE_TRY_LINK: u8 = 6;
const ER_STATE_VALIDATE_CARD: u8 = 15;
const ER_STATE_WAIT_DISCONNECT: u8 = 16;
const ER_STATE_WAIT_RECV_CARD: u8 = 14;
const RECV_ACTIVE: u32 = 0;
const RECV_CANCELED: u32 = 1;
const RECV_DISCONNECTED: u32 = 4;
const RECV_ERROR: u32 = 3;
const RECV_STATE_EXCHANGE: u8 = 3;
const RECV_STATE_INIT: u8 = 0;
const RECV_STATE_START: u8 = 2;
const RECV_STATE_START_DISCONNECT: u8 = 4;
const RECV_STATE_WAIT_DISCONNECT: u8 = 5;
const RECV_STATE_WAIT_START: u8 = 1;
const RECV_SUCCESS: u32 = 2;
const RECV_TIMEOUT: u32 = 5;
const TRANSFER_ACTIVE: u8 = 0;
const TRANSFER_CANCELED: u8 = 2;
const TRANSFER_SUCCESS: u8 = 1;
const TRANSFER_TIMEOUT: u8 = 3;

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gUnknownSpace: crate::global::Global<Aligned<CArray<u8, 64>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gEReaderData: crate::global::Global<EReaderData> = crate::global::Global::new(zeroed());

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}

fn EReader_Load(
    eReader: &crate::global::Global<EReaderData>,
    size: i32,
    data: crate::global::Link<u32>,
) {
    let mut backupIME: u16 = 0;
    crate::store!(
        backupIME,
        crate::global::Link::<u16>::io(67109384_).read_volatile()
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    (*crate::global::Loan::to(crate::gl!(&@at crate::agb_main::gIntrTable;))
        .cast::<CArray<Option<crate::agb_main::IntrFunc>, 0>>())[1] =
        Some(EReaderHelper_SerialCallback);
    (*crate::global::Loan::to(crate::gl!(&@at crate::agb_main::gIntrTable;))
        .cast::<CArray<Option<crate::agb_main::IntrFunc>, 0>>())[2] =
        Some(EReaderHelper_Timer3Callback);
    EReaderHelper_SaveRegsState();
    EReaderHelper_ClearSendRecvMgr();
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_VCOUNT,
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(crate::c::load(&backupIME));
    crate::gl!(eReader.status = 0);
    crate::gl!(eReader.size = size as u32);
    crate::gl!(eReader.data = data);
}
fn EReader_Reset(eReader: &crate::global::Global<EReaderData>) {
    let mut backupIME: u16 = 0;
    crate::store!(
        backupIME,
        crate::global::Link::<u16>::io(67109384_).read_volatile()
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    EReaderHelper_ClearSendRecvMgr();
    EReaderHelper_RestoreRegsState();
    RestoreSerialTimer3IntrHandlers();
    crate::global::Link::<u16>::io(67109384_).write_volatile(crate::c::load(&backupIME));
}
fn EReader_Transfer(eReader: &crate::global::Global<EReaderData>) -> u8 {
    let mut transferStatus: u8 = TRANSFER_ACTIVE;
    crate::gl!(
        eReader.status = EReaderHandleTransfer(
            TRUE,
            crate::gl!(eReader.size),
            crate::gl!(eReader.data).cast(),
            crate::global::Link::NULL,
        ) as u16
    );
    if crate::gl!(eReader.status) as i32 & EREADER_XFER_MASK == 0
        && crate::gl!(eReader.status) as i32 & EREADER_CHECKSUM_OK_MASK != 0
    {
        transferStatus = TRANSFER_SUCCESS;
    }
    if crate::gl!(eReader.status) as i32 & EREADER_CANCEL_KEY_MASK != 0 {
        transferStatus = TRANSFER_CANCELED;
    }
    if crate::gl!(eReader.status) as i32 & EREADER_CANCEL_TIMEOUT_MASK != 0 {
        transferStatus = TRANSFER_TIMEOUT;
    }
    gShouldAdvanceLinkState.set(0);
    transferStatus
}
fn OpenEReaderLink() {
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0]))
            .cast::<u8>(),
        0,
        0x2000,
    );
    gLinkType.set(LINKTYPE_EREADER_EM);
    OpenLink();
    SetSuppressLinkErrorMessage(TRUE);
}
fn ValidateEReaderConnection() -> u32 {
    let mut backupIME: u16 = 0;
    crate::store!(backupIME, 0);
    let mut handshakes: CArray<u16, 4> = zeroed();
    crate::store!(
        backupIME,
        crate::global::Link::<u16>::io(67109384_).read_volatile()
    );
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    crate::global::Loan::items(&mut handshakes)
        .cast::<u64>()
        .write(
            crate::global::Loan::to(crate::gl!(&gLink.handshakeBuffer[0]))
                .cast::<u64>()
                .read(),
        );
    crate::global::Link::<u16>::io(67109384_).write_volatile(crate::c::load(&backupIME));
    if handshakes[0] == SLAVE_HANDSHAKE
        && handshakes[1] == EREADER_HANDSHAKE
        && handshakes[2] == 0xFFFF
        && handshakes[3] == 0xFFFF
    {
        return TRUE as u32;
    }
    FALSE as u32
}
fn IsChildConnected() -> u32 {
    if IsLinkMaster() != 0 && GetLinkPlayerCount_2() == 2 {
        return TRUE as u32;
    }
    FALSE as u32
}
fn TryReceiveCard(
    mut state: crate::global::Loan<'_, u8>,
    mut timer: crate::global::Loan<'_, u16>,
) -> u32 {
    if *state >= RECV_STATE_EXCHANGE
        && *state <= RECV_STATE_WAIT_DISCONNECT
        && HasLinkErrorOccurred() != 0
    {
        *state = 0;
        return RECV_ERROR;
    }
    match *state {
        RECV_STATE_INIT => {
            if IsLinkMaster() != 0 && GetLinkPlayerCount_2() > 1 {
                *state = RECV_STATE_WAIT_START;
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                *state = 0;
                return RECV_CANCELED;
            }
        }
        RECV_STATE_WAIT_START => {
            if ({
                *timer += 1;
                *timer
            }) > 5
            {
                *timer = 0;
                *state = RECV_STATE_START;
            }
        }
        RECV_STATE_START => {
            if GetLinkPlayerCount_2() == 2 {
                PlaySE(SE_DING_DONG);
                CheckShouldAdvanceLinkState();
                *timer = 0;
                *state = RECV_STATE_EXCHANGE;
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                *state = 0;
                return RECV_CANCELED;
            }
        }
        RECV_STATE_EXCHANGE => {
            if ({
                *timer += 1;
                *timer
            }) > 30
            {
                *state = 0;
                return RECV_TIMEOUT;
            }
            if IsLinkConnectionEstablished() != 0 {
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    if IsLinkPlayerDataExchangeComplete() != 0 {
                        *state = 0;
                        return RECV_SUCCESS;
                    } else {
                        *state = RECV_STATE_START_DISCONNECT;
                    }
                } else {
                    *state = RECV_STATE_EXCHANGE;
                }
            }
        }
        RECV_STATE_START_DISCONNECT => {
            SetCloseLinkCallbackAndType(0);
            *state = RECV_STATE_WAIT_DISCONNECT;
        }
        RECV_STATE_WAIT_DISCONNECT => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                *state = 0;
                return RECV_DISCONNECTED;
            }
        }
        _ => {
            return RECV_ACTIVE;
        }
    }
    RECV_ACTIVE
}
pub fn CreateEReaderTask() {
    let mut data: &crate::global::Global<EReaderTaskData> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_EReader), 0);
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    crate::gl!(data.state = 0);
    crate::gl!(data.textState = 0);
    crate::gl!(data.unused4 = 0);
    crate::gl!(data.unused5 = 0);
    crate::gl!(data.unused6 = 0);
    crate::gl!(data.unused7 = 0);
    crate::gl!(data.timer = 0);
    crate::gl!(data.unused1 = 0);
    crate::gl!(data.unused2 = 0);
    crate::gl!(data.unused3 = 0);
    crate::gl!(data.status = 0);
    crate::gl!(data.unusedBuffer = crate::global::Link::<u8>::alloc_zeroed(CLIENT_MAX_MSG_SIZE));
}
fn ResetTimer(mut timer: crate::global::Loan<'_, u16>) {
    *timer = 0;
}
fn UpdateTimer(mut timer: crate::global::Loan<'_, u16>, time: u16) -> u32 {
    if ({
        *timer += 1;
        *timer
    }) > time
    {
        *timer = 0;
        return TRUE as u32;
    }
    FALSE as u32
}
pub(crate) fn Task_EReader(taskId: u8) {
    let data: &crate::global::Global<EReaderTaskData> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    match crate::gl!(data.state) {
        ER_STATE_START => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(
                    &crate::data::strings::gJPText_ReceiveMysteryGiftWithEReader,
                ),
            ) != 0
            {
                crate::gl!(data.state = ER_STATE_INIT_LINK);
            }
        }
        ER_STATE_INIT_LINK => {
            OpenEReaderLink();
            ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
            crate::gl!(data.state = ER_STATE_INIT_LINK_WAIT);
        }
        ER_STATE_INIT_LINK_WAIT => {
            if UpdateTimer(crate::global::Loan::to(crate::gl!(&data.timer)), 10) != 0 {
                crate::gl!(data.state = ER_STATE_INIT_LINK_CHECK);
            }
        }
        ER_STATE_INIT_LINK_CHECK => {
            if IsChildConnected() == 0 {
                CloseLink();
                crate::gl!(data.state = ER_STATE_MSG_SELECT_CONNECT);
            } else {
                crate::gl!(data.state = ER_STATE_LOAD_CARD);
            }
        }
        ER_STATE_MSG_SELECT_CONNECT => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(
                    &crate::data::strings::gJPText_SelectConnectFromEReaderMenu,
                ),
            ) != 0
            {
                MG_AddMessageTextPrinter(crate::global::Link::table(
                    &crate::data::strings::gJPText_SelectConnectWithGBA,
                ));
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                crate::gl!(data.state = ER_STATE_MSG_SELECT_CONNECT_WAIT);
            }
        }
        ER_STATE_MSG_SELECT_CONNECT_WAIT => {
            if UpdateTimer(crate::global::Loan::to(crate::gl!(&data.timer)), 90) != 0 {
                OpenEReaderLink();
                crate::gl!(data.state = ER_STATE_TRY_LINK);
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                PlaySE(SE_SELECT);
                crate::gl!(data.state = ER_STATE_CANCELED_CARD_READ);
            }
        }
        ER_STATE_TRY_LINK => {
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                PlaySE(SE_SELECT);
                CloseLink();
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                crate::gl!(data.state = ER_STATE_CANCELED_CARD_READ);
            } else if GetLinkPlayerCount_2() > 1 {
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                CloseLink();
                crate::gl!(data.state = ER_STATE_INCORRECT_LINK);
            } else if ValidateEReaderConnection() != 0 {
                PlaySE(SE_SELECT);
                CloseLink();
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                crate::gl!(data.state = ER_STATE_CONNECTING);
            } else if UpdateTimer(crate::global::Loan::to(crate::gl!(&data.timer)), 10) != 0 {
                CloseLink();
                OpenEReaderLink();
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
            }
        }
        ER_STATE_INCORRECT_LINK => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(&crate::data::strings::gJPText_LinkIsIncorrect),
            ) != 0
            {
                crate::gl!(data.state = ER_STATE_MSG_SELECT_CONNECT);
            }
        }
        ER_STATE_CONNECTING => {
            MG_AddMessageTextPrinter(crate::global::Link::table(
                &crate::data::strings::gJPText_Connecting,
            ));
            EReader_Load(
                crate::gl!(&gEReaderData),
                ((*crate::label!(gMultiBootProgram_EReader_End).cast::<CArray<u8, 0>>())
                    .as_ptr()
                    .cast_mut() as usize)
                    .wrapping_sub(
                        (*crate::label!(gMultiBootProgram_EReader_Start).cast::<CArray<u8, 0>>())
                            .as_ptr()
                            .cast_mut() as usize,
                    ) as i32,
                crate::label!(gMultiBootProgram_EReader_Start)
                    .cast::<u8>()
                    .link()
                    .cast::<u32>(),
            );
            crate::gl!(data.state = ER_STATE_TRANSFER);
        }
        ER_STATE_TRANSFER => {
            crate::gl!(data.status = EReader_Transfer(crate::gl!(&gEReaderData)));
            if crate::gl!(data.status) != TRANSFER_ACTIVE {
                crate::gl!(data.state = ER_STATE_TRANSFER_END);
            }
        }
        ER_STATE_TRANSFER_END => {
            EReader_Reset(crate::gl!(&gEReaderData));
            if crate::gl!(data.status) == TRANSFER_TIMEOUT {
                crate::gl!(data.state = ER_STATE_LINK_ERROR);
            } else if crate::gl!(data.status) == TRANSFER_SUCCESS {
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                MG_AddMessageTextPrinter(crate::global::Link::table(
                    &crate::data::strings::gJPText_PleaseWaitAMoment,
                ));
                crate::gl!(data.state = ER_STATE_TRANSFER_SUCCESS);
            } else {
                crate::gl!(data.state = ER_STATE_START);
            }
        }
        ER_STATE_TRANSFER_SUCCESS => {
            if UpdateTimer(crate::global::Loan::to(crate::gl!(&data.timer)), 840) != 0 {
                crate::gl!(data.state = ER_STATE_LOAD_CARD_START);
            }
        }
        ER_STATE_LOAD_CARD_START => {
            OpenEReaderLink();
            MG_AddMessageTextPrinter(crate::global::Link::table(
                &crate::data::strings::gJPText_AllowEReaderToLoadCard,
            ));
            crate::gl!(data.state = ER_STATE_LOAD_CARD);
        }
        ER_STATE_LOAD_CARD => {
            match TryReceiveCard(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&data.timer)),
            ) {
                RECV_ACTIVE => {}
                RECV_SUCCESS => {
                    MG_AddMessageTextPrinter(crate::global::Link::table(
                        &crate::data::strings::gJPText_Connecting,
                    ));
                    crate::gl!(data.state = ER_STATE_WAIT_RECV_CARD);
                }
                RECV_CANCELED => {
                    PlaySE(SE_SELECT);
                    CloseLink();
                    crate::gl!(data.state = ER_STATE_CANCELED_CARD_READ);
                }
                RECV_TIMEOUT => {
                    CloseLink();
                    crate::gl!(data.state = ER_STATE_LINK_ERROR_TRY_AGAIN);
                }
                RECV_ERROR | RECV_DISCONNECTED => {
                    CloseLink();
                    crate::gl!(data.state = ER_STATE_LINK_ERROR);
                }
                _ => {}
            }
        }
        ER_STATE_WAIT_RECV_CARD => {
            if HasLinkErrorOccurred() != 0 {
                CloseLink();
                crate::gl!(data.state = ER_STATE_LINK_ERROR);
            } else if GetBlockReceivedStatus() != 0 {
                ResetBlockReceivedFlags();
                crate::gl!(data.state = ER_STATE_VALIDATE_CARD);
            }
        }
        ER_STATE_VALIDATE_CARD => {
            crate::gl!(
                data.status = ValidateTrainerHillData(
                    crate::global::Loan::to(crate::gl!(
                        &(crate::global::decompression_buffer())[0]
                    ))
                    .seen(),
                )
            );
            SetCloseLinkCallbackAndType(crate::gl!(data.status) as u16);
            crate::gl!(data.state = ER_STATE_WAIT_DISCONNECT);
        }
        ER_STATE_WAIT_DISCONNECT => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                if crate::gl!(data.status) == TRUE {
                    crate::gl!(data.state = ER_STATE_SAVE);
                } else {
                    crate::gl!(data.state = ER_STATE_LINK_ERROR);
                }
            }
        }
        ER_STATE_SAVE => {
            if TryWriteTrainerHill(
                crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())))
                    .seen(),
            ) != 0
            {
                MG_AddMessageTextPrinter(crate::global::Link::table(
                    &crate::data::strings::gJPText_ConnectionComplete,
                ));
                ResetTimer(crate::global::Loan::to(crate::gl!(&data.timer)));
                crate::gl!(data.state = ER_STATE_SUCCESS_MSG);
            } else {
                crate::gl!(data.state = ER_STATE_SAVE_FAILED);
            }
        }
        ER_STATE_SUCCESS_MSG => {
            if UpdateTimer(crate::global::Loan::to(crate::gl!(&data.timer)), 120) != 0 {
                MG_AddMessageTextPrinter(crate::global::Link::table(
                    &crate::data::strings::gJPText_NewTrainerHasComeToHoenn,
                ));
                PlayFanfare(MUS_OBTAIN_ITEM);
                crate::gl!(data.state = ER_STATE_SUCCESS_END);
            }
        }
        ER_STATE_SUCCESS_END => {
            if IsFanfareTaskInactive() != 0 && crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                crate::gl!(data.state = ER_STATE_END);
            }
        }
        ER_STATE_CANCELED_CARD_READ => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(&crate::data::strings::gJPText_CardReadingHasBeenHalted),
            ) != 0
            {
                crate::gl!(data.state = ER_STATE_END);
            }
        }
        ER_STATE_LINK_ERROR => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(&crate::data::strings::gJPText_ConnectionErrorCheckLink),
            ) != 0
            {
                crate::gl!(data.state = ER_STATE_START);
            }
        }
        ER_STATE_LINK_ERROR_TRY_AGAIN => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(&crate::data::strings::gJPText_ConnectionErrorTryAgain),
            ) != 0
            {
                crate::gl!(data.state = ER_STATE_START);
            }
        }
        ER_STATE_SAVE_FAILED => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::table(
                    &crate::data::strings::gJPText_WriteErrorUnableToSaveData,
                ),
            ) != 0
            {
                crate::gl!(data.state = ER_STATE_START);
            }
        }
        ER_STATE_END => {
            Free(crate::gl!(data.unusedBuffer).cast());
            DestroyTask(taskId);
            SetMainCallback2(Some(MainCB_FreeAllBuffersAndReturnToInitTitleScreen));
        }
        _ => {}
    }
}
