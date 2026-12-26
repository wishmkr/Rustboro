//! Translated from `src/link_rfu_3.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    dead_code,
    unreachable_code,
    unused_assignments
)]

use crate::AgbRfu_LinkManager::lman;
use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, IsNationalPokedexEnabled};
use crate::librfu_rfu::gRfuLinkStatus;
use crate::link::{GetLinkPlayerCount, GetMultiplayerId, gLinkPlayers, gWirelessCommType};
use crate::link_rfu_2::gHostRfuUsername;
use crate::link_rfu_2::{IsRfuRecoveringFromLinkLoss, IsRfuSerialNumberValid, RfuGetStatus};
use crate::random::Random;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::GetSpriteTileStartByTag;
use crate::sprite::gSprites;
#[allow(unused_imports)]
use crate::types::*;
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
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `StringCompare` with this module's view of its types.
#[inline]
fn StringCompare(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>) -> i32 {
    crate::string_util::StringCompare(a0.rom().cast(), a1.rom().cast())
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const sNextAnimNum: usize = 0;
const sSavedAnimNum: usize = 1;
const sCurrAnimNum: usize = 2;
const sFrameDelay: usize = 3;
const sFrameIdx: usize = 4;
const sTileStart: usize = 6;
const sValidator: usize = 7;
// Data tables (translate with cdata.py): sWirelessLinkIconPalette sWirelessLinkIconPic sWireless_ASCIItoRSETable sWireless_RSEtoASCIITable sWirelessStatusIndicatorOamData sWirelessStatusIndicator_3Bars sWirelessStatusIndicator_2Bars sWirelessStatusIndicator_1Bar sWirelessStatusIndicator_Searching sWirelessStatusIndicator_Error sWirelessStatusIndicatorAnims sWirelessStatusIndicatorSpriteSheet sWirelessStatusIndicatorSpritePalette sWirelessStatusIndicatorSpriteTemplate

/// `struct RfuUnusedQueue`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RfuUnusedQueue {
    pub slots: CArray<CArray<u8, 256>, 2>,
    pub recvSlot: u8,
    pub sendSlot: u8,
    pub count: u8,
    pub full: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RfuUnusedQueue {}

unsafe impl Sync for RfuUnusedQueue {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<RfuUnusedQueue>() == 516);
    assert!(offset_of!(RfuUnusedQueue, slots) == 0);
    assert!(offset_of!(RfuUnusedQueue, recvSlot) == 512);
    assert!(offset_of!(RfuUnusedQueue, sendSlot) == 513);
    assert!(offset_of!(RfuUnusedQueue, count) == 514);
    assert!(offset_of!(RfuUnusedQueue, full) == 515);
};

const SEQ_ARRAY_MAX_SIZE: i32 = 200;
const STATUS_INDICATOR_ACTIVE: i16 = 4660;
const UNUSED_QUEUE_NUM_SLOTS: i32 = 2;
const UNUSED_QUEUE_SLOT_LENGTH: i32 = 256;
const WIRELESS_STATUS_ANIM_1_BAR: i16 = 2;
const WIRELESS_STATUS_ANIM_2_BARS: i16 = 1;
const WIRELESS_STATUS_ANIM_3_BARS: i16 = 0;
const WIRELESS_STATUS_ANIM_ERROR: i16 = 4;
const WIRELESS_STATUS_ANIM_SEARCHING: i16 = 3;

static sWirelessStatusIndicatorOamData: Table<OamData> =
    Table((&raw const crate::data::link_rfu_3::sWirelessStatusIndicatorOamData).cast());
static sWirelessStatusIndicatorSpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::link_rfu_3::sWirelessStatusIndicatorSpritePalette).cast());
static sWirelessStatusIndicatorSpriteSheet: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::link_rfu_3::sWirelessStatusIndicatorSpriteSheet).cast());
static sWirelessStatusIndicatorSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::link_rfu_3::sWirelessStatusIndicatorSpriteTemplate).cast());
static sWireless_ASCIItoRSETable: Table<CArray<u8, 256>> =
    Table((&raw const crate::data::link_rfu_3::sWireless_ASCIItoRSETable).cast());
static sWireless_RSEtoASCIITable: Table<CArray<u8, 256>> =
    Table((&raw const crate::data::link_rfu_3::sWireless_RSEtoASCIITable).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gWirelessStatusIndicatorSpriteId: crate::global::Global<u8> =
    crate::global::Global::new(0);
pub(crate) static sSequenceArrayValOffset: crate::global::Global<u8> =
    crate::global::Global::new(0);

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

pub fn RfuRecvQueue_Reset(queue: &crate::global::Global<RfuRecvQueue>) {
    for i in 0..RECV_QUEUE_NUM_SLOTS {
        for j in 0..70i32 {
            crate::gl!(queue.slots[i][j] = 0);
        }
    }
    crate::gl!(&queue.sendSlot).write_volatile(0);
    crate::gl!(&queue.recvSlot).write_volatile(0);
    crate::gl!(&queue.count).write_volatile(0);
    crate::gl!(&queue.full).write_volatile(FALSE);
}
pub fn RfuSendQueue_Reset(queue: &crate::global::Global<RfuSendQueue>) {
    for i in 0..SEND_QUEUE_NUM_SLOTS {
        for j in 0..COMM_SLOT_LENGTH {
            crate::gl!(queue.slots[i][j] = 0);
        }
    }
    crate::gl!(&queue.sendSlot).write_volatile(0);
    crate::gl!(&queue.recvSlot).write_volatile(0);
    crate::gl!(&queue.count).write_volatile(0);
    crate::gl!(&queue.full).write_volatile(FALSE);
}
fn RfuUnusedQueue_Reset(queue: &crate::global::Global<RfuUnusedQueue>) {
    for i in 0..UNUSED_QUEUE_NUM_SLOTS {
        for j in 0..UNUSED_QUEUE_SLOT_LENGTH {
            crate::gl!(queue.slots[i][j] = 0);
        }
    }
    crate::gl!(&queue.sendSlot).write_volatile(0);
    crate::gl!(&queue.recvSlot).write_volatile(0);
    crate::gl!(&queue.count).write_volatile(0);
    crate::gl!(&queue.full).write_volatile(FALSE);
}
pub fn RfuRecvQueue_Enqueue(
    queue: &crate::global::Global<RfuRecvQueue>,
    data: crate::global::Loan<'_, u8>,
) {
    let mut i: i32 = 0;
    let mut imeBak: u16 = 0;
    let mut count: u8 = 0;
    if crate::gl!(&queue.count).read_volatile() < RECV_QUEUE_NUM_SLOTS as u8 {
        imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        count = 0;
        i = 0;
        while i < 70 {
            if *data.at(i) == 0 && *data.at(i + 1) == 0 {
                count += 1;
            }
            i += COMM_SLOT_LENGTH;
        }
        if count != MAX_RFU_PLAYERS as u8 {
            for i in 0..70i32 {
                crate::gl!(
                    queue.slots[crate::gl!(&queue.recvSlot).read_volatile()][i] = *data.at(i)
                );
            }
            crate::gl!(&queue.recvSlot)
                .write_volatile(crate::gl!(&queue.recvSlot).read_volatile() + 1);
            crate::gl!(&queue.recvSlot)
                .write_volatile((crate::gl!(&queue.recvSlot).read_volatile() as i32 % 32) as u8);
            crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() + 1);
            for i in 0..70i32 {
                *data.at(i) = 0;
            }
        }
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    } else {
        crate::gl!(&queue.full).write_volatile(TRUE);
    }
}
pub fn RfuSendQueue_Enqueue(
    queue: &crate::global::Global<RfuSendQueue>,
    data: crate::global::Loan<'_, u8>,
) {
    let mut i: i32 = 0;
    let mut imeBak: u16 = 0;
    if crate::gl!(&queue.count).read_volatile() < SEND_QUEUE_NUM_SLOTS as u8 {
        imeBak = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        i = 0;
        while i < COMM_SLOT_LENGTH {
            if *data.at(i) != 0 {
                break;
            }
            i += 1;
        }
        if i != COMM_SLOT_LENGTH {
            i = 0;
            while i < COMM_SLOT_LENGTH {
                crate::gl!(
                    queue.slots[crate::gl!(&queue.recvSlot).read_volatile()][i] = *data.at(i)
                );
                i += 1;
            }
            crate::gl!(&queue.recvSlot)
                .write_volatile(crate::gl!(&queue.recvSlot).read_volatile() + 1);
            crate::gl!(&queue.recvSlot)
                .write_volatile((crate::gl!(&queue.recvSlot).read_volatile() as i32 % 40) as u8);
            crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() + 1);
            for i in 0..COMM_SLOT_LENGTH {
                *data.at(i) = 0;
            }
        }
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    } else {
        crate::gl!(&queue.full).write_volatile(TRUE);
    }
}
pub fn RfuRecvQueue_Dequeue(
    queue: &crate::global::Global<RfuRecvQueue>,
    src: crate::global::Loan<'_, u8>,
) -> u8 {
    let imeBak: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    if crate::gl!(&queue.recvSlot).read_volatile() == crate::gl!(&queue.sendSlot).read_volatile()
        || crate::gl!(&queue.full).read_volatile() != 0
    {
        for i in 0..70i32 {
            *src.at(i) = 0;
        }
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
        return FALSE;
    }
    for i in 0..70i32 {
        *src.at(i) = crate::gl!(queue.slots[crate::gl!(&queue.sendSlot).read_volatile()][i]);
    }
    crate::gl!(&queue.sendSlot).write_volatile(crate::gl!(&queue.sendSlot).read_volatile() + 1);
    crate::gl!(&queue.sendSlot)
        .write_volatile((crate::gl!(&queue.sendSlot).read_volatile() as i32 % 32) as u8);
    crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() - 1);
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    TRUE
}
pub fn RfuSendQueue_Dequeue(
    queue: &crate::global::Global<RfuSendQueue>,
    src: crate::global::Loan<'_, u8>,
) -> u8 {
    if crate::gl!(&queue.recvSlot).read_volatile() == crate::gl!(&queue.sendSlot).read_volatile()
        || crate::gl!(&queue.full).read_volatile() != 0
    {
        return FALSE;
    }
    let imeBak: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    for i in 0..COMM_SLOT_LENGTH {
        *src.at(i) = crate::gl!(queue.slots[crate::gl!(&queue.sendSlot).read_volatile()][i]);
    }
    crate::gl!(&queue.sendSlot).write_volatile(crate::gl!(&queue.sendSlot).read_volatile() + 1);
    crate::gl!(&queue.sendSlot)
        .write_volatile((crate::gl!(&queue.sendSlot).read_volatile() as i32 % 40) as u8);
    crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() - 1);
    crate::global::Link::<u16>::io(67109384_).write_volatile(imeBak);
    TRUE
}
pub fn RfuBackupQueue_Enqueue(
    queue: &crate::global::Global<RfuBackupQueue>,
    data: crate::global::Loan<'_, u8>,
) {
    if *data.at(1) == 0 {
        RfuBackupQueue_Dequeue(queue, crate::global::Link::NULL);
    } else {
        for i in 0..COMM_SLOT_LENGTH {
            crate::gl!(queue.slots[crate::gl!(&queue.recvSlot).read_volatile()][i] = *data.at(i));
        }
        crate::gl!(&queue.recvSlot).write_volatile(crate::gl!(&queue.recvSlot).read_volatile() + 1);
        crate::gl!(&queue.recvSlot)
            .write_volatile((crate::gl!(&queue.recvSlot).read_volatile() as i32 % 2) as u8);
        if crate::gl!(&queue.count).read_volatile() < BACKUP_QUEUE_NUM_SLOTS {
            crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() + 1);
        } else {
            crate::gl!(&queue.sendSlot).write_volatile(crate::gl!(&queue.recvSlot).read_volatile());
        }
    }
}
pub fn RfuBackupQueue_Dequeue(
    queue: &crate::global::Global<RfuBackupQueue>,
    src: crate::global::Loan<'_, u8>,
) -> u8 {
    if crate::gl!(&queue.count).read_volatile() == 0 {
        return FALSE;
    }
    if !src.is_null() {
        for i in 0..COMM_SLOT_LENGTH {
            *src.at(i) = crate::gl!(queue.slots[crate::gl!(&queue.sendSlot).read_volatile()][i]);
        }
    }
    crate::gl!(&queue.sendSlot).write_volatile(crate::gl!(&queue.sendSlot).read_volatile() + 1);
    crate::gl!(&queue.sendSlot)
        .write_volatile((crate::gl!(&queue.sendSlot).read_volatile() as i32 % 2) as u8);
    crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() - 1);
    TRUE
}
fn RfuUnusedQueue_Enqueue(
    queue: &crate::global::Global<RfuUnusedQueue>,
    data: crate::global::Loan<'_, u8>,
) {
    if crate::gl!(&queue.count).read_volatile() < UNUSED_QUEUE_NUM_SLOTS as u8 {
        for i in 0..UNUSED_QUEUE_SLOT_LENGTH {
            crate::gl!(queue.slots[crate::gl!(&queue.recvSlot).read_volatile()][i] = *data.at(i));
        }
        crate::gl!(&queue.recvSlot).write_volatile(crate::gl!(&queue.recvSlot).read_volatile() + 1);
        crate::gl!(&queue.recvSlot)
            .write_volatile((crate::gl!(&queue.recvSlot).read_volatile() as i32 % 2) as u8);
        crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() + 1);
    } else {
        crate::gl!(&queue.full).write_volatile(TRUE);
    }
}
fn RfuUnusedQueue_Dequeue(
    queue: &crate::global::Global<RfuUnusedQueue>,
    dest: crate::global::Loan<'_, u8>,
) -> u8 {
    if crate::gl!(&queue.recvSlot).read_volatile() == crate::gl!(&queue.sendSlot).read_volatile()
        || crate::gl!(&queue.full).read_volatile() != 0
    {
        return FALSE;
    }
    for i in 0..UNUSED_QUEUE_SLOT_LENGTH {
        *dest.at(i) = crate::gl!(queue.slots[crate::gl!(&queue.sendSlot).read_volatile()][i]);
    }
    crate::gl!(&queue.sendSlot).write_volatile(crate::gl!(&queue.sendSlot).read_volatile() + 1);
    crate::gl!(&queue.sendSlot)
        .write_volatile((crate::gl!(&queue.sendSlot).read_volatile() as i32 % 2) as u8);
    crate::gl!(&queue.count).write_volatile(crate::gl!(&queue.count).read_volatile() - 1);
    TRUE
}
fn PopulateArrayWithSequence(arr: crate::global::Loan<'_, u8>, mode: u8) {
    let mut i: i32 = 0;
    let mut rval: u8 = 0;
    let mut total: u16 = 0;
    match mode {
        0 => {
            i = 0;
            while i < SEQ_ARRAY_MAX_SIZE {
                *arr.at(i) = i as u8 + 1;
                total += i as u16 + 1;
                i += 1;
            }
            *(arr.at(i)).cast::<u16>() = total;
        }
        1 => {
            for i in 0..100i32 {
                *arr.at(i) = i as u8 + 1;
                total += i as u16 + 1;
            }
            *(arr.at(200)).cast::<u16>() = total;
        }
        2 => {
            i = 0;
            while i < SEQ_ARRAY_MAX_SIZE {
                rval = Random() as u8;
                *arr.at(i) = rval;
                total += rval as u16;
                i += 1;
            }
            *(arr.at(i)).cast::<u16>() = total;
        }
        3 => {
            i = 0;
            while i < SEQ_ARRAY_MAX_SIZE {
                *arr.at(i) = i as u8 + 1 + sSequenceArrayValOffset.get();
                total += (i as u16 + 1 + sSequenceArrayValOffset.get() as u16) & 0xFF;
                i += 1;
            }
            *(arr.at(i)).cast::<u16>() = total;
            sSequenceArrayValOffset.set(sSequenceArrayValOffset.get() + 1);
        }
        _ => {}
    }
}
fn PkmnStrToASCII(asciiStr: crate::global::Loan<'_, u8>, pkmnStr: crate::global::Loan<'_, u8>) {
    let mut i: i32 = 0;
    while *pkmnStr.at(i) != EOS {
        *asciiStr.at(i) = sWireless_RSEtoASCIITable[*pkmnStr.at(i)];
        i += 1;
    }
    *asciiStr.at(i) = 0;
}
fn ASCIIToPkmnStr(pkmnStr: crate::global::Loan<'_, u8>, asciiStr: crate::global::Loan<'_, u8>) {
    let mut i: i32 = 0;
    while *asciiStr.at(i) != 0 {
        *pkmnStr.at(i) = sWireless_ASCIItoRSETable[*asciiStr.at(i)];
        i += 1;
    }
    *pkmnStr.at(i) = EOS;
}
fn GetConnectedChildStrength(maxFlags: u8) -> u8 {
    let mut flagCount: u8 = 0;
    let mut flags: u32 = crate::gl!((gRfuLinkStatus.r()).connSlotFlag) as u32;
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        for i in 0..4u8 {
            if flags & 1 != 0 {
                if maxFlags as i32 == flagCount as i32 + 1 {
                    return crate::gl!((gRfuLinkStatus.r()).strength[i]);
                    break;
                }
                flagCount += 1;
            }
            flags >>= 1;
        }
    } else {
        for i in 0..4u8 {
            if flags & 1 != 0 {
                return crate::gl!((gRfuLinkStatus.r()).strength[i]);
            }
            flags >>= 1;
        }
    }
    0
}
pub fn InitHostRfuGameData(
    data: &crate::global::Global<RfuGameData>,
    activity: u8,
    startedActivity: u32,
    mut partnerInfo: i32,
) {
    let mut i: i32 = 0;
    while i < 2 {
        crate::gl!(
            data.compatibility.playerTrainerId[i] =
                crate::gl!((crate::save_blocks::save2()).playerTrainerId[i])
        );
        i += 1;
    }
    for i in 0..(RFU_CHILD_MAX as i32) {
        crate::gl!(data.partnerInfo[i] = partnerInfo as u8);
        partnerInfo >>= 8;
    }
    crate::gl!(data.set_playerGender(crate::gl!((crate::save_blocks::save2()).playerGender)));
    crate::gl!(data.set_activity(activity));
    crate::gl!(data.set_startedActivity(startedActivity as u8));
    crate::gl!(data.compatibility.set_language(GAME_LANGUAGE as u16));
    crate::gl!(data.compatibility.set_version(GAME_VERSION as u16));
    crate::gl!(data.compatibility.set_hasNews(FALSE as u16));
    crate::gl!(data.compatibility.set_hasCard(FALSE as u16));
    crate::gl!(data.compatibility.set_unknown(FALSE as u16));
    crate::gl!(
        data.compatibility
            .set_canLinkNationally(FlagGet(FLAG_IS_CHAMPION) as u16)
    );
    crate::gl!(
        data.compatibility
            .set_hasNationalDex(IsNationalPokedexEnabled() as u16)
    );
    crate::gl!(
        data.compatibility
            .set_gameClear(FlagGet(FLAG_SYS_GAME_CLEAR) as u16)
    );
}
pub fn Rfu_GetCompatiblePlayerData(
    gameData: crate::global::Loan<'_, RfuGameData>,
    username: crate::global::Loan<'_, u8>,
    idx: u8,
) -> u8 {
    let mut retVal: u8 = 0;
    if crate::gl!(lman.parent_child) == MODE_PARENT {
        retVal = TRUE;
        if IsRfuSerialNumberValid(crate::gl!((gRfuLinkStatus.r()).partner[idx].serialNo) as u32)
            != 0
            && shr_i32(
                crate::gl!((gRfuLinkStatus.r()).getNameFlag) as i32,
                idx as u32,
            ) & 1
                != 0
        {
            crate::c::copy(
                gameData.cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[idx].gname[0]))
                    .cast::<u8>(),
                RFU_GAME_NAME_LENGTH,
            );
            crate::c::copy(
                username.cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[idx].uname[0]))
                    .cast::<u8>(),
                RFU_USER_NAME_LENGTH,
            );
        } else {
            crate::c::fill(gameData.cast::<u8>(), 0, RFU_GAME_NAME_LENGTH);
            crate::c::fill(username.cast::<u8>(), 0, RFU_USER_NAME_LENGTH);
        }
    } else {
        retVal = FALSE;
        if IsRfuSerialNumberValid(crate::gl!((gRfuLinkStatus.r()).partner[idx].serialNo) as u32)
            != 0
        {
            crate::c::copy(
                gameData.cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[idx].gname[0]))
                    .cast::<u8>(),
                RFU_GAME_NAME_LENGTH,
            );
            crate::c::copy(
                username.cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[idx].uname[0]))
                    .cast::<u8>(),
                RFU_USER_NAME_LENGTH,
            );
        } else {
            crate::c::fill(gameData.cast::<u8>(), 0, RFU_GAME_NAME_LENGTH);
            crate::c::fill(username.cast::<u8>(), 0, RFU_USER_NAME_LENGTH);
        }
    }
    retVal
}
pub fn Rfu_GetWonderDistributorPlayerData(
    gameData: crate::global::Loan<'_, RfuGameData>,
    username: crate::global::Loan<'_, u8>,
    idx: u8,
) -> u8 {
    let mut retVal: u8 = FALSE;
    if crate::gl!((gRfuLinkStatus.r()).partner[idx].serialNo) == RFU_SERIAL_WONDER_DISTRIBUTOR {
        crate::c::copy(
            gameData.cast::<u8>(),
            crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[idx].gname[0]))
                .cast::<u8>(),
            RFU_GAME_NAME_LENGTH,
        );
        crate::c::copy(
            username.cast::<u8>(),
            crate::global::Loan::to(crate::gl!(&(gRfuLinkStatus.r()).partner[idx].uname[0]))
                .cast::<u8>(),
            RFU_USER_NAME_LENGTH,
        );
        retVal = TRUE;
    } else {
        crate::c::fill(gameData.cast::<u8>(), 0, RFU_GAME_NAME_LENGTH);
        crate::c::fill(username.cast::<u8>(), 0, RFU_USER_NAME_LENGTH);
    }
    retVal
}
pub fn CopyHostRfuGameDataAndUsername(
    gameData: crate::global::Loan<'_, RfuGameData>,
    username: crate::global::Loan<'_, u8>,
) {
    crate::c::copy(
        gameData.cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&@at crate::link_rfu_2::gHostRfuGameData;)).cast::<u8>(),
        RFU_GAME_NAME_LENGTH,
    );
    crate::c::copy(
        username.cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&gHostRfuUsername[0])).cast::<u8>(),
        RFU_USER_NAME_LENGTH,
    );
}
#[unsafe(no_mangle)]
pub fn CreateWirelessStatusIndicatorSprite(mut x: u8, mut y: u8) {
    let mut sprId: u8 = 0;
    if x == 0 && y == 0 {
        x = 231;
        y = 8;
    }
    if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
        sprId = CreateSprite(
            crate::global::Rom::of(&*sWirelessStatusIndicatorSpriteTemplate),
            x as i16,
            y as i16,
            0,
        );
        {
            let gl_i0 = sValidator;
            crate::gl!(gSprites[sprId].data[gl_i0] = STATUS_INDICATOR_ACTIVE)
        };
        {
            let gl_v = GetSpriteTileStartByTag(sWirelessStatusIndicatorSpriteSheet.tag) as i16;
            let gl_i1 = sTileStart;
            crate::gl!(gSprites[sprId].data[gl_i1] = gl_v)
        };
        crate::gl!(gSprites[sprId].set_invisible(TRUE as u16));
        gWirelessStatusIndicatorSpriteId.set(sprId);
    } else {
        gWirelessStatusIndicatorSpriteId.set(CreateSprite(
            crate::global::Rom::of(&*sWirelessStatusIndicatorSpriteTemplate),
            x as i16,
            y as i16,
            0,
        ));
        {
            let gl_i2 = gWirelessStatusIndicatorSpriteId.get();
            let gl_i3 = sValidator;
            crate::gl!(gSprites[gl_i2].data[gl_i3] = STATUS_INDICATOR_ACTIVE)
        };
        {
            let gl_v = GetSpriteTileStartByTag(sWirelessStatusIndicatorSpriteSheet.tag) as i16;
            let gl_i4 = gWirelessStatusIndicatorSpriteId.get();
            let gl_i5 = sTileStart;
            crate::gl!(gSprites[gl_i4].data[gl_i5] = gl_v)
        };
        crate::gl!(gSprites[gWirelessStatusIndicatorSpriteId.get()].set_invisible(TRUE as u16));
    }
}
pub fn DestroyWirelessStatusIndicatorSprite() {
    if ({
        let gl_i6 = gWirelessStatusIndicatorSpriteId.get();
        let gl_i7 = sValidator;
        crate::gl!(gSprites[gl_i6].data[gl_i7])
    }) == STATUS_INDICATOR_ACTIVE
    {
        {
            let gl_i8 = gWirelessStatusIndicatorSpriteId.get();
            let gl_i9 = sValidator;
            crate::gl!(gSprites[gl_i8].data[gl_i9] = 0)
        };
        DestroySprite({
            let gl_i10 = gWirelessStatusIndicatorSpriteId.get();
            crate::gl!(&gSprites[gl_i10])
        });
        crate::gl!(
            gMain.oamBuffer[125] = *crate::global::Rom::of(&crate::sprite::gDummyOamData)
                .link()
                .cast::<OamData>()
        );
        CpuSet(
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                    ((&raw const (*crate::c::view::<OamData, _>(&crate::sprite::gDummyOamData)))
                        .cast_mut() as *mut c_void)
                        .cast(),
                )
                }
            },
            {
                crate::global::Link::<u8>::video(
                    ((OAM as i32 as usize as *mut OamData).at(125)) as usize,
                )
                .cast()
            },
            4,
        );
    }
}
#[unsafe(no_mangle)]
pub fn LoadWirelessStatusIndicatorSpriteGfx() {
    if GetSpriteTileStartByTag(sWirelessStatusIndicatorSpriteSheet.tag) == 0xFFFF {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&*sWirelessStatusIndicatorSpriteSheet)
                .link()
                .r(),
        );
    }
    LoadSpritePalette(crate::global::Rom::of(&*sWirelessStatusIndicatorSpritePalette).link());
    gWirelessStatusIndicatorSpriteId.set(SPRITE_NONE);
}
fn GetParentSignalStrength() -> u8 {
    let mut flags: u8 = crate::gl!((gRfuLinkStatus.r()).connSlotFlag);
    for i in 0..RFU_CHILD_MAX {
        if flags as i32 & 1 != 0 {
            return crate::gl!((gRfuLinkStatus.r()).strength[i]);
        }
        flags >>= 1;
    }
    0
}
fn SetWirelessStatusIndicatorAnim(sprite: &crate::global::Global<Sprite>, animNum: i32) {
    if crate::gl!(sprite.data[sCurrAnimNum]) as i32 != animNum {
        crate::gl!(sprite.data[sCurrAnimNum] = animNum as i16);
        crate::gl!(sprite.data[sFrameDelay] = 0);
        crate::gl!(sprite.data[sFrameIdx] = 0);
    }
}
#[unsafe(no_mangle)]
pub fn UpdateWirelessStatusIndicatorSprite() {
    if gWirelessStatusIndicatorSpriteId.get() != SPRITE_NONE
        && ({
            let gl_i11 = gWirelessStatusIndicatorSpriteId.get();
            let gl_i12 = sValidator;
            crate::gl!(gSprites[gl_i11].data[gl_i12])
        }) == STATUS_INDICATOR_ACTIVE
    {
        let sprite: &crate::global::Global<Sprite> = {
            let gl_i13 = gWirelessStatusIndicatorSpriteId.get();
            crate::gl!(&gSprites[gl_i13])
        };
        let mut signalStrength: u8 = RFU_LINK_ICON_LEVEL4_MAX;
        let mut i: u8 = 0;
        if crate::gl!((gRfuLinkStatus.r()).parentChild) == MODE_PARENT {
            i = 0;
            while (i as i32) < GetLinkPlayerCount() as i32 - 1 {
                if signalStrength >= GetConnectedChildStrength(i + 1) {
                    signalStrength = GetConnectedChildStrength(i + 1);
                }
                i += 1;
            }
        } else {
            signalStrength = GetParentSignalStrength();
        }
        if IsRfuRecoveringFromLinkLoss() == TRUE {
            crate::gl!(sprite.data[sNextAnimNum] = WIRELESS_STATUS_ANIM_ERROR);
        } else if signalStrength <= RFU_LINK_ICON_LEVEL1_MAX {
            crate::gl!(sprite.data[sNextAnimNum] = WIRELESS_STATUS_ANIM_SEARCHING);
        } else if (RFU_LINK_ICON_LEVEL2_MIN..=RFU_LINK_ICON_LEVEL2_MAX).contains(&signalStrength) {
            crate::gl!(sprite.data[sNextAnimNum] = WIRELESS_STATUS_ANIM_1_BAR);
        } else if (RFU_LINK_ICON_LEVEL3_MIN..=RFU_LINK_ICON_LEVEL3_MAX).contains(&signalStrength) {
            crate::gl!(sprite.data[sNextAnimNum] = WIRELESS_STATUS_ANIM_2_BARS);
        } else if signalStrength >= RFU_LINK_ICON_LEVEL4_MIN {
            crate::gl!(sprite.data[sNextAnimNum] = WIRELESS_STATUS_ANIM_3_BARS);
        }
        if crate::gl!(sprite.data[sNextAnimNum]) != crate::gl!(sprite.data[sSavedAnimNum]) {
            SetWirelessStatusIndicatorAnim(sprite, crate::gl!(sprite.data[sNextAnimNum]) as i32);
            crate::gl!(sprite.data[sSavedAnimNum] = crate::gl!(sprite.data[sNextAnimNum]));
        }
        if unsafe {
            /* SAFETY: the game is the only user, as in C. */
            crate::gl!(sprite.anims)
                .at(crate::gl!(sprite.data[sCurrAnimNum]))
                .get()
                .at(crate::gl!(sprite.data[sFrameIdx]))
                .get()
                .frame
                .duration()
        } < crate::gl!(sprite.data[sFrameDelay]) as u32
        {
            crate::gl!(sprite.data[sFrameIdx] += 1);
            crate::gl!(sprite.data[sFrameDelay] = 0);
            if unsafe {
                /* SAFETY: the game is the only user, as in C. */
                crate::gl!(sprite.anims)
                    .at(crate::gl!(sprite.data[sCurrAnimNum]))
                    .get()
                    .at(crate::gl!(sprite.data[sFrameIdx]))
                    .get()
                    .r#type
            } == -2
            {
                crate::gl!(sprite.data[sFrameIdx] = 0);
            }
        } else {
            crate::gl!(sprite.data[sFrameDelay] += 1);
        }
        crate::gl!(gMain.oamBuffer[125] = *sWirelessStatusIndicatorOamData);
        crate::gl!(
            gMain.oamBuffer[125]
                .set_x(crate::gl!(sprite.x) as u32 + crate::gl!(sprite.centerToCornerVecX) as u32)
        );
        crate::gl!(
            gMain.oamBuffer[125]
                .set_y(crate::gl!(sprite.y) as u32 + crate::gl!(sprite.centerToCornerVecY) as u32)
        );
        crate::gl!(gMain.oamBuffer[125].set_paletteNum(crate::gl!(sprite.oam.paletteNum())));
        crate::gl!(gMain.oamBuffer[125].set_tileNum(
            crate::gl!(sprite.data[sTileStart]) as u16
                + unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    crate::gl!(sprite.anims)
                        .at(crate::gl!(sprite.data[sCurrAnimNum]))
                        .get()
                        .at(crate::gl!(sprite.data[sFrameIdx]))
                        .get()
                        .frame
                        .imageValue()
                } as u16,
        ));
        CpuSet(
            crate::global::Loan::to(crate::gl!(&gMain.oamBuffer[125])).cast(),
            {
                crate::global::Link::<u8>::video(
                    ((OAM as i32 as usize as *mut OamData).at(125)) as usize,
                )
                .cast()
            },
            4,
        );
        if RfuGetStatus() == RFU_STATUS_FATAL_ERROR {
            DestroyWirelessStatusIndicatorSprite();
        }
    }
}
fn CopyTrainerRecord(
    dest: &crate::global::Global<TrainerNameRecord>,
    trainerId: u32,
    name: crate::global::Loan<'_, u8>,
) {
    crate::gl!(dest.trainerId = trainerId);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&dest.trainerName[0])),
        name,
    );
}
fn NameIsNotEmpty(name: crate::global::Loan<'_, u8>) -> u32 {
    for i in 0..8i32 {
        if *name.at(i) != 0 {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub fn SaveLinkTrainerNames() {
    if gWirelessCommType.get() != 0 {
        let mut connectedTrainerRecordIndices: CArray<i32, 5> = zeroed();
        let newRecords: crate::global::Loan<'_, TrainerNameRecord> = AllocZeroed(240).cast();
        let mut i: i32 = 0;
        while i < GetLinkPlayerCount() as i32 {
            connectedTrainerRecordIndices[i] = -1;
            for j in 0..20i32 {
                if crate::gl!(gLinkPlayers[i].trainerId) as u16 as u32
                    == crate::gl!((crate::save_blocks::save1()).trainerNameRecords[j].trainerId)
                    && StringCompare(
                        crate::global::Loan::to(crate::gl!(&gLinkPlayers[i].name[0])),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save1()).trainerNameRecords[j].trainerName[0]
                        )),
                    ) == 0
                {
                    connectedTrainerRecordIndices[i] = j;
                }
            }
            i += 1;
        }
        let mut nextSpace: i32 = 0;
        i = 0;
        while i < GetLinkPlayerCount() as i32 {
            if i != GetMultiplayerId() as i32
                && crate::gl!(gLinkPlayers[i].language) != LANGUAGE_JAPANESE as u16
            {
                CopyTrainerRecord(
                    (newRecords.at(nextSpace)).r(),
                    crate::gl!(gLinkPlayers[i].trainerId) as u16 as u32,
                    crate::global::Loan::to(crate::gl!(&gLinkPlayers[i].name[0])),
                );
                if connectedTrainerRecordIndices[i] >= 0 {
                    crate::c::fill(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save1()).trainerNameRecords
                                [connectedTrainerRecordIndices[i]]
                                .trainerName[0]
                        ))
                        .cast::<u8>(),
                        0,
                        8,
                    );
                }
                nextSpace += 1;
            }
            i += 1;
        }
        for i in 0..20i32 {
            if NameIsNotEmpty(crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).trainerNameRecords[i].trainerName[0]
            ))) != 0
            {
                CopyTrainerRecord(
                    (newRecords.at(nextSpace)).r(),
                    crate::gl!((crate::save_blocks::save1()).trainerNameRecords[i].trainerId),
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save1()).trainerNameRecords[i].trainerName[0]
                    )),
                );
                if ({
                    nextSpace += 1;
                    nextSpace
                }) >= 20
                {
                    break;
                }
            }
        }
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).trainerNameRecords[0]
            ))
            .cast::<u8>(),
            newRecords.cast::<u8>(),
            240,
        );
        Free(newRecords.cast());
    }
}
pub fn PlayerHasMetTrainerBefore(id: u16, name: crate::global::Loan<'_, u8>) -> u32 {
    for i in 0..20i32 {
        if StringCompare(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).trainerNameRecords[i].trainerName[0]
            )),
            name,
        ) == 0
            && crate::gl!((crate::save_blocks::save1()).trainerNameRecords[i].trainerId)
                == id as u32
        {
            return TRUE as u32;
        }
        if NameIsNotEmpty(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).trainerNameRecords[i].trainerName[0]
        ))) == 0
        {
            return FALSE as u32;
        }
    }
    FALSE as u32
}
#[unsafe(no_mangle)]
pub fn WipeTrainerNameRecords() {
    for i in 0..20i32 {
        crate::gl!((crate::save_blocks::save1()).trainerNameRecords[i].trainerId = 0);
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save1()).trainerNameRecords[i].trainerName[0]
                    ))
                    .cast(),
                    0x1000004,
                );
            }
        }
    }
}
