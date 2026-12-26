//! Translated from `src/pokemon_jump.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_labels,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, HideBg,
    IsDma3ManagerBusyWithBgCopy, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::digit_obj_util::{
    DigitObjUtil_CreatePrinter, DigitObjUtil_Free, DigitObjUtil_Init, DigitObjUtil_PrintNumOn,
};
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::ffi::gSpecialVar_Result;
use crate::item::{AddBagItem, CheckBagHasSpace, CopyItemName, CopyItemNameHandlePlural};
use crate::link::gRecvCmds;
use crate::link::{
    GetLinkPlayerCount, GetMultiplayerId, IsLinkTaskFinished, SetCloseLinkCallback, gLinkPlayers,
    gReceivedRemoteLinkPlayers,
};
use crate::link_rfu_2::{Rfu_SendPacket, gRfu};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::menu::{
    AddTextPrinterParameterized3, CreateYesNoMenu, DecompressAndCopyTileDataToVram,
    EraseYesNoWindow, FreeTempTileDataBuffersIfPossible, Menu_ProcessInputNoWrapClearOnChoose,
    ResetBgPositions, ResetTempTileDataBuffers,
};
use crate::minigame_countdown::{IsMinigameCountdownRunning, StartMinigameCountdown};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::pokemon::{GetMonData2, GetMonSpritePalFromSpeciesAndPersonality, gPlayerParty};
use crate::random::Random;
use crate::save::Task_LinkFullSave;
use crate::script::ScriptContext_Enable;
use crate::sound::{
    FadeOutAndPlayNewMapMusic, FadeOutMapMusic, IsFanfareTaskInactive, IsNotWaitingForBGMStop,
    PlayFanfare, PlaySE,
};
use crate::sprite::CreateSprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, IndexOfSpritePaletteTag, LoadOam,
    ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::gStringVar1;
use crate::task::gTasks;
use crate::task::{DestroyTask, GetWordTaskArg, ResetTasks, RunTasks, SetWordTaskArg};
use crate::text_window::{
    DrawTextBorderOuter, LoadUserWindowBorderGfx_, LoadUserWindowBorderGfxOnBg, rbox_fill_rectangle,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ConvertIntToDecimalStringN` with this module's view of its types.
#[inline]
fn ConvertIntToDecimalStringN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: i32,
    a2: i32,
    a3: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::ConvertIntToDecimalStringN(a0 as _, a1, a2, a3).cast()
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `DynamicPlaceholderTextUtil_ExpandPlaceholders` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_ExpandPlaceholders(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
) -> crate::global::Link<u8> {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_ExpandPlaceholders(
            a0 as _,
            a1.rom().cast(),
        )
        .cast()
    }
}
/// `DynamicPlaceholderTextUtil_SetPlaceholderPtr` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_SetPlaceholderPtr(a0: u8, a1: crate::global::Link<u8>) {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            a0,
            a1.rom().cast(),
        );
    }
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
}
/// `HandleLoadSpecialPokePic` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LoadCompressedSpritePalette` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePalette(a0: &crate::global::Global<CompressedSpritePalette>) {
    crate::decompress::LoadCompressedSpritePalette(crate::global::View::of_cell(a0).cast());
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
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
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
const sState: usize = 0;
const sHopPos: usize = 1;
const sNumHops: usize = 2;
const sNumShakes: usize = 2;
const sOffset: usize = 7;
// Data tables (translate with cdata.py): sPokeJumpMons sPokeJumpLeaderFuncs sPokeJumpMemberFuncs sVineBaseSpeeds sVineSpeedDelays sSoundEffects sJumpOffsets sScoreBonuses sPrizeItems sPrizeQuantityData sPokeJumpPal1 sPokeJumpPal2 sVine1_Gfx sVine2_Gfx sVine3_Gfx sVine4_Gfx sStar_Gfx sCompressedSpriteSheets sSpritePalettes sOamData_JumpMon sSpriteTemplate_Vine1 sSpriteTemplate_Vine2 sSpriteTemplate_Vine3 sSpriteTemplate_Vine4 sSpriteTemplate_JumpMon sVineYCoords sVineXCoords sSpriteTemplates_Vine sOamData_JumpMon sOamData_Vine16x32 sOamData_Vine32x32 sOamData_Vine32x16 sAnims_Vine_Highest sAnims_Vine_Higher sAnims_Vine_High sAnims_Vine_Low sAnims_Vine_Lower sAnims_Vine_Lowest sAnims_VineTall_Highest sAnims_VineTall_Higher sAnims_VineTall_High sAnims_VineTall_Low sAnims_VineTall_Lower sAnims_VineTall_Lowest sAnims_Vine sAnims_VineTall sSpriteTemplate_Vine1 sSpriteTemplate_Vine2 sSpriteTemplate_Vine3 sSpriteTemplate_Vine4 sOamData_Star sAnim_Star_Still sAnim_Star_Spinning sAnims_Star sSpriteTemplate_Star sInterface_Pal sBg_Pal sBg_Gfx sBg_Tilemap sVenusaur_Pal sVenusaur_Gfx sVenusaur_Tilemap sBonuses_Pal sBonuses_Gfx sBonuses_Tilemap sBgTemplates sWindowTemplates sPokeJumpGfxFuncs sVenusaurStates sSpriteSheet_Digits sSpritePalette_Digits sPlayerNameWindowCoords_2Players sPlayerNameWindowCoords_3Players sPlayerNameWindowCoords_4Players sPlayerNameWindowCoords_5Players sPlayerNameWindowCoords sMonXCoords_2Players sMonXCoords_3Players sMonXCoords_4Players sMonXCoords_5Players sMonXCoords sWindowTemplate_Records sRecordsTexts

/// `struct PokemonJump`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonJump {
    pub exitCallback: Option<fn()>,
    pub taskId: u8,
    pub numPlayers: u8,
    pub multiplayerId: u8,
    pub startDelayTimer: u8,
    pub mainState: u16,
    pub helperState: u16,
    pub excellentsInRow: u16,
    pub excellentsInRowRecord: u16,
    pub gameOver: u32,
    pub vineState: u32,
    pub prevVineState: u32,
    pub vineSpeed: i32,
    pub vineSpeedAccel: u32,
    pub rngSeed: u32,
    pub nextVineSpeed: u32,
    pub linkTimer: i32,
    pub linkTimerLimit: u32,
    pub vineStateTimer: u16,
    pub ignoreJumpInput: u16,
    pub unused1: u16,
    pub unused2: u16,
    pub timer: u16,
    pub prizeItemId: u16,
    pub prizeItemQuantity: u16,
    pub playAgainComm: u16,
    pub unused3: u8,
    pub playAgainState: u8,
    pub allowVineUpdates: u8,
    pub isLeader: u8,
    pub funcActive: u8,
    pub allPlayersReady: u8,
    pub vineTimer: u16,
    pub nextFuncId: u8,
    pub showBonus: u8,
    pub vineSpeedDelay: u16,
    pub vineBaseSpeedIdx: u8,
    pub vineSpeedStage: u8,
    pub numPlayersAtPeak: i32,
    pub initScoreUpdate: u32,
    pub updateScore: u32,
    pub unused4: u32,
    pub giveBonus: u32,
    pub skipJumpUpdate: u32,
    pub atMaxSpeedStage: u32,
    pub comm: PokemonJump_CommData,
    pub atJumpPeak: CArray<u8, 5>,
    pub atJumpPeak2: CArray<u8, 5>,
    pub atJumpPeak3: CArray<u8, 5>,
    pub memberFuncIds: CArray<u8, 5>,
    pub playAgainStates: CArray<u16, 5>,
    pub jumpTimeStarts: CArray<u16, 5>,
    pub jumpGfx: PokemonJumpGfx,
    pub monInfo: CArray<PokemonJump_MonInfo, 5>,
    pub players: CArray<PokemonJump_Player, 5>,
    pub player: crate::global::Link<PokemonJump_Player>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonJump {}

unsafe impl Sync for PokemonJump {}

/// `struct PokemonJumpGfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonJumpGfx {
    pub funcFinished: u32,
    pub mainState: u16,
    pub taskId: u8,
    pub unused1: CArray<u8, 3>,
    pub resetVineState: u8,
    pub resetVineTimer: u8,
    pub vineState: u8,
    pub msgWindowState: u8,
    pub vinePalNumDownswing: u8,
    pub vinePalNumUpswing: u8,
    pub unused2: u16,
    pub msgWindowId: u16,
    pub fanfare: u16,
    pub bonusTimer: u32,
    pub nameWindowIds: CArray<u16, 5>,
    pub itemName: CArray<u8, 64>,
    pub itemQuantityStr: CArray<u8, 64>,
    pub prizeMsg: CArray<u8, 256>,
    pub tilemapBuffer: CArray<u16, 16384>,
    pub monSprites: CArray<crate::global::Link<Sprite>, 5>,
    pub starSprites: CArray<crate::global::Link<Sprite>, 5>,
    pub vineSprites: CArray<crate::global::Link<Sprite>, 8>,
    pub unused3: CArray<u8, 12>,
    pub monSpriteSubpriorities: CArray<u8, 5>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonJumpGfx {}

unsafe impl Sync for PokemonJumpGfx {}

/// `struct PokemonJump_MonInfo`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonJump_MonInfo {
    pub species: u16,
    pub otId: u32,
    pub personality: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonJump_MonInfo {}

unsafe impl Sync for PokemonJump_MonInfo {}

/// `struct PokemonJump_Player`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonJump_Player {
    pub jumpOffset: i32,
    pub jumpOffsetIdx: i32,
    pub unused: u32,
    pub monJumpType: u16,
    pub jumpTimeStart: u16,
    pub monState: u16,
    pub prevMonState: u16,
    pub jumpState: i32,
    pub funcFinished: u32,
    pub name: CArray<u8, 11>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonJump_Player {}

unsafe impl Sync for PokemonJump_Player {}

/// `struct PokemonJump_CommData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonJump_CommData {
    pub funcId: u8,
    pub receivedBonusFlags: u8,
    pub data: u16,
    pub jumpsInRow: u16,
    pub jumpScore: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonJump_CommData {}

unsafe impl Sync for PokemonJump_CommData {}

/// `struct MonInfoPacket`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MonInfoPacket {
    pub id: u8,
    pub species: u16,
    pub personality: u32,
    pub otId: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MonInfoPacket {}

unsafe impl Sync for MonInfoPacket {}

/// `struct UnusedPacket`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnusedPacket {
    pub id: u8,
    pub data: u32,
    pub filler: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for UnusedPacket {}

unsafe impl Sync for UnusedPacket {}

/// `struct LeaderStatePacket`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeaderStatePacket {
    pub id: u8,
    pub funcId: u8,
    pub monState: u8,
    bits_3: u8,
    pub jumpTimeStart: u16,
    pub vineTimer: u16,
    bits_8: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for LeaderStatePacket {}

impl LeaderStatePacket {
    #[inline(always)]
    pub fn receivedBonusFlags(&self) -> u8 {
        ((self.bits_3 as u32) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_receivedBonusFlags(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !0x1f) | (v & 0x1f);
    }
    #[inline(always)]
    pub fn jumpState(&self) -> u8 {
        ((self.bits_3 as u32 >> 5) & 0x7) as u8
    }
    #[inline(always)]
    pub fn set_jumpState(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !(0x7 << 5)) | ((v & 0x7) << 5);
    }
    #[inline(always)]
    pub fn jumpsInRow(&self) -> u32 {
        self.bits_8 & 0x7fff
    }
    #[inline(always)]
    pub fn set_jumpsInRow(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !0x7fff) | (v & 0x7fff);
    }
    #[inline(always)]
    pub fn jumpScore(&self) -> u32 {
        (self.bits_8 >> 15) & 0x1ffff
    }
    #[inline(always)]
    pub fn set_jumpScore(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !(0x1ffff << 15)) | ((v & 0x1ffff) << 15);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for LeaderStatePacket {}

unsafe impl Sync for LeaderStatePacket {}

/// `struct MemberStatePacket`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct MemberStatePacket {
    pub id: u8,
    pub monState: u8,
    pub jumpState: u8,
    pub funcFinished: u8,
    pub jumpTimeStart: u16,
    pub funcId: u8,
    pub playAgainState: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MemberStatePacket {}

unsafe impl Sync for MemberStatePacket {}

/// `__typeof__(sPokeJumpGfxFuncs[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sPokeJumpGfxFuncs_0_t {
    pub id: i32,
    pub func: Option<fn()>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPokeJumpGfxFuncs_0_t {}

unsafe impl Sync for sPokeJumpGfxFuncs_0_t {}

/// `struct PokemonJumpMons`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PokemonJumpMons {
    pub species: u16,
    pub jumpType: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonJumpMons {}

unsafe impl Sync for PokemonJumpMons {}

/// `__typeof__(sPrizeQuantityData[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sPrizeQuantityData_0_t {
    pub score: u32,
    pub quantity: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPrizeQuantityData_0_t {}

unsafe impl Sync for sPrizeQuantityData_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokemonJump>() == 33712);
    assert!(offset_of!(PokemonJump, exitCallback) == 0);
    assert!(offset_of!(PokemonJump, taskId) == 4);
    assert!(offset_of!(PokemonJump, numPlayers) == 5);
    assert!(offset_of!(PokemonJump, multiplayerId) == 6);
    assert!(offset_of!(PokemonJump, startDelayTimer) == 7);
    assert!(offset_of!(PokemonJump, mainState) == 8);
    assert!(offset_of!(PokemonJump, helperState) == 10);
    assert!(offset_of!(PokemonJump, excellentsInRow) == 12);
    assert!(offset_of!(PokemonJump, excellentsInRowRecord) == 14);
    assert!(offset_of!(PokemonJump, gameOver) == 16);
    assert!(offset_of!(PokemonJump, vineState) == 20);
    assert!(offset_of!(PokemonJump, prevVineState) == 24);
    assert!(offset_of!(PokemonJump, vineSpeed) == 28);
    assert!(offset_of!(PokemonJump, vineSpeedAccel) == 32);
    assert!(offset_of!(PokemonJump, rngSeed) == 36);
    assert!(offset_of!(PokemonJump, nextVineSpeed) == 40);
    assert!(offset_of!(PokemonJump, linkTimer) == 44);
    assert!(offset_of!(PokemonJump, linkTimerLimit) == 48);
    assert!(offset_of!(PokemonJump, vineStateTimer) == 52);
    assert!(offset_of!(PokemonJump, ignoreJumpInput) == 54);
    assert!(offset_of!(PokemonJump, unused1) == 56);
    assert!(offset_of!(PokemonJump, unused2) == 58);
    assert!(offset_of!(PokemonJump, timer) == 60);
    assert!(offset_of!(PokemonJump, prizeItemId) == 62);
    assert!(offset_of!(PokemonJump, prizeItemQuantity) == 64);
    assert!(offset_of!(PokemonJump, playAgainComm) == 66);
    assert!(offset_of!(PokemonJump, unused3) == 68);
    assert!(offset_of!(PokemonJump, playAgainState) == 69);
    assert!(offset_of!(PokemonJump, allowVineUpdates) == 70);
    assert!(offset_of!(PokemonJump, isLeader) == 71);
    assert!(offset_of!(PokemonJump, funcActive) == 72);
    assert!(offset_of!(PokemonJump, allPlayersReady) == 73);
    assert!(offset_of!(PokemonJump, vineTimer) == 74);
    assert!(offset_of!(PokemonJump, nextFuncId) == 76);
    assert!(offset_of!(PokemonJump, showBonus) == 77);
    assert!(offset_of!(PokemonJump, vineSpeedDelay) == 78);
    assert!(offset_of!(PokemonJump, vineBaseSpeedIdx) == 80);
    assert!(offset_of!(PokemonJump, vineSpeedStage) == 81);
    assert!(offset_of!(PokemonJump, numPlayersAtPeak) == 84);
    assert!(offset_of!(PokemonJump, initScoreUpdate) == 88);
    assert!(offset_of!(PokemonJump, updateScore) == 92);
    assert!(offset_of!(PokemonJump, unused4) == 96);
    assert!(offset_of!(PokemonJump, giveBonus) == 100);
    assert!(offset_of!(PokemonJump, skipJumpUpdate) == 104);
    assert!(offset_of!(PokemonJump, atMaxSpeedStage) == 108);
    assert!(offset_of!(PokemonJump, comm) == 112);
    assert!(offset_of!(PokemonJump, atJumpPeak) == 124);
    assert!(offset_of!(PokemonJump, atJumpPeak2) == 129);
    assert!(offset_of!(PokemonJump, atJumpPeak3) == 134);
    assert!(offset_of!(PokemonJump, memberFuncIds) == 139);
    assert!(offset_of!(PokemonJump, playAgainStates) == 144);
    assert!(offset_of!(PokemonJump, jumpTimeStarts) == 154);
    assert!(offset_of!(PokemonJump, jumpGfx) == 164);
    assert!(offset_of!(PokemonJump, monInfo) == 33448);
    assert!(offset_of!(PokemonJump, players) == 33508);
    assert!(offset_of!(PokemonJump, player) == 33708);
    assert!(size_of::<PokemonJumpGfx>() == 33284);
    assert!(offset_of!(PokemonJumpGfx, funcFinished) == 0);
    assert!(offset_of!(PokemonJumpGfx, mainState) == 4);
    assert!(offset_of!(PokemonJumpGfx, taskId) == 6);
    assert!(offset_of!(PokemonJumpGfx, unused1) == 7);
    assert!(offset_of!(PokemonJumpGfx, resetVineState) == 10);
    assert!(offset_of!(PokemonJumpGfx, resetVineTimer) == 11);
    assert!(offset_of!(PokemonJumpGfx, vineState) == 12);
    assert!(offset_of!(PokemonJumpGfx, msgWindowState) == 13);
    assert!(offset_of!(PokemonJumpGfx, vinePalNumDownswing) == 14);
    assert!(offset_of!(PokemonJumpGfx, vinePalNumUpswing) == 15);
    assert!(offset_of!(PokemonJumpGfx, unused2) == 16);
    assert!(offset_of!(PokemonJumpGfx, msgWindowId) == 18);
    assert!(offset_of!(PokemonJumpGfx, fanfare) == 20);
    assert!(offset_of!(PokemonJumpGfx, bonusTimer) == 24);
    assert!(offset_of!(PokemonJumpGfx, nameWindowIds) == 28);
    assert!(offset_of!(PokemonJumpGfx, itemName) == 38);
    assert!(offset_of!(PokemonJumpGfx, itemQuantityStr) == 102);
    assert!(offset_of!(PokemonJumpGfx, prizeMsg) == 166);
    assert!(offset_of!(PokemonJumpGfx, tilemapBuffer) == 422);
    assert!(offset_of!(PokemonJumpGfx, monSprites) == 33192);
    assert!(offset_of!(PokemonJumpGfx, starSprites) == 33212);
    assert!(offset_of!(PokemonJumpGfx, vineSprites) == 33232);
    assert!(offset_of!(PokemonJumpGfx, unused3) == 33264);
    assert!(offset_of!(PokemonJumpGfx, monSpriteSubpriorities) == 33276);
    assert!(size_of::<PokemonJump_MonInfo>() == 12);
    assert!(offset_of!(PokemonJump_MonInfo, species) == 0);
    assert!(offset_of!(PokemonJump_MonInfo, otId) == 4);
    assert!(offset_of!(PokemonJump_MonInfo, personality) == 8);
    assert!(size_of::<PokemonJump_Player>() == 40);
    assert!(offset_of!(PokemonJump_Player, jumpOffset) == 0);
    assert!(offset_of!(PokemonJump_Player, jumpOffsetIdx) == 4);
    assert!(offset_of!(PokemonJump_Player, unused) == 8);
    assert!(offset_of!(PokemonJump_Player, monJumpType) == 12);
    assert!(offset_of!(PokemonJump_Player, jumpTimeStart) == 14);
    assert!(offset_of!(PokemonJump_Player, monState) == 16);
    assert!(offset_of!(PokemonJump_Player, prevMonState) == 18);
    assert!(offset_of!(PokemonJump_Player, jumpState) == 20);
    assert!(offset_of!(PokemonJump_Player, funcFinished) == 24);
    assert!(offset_of!(PokemonJump_Player, name) == 28);
    assert!(size_of::<PokemonJump_CommData>() == 12);
    assert!(offset_of!(PokemonJump_CommData, funcId) == 0);
    assert!(offset_of!(PokemonJump_CommData, receivedBonusFlags) == 1);
    assert!(offset_of!(PokemonJump_CommData, data) == 2);
    assert!(offset_of!(PokemonJump_CommData, jumpsInRow) == 4);
    assert!(offset_of!(PokemonJump_CommData, jumpScore) == 8);
    assert!(size_of::<MonInfoPacket>() == 12);
    assert!(offset_of!(MonInfoPacket, id) == 0);
    assert!(offset_of!(MonInfoPacket, species) == 2);
    assert!(offset_of!(MonInfoPacket, personality) == 4);
    assert!(offset_of!(MonInfoPacket, otId) == 8);
    assert!(size_of::<UnusedPacket>() == 12);
    assert!(offset_of!(UnusedPacket, id) == 0);
    assert!(offset_of!(UnusedPacket, data) == 4);
    assert!(offset_of!(UnusedPacket, filler) == 8);
    assert!(size_of::<LeaderStatePacket>() == 12);
    assert!(offset_of!(LeaderStatePacket, id) == 0);
    assert!(offset_of!(LeaderStatePacket, funcId) == 1);
    assert!(offset_of!(LeaderStatePacket, monState) == 2);
    assert!(offset_of!(LeaderStatePacket, bits_3) == 3);
    assert!(offset_of!(LeaderStatePacket, jumpTimeStart) == 4);
    assert!(offset_of!(LeaderStatePacket, vineTimer) == 6);
    assert!(offset_of!(LeaderStatePacket, bits_8) == 8);
    assert!(size_of::<MemberStatePacket>() == 12);
    assert!(offset_of!(MemberStatePacket, id) == 0);
    assert!(offset_of!(MemberStatePacket, monState) == 1);
    assert!(offset_of!(MemberStatePacket, jumpState) == 2);
    assert!(offset_of!(MemberStatePacket, funcFinished) == 3);
    assert!(offset_of!(MemberStatePacket, jumpTimeStart) == 4);
    assert!(offset_of!(MemberStatePacket, funcId) == 6);
    assert!(offset_of!(MemberStatePacket, playAgainState) == 8);
    assert!(size_of::<sPokeJumpGfxFuncs_0_t>() == 8);
    assert!(offset_of!(sPokeJumpGfxFuncs_0_t, id) == 0);
    assert!(offset_of!(sPokeJumpGfxFuncs_0_t, func) == 4);
    assert!(size_of::<PokemonJumpMons>() == 4);
    assert!(offset_of!(PokemonJumpMons, species) == 0);
    assert!(offset_of!(PokemonJumpMons, jumpType) == 2);
    assert!(size_of::<sPrizeQuantityData_0_t>() == 8);
    assert!(offset_of!(sPrizeQuantityData_0_t, score) == 0);
    assert!(offset_of!(sPrizeQuantityData_0_t, quantity) == 4);
};

const BG_BONUSES: u8 = 1;
const BG_INTERFACE: u8 = 0;
const BG_SCENERY: u8 = 3;
const BG_VENUSAUR: u8 = 2;
const DATAIDX_GAME_STRUCT: u8 = 14;
const FUNC_ASK_PLAY_AGAIN: u8 = 4;
const FUNC_EXIT: u8 = 6;
const FUNC_GAME_INTRO: u8 = 0;
const FUNC_GAME_OVER: u8 = 3;
const FUNC_GAME_ROUND: u8 = 2;
const FUNC_GIVE_PRIZE: u8 = 7;
const FUNC_NONE: u8 = 9;
const FUNC_RESET_GAME: u8 = 5;
const FUNC_SAVE: u8 = 8;
const FUNC_WAIT_ROUND: u8 = 1;
const F_SE_FAIL: i32 = 2;
const F_SE_JUMP: i32 = 1;
const GFXFUNC_COUNTDOWN: i32 = 9;
const GFXFUNC_ERASE_MSG: i32 = 6;
const GFXFUNC_ERASE_NAMES: i32 = 3;
const GFXFUNC_MSG_COMM_STANDBY: i32 = 8;
const GFXFUNC_MSG_PLAYER_DROPPED: i32 = 7;
const GFXFUNC_MSG_PLAY_AGAIN: i32 = 4;
const GFXFUNC_MSG_SAVING: i32 = 5;
const GFXFUNC_SHOW_NAMES: i32 = 1;
const GFXFUNC_SHOW_NAMES_HIGHLIGHT: i32 = 2;
const GFXTAG_COUNTDOWN: u16 = 9;
const JUMPSTATE_FAILURE: i32 = 2;
const JUMPSTATE_NONE: i32 = 0;
const JUMPSTATE_SUCCESS: i32 = 1;
const JUMP_PEAK: i32 = -30;
const LINK_INTERVAL_LONG: i32 = 5;
const LINK_INTERVAL_MEDIUM: i32 = 4;
const LINK_INTERVAL_NONE: i32 = 0;
const LINK_INTERVAL_SHORT: i32 = 3;
const LINK_TIMER_STOPPED: u32 = 4369;
const MAX_JUMPS: u16 = 9999;
const MAX_JUMP_SCORE: u32 = 0x18696;
const MONSTATE_HIT: u16 = 2;
const MONSTATE_JUMP: u16 = 1;
const MONSTATE_NORMAL: u16 = 0;
const NUM_VINESTATES: i32 = 10;
const NUM_WINDOWS: u32 = 2;
const PACKET_LEADER_STATE: u8 = 3;
const PACKET_MEMBER_STATE: u8 = 4;
const PACKET_MON_INFO: u8 = 1;
const PACKET_UNUSED: u8 = 2;
const PALTAG_1: u16 = 5;
const PALTAG_2: u16 = 6;
const PALTAG_COUNTDOWN: u16 = 7;
const PLAY_AGAIN_NO: u8 = 1;
const PLAY_AGAIN_YES: u8 = 2;
const VINE_HIGHEST: u32 = 0;
const VINE_LOWEST: i32 = 5;
const VINE_SPRITES_PER_SIDE: i32 = 4;
const VINE_UPSWING_HIGH: u32 = 8;
const VINE_UPSWING_LOW: u32 = 7;
const VINE_UPSWING_LOWER: u32 = 6;
const WIN_POINTS: u8 = 0;
const WIN_TIMES: u8 = 1;

static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::pokemon_jump::sBgTemplates).cast());
static sBg_Gfx: Table<CArray<u32, 139>> =
    Table((&raw const crate::data::pokemon_jump::sBg_Gfx).cast());
static sBg_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_jump::sBg_Pal).cast());
static sBg_Tilemap: Table<CArray<u32, 108>> =
    Table((&raw const crate::data::pokemon_jump::sBg_Tilemap).cast());
static sBonuses_Gfx: Table<CArray<u32, 684>> =
    Table((&raw const crate::data::pokemon_jump::sBonuses_Gfx).cast());
static sBonuses_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_jump::sBonuses_Pal).cast());
static sBonuses_Tilemap: Table<CArray<u32, 331>> =
    Table((&raw const crate::data::pokemon_jump::sBonuses_Tilemap).cast());
static sCompressedSpriteSheets: Table<CArray<CompressedSpriteSheet, 5>> =
    Table((&raw const crate::data::pokemon_jump::sCompressedSpriteSheets).cast());
static sInterface_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_jump::sInterface_Pal).cast());
static sJumpOffsets: Table<CArray<CArray<i8, 48>, 3>> =
    Table((&raw const crate::data::pokemon_jump::sJumpOffsets).cast());
static sMonXCoords: Table<CArray<crate::global::Link<i16>, 4>> =
    Table((&raw const crate::data::pokemon_jump::sMonXCoords).cast());
static sPlayerNameWindowCoords: Table<CArray<crate::global::Link<u16>, 4>> =
    Table((&raw const crate::data::pokemon_jump::sPlayerNameWindowCoords).cast());
static sPokeJumpGfxFuncs: Table<CArray<sPokeJumpGfxFuncs_0_t, 10>> =
    Table((&raw const crate::data::pokemon_jump::sPokeJumpGfxFuncs).cast());
static sPokeJumpLeaderFuncs: Table<CArray<Option<fn() -> u32>, 9>> =
    Table((&raw const crate::data::pokemon_jump::sPokeJumpLeaderFuncs).cast());
static sPokeJumpMemberFuncs: Table<CArray<Option<fn() -> u32>, 9>> =
    Table((&raw const crate::data::pokemon_jump::sPokeJumpMemberFuncs).cast());
static sPokeJumpMons: Table<CArray<PokemonJumpMons, 100>> =
    Table((&raw const crate::data::pokemon_jump::sPokeJumpMons).cast());
static sPrizeItems: Table<CArray<u16, 8>> =
    Table((&raw const crate::data::pokemon_jump::sPrizeItems).cast());
static sPrizeQuantityData: Table<CArray<sPrizeQuantityData_0_t, 5>> =
    Table((&raw const crate::data::pokemon_jump::sPrizeQuantityData).cast());
static sRecordsTexts: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::pokemon_jump::sRecordsTexts).cast());
static sScoreBonuses: Table<CArray<i32, 6>> =
    Table((&raw const crate::data::pokemon_jump::sScoreBonuses).cast());
static sSoundEffects: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::pokemon_jump::sSoundEffects).cast());
static sSpritePalette_Digits: Table<SpritePalette> =
    Table((&raw const crate::data::pokemon_jump::sSpritePalette_Digits).cast());
static sSpritePalettes: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::pokemon_jump::sSpritePalettes).cast());
static sSpriteSheet_Digits: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokemon_jump::sSpriteSheet_Digits).cast());
static sSpriteTemplate_JumpMon: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_jump::sSpriteTemplate_JumpMon).cast());
static sSpriteTemplate_Star: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_jump::sSpriteTemplate_Star).cast());
static sSpriteTemplates_Vine: Table<CArray<crate::global::Link<SpriteTemplate>, 4>> =
    Table((&raw const crate::data::pokemon_jump::sSpriteTemplates_Vine).cast());
static sVenusaurStates: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::pokemon_jump::sVenusaurStates).cast());
static sVenusaur_Gfx: Table<CArray<u32, 596>> =
    Table((&raw const crate::data::pokemon_jump::sVenusaur_Gfx).cast());
static sVenusaur_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_jump::sVenusaur_Pal).cast());
static sVenusaur_Tilemap: Table<CArray<u32, 238>> =
    Table((&raw const crate::data::pokemon_jump::sVenusaur_Tilemap).cast());
static sVineBaseSpeeds: Table<CArray<u16, 8>> =
    Table((&raw const crate::data::pokemon_jump::sVineBaseSpeeds).cast());
static sVineSpeedDelays: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::pokemon_jump::sVineSpeedDelays).cast());
static sVineXCoords: Table<CArray<i16, 8>> =
    Table((&raw const crate::data::pokemon_jump::sVineXCoords).cast());
static sVineYCoords: Table<CArray<CArray<i16, 10>, 4>> =
    Table((&raw const crate::data::pokemon_jump::sVineYCoords).cast());
static sWindowTemplate_Records: Table<WindowTemplate> =
    Table((&raw const crate::data::pokemon_jump::sWindowTemplate_Records).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::pokemon_jump::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokemonJump: crate::global::Slot<PokemonJump> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokemonJumpGfx: crate::global::Slot<PokemonJumpGfx> = crate::global::Slot::new();

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Link<u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}

pub fn StartPokemonJump(partyId: u16, exitCallback: Option<fn()>) {
    let mut taskId: u8 = 0;
    if gReceivedRemoteLinkPlayers.get() != 0 {
        sPokemonJump.alloc(33712);
        if !sPokemonJump.link().is_null() {
            ResetTasks();
            taskId = CreateTask(Some(Task_StartPokemonJump), 1);
            crate::gl!((sPokemonJump.r()).mainState = 0);
            crate::gl!((sPokemonJump.r()).exitCallback = exitCallback);
            crate::gl!((sPokemonJump.r()).taskId = taskId);
            crate::gl!((sPokemonJump.r()).multiplayerId = GetMultiplayerId());
            InitJumpMonInfo(
                crate::gl!(
                    &(sPokemonJump.r()).monInfo[crate::gl!((sPokemonJump.r()).multiplayerId)]
                ),
                crate::gl!(&gPlayerParty[partyId]),
            );
            InitGame(sPokemonJump.r());
            SetWordTaskArg(taskId, 2, sPokemonJump.ptr() as usize as u32);
            SetMainCallback2(Some(CB2_PokemonJump));
            return;
        }
    }
    SetMainCallback2(exitCallback);
}
fn FreePokemonJump() {
    FreeWindowsAndDigitObj();
    Free(sPokemonJump.link().cast());
}
fn InitGame(jump: &crate::global::Global<PokemonJump>) {
    crate::gl!(jump.numPlayers = GetLinkPlayerCount());
    crate::gl!(jump.comm.funcId = FUNC_RESET_GAME);
    crate::gl!(jump.comm.data = 0);
    InitPlayerAndJumpTypes();
    ResetForNewGame(jump);
    if crate::gl!(jump.numPlayers) == MAX_RFU_PLAYERS as u8 {
        IncrementGamesWithMaxPlayers();
    }
}
fn ResetForNewGame(jump: &crate::global::Global<PokemonJump>) {
    crate::gl!(jump.vineState = VINE_UPSWING_LOWER);
    crate::gl!(jump.prevVineState = VINE_UPSWING_LOWER);
    crate::gl!(jump.vineTimer = 0);
    crate::gl!(jump.vineSpeed = 0);
    crate::gl!(jump.updateScore = FALSE as u32);
    crate::gl!(jump.isLeader = (GetMultiplayerId() == 0) as u8);
    crate::gl!(jump.mainState = 0);
    crate::gl!(jump.helperState = 0);
    crate::gl!(jump.excellentsInRow = 0);
    crate::gl!(jump.excellentsInRowRecord = 0);
    crate::gl!(jump.initScoreUpdate = FALSE as u32);
    crate::gl!(jump.unused2 = 0);
    crate::gl!(jump.unused3 = 0);
    crate::gl!(jump.numPlayersAtPeak = 0);
    crate::gl!(jump.allowVineUpdates = FALSE);
    crate::gl!(jump.allPlayersReady = FALSE);
    crate::gl!(jump.funcActive = TRUE);
    crate::gl!(jump.comm.jumpScore = 0);
    crate::gl!(jump.comm.receivedBonusFlags = 0);
    crate::gl!(jump.comm.jumpsInRow = 0);
    crate::gl!(jump.unused4 = TRUE as u32);
    crate::gl!(jump.showBonus = FALSE);
    crate::gl!(jump.skipJumpUpdate = FALSE as u32);
    crate::gl!(jump.giveBonus = FALSE as u32);
    crate::gl!(jump.linkTimer = 0);
    crate::gl!(jump.linkTimerLimit = 0);
    ResetPlayersForNewGame();
    ResetPlayersJumpStates();
    for i in 0..MAX_RFU_PLAYERS {
        crate::gl!(jump.atJumpPeak[i] = FALSE);
        crate::gl!(jump.jumpTimeStarts[i] = 0);
    }
}
fn InitPlayerAndJumpTypes() {
    let mut index: i32 = 0;
    for i in 0..MAX_RFU_PLAYERS {
        index = GetPokemonJumpSpeciesIdx(crate::gl!((sPokemonJump.r()).monInfo[i].species)) as i32;
        crate::gl!((sPokemonJump.r()).players[i].monJumpType = sPokeJumpMons[index].jumpType);
    }
    crate::gl!(
        (sPokemonJump.r()).player = crate::global::Loan::to(crate::gl!(
            &(sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)]
        ))
    );
}
fn ResetPlayersForNewGame() {
    for i in 0..MAX_RFU_PLAYERS {
        crate::gl!((sPokemonJump.r()).players[i].jumpTimeStart = 0);
        crate::gl!((sPokemonJump.r()).players[i].monState = MONSTATE_NORMAL);
        crate::gl!((sPokemonJump.r()).players[i].prevMonState = MONSTATE_NORMAL);
        crate::gl!((sPokemonJump.r()).players[i].jumpOffset = 0);
        crate::gl!((sPokemonJump.r()).players[i].jumpOffsetIdx = 2147483647);
        crate::gl!((sPokemonJump.r()).players[i].jumpState = JUMPSTATE_NONE);
        crate::gl!((sPokemonJump.r()).memberFuncIds[i] = FUNC_NONE);
    }
}
fn GetPokemonJumpSpeciesIdx(species: u16) -> i16 {
    for i in 0..100u32 {
        if sPokeJumpMons[i].species == species {
            return i as i16;
        }
    }
    -1
}
fn InitJumpMonInfo(
    monInfo: &crate::global::Global<PokemonJump_MonInfo>,
    mon: &crate::global::Global<Pokemon>,
) {
    crate::gl!(monInfo.species = GetMonData2(mon, MON_DATA_SPECIES) as u16);
    crate::gl!(monInfo.otId = GetMonData2(mon, MON_DATA_OT_ID));
    crate::gl!(monInfo.personality = GetMonData2(mon, MON_DATA_PERSONALITY));
}
pub(crate) fn VBlankCB_PokemonJump() {
    TransferPlttBuffer();
    LoadOam();
    ProcessSpriteCopyRequests();
}
pub(crate) fn CB2_PokemonJump() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn SetPokeJumpTask(func: Option<fn(u8)>) {
    crate::gl!((sPokemonJump.r()).taskId = CreateTask(func, 1));
    crate::gl!((sPokemonJump.r()).mainState = 0);
}
pub(crate) fn Task_StartPokemonJump(taskId: u8) {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            SetVBlankCallback(None);
            ResetSpriteData();
            FreeAllSpritePalettes();
            SetTaskWithPokeJumpStruct(Some(Task_CommunicateMonInfo), 5);
            FadeOutMapMusic(4);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        1 => {
            if FuncIsActiveTask(Some(Task_CommunicateMonInfo)) == 0 {
                StartPokeJumpGfx(crate::gl!(&(sPokemonJump.r()).jumpGfx));
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        2 => {
            if IsPokeJumpGfxFuncFinished() == 0 && IsNotWaitingForBGMStop() == TRUE {
                FadeOutAndPlayNewMapMusic(MUS_RG_POKE_JUMP, 8);
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        3 => {
            if IsLinkTaskFinished() != 0 {
                BlendPalettes(PALETTES_ALL, 16, 0);
                BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
                SetVBlankCallback(Some(VBlankCB_PokemonJump));
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        4 => {
            UpdatePaletteFade();
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sPokemonJump.r()).startDelayTimer = 0);
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        5 => {
            crate::gl!((sPokemonJump.r()).startDelayTimer += 1);
            if crate::gl!((sPokemonJump.r()).startDelayTimer) >= 20 {
                if crate::gl!((sPokemonJump.r()).isLeader) != 0 {
                    SetPokeJumpTask(Some(Task_PokemonJump_Leader));
                } else {
                    SetPokeJumpTask(Some(Task_PokemonJump_Member));
                }
                InitVineState();
                DestroyTask(taskId);
            }
        }
        _ => {}
    }
}
fn SetLinkTimeInterval(intervalId: i32) {
    if intervalId == LINK_INTERVAL_NONE {
        crate::gl!((sPokemonJump.r()).linkTimerLimit = LINK_TIMER_STOPPED);
        crate::gl!((sPokemonJump.r()).linkTimer = 1);
    } else {
        crate::gl!(
            (sPokemonJump.r()).linkTimerLimit = shl_i32(1, intervalId as u32 - 1) as u32 - 1
        );
        crate::gl!((sPokemonJump.r()).linkTimer = 0);
    }
}
fn SetFunc_Leader(funcId: u8) {
    crate::gl!((sPokemonJump.r()).comm.funcId = funcId);
    crate::gl!((sPokemonJump.r()).mainState = 0);
    crate::gl!((sPokemonJump.r()).helperState = 0);
    crate::gl!((sPokemonJump.r()).funcActive = TRUE);
    crate::gl!((sPokemonJump.r()).allPlayersReady = FALSE);
    let mut i: i32 = 1;
    while i < crate::gl!((sPokemonJump.r()).numPlayers) as i32 {
        crate::gl!((sPokemonJump.r()).players[i].funcFinished = FALSE as u32);
        i += 1;
    }
}
pub(crate) fn RecvLinkData_Leader() {
    let mut monState: u16 = 0;
    let mut funcId: u8 = 0;
    let mut playAgainState: u16 = 0;
    let mut i: i32 = 1;
    let mut numReady: i32 = 0;
    while i < crate::gl!((sPokemonJump.r()).numPlayers) as i32 {
        monState = crate::gl!((sPokemonJump.r()).players[i].monState);
        if RecvPacket_MemberStateToLeader(
            crate::gl!(&(sPokemonJump.r()).players[i]),
            i,
            crate::global::Loan::of(&mut funcId),
            crate::global::Loan::of(&mut playAgainState),
        ) != 0
        {
            crate::gl!((sPokemonJump.r()).playAgainStates[i] = playAgainState);
            crate::gl!((sPokemonJump.r()).memberFuncIds[i] = funcId);
            crate::gl!((sPokemonJump.r()).players[i].prevMonState = monState);
        }
        if crate::gl!((sPokemonJump.r()).players[i].funcFinished) != 0
            && crate::gl!((sPokemonJump.r()).memberFuncIds[i])
                == crate::gl!((sPokemonJump.r()).comm.funcId)
        {
            numReady += 1;
        }
        i += 1;
    }
    if numReady == crate::gl!((sPokemonJump.r()).numPlayers) as i32 - 1 {
        crate::gl!((sPokemonJump.r()).allPlayersReady = TRUE);
    }
}
pub(crate) fn Task_PokemonJump_Leader(taskId: u8) {
    RecvLinkData_Leader();
    TryUpdateScore();
    if crate::gl!((sPokemonJump.r()).funcActive) == 0
        && crate::gl!((sPokemonJump.r()).allPlayersReady) != 0
    {
        SetFunc_Leader(crate::gl!((sPokemonJump.r()).nextFuncId));
        SetLinkTimeInterval(LINK_INTERVAL_SHORT);
    }
    if crate::gl!((sPokemonJump.r()).funcActive) == TRUE
        && sPokeJumpLeaderFuncs[crate::gl!((sPokemonJump.r()).comm.funcId)]
            .unwrap_or_else(|| crate::c::missing())()
            == 0
    {
        crate::gl!((sPokemonJump.r()).funcActive = FALSE);
        crate::gl!(
            (sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)].funcFinished =
                TRUE as u32
        );
    }
    UpdateGame();
    SendLinkData_Leader();
}
pub(crate) fn SendLinkData_Leader() {
    if crate::gl!((sPokemonJump.r()).linkTimer) == 0 {
        SendPacket_LeaderState(
            crate::gl!(&(sPokemonJump.r()).players[0]),
            crate::gl!(&(sPokemonJump.r()).comm),
        );
    }
    if crate::gl!((sPokemonJump.r()).linkTimerLimit) != LINK_TIMER_STOPPED {
        crate::gl!((sPokemonJump.r()).linkTimer += 1);
        crate::gl!(
            (sPokemonJump.r()).linkTimer &= crate::gl!((sPokemonJump.r()).linkTimerLimit) as i32
        );
    }
}
fn SetFunc_Member(funcId: u8) {
    crate::gl!((sPokemonJump.r()).comm.funcId = funcId);
    crate::gl!((sPokemonJump.r()).mainState = 0);
    crate::gl!((sPokemonJump.r()).helperState = 0);
    crate::gl!((sPokemonJump.r()).funcActive = TRUE);
    crate::gl!(
        (sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)].funcFinished =
            FALSE as u32
    );
}
pub(crate) fn RecvLinkData_Member() {
    let mut monState: u16 = 0;
    let mut leaderData: PokemonJump_CommData = zeroed();
    monState = crate::gl!((sPokemonJump.r()).players[0].monState);
    if RecvPacket_LeaderState(
        crate::gl!(&(sPokemonJump.r()).players[0]),
        crate::global::lend(&mut leaderData),
    ) != 0
    {
        if crate::gl!(
            (sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)].funcFinished
        ) == TRUE as u32
            && leaderData.funcId != crate::gl!((sPokemonJump.r()).comm.funcId)
        {
            SetFunc_Member(leaderData.funcId);
        }
        if crate::gl!((sPokemonJump.r()).comm.jumpScore) != leaderData.jumpScore {
            crate::gl!((sPokemonJump.r()).comm.jumpScore = leaderData.jumpScore);
            crate::gl!((sPokemonJump.r()).updateScore = TRUE as u32);
            crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags = leaderData.receivedBonusFlags);
            if crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags) != 0 {
                crate::gl!((sPokemonJump.r()).showBonus = TRUE);
            } else {
                crate::gl!((sPokemonJump.r()).showBonus = FALSE);
            }
        }
        crate::gl!((sPokemonJump.r()).comm.data = leaderData.data);
        crate::gl!((sPokemonJump.r()).comm.jumpsInRow = leaderData.jumpsInRow);
        crate::gl!((sPokemonJump.r()).players[0].prevMonState = monState);
    }
    let mut i: i32 = 1;
    while i < crate::gl!((sPokemonJump.r()).numPlayers) as i32 {
        if i != crate::gl!((sPokemonJump.r()).multiplayerId) as i32 {
            monState = crate::gl!((sPokemonJump.r()).players[i].monState);
            if RecvPacket_MemberStateToMember(crate::gl!(&(sPokemonJump.r()).players[i]), i) != 0 {
                crate::gl!((sPokemonJump.r()).players[i].prevMonState = monState);
            }
        }
        i += 1;
    }
}
pub(crate) fn Task_PokemonJump_Member(taskId: u8) {
    RecvLinkData_Member();
    if crate::gl!((sPokemonJump.r()).funcActive) != 0
        && sPokeJumpMemberFuncs[crate::gl!((sPokemonJump.r()).comm.funcId)]
            .unwrap_or_else(|| crate::c::missing())()
            == 0
    {
        crate::gl!((sPokemonJump.r()).funcActive = FALSE);
        crate::gl!(
            (sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)].funcFinished =
                TRUE as u32
        );
        SetLinkTimeInterval(LINK_INTERVAL_SHORT);
    }
    UpdateGame();
    SendLinkData_Member();
}
pub(crate) fn SendLinkData_Member() {
    if crate::gl!((sPokemonJump.r()).linkTimer) == 0 {
        SendPacket_MemberState(
            crate::gl!(&(sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)]),
            crate::gl!((sPokemonJump.r()).comm.funcId),
            crate::gl!((sPokemonJump.r()).playAgainComm),
        );
    }
    if crate::gl!((sPokemonJump.r()).linkTimerLimit) != LINK_TIMER_STOPPED {
        crate::gl!((sPokemonJump.r()).linkTimer += 1);
        crate::gl!(
            (sPokemonJump.r()).linkTimer &= crate::gl!((sPokemonJump.r()).linkTimerLimit) as i32
        );
    }
}
pub(crate) fn GameIntro_Leader() -> u32 {
    'l1: {
        let sw1: u16 = crate::gl!((sPokemonJump.r()).mainState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            SetLinkTimeInterval(LINK_INTERVAL_SHORT);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        if fall || sw1 == 1 {
            if DoGameIntro() == 0 {
                crate::gl!((sPokemonJump.r()).comm.data = crate::gl!((sPokemonJump.r()).vineTimer));
                crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_WAIT_ROUND);
                return FALSE as u32;
            }
            break 'l1;
        }
    }
    TRUE as u32
}
pub(crate) fn GameIntro_Member() -> u32 {
    'l1: {
        let sw1: u16 = crate::gl!((sPokemonJump.r()).mainState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            SetLinkTimeInterval(LINK_INTERVAL_NONE);
            crate::gl!(
                (sPokemonJump.r()).rngSeed = crate::gl!((sPokemonJump.r()).comm.data) as u32
            );
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        if fall || sw1 == 1 {
            return DoGameIntro();
        }
    }
    TRUE as u32
}
pub(crate) fn WaitRound_Leader() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            ResetPlayersJumpStates();
            SetLinkTimeInterval(LINK_INTERVAL_LONG);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        1 if crate::gl!((sPokemonJump.r()).allPlayersReady) != 0 => {
            crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_GAME_ROUND);
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn WaitRound_Member() -> u32 {
    'l1: {
        let sw1: u16 = crate::gl!((sPokemonJump.r()).mainState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            ResetPlayersJumpStates();
            SetLinkTimeInterval(LINK_INTERVAL_NONE);
            crate::gl!((sPokemonJump.r()).vineTimer = crate::gl!((sPokemonJump.r()).comm.data));
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        if fall || sw1 == 1 {
            if AreLinkQueuesEmpty() != 0 {
                return FALSE as u32;
            }
            break 'l1;
        }
    }
    TRUE as u32
}
pub(crate) fn GameRound_Leader() -> u32 {
    if HandleSwingRound() == 0 {
        crate::gl!((sPokemonJump.r()).comm.data = crate::gl!((sPokemonJump.r()).vineTimer));
        crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_WAIT_ROUND);
    } else if UpdateVineHitStates() != 0 {
        return TRUE as u32;
    } else {
        ResetVineAfterHit();
        crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_GAME_OVER);
    }
    FALSE as u32
}
pub(crate) fn GameRound_Member() -> u32 {
    if HandleSwingRound() == 0 {
    } else if UpdateVineHitStates() != 0 {
        return TRUE as u32;
    } else {
        ResetVineAfterHit();
    }
    FALSE as u32
}
pub(crate) fn GameOver_Leader() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            UpdateVineHitStates();
            if AllPlayersJumpedOrHit() != 0 {
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        1 => {
            if DoVineHitEffect() == 0 {
                if HasEnoughScoreForPrize() != 0 {
                    crate::gl!((sPokemonJump.r()).comm.data = GetPrizeData());
                    crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_GIVE_PRIZE);
                } else if crate::gl!((sPokemonJump.r()).comm.jumpsInRow) >= 200 {
                    crate::gl!(
                        (sPokemonJump.r()).comm.data =
                            crate::gl!((sPokemonJump.r()).excellentsInRowRecord)
                    );
                    crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_SAVE);
                } else {
                    crate::gl!(
                        (sPokemonJump.r()).comm.data =
                            crate::gl!((sPokemonJump.r()).excellentsInRowRecord)
                    );
                    crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_ASK_PLAY_AGAIN);
                }
                crate::gl!((sPokemonJump.r()).mainState += 1);
                return FALSE as u32;
            }
        }
        2 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn GameOver_Member() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            if UpdateVineHitStates() == 0 {
                ResetVineAfterHit();
            }
            if AllPlayersJumpedOrHit() != 0 {
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        1 => {
            if DoVineHitEffect() == 0 {
                crate::gl!((sPokemonJump.r()).mainState += 1);
                return FALSE as u32;
            }
        }
        2 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn AskPlayAgain_Leader() -> u32 {
    'l1: {
        let sw1: u16 = crate::gl!((sPokemonJump.r()).mainState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            SetLinkTimeInterval(LINK_INTERVAL_MEDIUM);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        if fall || sw1 == 1 {
            if DoPlayAgainPrompt() == 0 {
                TryUpdateRecords(
                    crate::gl!((sPokemonJump.r()).comm.jumpScore),
                    crate::gl!((sPokemonJump.r()).comm.jumpsInRow),
                    crate::gl!((sPokemonJump.r()).comm.data),
                );
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!((sPokemonJump.r()).allPlayersReady) != 0 {
                if ShouldPlayAgain() != 0 {
                    crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_RESET_GAME);
                } else {
                    crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_EXIT);
                }
                crate::gl!((sPokemonJump.r()).mainState += 1);
                return FALSE as u32;
            }
            break 'l1;
        }
        if sw1 == 3 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
pub(crate) fn AskPlayAgain_Member() -> u32 {
    'l1: {
        let sw1: u16 = crate::gl!((sPokemonJump.r()).mainState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            SetLinkTimeInterval(LINK_INTERVAL_NONE);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        if fall || sw1 == 1 {
            if DoPlayAgainPrompt() == 0 {
                TryUpdateRecords(
                    crate::gl!((sPokemonJump.r()).comm.jumpScore),
                    crate::gl!((sPokemonJump.r()).comm.jumpsInRow),
                    crate::gl!((sPokemonJump.r()).comm.data),
                );
                crate::gl!(
                    (sPokemonJump.r()).playAgainComm =
                        crate::gl!((sPokemonJump.r()).playAgainState) as u16
                );
                return FALSE as u32;
            }
            break 'l1;
        }
    }
    TRUE as u32
}
pub(crate) fn ResetGame_Leader() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            if CloseMessageAndResetScore() == 0 {
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        1 if crate::gl!((sPokemonJump.r()).allPlayersReady) != 0 => {
            ResetForNewGame(sPokemonJump.r());
            crate::gl!((sPokemonJump.r()).rngSeed = Random() as u32);
            crate::gl!(
                (sPokemonJump.r()).comm.data = crate::gl!((sPokemonJump.r()).rngSeed) as u16
            );
            crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_GAME_INTRO);
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn ResetGame_Member() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            if CloseMessageAndResetScore() == 0 {
                ResetForNewGame(sPokemonJump.r());
                crate::gl!((sPokemonJump.r()).mainState += 1);
                return FALSE as u32;
            }
        }
        1 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn ExitGame() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            crate::gl!((sPokemonJump.r()).mainState = 1);
        }
        1 => {
            SetLinkTimeInterval(LINK_INTERVAL_NONE);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        2 if ClosePokeJumpLink() == 0 => {
            SetMainCallback2(crate::gl!((sPokemonJump.r()).exitCallback));
            FreePokemonJump();
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn GivePrize_Leader() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            SetLinkTimeInterval(LINK_INTERVAL_MEDIUM);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        1 if TryGivePrize() == 0 => {
            crate::gl!(
                (sPokemonJump.r()).comm.data = crate::gl!((sPokemonJump.r()).excellentsInRowRecord)
            );
            crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_SAVE);
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn GivePrize_Member() -> u32 {
    SetLinkTimeInterval(LINK_INTERVAL_NONE);
    if TryGivePrize() == 0 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn SavePokeJump() -> u32 {
    match crate::gl!((sPokemonJump.r()).mainState) {
        0 => {
            TryUpdateRecords(
                crate::gl!((sPokemonJump.r()).comm.jumpScore),
                crate::gl!((sPokemonJump.r()).comm.jumpsInRow),
                crate::gl!((sPokemonJump.r()).comm.data),
            );
            SetUpPokeJumpGfxFuncById(GFXFUNC_MSG_SAVING);
            crate::gl!((sPokemonJump.r()).mainState += 1);
        }
        1 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                SetLinkTimeInterval(LINK_INTERVAL_NONE);
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        2 => {
            if AreLinkQueuesEmpty() != 0 {
                CreateTask(Some(Task_LinkFullSave), 6);
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        3 => {
            if FuncIsActiveTask(Some(Task_LinkFullSave)) == 0 {
                ClearMessageWindow();
                crate::gl!((sPokemonJump.r()).mainState += 1);
            }
        }
        4 if RemoveMessageWindow() == 0 => {
            crate::gl!((sPokemonJump.r()).nextFuncId = FUNC_ASK_PLAY_AGAIN);
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn DoGameIntro() -> u32 {
    match crate::gl!((sPokemonJump.r()).helperState) {
        0 => {
            SetUpPokeJumpGfxFuncById(GFXFUNC_SHOW_NAMES_HIGHLIGHT);
            ResetMonSpriteSubpriorities();
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        1 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                StartMonIntroBounce(crate::gl!((sPokemonJump.r()).multiplayerId) as i32);
                crate::gl!((sPokemonJump.r()).timer = 0);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        2 => {
            if ({
                crate::gl!((sPokemonJump.r()).timer += 1);
                crate::gl!((sPokemonJump.r()).timer)
            }) > 120
            {
                SetUpPokeJumpGfxFuncById(GFXFUNC_ERASE_NAMES);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        3 => {
            if IsPokeJumpGfxFuncFinished() != TRUE as u32 && IsMonIntroBounceActive() != TRUE as i32
            {
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        4 => {
            SetUpPokeJumpGfxFuncById(GFXFUNC_COUNTDOWN);
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        5 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                DisallowVineUpdates();
                SetUpResetVineGfx();
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        6 => {
            if ResetVineGfx() == 0 {
                AllowVineUpdates();
                ResetVineState();
                crate::gl!((sPokemonJump.r()).helperState += 1);
                return FALSE as u32;
            }
        }
        7 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
fn HandleSwingRound() -> u32 {
    UpdateVineState();
    if crate::gl!((sPokemonJump.r()).ignoreJumpInput) != 0 {
        crate::gl!((sPokemonJump.r()).ignoreJumpInput = FALSE as u16);
        return FALSE as u32;
    }
    'l1: {
        let sw1: u16 = crate::gl!((sPokemonJump.r()).helperState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            if IsPlayersMonState(MONSTATE_NORMAL) != 0 {
                crate::gl!((sPokemonJump.r()).helperState += 1);
            } else {
                break 'l1;
            }
        }
        if fall || sw1 == 1 {
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                SetMonStateJump();
                SetLinkTimeInterval(LINK_INTERVAL_SHORT);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if IsPlayersMonState(MONSTATE_JUMP) == TRUE as u32 {
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if IsPlayersMonState(MONSTATE_NORMAL) == TRUE as u32 {
                crate::gl!((sPokemonJump.r()).helperState = 0);
            }
            break 'l1;
        }
    }
    TRUE as u32
}
fn DoVineHitEffect() -> u32 {
    let mut i: i32 = 0;
    match crate::gl!((sPokemonJump.r()).helperState) {
        0 => {
            i = 0;
            while i < crate::gl!((sPokemonJump.r()).numPlayers) as i32 {
                if IsMonHitShakeActive(i) == TRUE as i32 {
                    return TRUE as u32;
                }
                i += 1;
            }
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        1 => {
            i = 0;
            while i < crate::gl!((sPokemonJump.r()).numPlayers) as i32 {
                if crate::gl!((sPokemonJump.r()).players[i].monState) == MONSTATE_HIT {
                    StartMonHitFlash(i as u8);
                }
                i += 1;
            }
            SetUpPokeJumpGfxFuncById(GFXFUNC_SHOW_NAMES);
            crate::gl!((sPokemonJump.r()).timer = 0);
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        2 => {
            if ({
                crate::gl!((sPokemonJump.r()).timer += 1);
                crate::gl!((sPokemonJump.r()).timer)
            }) > 100
            {
                SetUpPokeJumpGfxFuncById(GFXFUNC_ERASE_NAMES);
                crate::gl!((sPokemonJump.r()).timer = 0);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        3 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                StopMonHitFlash();
                crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags = 0);
                ResetPlayersMonState();
                crate::gl!((sPokemonJump.r()).helperState += 1);
                return FALSE as u32;
            }
        }
        4 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn TryGivePrize() -> u32 {
    'l1: {
        match crate::gl!((sPokemonJump.r()).helperState) {
            0 => {
                UnpackPrizeData(
                    crate::gl!((sPokemonJump.r()).comm.data),
                    crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).prizeItemId)),
                    crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).prizeItemQuantity)),
                );
                PrintPrizeMessage(
                    crate::gl!((sPokemonJump.r()).prizeItemId),
                    crate::gl!((sPokemonJump.r()).prizeItemQuantity),
                );
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
            1 | 4 => {
                if DoPrizeMessageAndFanfare() == 0 {
                    crate::gl!((sPokemonJump.r()).timer = 0);
                    crate::gl!((sPokemonJump.r()).helperState += 1);
                }
            }
            2 | 5 => {
                crate::gl!((sPokemonJump.r()).timer += 1);
                if crate::gl!(gMain.newKeys) as i32 & 3 != 0
                    || crate::gl!((sPokemonJump.r()).timer) > 180
                {
                    ClearMessageWindow();
                    crate::gl!((sPokemonJump.r()).helperState += 1);
                }
            }
            3 => {
                if RemoveMessageWindow() == 0 {
                    crate::gl!(
                        (sPokemonJump.r()).prizeItemQuantity = GetQuantityLimitedByBag(
                            crate::gl!((sPokemonJump.r()).prizeItemId),
                            crate::gl!((sPokemonJump.r()).prizeItemQuantity),
                        )
                    );
                    if crate::gl!((sPokemonJump.r()).prizeItemQuantity) != 0
                        && AddBagItem(
                            crate::gl!((sPokemonJump.r()).prizeItemId),
                            crate::gl!((sPokemonJump.r()).prizeItemQuantity),
                        ) != 0
                    {
                        if CheckBagHasSpace(crate::gl!((sPokemonJump.r()).prizeItemId), 1) == 0 {
                            PrintPrizeFilledBagMessage(crate::gl!((sPokemonJump.r()).prizeItemId));
                            crate::gl!((sPokemonJump.r()).helperState = 4);
                        } else {
                            crate::gl!((sPokemonJump.r()).helperState = 6);
                            break 'l1;
                        }
                    } else {
                        PrintNoRoomForPrizeMessage(crate::gl!((sPokemonJump.r()).prizeItemId));
                        crate::gl!((sPokemonJump.r()).helperState = 4);
                    }
                }
            }
            6 if RemoveMessageWindow() == 0 => {
                return FALSE as u32;
            }
            _ => {}
        }
    }
    TRUE as u32
}
fn DoPlayAgainPrompt() -> u32 {
    let mut input: i8 = 0;
    match crate::gl!((sPokemonJump.r()).helperState) {
        0 => {
            SetUpPokeJumpGfxFuncById(GFXFUNC_MSG_PLAY_AGAIN);
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        1 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        2 => {
            input = HandlePlayAgainInput();
            match input {
                MENU_B_PRESSED | 1 => {
                    crate::gl!((sPokemonJump.r()).playAgainState = PLAY_AGAIN_NO);
                    SetUpPokeJumpGfxFuncById(GFXFUNC_ERASE_MSG);
                    crate::gl!((sPokemonJump.r()).helperState += 1);
                }
                0 => {
                    crate::gl!((sPokemonJump.r()).playAgainState = PLAY_AGAIN_YES);
                    SetUpPokeJumpGfxFuncById(GFXFUNC_ERASE_MSG);
                    crate::gl!((sPokemonJump.r()).helperState += 1);
                }
                _ => {}
            }
        }
        3 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        4 => {
            SetUpPokeJumpGfxFuncById(GFXFUNC_MSG_COMM_STANDBY);
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        5 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                crate::gl!((sPokemonJump.r()).helperState += 1);
                return FALSE as u32;
            }
        }
        6 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
fn ClosePokeJumpLink() -> u32 {
    match crate::gl!((sPokemonJump.r()).helperState) {
        0 => {
            ClearMessageWindow();
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        1 => {
            if RemoveMessageWindow() == 0 {
                SetUpPokeJumpGfxFuncById(GFXFUNC_MSG_PLAYER_DROPPED);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        2 => {
            if IsPokeJumpGfxFuncFinished() == 0 {
                crate::gl!((sPokemonJump.r()).timer = 0);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        3 => {
            if ({
                crate::gl!((sPokemonJump.r()).timer += 1);
                crate::gl!((sPokemonJump.r()).timer)
            }) > 120
            {
                BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        4 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetCloseLinkCallback();
                crate::gl!((sPokemonJump.r()).helperState += 1);
            }
        }
        5 if gReceivedRemoteLinkPlayers.get() == 0 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
fn CloseMessageAndResetScore() -> u32 {
    match crate::gl!((sPokemonJump.r()).helperState) {
        0 => {
            ClearMessageWindow();
            PrintScore(0);
            crate::gl!((sPokemonJump.r()).helperState += 1);
        }
        1 => {
            if RemoveMessageWindow() == 0 {
                crate::gl!((sPokemonJump.r()).helperState += 1);
                return FALSE as u32;
            }
        }
        2 => {
            return FALSE as u32;
        }
        _ => {}
    }
    TRUE as u32
}
pub(crate) fn Task_CommunicateMonInfo(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let jump: &crate::global::Global<PokemonJump> =
        crate::global::cell(
            GetWordTaskArg(taskId, DATAIDX_GAME_STRUCT) as usize as *mut PokemonJump
        );
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            for i in 0..MAX_RFU_PLAYERS {
                *data.at(i + 2) = FALSE as i16;
            }
            *data += 1;
        }
        if fall || sw1 == 1 {
            SendPacket_MonInfo(crate::gl!(&jump.monInfo[crate::gl!(jump.multiplayerId)]));
            for i in 0..MAX_RFU_PLAYERS {
                if *data.at(i + 2) == 0 && RecvPacket_MonInfo(i, crate::gl!(&jump.monInfo[i])) != 0
                {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&jump.players[i].name[0])),
                        crate::global::Loan::to(crate::gl!(&gLinkPlayers[i].name[0])),
                    );
                    *data.at(i + 2) = TRUE as i16;
                    *data.at(1) += 1;
                    if *data.at(1) == crate::gl!(jump.numPlayers) as i16 {
                        InitPlayerAndJumpTypes();
                        DestroyTask(taskId);
                        break;
                    }
                }
            }
            break 'l1;
        }
    }
}
fn SetTaskWithPokeJumpStruct(func: Option<fn(u8)>, taskPriority: u8) {
    let taskId: u8 = CreateTask(func, taskPriority);
    SetWordTaskArg(
        taskId,
        DATAIDX_GAME_STRUCT,
        sPokemonJump.ptr() as usize as u32,
    );
}
fn InitVineState() {
    crate::gl!((sPokemonJump.r()).vineTimer = 0);
    crate::gl!((sPokemonJump.r()).vineState = VINE_UPSWING_LOWER);
    crate::gl!((sPokemonJump.r()).vineStateTimer = 0);
    crate::gl!((sPokemonJump.r()).vineSpeed = 0);
    crate::gl!((sPokemonJump.r()).ignoreJumpInput = FALSE as u16);
    crate::gl!((sPokemonJump.r()).gameOver = FALSE as u32);
}
fn ResetVineState() {
    crate::gl!((sPokemonJump.r()).vineTimer = 0);
    crate::gl!((sPokemonJump.r()).vineStateTimer = 1791);
    crate::gl!((sPokemonJump.r()).vineState = VINE_UPSWING_LOW);
    crate::gl!((sPokemonJump.r()).ignoreJumpInput = FALSE as u16);
    crate::gl!((sPokemonJump.r()).gameOver = FALSE as u32);
    crate::gl!((sPokemonJump.r()).vineSpeedStage = 0);
    crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx = 0);
    crate::gl!((sPokemonJump.r()).vineSpeedAccel = 0);
    crate::gl!((sPokemonJump.r()).vineSpeedDelay = 0);
    crate::gl!((sPokemonJump.r()).atMaxSpeedStage = FALSE as u32);
    UpdateVineSpeed();
}
fn UpdateVineState() {
    if crate::gl!((sPokemonJump.r()).allowVineUpdates) != 0 {
        crate::gl!((sPokemonJump.r()).vineTimer += 1);
        crate::gl!((sPokemonJump.r()).vineStateTimer += GetVineSpeed() as u16);
        if crate::gl!((sPokemonJump.r()).vineStateTimer) >= 2559 {
            crate::gl!((sPokemonJump.r()).vineStateTimer -= 2559);
        }
        crate::gl!((sPokemonJump.r()).prevVineState = crate::gl!((sPokemonJump.r()).vineState));
        crate::gl!(
            (sPokemonJump.r()).vineState =
                (crate::gl!((sPokemonJump.r()).vineStateTimer) >> 8) as u32
        );
        if crate::gl!((sPokemonJump.r()).vineState) > VINE_UPSWING_LOWER
            && crate::gl!((sPokemonJump.r()).prevVineState) < VINE_UPSWING_LOW
        {
            crate::gl!((sPokemonJump.r()).ignoreJumpInput += 1);
            UpdateVineSpeed();
        }
    }
}
fn GetVineSpeed() -> i32 {
    if crate::gl!((sPokemonJump.r()).gameOver) != 0 {
        return 0;
    }
    let mut speed: i32 = crate::gl!((sPokemonJump.r()).vineSpeed);
    if crate::gl!((sPokemonJump.r()).vineStateTimer) <= 1535 {
        crate::gl!((sPokemonJump.r()).vineSpeedAccel += 80);
        speed += (crate::gl!((sPokemonJump.r()).vineSpeedAccel) / 256) as i32;
    }
    speed
}
fn UpdateVineSpeed() {
    let mut baseSpeed: i32 = 0;
    crate::gl!((sPokemonJump.r()).vineSpeedAccel = 0);
    if crate::gl!((sPokemonJump.r()).vineSpeedDelay) != 0 {
        crate::gl!((sPokemonJump.r()).vineSpeedDelay -= 1);
        if crate::gl!((sPokemonJump.r()).atMaxSpeedStage) != 0 {
            if PokeJumpRandom() % 4 != 0 {
                crate::gl!(
                    (sPokemonJump.r()).vineSpeed =
                        crate::gl!((sPokemonJump.r()).nextVineSpeed) as i32
                );
            } else {
                if crate::gl!((sPokemonJump.r()).nextVineSpeed) > 54 {
                    crate::gl!((sPokemonJump.r()).vineSpeed = 30);
                } else {
                    crate::gl!((sPokemonJump.r()).vineSpeed = 82);
                }
            }
        }
    } else {
        if crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx) as u32 & 8 == 0 {
            crate::gl!(
                (sPokemonJump.r()).nextVineSpeed =
                    sVineBaseSpeeds[crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx)] as u32
                        + crate::gl!((sPokemonJump.r()).vineSpeedStage) as u32 * 7
            );
            crate::gl!(
                (sPokemonJump.r()).vineSpeedDelay = sVineSpeedDelays[PokeJumpRandom() % 4] + 2
            );
            crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx += 1);
        } else {
            if crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx) == 8 {
                if crate::gl!((sPokemonJump.r()).vineSpeedStage) < 3 {
                    crate::gl!((sPokemonJump.r()).vineSpeedStage += 1);
                } else {
                    crate::gl!((sPokemonJump.r()).atMaxSpeedStage = TRUE as u32);
                }
            }
            baseSpeed =
                sVineBaseSpeeds[15 - crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx) as i32] as i32;
            crate::gl!(
                (sPokemonJump.r()).nextVineSpeed =
                    baseSpeed as u32 + crate::gl!((sPokemonJump.r()).vineSpeedStage) as u32 * 7
            );
            if ({
                crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx += 1);
                crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx)
            }) > 15
            {
                if PokeJumpRandom() % 4 == 0 {
                    crate::gl!((sPokemonJump.r()).nextVineSpeed -= 5);
                }
                crate::gl!((sPokemonJump.r()).vineBaseSpeedIdx = 0);
            }
        }
        crate::gl!(
            (sPokemonJump.r()).vineSpeed = crate::gl!((sPokemonJump.r()).nextVineSpeed) as i32
        );
    }
}
fn PokeJumpRandom() -> i32 {
    crate::gl!(
        (sPokemonJump.r()).rngSeed = 0x41c64e6d * crate::gl!((sPokemonJump.r()).rngSeed) + 24691
    );
    (crate::gl!((sPokemonJump.r()).rngSeed) >> 16) as i32
}
fn ResetVineAfterHit() {
    crate::gl!((sPokemonJump.r()).gameOver = TRUE as u32);
    crate::gl!((sPokemonJump.r()).vineState = VINE_UPSWING_LOWER);
    crate::gl!((sPokemonJump.r()).vineStateTimer = 1535);
    AllowVineUpdates();
}
fn IsGameOver() -> i32 {
    crate::gl!((sPokemonJump.r()).gameOver) as i32
}
fn ResetPlayersJumpStates() {
    for i in 0..MAX_RFU_PLAYERS {
        crate::gl!((sPokemonJump.r()).players[i].jumpState = JUMPSTATE_NONE);
    }
}
fn ResetPlayersMonState() {
    (*crate::gl!((sPokemonJump.r()).player)).monState = MONSTATE_NORMAL;
    (*crate::gl!((sPokemonJump.r()).player)).prevMonState = MONSTATE_NORMAL;
}
fn IsPlayersMonState(monState: u16) -> u32 {
    if crate::gl!((sPokemonJump.r()).players[crate::gl!((sPokemonJump.r()).multiplayerId)].monState)
        == monState
    {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetMonStateJump() {
    (*crate::gl!((sPokemonJump.r()).player)).jumpTimeStart =
        crate::gl!((sPokemonJump.r()).vineTimer);
    (*crate::gl!((sPokemonJump.r()).player)).prevMonState =
        (*crate::gl!((sPokemonJump.r()).player)).monState;
    (*crate::gl!((sPokemonJump.r()).player)).monState = MONSTATE_JUMP;
}
fn SetMonStateHit() {
    (*crate::gl!((sPokemonJump.r()).player)).prevMonState =
        (*crate::gl!((sPokemonJump.r()).player)).monState;
    (*crate::gl!((sPokemonJump.r()).player)).monState = MONSTATE_HIT;
    (*crate::gl!((sPokemonJump.r()).player)).jumpTimeStart =
        crate::gl!((sPokemonJump.r()).vineTimer);
    (*crate::gl!((sPokemonJump.r()).player)).jumpState = JUMPSTATE_FAILURE;
}
fn SetMonStateNormal() {
    (*crate::gl!((sPokemonJump.r()).player)).prevMonState =
        (*crate::gl!((sPokemonJump.r()).player)).monState;
    (*crate::gl!((sPokemonJump.r()).player)).monState = MONSTATE_NORMAL;
}
pub(crate) fn UpdateGame() {
    if crate::gl!((sPokemonJump.r()).updateScore) != 0 {
        PrintScore(crate::gl!((sPokemonJump.r()).comm.jumpScore) as i32);
        crate::gl!((sPokemonJump.r()).updateScore = FALSE as u32);
        if crate::gl!((sPokemonJump.r()).showBonus) != 0 {
            let numPlayers: i32 =
                DoSameJumpTimeBonus(crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags));
            PlaySE(sSoundEffects[numPlayers - 2]);
            crate::gl!((sPokemonJump.r()).showBonus = FALSE);
        }
    }
    PrintJumpsInRow(crate::gl!((sPokemonJump.r()).comm.jumpsInRow));
    HandleMonState();
    TryUpdateVineSwing();
}
fn TryUpdateVineSwing() {
    if crate::gl!((sPokemonJump.r()).allowVineUpdates) != 0 {
        UpdateVineSwing(crate::gl!((sPokemonJump.r()).vineState) as i32);
    }
}
fn DisallowVineUpdates() {
    crate::gl!((sPokemonJump.r()).allowVineUpdates = FALSE);
}
fn AllowVineUpdates() {
    crate::gl!((sPokemonJump.r()).allowVineUpdates = TRUE);
}
fn HandleMonState() {
    let mut soundFlags: i32 = 0;
    let numPlayers: i32 = crate::gl!((sPokemonJump.r()).numPlayers) as i32;
    for i in 0..numPlayers {
        match crate::gl!((sPokemonJump.r()).players[i].monState) {
            MONSTATE_NORMAL => {
                SetMonSpriteY(i as u32, 0);
            }
            MONSTATE_JUMP => {
                if crate::gl!((sPokemonJump.r()).players[i].prevMonState) != MONSTATE_JUMP
                    || crate::gl!((sPokemonJump.r()).players[i].jumpTimeStart)
                        != crate::gl!((sPokemonJump.r()).jumpTimeStarts[i])
                {
                    if i == crate::gl!((sPokemonJump.r()).multiplayerId) as i32 {
                        crate::gl!((sPokemonJump.r()).players[i].prevMonState = MONSTATE_JUMP);
                    }
                    soundFlags |= F_SE_JUMP;
                    crate::gl!((sPokemonJump.r()).players[i].jumpOffsetIdx = 2147483647);
                    crate::gl!(
                        (sPokemonJump.r()).jumpTimeStarts[i] =
                            crate::gl!((sPokemonJump.r()).players[i].jumpTimeStart)
                    );
                }
                UpdateJump(i);
            }
            MONSTATE_HIT
                if crate::gl!((sPokemonJump.r()).players[i].prevMonState) != MONSTATE_HIT =>
            {
                if i == crate::gl!((sPokemonJump.r()).multiplayerId) as i32 {
                    crate::gl!((sPokemonJump.r()).players[i].prevMonState = MONSTATE_HIT);
                }
                soundFlags |= F_SE_FAIL;
                StartMonHitShake(i as u8);
            }
            _ => {}
        }
    }
    if soundFlags & F_SE_FAIL != 0 {
        PlaySE(SE_RG_POKE_JUMP_FAILURE);
    } else if soundFlags & F_SE_JUMP != 0 {
        PlaySE(SE_LEDGE);
    }
}
fn UpdateJump(multiplayerId: i32) {
    let mut jumpOffsetIdx: i32 = 0;
    let mut jumpOffset: i32 = 0;
    if crate::gl!((sPokemonJump.r()).skipJumpUpdate) != 0 {
        return;
    }
    let player: &crate::global::Global<PokemonJump_Player> =
        crate::gl!(&(sPokemonJump.r()).players[multiplayerId]);
    if crate::gl!(player.jumpOffsetIdx) != 2147483647 {
        crate::gl!(player.jumpOffsetIdx += 1);
        jumpOffsetIdx = crate::gl!(player.jumpOffsetIdx);
    } else {
        jumpOffsetIdx = crate::gl!((sPokemonJump.r()).vineTimer) as i32
            - crate::gl!(player.jumpTimeStart) as i32;
        if jumpOffsetIdx >= 65000 {
            jumpOffsetIdx -= 65000;
            jumpOffsetIdx += crate::gl!((sPokemonJump.r()).vineTimer) as i32;
        }
        crate::gl!(player.jumpOffsetIdx = jumpOffsetIdx);
    }
    if jumpOffsetIdx < 4 {
        return;
    }
    jumpOffsetIdx -= 4;
    if jumpOffsetIdx < 48 {
        jumpOffset = sJumpOffsets[crate::gl!(player.monJumpType)][jumpOffsetIdx] as i32;
    } else {
        jumpOffset = 0;
    }
    SetMonSpriteY(multiplayerId as u32, jumpOffset as i16);
    if jumpOffset == 0 && multiplayerId == crate::gl!((sPokemonJump.r()).multiplayerId) as i32 {
        SetMonStateNormal();
    }
    crate::gl!(player.jumpOffset = jumpOffset);
}
fn TryUpdateScore() {
    if crate::gl!((sPokemonJump.r()).vineState) == VINE_UPSWING_HIGH
        && crate::gl!((sPokemonJump.r()).prevVineState) == VINE_UPSWING_LOW
    {
        if crate::gl!((sPokemonJump.r()).initScoreUpdate) == 0 {
            ClearUnreadField();
            crate::gl!((sPokemonJump.r()).numPlayersAtPeak = 0);
            crate::gl!((sPokemonJump.r()).initScoreUpdate = TRUE as u32);
            crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags = 0);
        } else {
            if crate::gl!((sPokemonJump.r()).numPlayersAtPeak) == MAX_RFU_PLAYERS {
                crate::gl!((sPokemonJump.r()).excellentsInRow += 1);
                TryUpdateExcellentsRecord(crate::gl!((sPokemonJump.r()).excellentsInRow));
            } else {
                crate::gl!((sPokemonJump.r()).excellentsInRow = 0);
            }
            if crate::gl!((sPokemonJump.r()).numPlayersAtPeak) > 1 {
                crate::gl!((sPokemonJump.r()).giveBonus = TRUE as u32);
                crate::c::copy(
                    crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).atJumpPeak3[0]))
                        .cast::<u8>(),
                    crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).atJumpPeak2[0]))
                        .cast::<u8>(),
                    MAX_RFU_PLAYERS as u32,
                );
            }
            ClearUnreadField();
            crate::gl!((sPokemonJump.r()).numPlayersAtPeak = 0);
            crate::gl!((sPokemonJump.r()).initScoreUpdate = TRUE as u32);
            crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags = 0);
            if crate::gl!((sPokemonJump.r()).comm.jumpsInRow) < MAX_JUMPS {
                crate::gl!((sPokemonJump.r()).comm.jumpsInRow += 1);
            }
            AddJumpScore(10);
            SetLinkTimeInterval(LINK_INTERVAL_SHORT);
        }
    }
    if crate::gl!((sPokemonJump.r()).giveBonus) != 0
        && (DidAllPlayersClearVine() == TRUE as u32
            || crate::gl!((sPokemonJump.r()).vineState) == VINE_HIGHEST)
    {
        let numPlayers: i32 = GetNumPlayersForBonus(crate::global::Loan::to(crate::gl!(
            &(sPokemonJump.r()).atJumpPeak3[0]
        )));
        AddJumpScore(GetScoreBonus(numPlayers));
        SetLinkTimeInterval(LINK_INTERVAL_SHORT);
        crate::gl!((sPokemonJump.r()).giveBonus = FALSE as u32);
    }
    if crate::gl!((sPokemonJump.r()).initScoreUpdate) != 0 {
        let numAtPeak: i32 = GetPlayersAtJumpPeak();
        if numAtPeak > crate::gl!((sPokemonJump.r()).numPlayersAtPeak) {
            crate::gl!((sPokemonJump.r()).numPlayersAtPeak = numAtPeak);
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).atJumpPeak2[0]))
                    .cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).atJumpPeak[0])).cast::<u8>(),
                MAX_RFU_PLAYERS as u32,
            );
        }
    }
}
fn UpdateVineHitStates() -> u32 {
    if crate::gl!((sPokemonJump.r()).vineState) == VINE_UPSWING_LOWER
        && (*crate::gl!((sPokemonJump.r()).player)).jumpOffset == 0
    {
        if (*crate::gl!((sPokemonJump.r()).player)).prevMonState == MONSTATE_JUMP
            && IsGameOver() == TRUE as i32
        {
            (*crate::gl!((sPokemonJump.r()).player)).jumpState = JUMPSTATE_SUCCESS;
        } else {
            SetMonStateHit();
            SetLinkTimeInterval(LINK_INTERVAL_SHORT);
        }
    }
    if crate::gl!((sPokemonJump.r()).vineState) == VINE_UPSWING_LOW
        && crate::gl!((sPokemonJump.r()).prevVineState) == VINE_UPSWING_LOWER
        && (*crate::gl!((sPokemonJump.r()).player)).monState != MONSTATE_HIT
    {
        (*crate::gl!((sPokemonJump.r()).player)).jumpState = JUMPSTATE_SUCCESS;
        SetLinkTimeInterval(LINK_INTERVAL_SHORT);
    }
    for i in 0..(crate::gl!((sPokemonJump.r()).numPlayers) as i32) {
        if crate::gl!((sPokemonJump.r()).players[i].monState) == MONSTATE_HIT {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn AllPlayersJumpedOrHit() -> u32 {
    let numPlayers: i32 = crate::gl!((sPokemonJump.r()).numPlayers) as i32;
    let mut numJumpedOrHit: i32 = 0;
    for i in 0..numPlayers {
        if crate::gl!((sPokemonJump.r()).players[i].jumpState) != JUMPSTATE_NONE {
            numJumpedOrHit += 1;
        }
    }
    (numJumpedOrHit == numPlayers) as u32
}
fn DidAllPlayersClearVine() -> u32 {
    for i in 0..(crate::gl!((sPokemonJump.r()).numPlayers) as i32) {
        if crate::gl!((sPokemonJump.r()).players[i].jumpState) != JUMPSTATE_SUCCESS {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn ShouldPlayAgain() -> u32 {
    if crate::gl!((sPokemonJump.r()).playAgainState) == PLAY_AGAIN_NO {
        return FALSE as u32;
    }
    for i in 1..(crate::gl!((sPokemonJump.r()).numPlayers) as i32) {
        if crate::gl!((sPokemonJump.r()).playAgainStates[i]) == PLAY_AGAIN_NO as u16 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn AddJumpScore(score: i32) {
    crate::gl!((sPokemonJump.r()).comm.jumpScore += score as u32);
    crate::gl!((sPokemonJump.r()).updateScore = TRUE as u32);
    if crate::gl!((sPokemonJump.r()).comm.jumpScore) >= MAX_JUMP_SCORE {
        crate::gl!((sPokemonJump.r()).comm.jumpScore = MAX_JUMP_SCORE);
    }
}
fn GetPlayersAtJumpPeak() -> i32 {
    let mut numAtPeak: i32 = 0;
    let numPlayers: i32 = crate::gl!((sPokemonJump.r()).numPlayers) as i32;
    for i in 0..numPlayers {
        if crate::gl!((sPokemonJump.r()).players[i].jumpOffset) == JUMP_PEAK {
            crate::gl!((sPokemonJump.r()).atJumpPeak[i] = TRUE);
            numAtPeak += 1;
        } else {
            crate::gl!((sPokemonJump.r()).atJumpPeak[i] = FALSE);
        }
    }
    numAtPeak
}
fn AreLinkQueuesEmpty() -> u32 {
    (crate::gl!(&gRfu.recvQueue.count).read_volatile() == 0
        && crate::gl!(&gRfu.sendQueue.count).read_volatile() == 0) as u32
}
fn GetNumPlayersForBonus(atJumpPeak: crate::global::Loan<'_, u8>) -> i32 {
    let mut flags: i32 = 0;
    let mut count: i32 = 0;
    for i in 0..MAX_RFU_PLAYERS {
        if *atJumpPeak.at(i) != 0 {
            flags |= shl_i32(1, i as u32);
            count += 1;
        }
    }
    crate::gl!((sPokemonJump.r()).comm.receivedBonusFlags = flags as u8);
    if flags != 0 {
        crate::gl!((sPokemonJump.r()).showBonus = TRUE);
    }
    count
}
fn ClearUnreadField() {
    crate::gl!((sPokemonJump.r()).unused3 = 0);
}
fn GetScoreBonus(numPlayers: i32) -> i32 {
    sScoreBonuses[numPlayers]
}
fn TryUpdateExcellentsRecord(excellentsInRow: u16) {
    if excellentsInRow > crate::gl!((sPokemonJump.r()).excellentsInRowRecord) {
        crate::gl!((sPokemonJump.r()).excellentsInRowRecord = excellentsInRow);
    }
}
fn HasEnoughScoreForPrize() -> u32 {
    if crate::gl!((sPokemonJump.r()).comm.jumpScore) >= sPrizeQuantityData[0].score {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetPrizeData() -> u16 {
    let itemId: u16 = GetPrizeItemId();
    let quantity: u16 = GetPrizeQuantity();
    quantity << 12 | itemId & 0xFFF
}
fn UnpackPrizeData(
    data: u16,
    mut itemId: crate::global::Loan<'_, u16>,
    mut quantity: crate::global::Loan<'_, u16>,
) {
    *quantity = data >> 12;
    *itemId = data & 0xFFF;
}
pub(crate) fn GetPrizeItemId() -> u16 {
    let index: u16 = Random() % 8;
    sPrizeItems[index]
}
fn GetPrizeQuantity() -> u16 {
    let mut quantity: u32 = 0;
    for i in 0..5u32 {
        if crate::gl!((sPokemonJump.r()).comm.jumpScore) >= sPrizeQuantityData[i].score {
            quantity = sPrizeQuantityData[i].quantity;
        } else {
            break;
        }
    }
    quantity as u16
}
fn GetQuantityLimitedByBag(item: u16, mut quantity: u16) -> u16 {
    while quantity != 0 && CheckBagHasSpace(item, quantity) == 0 {
        quantity -= 1;
    }
    quantity
}
fn GetNumPokeJumpPlayers() -> u16 {
    GetLinkPlayerCount() as u16
}
fn GetPokeJumpMultiplayerId() -> u16 {
    crate::gl!((sPokemonJump.r()).multiplayerId) as u16
}
fn GetMonInfoByMultiplayerId(multiplayerId: u8) -> crate::global::Link<PokemonJump_MonInfo> {
    crate::global::Loan::to(crate::gl!(&(sPokemonJump.r()).monInfo[multiplayerId]))
}
fn GetPokeJumpPlayerName(multiplayerId: u8) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(
        &(sPokemonJump.r()).players[multiplayerId].name[0]
    ))
}
pub fn IsSpeciesAllowedInPokemonJump(species: u16) -> u32 {
    (GetPokemonJumpSpeciesIdx(species) > -1) as u32
}
#[unsafe(no_mangle)]
pub fn IsPokemonJumpSpeciesInParty() {
    for i in 0..PARTY_SIZE {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SANITY_HAS_SPECIES) != 0 {
            let species: u16 =
                GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG) as u16;
            if IsSpeciesAllowedInPokemonJump(species) != 0 {
                gSpecialVar_Result.set(TRUE as u16);
                return;
            }
        }
    }
    gSpecialVar_Result.set(FALSE as u16);
}
fn LoadSpriteSheetsAndPalettes(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    for i in 0..5i32 {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sCompressedSpriteSheets[i])
                .link()
                .r(),
        );
    }
    for i in 0..2i32 {
        LoadSpritePalette(crate::global::Rom::of(&sSpritePalettes[i]).link());
    }
    crate::gl!(jumpGfx.vinePalNumDownswing = IndexOfSpritePaletteTag(PALTAG_1));
    crate::gl!(jumpGfx.vinePalNumUpswing = IndexOfSpritePaletteTag(PALTAG_2));
}
fn ResetPokeJumpSpriteData(sprite: &crate::global::Global<Sprite>) {
    for i in 0..8i32 {
        crate::gl!(sprite.data[i] = 0);
    }
}
fn CreateJumpMonSprite(
    jumpGfx: crate::global::Ref<PokemonJumpGfx>,
    monInfo: &crate::global::Global<PokemonJump_MonInfo>,
    x: i16,
    y: i16,
    multiplayerId: u8,
) {
    let mut spriteSheet: SpriteSheet = zeroed();
    let mut spritePalette: CompressedSpritePalette = zeroed();
    let mut subpriority: u8 = 0;
    let mut spriteId: u8 = 0;
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplate_JumpMon;
    let buffer: crate::global::Loan<'_, u8> = Alloc(8192);
    let unusedBuffer: crate::global::Loan<'_, u8> = Alloc(MON_PIC_SIZE as u32);
    if multiplayerId as u16 == GetPokeJumpMultiplayerId() {
        subpriority = 3;
    } else {
        subpriority = multiplayerId + 4;
    }
    if !buffer.is_null() && !unusedBuffer.is_null() {
        HandleLoadSpecialPokePic(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonStillFrontPicTable,
                ))[crate::gl!(monInfo.species)],
            )
            .link()
            .r(),
            buffer.cast(),
            crate::gl!(monInfo.species) as i32,
            crate::gl!(monInfo.personality),
        );
        spriteSheet.data = buffer.cast();
        spriteSheet.tag = multiplayerId as u16;
        spriteSheet.size = MON_PIC_SIZE;
        LoadSpriteSheet(crate::global::Loan::of(&mut spriteSheet));
        spritePalette.data = (GetMonSpritePalFromSpeciesAndPersonality(
            crate::gl!(monInfo.species),
            crate::gl!(monInfo.otId),
            crate::gl!(monInfo.personality),
        ))
        .cast();
        spritePalette.tag = multiplayerId as u16;
        LoadCompressedSpritePalette(crate::global::lend(&mut spritePalette));
        Free(buffer.cast());
        Free(unusedBuffer.cast());
        spriteTemplate.tileTag += multiplayerId as u16;
        spriteTemplate.paletteTag += multiplayerId as u16;
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const spriteTemplate)
            },
            x,
            y,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(
                jumpGfx.monSprites[multiplayerId] =
                    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            crate::gl!(jumpGfx.monSpriteSubpriorities[multiplayerId] = subpriority);
            return;
        }
    }
    crate::gl!(jumpGfx.monSprites[multiplayerId] = crate::global::Link::NULL);
}
fn DoStarAnim(jumpGfx: crate::global::Ref<PokemonJumpGfx>, multiplayerId: i32) {
    ResetPokeJumpSpriteData(crate::gl!(jumpGfx.starSprites[multiplayerId]).r());
    (*crate::gl!(jumpGfx.starSprites[multiplayerId])).data[sOffset] =
        ((crate::gl!(jumpGfx.monSprites[multiplayerId]).ptr() as usize)
            .wrapping_sub(crate::gl!(&raw gSprites[0]) as usize) as i32
            / 68) as i16;
    (*crate::gl!(jumpGfx.starSprites[multiplayerId])).set_invisible(FALSE as u16);
    (*crate::gl!(jumpGfx.starSprites[multiplayerId])).y = 96;
    (*crate::gl!(jumpGfx.starSprites[multiplayerId])).callback = Some(SpriteCB_Star);
    StartSpriteAnim(crate::gl!(jumpGfx.starSprites[multiplayerId]).r(), 1);
}
pub(crate) fn SpriteCB_Star(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            if crate::gl!(sprite.animEnded()) != 0 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
            }
        }
        1 => {
            crate::gl!(sprite.y -= 1);
            crate::gl!(sprite.data[1] += 1);
            if crate::gl!(sprite.y) <= 72 {
                crate::gl!(sprite.y = 72);
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        2 if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) >= 48 =>
        {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
        _ => {}
    }
}
fn Gfx_StartMonHitShake(jumpGfx: crate::global::Ref<PokemonJumpGfx>, multiplayerId: i32) {
    (*crate::gl!(jumpGfx.monSprites[multiplayerId])).callback = Some(SpriteCB_MonHitShake);
    (*crate::gl!(jumpGfx.monSprites[multiplayerId])).y2 = 0;
    ResetPokeJumpSpriteData(crate::gl!(jumpGfx.monSprites[multiplayerId]).r());
}
fn Gfx_IsMonHitShakeActive(jumpGfx: crate::global::Ref<PokemonJumpGfx>, multiplayerId: i32) -> u32 {
    ((*crate::gl!(jumpGfx.monSprites[multiplayerId])).callback
        == Some(SpriteCB_MonHitShake as fn(crate::global::Ref<Sprite>))) as u32
}
pub(crate) fn SpriteCB_MonHitShake(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 1
    {
        if ({
            crate::gl!(sprite.data[sNumShakes] += 1);
            crate::gl!(sprite.data[sNumShakes])
        }) as i32
            & 1
            != 0
        {
            crate::gl!(sprite.y2 = 2);
        } else {
            crate::gl!(sprite.y2 = -2);
        }
        crate::gl!(sprite.data[1] = 0);
    }
    if crate::gl!(sprite.data[sNumShakes]) > 12 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn Gfx_StartMonHitFlash(jumpGfx: crate::global::Ref<PokemonJumpGfx>, multiplayerId: i32) {
    ResetPokeJumpSpriteData(crate::gl!(jumpGfx.monSprites[multiplayerId]).r());
    (*crate::gl!(jumpGfx.monSprites[multiplayerId])).callback = Some(SpriteCB_MonHitFlash);
}
fn Gfx_StopMonHitFlash(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    let numPlayers: u16 = GetNumPokeJumpPlayers();
    for i in 0..(numPlayers as i32) {
        if (*crate::gl!(jumpGfx.monSprites[i])).callback
            == Some(SpriteCB_MonHitFlash as fn(crate::global::Ref<Sprite>))
        {
            (*crate::gl!(jumpGfx.monSprites[i])).set_invisible(FALSE as u16);
            (*crate::gl!(jumpGfx.monSprites[i])).callback = Some(SpriteCallbackDummy);
            (*crate::gl!(jumpGfx.monSprites[i])).subpriority = 10;
        }
    }
}
pub(crate) fn SpriteCB_MonHitFlash(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 3
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
}
fn Gfx_ResetMonSpriteSubpriorities(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    let numPlayers: u16 = GetNumPokeJumpPlayers();
    for i in 0..(numPlayers as i32) {
        (*crate::gl!(jumpGfx.monSprites[i])).subpriority =
            crate::gl!(jumpGfx.monSpriteSubpriorities[i]);
    }
}
fn Gfx_StartMonIntroBounce(jumpGfx: crate::global::Ref<PokemonJumpGfx>, multiplayerId: i32) {
    ResetPokeJumpSpriteData(crate::gl!(jumpGfx.monSprites[multiplayerId]).r());
    (*crate::gl!(jumpGfx.monSprites[multiplayerId])).callback = Some(SpriteCB_MonIntroBounce);
}
fn Gfx_IsMonIntroBounceActive(jumpGfx: crate::global::Ref<PokemonJumpGfx>) -> u32 {
    let numPlayers: u16 = GetNumPokeJumpPlayers();
    for i in 0..(numPlayers as i32) {
        if (*crate::gl!(jumpGfx.monSprites[i])).callback
            == Some(SpriteCB_MonIntroBounce as fn(crate::global::Ref<Sprite>))
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub(crate) fn SpriteCB_MonIntroBounce(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            PlaySE(SE_BIKE_HOP);
            crate::gl!(sprite.data[sHopPos] = 0);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[sHopPos] += 4);
            if crate::gl!(sprite.data[sHopPos]) > 127 {
                crate::gl!(sprite.data[sHopPos] = 0);
            }
            crate::gl!(
                sprite.y2 = -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[sHopPos])]
                    >> 3)
            );
            if crate::gl!(sprite.data[sHopPos]) == 0 {
                if ({
                    crate::gl!(sprite.data[sNumHops] += 1);
                    crate::gl!(sprite.data[sNumHops])
                }) < 2
                {
                    crate::gl!(sprite.data[sState] = 0);
                } else {
                    crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
                }
            }
            break 'l1;
        }
    }
}
fn CreateStarSprite(
    jumpGfx: crate::global::Ref<PokemonJumpGfx>,
    x: i16,
    y: i16,
    multiplayerId: u8,
) {
    let spriteId: u8 = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Star), x, y, 1);
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
        crate::gl!(
            jumpGfx.starSprites[multiplayerId] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
    }
}
fn CreateVineSprites(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    let mut spriteId: u8 = 0;
    let mut count: i32 = 0;
    for i in 0..VINE_SPRITES_PER_SIDE {
        spriteId = CreateSprite(
            sSpriteTemplates_Vine[i].rom(),
            sVineXCoords[count],
            sVineYCoords[i][0],
            2,
        );
        crate::gl!(
            jumpGfx.vineSprites[count] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        count += 1;
    }
    let mut i: i32 = 3;
    while i >= 0 {
        spriteId = CreateSprite(
            sSpriteTemplates_Vine[i].rom(),
            sVineXCoords[count],
            sVineYCoords[i][0],
            2,
        );
        crate::gl!(
            jumpGfx.vineSprites[count] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!(jumpGfx.vineSprites[count])).set_hFlip(TRUE as u16);
        count += 1;
        i -= 1;
    }
}
fn UpdateVineAnim(jumpGfx: crate::global::Ref<PokemonJumpGfx>, mut vineState: i32) {
    let mut palNum: i32 = 0;
    let mut priority: i32 = 0;
    if vineState > VINE_LOWEST {
        vineState = NUM_VINESTATES - vineState;
        priority = 3;
        palNum = crate::gl!(jumpGfx.vinePalNumUpswing) as i32;
    } else {
        priority = 2;
        palNum = crate::gl!(jumpGfx.vinePalNumDownswing) as i32;
    }
    let mut count: i32 = 0;
    for i in 0..VINE_SPRITES_PER_SIDE {
        (*crate::gl!(jumpGfx.vineSprites[count])).y = sVineYCoords[i][vineState];
        (*crate::gl!(jumpGfx.vineSprites[count]))
            .oam
            .set_priority(priority as u16);
        (*crate::gl!(jumpGfx.vineSprites[count]))
            .oam
            .set_paletteNum(palNum as u16);
        StartSpriteAnim(crate::gl!(jumpGfx.vineSprites[count]).r(), vineState as u8);
        count += 1;
    }
    let mut i: i32 = 3;
    while i >= 0 {
        (*crate::gl!(jumpGfx.vineSprites[count])).y = sVineYCoords[i][vineState];
        (*crate::gl!(jumpGfx.vineSprites[count]))
            .oam
            .set_priority(priority as u16);
        (*crate::gl!(jumpGfx.vineSprites[count]))
            .oam
            .set_paletteNum(palNum as u16);
        StartSpriteAnim(crate::gl!(jumpGfx.vineSprites[count]).r(), vineState as u8);
        count += 1;
        i -= 1;
    }
}
fn StartPokeJumpCountdown(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    StartMinigameCountdown(GFXTAG_COUNTDOWN, PALTAG_COUNTDOWN, 120, 80, 0);
    Gfx_ResetMonSpriteSubpriorities(jumpGfx);
}
fn IsPokeJumpCountdownRunning() -> u32 {
    IsMinigameCountdownRunning()
}
fn StartPokeJumpGfx(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    sPokemonJumpGfx.follow(crate::global::Loan::to(jumpGfx));
    InitPokeJumpGfx(sPokemonJumpGfx.r());
    let taskId: u8 = CreateTask(Some(Task_RunPokeJumpGfxFunc), 3);
    crate::gl!((sPokemonJumpGfx.r()).taskId = taskId);
    SetWordTaskArg(
        crate::gl!((sPokemonJumpGfx.r()).taskId),
        2,
        sPokemonJumpGfx.ptr() as usize as u32,
    );
    SetUpPokeJumpGfxFunc(Some(LoadPokeJumpGfx));
}
fn FreeWindowsAndDigitObj() {
    FreeAllWindowBuffers();
    DigitObjUtil_Free();
}
fn InitPokeJumpGfx(jumpGfx: crate::global::Ref<PokemonJumpGfx>) {
    crate::gl!(jumpGfx.mainState = 0);
    crate::gl!(jumpGfx.funcFinished = FALSE as u32);
    crate::gl!(jumpGfx.msgWindowId = WINDOW_NONE as u16);
}
fn SetUpPokeJumpGfxFuncById(id: i32) {
    for i in 0..10i32 {
        if sPokeJumpGfxFuncs[i].id == id {
            SetUpPokeJumpGfxFunc(sPokeJumpGfxFuncs[i].func);
        }
    }
}
fn IsPokeJumpGfxFuncFinished() -> u32 {
    (crate::gl!((sPokemonJumpGfx.r()).funcFinished) != TRUE as u32) as u32
}
fn SetUpPokeJumpGfxFunc(func: Option<fn()>) {
    SetWordTaskArg(crate::gl!((sPokemonJumpGfx.r()).taskId), 0, unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<_, usize>(func)
    } as u32);
    crate::gl!((sPokemonJumpGfx.r()).mainState = 0);
    crate::gl!((sPokemonJumpGfx.r()).funcFinished = FALSE as u32);
}
pub(crate) fn Task_RunPokeJumpGfxFunc(taskId: u8) {
    if crate::gl!((sPokemonJumpGfx.r()).funcFinished) == 0 {
        let func: Option<fn()> = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, Option<fn()>>(
                GetWordTaskArg(taskId, 0) as usize as *mut c_void
            )
        };
        func.unwrap_or_else(|| crate::c::missing())();
    }
}
pub(crate) fn LoadPokeJumpGfx() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
            InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
            ResetTempTileDataBuffers();
            LoadSpriteSheetsAndPalettes(sPokemonJumpGfx.r());
            InitDigitPrinters();
            LoadPalette(crate::global::Rom::of(&*sBg_Pal).link().cast(), 0, 32);
            DecompressAndCopyTileDataToVram(
                BG_SCENERY,
                crate::global::Rom::of(&*sBg_Gfx).link().cast(),
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                BG_SCENERY,
                crate::global::Rom::of(&*sBg_Tilemap).link().cast(),
                0,
                0,
                1,
            );
            LoadPalette(
                crate::global::Rom::of(&*sVenusaur_Pal).link().cast(),
                48,
                32,
            );
            DecompressAndCopyTileDataToVram(
                BG_VENUSAUR,
                crate::global::Rom::of(&*sVenusaur_Gfx).link().cast(),
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                BG_VENUSAUR,
                crate::global::Rom::of(&*sVenusaur_Tilemap).link().cast(),
                0,
                0,
                1,
            );
            LoadPalette(crate::global::Rom::of(&*sBonuses_Pal).link().cast(), 16, 32);
            DecompressAndCopyTileDataToVram(
                BG_BONUSES,
                crate::global::Rom::of(&*sBonuses_Gfx).link().cast(),
                0,
                0,
                0,
            );
            DecompressAndCopyTileDataToVram(
                BG_BONUSES,
                crate::global::Rom::of(&*sBonuses_Tilemap).link().cast(),
                0,
                0,
                1,
            );
            LoadPalette(
                crate::global::Rom::of(&*sInterface_Pal).link().cast(),
                32,
                32,
            );
            SetBgTilemapBuffer(
                BG_INTERFACE,
                crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).tilemapBuffer[0])).cast(),
            );
            FillBgTilemapBufferRect_Palette0(BG_INTERFACE, 0, 0, 0, 0x20, 0x20);
            PrintScoreSuffixes();
            PrintScore(0);
            LoadUserWindowBorderGfxOnBg(0, 1, 224);
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            CopyBgTilemapBufferToVram(BG_VENUSAUR);
            CopyBgTilemapBufferToVram(BG_BONUSES);
            ResetBgPositions();
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                CreateJumpMonSprites();
                CreateVineSprites(sPokemonJumpGfx.r());
                UpdateVineAnim(sPokemonJumpGfx.r(), VINE_UPSWING_LOWER as i32);
                ShowBg(BG_SCENERY);
                ShowBg(BG_INTERFACE);
                ShowBg(BG_VENUSAUR);
                HideBg(BG_BONUSES);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn PrintPlayerNamesNoHighlight() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            AddPlayerNameWindows();
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PrintPokeJumpPlayerNames(FALSE as u32);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                DrawPlayerNameWindows();
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn PrintPlayerNamesWithHighlight() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            AddPlayerNameWindows();
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PrintPokeJumpPlayerNames(TRUE as u32);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                DrawPlayerNameWindows();
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn ErasePlayerNames() {
    let numPlayers: i32 = GetNumPokeJumpPlayers() as i32;
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            for i in 0..numPlayers {
                ClearWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[i]) as u8);
            }
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            for i in 0..numPlayers {
                RemoveWindow(crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[i]) as u8);
            }
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn Msg_WantToPlayAgain() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(1, 8, 20, 2) as u16);
            AddTextPrinterParameterized(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_WantToPlayAgain2),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                COPYWIN_GFX,
            );
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
                DrawTextBorderOuter(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8, 1, 14);
                CreatePokeJumpYesNoMenu(23, 7, 0);
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn Msg_SavingDontTurnOff() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(2, 7, 26, 4) as u16);
            AddTextPrinterParameterized(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                FONT_NORMAL,
                crate::label!(gText_SavingDontTurnOffPower).link(),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                COPYWIN_GFX,
            );
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
                DrawTextBorderOuter(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8, 1, 14);
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn EraseMessage() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            ClearMessageWindow();
            EraseYesNoWindow();
            CopyBgTilemapBufferToVram(BG_INTERFACE);
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 if RemoveMessageWindow() == 0 && IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn Msg_SomeoneDroppedOut() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(2, 8, 22, 4) as u16);
            AddTextPrinterParameterized(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_SomeoneDroppedOut2),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                COPYWIN_GFX,
            );
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
                DrawTextBorderOuter(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8, 1, 14);
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn Msg_CommunicationStandby() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(7, 10, 16, 2) as u16);
            AddTextPrinterParameterized(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_CommunicationStandby4),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            CopyWindowToVram(
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
                COPYWIN_GFX,
            );
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
                DrawTextBorderOuter(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8, 1, 14);
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
            }
        }
        2 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
pub(crate) fn DoPokeJumpCountdown() {
    match crate::gl!((sPokemonJumpGfx.r()).mainState) {
        0 => {
            StartPokeJumpCountdown(sPokemonJumpGfx.r());
            crate::gl!((sPokemonJumpGfx.r()).mainState += 1);
        }
        1 if IsPokeJumpCountdownRunning() == 0 => {
            crate::gl!((sPokemonJumpGfx.r()).funcFinished = TRUE as u32);
        }
        _ => {}
    }
}
fn SetUpResetVineGfx() {
    crate::gl!((sPokemonJumpGfx.r()).resetVineState = 0);
    crate::gl!((sPokemonJumpGfx.r()).resetVineTimer = 0);
    crate::gl!((sPokemonJumpGfx.r()).vineState = VINE_UPSWING_LOWER as u8);
    UpdateVineSwing(crate::gl!((sPokemonJumpGfx.r()).vineState) as i32);
}
fn ResetVineGfx() -> u32 {
    'l1: {
        let sw1: u8 = crate::gl!((sPokemonJumpGfx.r()).resetVineState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!((sPokemonJumpGfx.r()).resetVineTimer += 1);
            if crate::gl!((sPokemonJumpGfx.r()).resetVineTimer) > 10 {
                crate::gl!((sPokemonJumpGfx.r()).resetVineTimer = 0);
                crate::gl!((sPokemonJumpGfx.r()).vineState += 1);
                if crate::gl!((sPokemonJumpGfx.r()).vineState) >= NUM_VINESTATES as u8 {
                    crate::gl!((sPokemonJumpGfx.r()).vineState = VINE_HIGHEST as u8);
                    crate::gl!((sPokemonJumpGfx.r()).resetVineState += 1);
                }
            }
            UpdateVineSwing(crate::gl!((sPokemonJumpGfx.r()).vineState) as i32);
            if crate::gl!((sPokemonJumpGfx.r()).vineState) != VINE_UPSWING_LOW as u8 {
                break 'l1;
            }
        }
        if fall || sw1 == 1 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn PrintPrizeMessage(itemId: u16, quantity: u16) {
    CopyItemNameHandlePlural(
        itemId,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemName[0])),
        quantity as u32,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemQuantityStr[0])),
        quantity as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        1,
    );
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemName[0])),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        1,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemQuantityStr[0])),
    );
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).prizeMsg[0])),
        crate::global::Link::table(&crate::data::strings::gText_AwesomeWonF701F700),
    );
    crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(4, 8, 22, 4) as u16);
    AddTextPrinterParameterized(
        crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).prizeMsg[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(
        crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
        COPYWIN_GFX,
    );
    crate::gl!((sPokemonJumpGfx.r()).fanfare = MUS_LEVEL_UP);
    crate::gl!((sPokemonJumpGfx.r()).msgWindowState = 0);
}
fn PrintPrizeFilledBagMessage(itemId: u16) {
    CopyItemName(
        itemId,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemName[0])),
    );
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemName[0])),
    );
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).prizeMsg[0])),
        crate::global::Link::table(&crate::data::strings::gText_FilledStorageSpace2),
    );
    crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(4, 8, 22, 4) as u16);
    AddTextPrinterParameterized(
        crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).prizeMsg[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(
        crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
        COPYWIN_GFX,
    );
    crate::gl!((sPokemonJumpGfx.r()).fanfare = MUS_DUMMY);
    crate::gl!((sPokemonJumpGfx.r()).msgWindowState = 0);
}
fn PrintNoRoomForPrizeMessage(itemId: u16) {
    CopyItemName(
        itemId,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemName[0])),
    );
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).itemName[0])),
    );
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).prizeMsg[0])),
        crate::global::Link::table(&crate::data::strings::gText_CantHoldMore),
    );
    crate::gl!((sPokemonJumpGfx.r()).msgWindowId = AddMessageWindow(4, 9, 22, 2) as u16);
    AddTextPrinterParameterized(
        crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&(sPokemonJumpGfx.r()).prizeMsg[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(
        crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
        COPYWIN_GFX,
    );
    crate::gl!((sPokemonJumpGfx.r()).fanfare = MUS_DUMMY);
    crate::gl!((sPokemonJumpGfx.r()).msgWindowState = 0);
}
fn DoPrizeMessageAndFanfare() -> u32 {
    'l1: {
        let sw1: u8 = crate::gl!((sPokemonJumpGfx.r()).msgWindowState);
        let mut fall = false;
        if sw1 == 0 {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PutWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
                DrawTextBorderOuter(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8, 1, 14);
                CopyBgTilemapBufferToVram(BG_INTERFACE);
                crate::gl!((sPokemonJumpGfx.r()).msgWindowState += 1);
            }
            break 'l1;
        }
        if sw1 == 1 {
            fall = true;
            if IsDma3ManagerBusyWithBgCopy() != 0 {
                break 'l1;
            }
            if crate::gl!((sPokemonJumpGfx.r()).fanfare) == MUS_DUMMY {
                crate::gl!((sPokemonJumpGfx.r()).msgWindowState += 2);
                return FALSE as u32;
            }
            PlayFanfare(crate::gl!((sPokemonJumpGfx.r()).fanfare));
            crate::gl!((sPokemonJumpGfx.r()).msgWindowState += 1);
        }
        if fall || sw1 == 2 {
            fall = true;
            if IsFanfareTaskInactive() == 0 {
                break 'l1;
            }
            crate::gl!((sPokemonJumpGfx.r()).msgWindowState += 1);
        }
        if fall || sw1 == 3 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn ClearMessageWindow() {
    if crate::gl!((sPokemonJumpGfx.r()).msgWindowId) != WINDOW_NONE as u16 {
        rbox_fill_rectangle(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
        CopyWindowToVram(
            crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8,
            COPYWIN_MAP,
        );
        crate::gl!((sPokemonJumpGfx.r()).msgWindowState = 0);
    }
}
fn RemoveMessageWindow() -> u32 {
    if crate::gl!((sPokemonJumpGfx.r()).msgWindowId) == WINDOW_NONE as u16 {
        return FALSE as u32;
    }
    'l1: {
        let sw1: u8 = crate::gl!((sPokemonJumpGfx.r()).msgWindowState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                RemoveWindow(crate::gl!((sPokemonJumpGfx.r()).msgWindowId) as u8);
                crate::gl!((sPokemonJumpGfx.r()).msgWindowId = WINDOW_NONE as u16);
                crate::gl!((sPokemonJumpGfx.r()).msgWindowState += 1);
            } else {
                break 'l1;
            }
        }
        if fall || sw1 == 1 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn HandlePlayAgainInput() -> i8 {
    Menu_ProcessInputNoWrapClearOnChoose()
}
fn AddMessageWindow(left: u32, top: u32, width: u32, height: u32) -> u32 {
    let mut window: WindowTemplate = zeroed();
    window.bg = BG_INTERFACE;
    window.tilemapLeft = left as u8;
    window.tilemapTop = top as u8;
    window.width = width as u8;
    window.height = height as u8;
    window.paletteNum = 15;
    window.baseBlock = 0x43;
    let windowId: u32 = AddWindow(&window) as u32;
    FillWindowPixelBuffer(windowId as u8, 0x11);
    windowId
}
fn CreatePokeJumpYesNoMenu(left: u16, top: u16, cursorPos: u8) {
    let mut window: WindowTemplate = zeroed();
    window.bg = BG_INTERFACE;
    window.tilemapLeft = left as u8;
    window.tilemapTop = top as u8;
    window.width = 6;
    window.height = 4;
    window.paletteNum = 2;
    window.baseBlock = 0x2B;
    CreateYesNoMenu(crate::global::lend(&mut window), 1, 0xD, cursorPos);
}
fn PrintScoreSuffixes() {
    let mut color: CArray<u8, 3> = CArray([0, 2, 3]);
    PutWindowTilemap(WIN_POINTS);
    PutWindowTilemap(WIN_TIMES);
    FillWindowPixelBuffer(WIN_POINTS, 0);
    FillWindowPixelBuffer(WIN_TIMES, 0);
    AddTextPrinterParameterized3(
        WIN_POINTS,
        FONT_SMALL,
        0,
        1,
        crate::global::Loan::items(&mut color),
        0,
        crate::global::Link::table(&crate::data::strings::gText_SpacePoints2),
    );
    AddTextPrinterParameterized3(
        WIN_TIMES,
        FONT_SMALL,
        0,
        1,
        crate::global::Loan::items(&mut color),
        0,
        crate::global::Link::table(&crate::data::strings::gText_SpaceTimes3),
    );
}
fn CreateJumpMonSprites() {
    let mut y: i32 = 0;
    let playersCount: i32 = GetNumPokeJumpPlayers() as i32;
    let mut xCoords: crate::global::Loan<'_, i16> = sMonXCoords[playersCount - 2];
    for i in 0..playersCount {
        let monInfo: &crate::global::Global<PokemonJump_MonInfo> =
            (GetMonInfoByMultiplayerId(i as u8)).r();
        y = (*crate::c::view::<CArray<MonCoords, 0>, _>(
            &crate::data::data_tables::gMonFrontPicCoords,
        ))[crate::gl!(monInfo.species)]
        .y_offset as i32;
        CreateJumpMonSprite(
            sPokemonJumpGfx.r(),
            monInfo,
            *xCoords,
            y as i16 + 112,
            i as u8,
        );
        CreateStarSprite(sPokemonJumpGfx.r(), *xCoords, 112, i as u8);
        xCoords = xCoords.at(1);
    }
}
fn SetMonSpriteY(id: u32, y: i16) {
    (*crate::gl!((sPokemonJumpGfx.r()).monSprites[id])).y2 = y;
}
fn UpdateVineSwing(vineState: i32) {
    UpdateVineAnim(sPokemonJumpGfx.r(), vineState);
    ChangeBgY(
        BG_VENUSAUR,
        (sVenusaurStates[vineState] as i32 * 5) << 13,
        BG_COORD_SET,
    );
}
fn DoSameJumpTimeBonus(mut flags: u8) -> i32 {
    let mut numPlayers: i32 = 0;
    for i in 0..MAX_RFU_PLAYERS {
        if flags as i32 & 1 != 0 {
            DoStarAnim(sPokemonJumpGfx.r(), i);
            numPlayers += 1;
        }
        flags >>= 1;
    }
    ShowBonus(numPlayers as u8 - 2);
    numPlayers
}
fn InitDigitPrinters() {
    let mut template: DigitObjUtilTemplate = zeroed();
    template.set_shape(0);
    template.set_size(0);
    template.set_strConvMode(0);
    template.set_priority(1);
    template.oamCount = 5;
    template.xDelta = 8;
    template.x = 108;
    template.y = 6;
    template.spriteSheet = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (&raw const *sSpriteSheet_Digits).cast_mut() as *mut c_void as *mut SpriteSheet
        )
    };
    template.spritePal = crate::global::Rom::of(&*sSpritePalette_Digits).link();
    DigitObjUtil_Init(NUM_WINDOWS);
    DigitObjUtil_CreatePrinter(WIN_POINTS as u32, 0, crate::global::lend(&mut template));
    template.oamCount = 4;
    template.x = 30;
    template.y = 6;
    DigitObjUtil_CreatePrinter(WIN_TIMES as u32, 0, crate::global::lend(&mut template));
}
fn PrintScore(num: i32) {
    DigitObjUtil_PrintNumOn(WIN_POINTS as u32, num);
}
fn PrintJumpsInRow(num: u16) {
    DigitObjUtil_PrintNumOn(WIN_TIMES as u32, num as i32);
}
fn StartMonHitShake(multiplayerId: u8) {
    Gfx_StartMonHitShake(sPokemonJumpGfx.r(), multiplayerId as i32);
}
fn StartMonHitFlash(multiplayerId: u8) {
    Gfx_StartMonHitFlash(sPokemonJumpGfx.r(), multiplayerId as i32);
}
fn IsMonHitShakeActive(multiplayerId: i32) -> i32 {
    Gfx_IsMonHitShakeActive(sPokemonJumpGfx.r(), multiplayerId) as i32
}
fn StopMonHitFlash() {
    Gfx_StopMonHitFlash(sPokemonJumpGfx.r());
}
fn ResetMonSpriteSubpriorities() {
    Gfx_ResetMonSpriteSubpriorities(sPokemonJumpGfx.r());
}
fn StartMonIntroBounce(multiplayerId: i32) {
    Gfx_StartMonIntroBounce(sPokemonJumpGfx.r(), multiplayerId);
}
fn IsMonIntroBounceActive() -> i32 {
    Gfx_IsMonIntroBounceActive(sPokemonJumpGfx.r()) as i32
}
fn AddPlayerNameWindows() {
    let mut window: WindowTemplate = zeroed();
    let playersCount: i32 = GetNumPokeJumpPlayers() as i32;
    let mut winCoords: crate::global::Loan<'_, u16> = sPlayerNameWindowCoords[playersCount - 2];
    window.bg = BG_INTERFACE;
    window.width = 8;
    window.height = 2;
    window.paletteNum = 2;
    window.baseBlock = 0x2B;
    for i in 0..playersCount {
        window.tilemapLeft = *winCoords as u8;
        window.tilemapTop = *winCoords.at(1) as u8;
        crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[i] = AddWindow(&window));
        ClearWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[i]) as u8);
        window.baseBlock += 0x10;
        winCoords = winCoords.at(2);
    }
    CopyBgTilemapBufferToVram(BG_INTERFACE);
}
fn PrintPokeJumpPlayerName(multiplayerId: i32, bgColor: u8, fgColor: u8, shadow: u8) {
    let mut colors: CArray<u8, 3> = zeroed();
    colors[0] = bgColor;
    colors[1] = fgColor;
    colors[2] = shadow;
    FillWindowPixelBuffer(
        crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[multiplayerId]) as u8,
        0,
    );
    let mut x: u32 =
        64 - GetStringWidth(FONT_NORMAL, GetPokeJumpPlayerName(multiplayerId as u8), -1) as u32;
    x /= 2;
    AddTextPrinterParameterized3(
        crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[multiplayerId]) as u8,
        FONT_NORMAL,
        x as u8,
        1,
        crate::global::Loan::items(&mut colors),
        TEXT_SKIP_DRAW as i8,
        GetPokeJumpPlayerName(multiplayerId as u8),
    );
    CopyWindowToVram(
        crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[multiplayerId]) as u8,
        COPYWIN_GFX,
    );
}
fn PrintPokeJumpPlayerNames(highlightSelf: u32) {
    let mut multiplayerId: i32 = 0;
    let playersCount: i32 = GetNumPokeJumpPlayers() as i32;
    if highlightSelf == 0 {
        for i in 0..playersCount {
            PrintPokeJumpPlayerName(
                i,
                TEXT_COLOR_TRANSPARENT,
                TEXT_COLOR_DARK_GRAY,
                TEXT_COLOR_LIGHT_GRAY,
            );
        }
    } else {
        multiplayerId = GetPokeJumpMultiplayerId() as i32;
        for i in 0..playersCount {
            if multiplayerId != i {
                PrintPokeJumpPlayerName(
                    i,
                    TEXT_COLOR_TRANSPARENT,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_LIGHT_GRAY,
                );
            } else {
                PrintPokeJumpPlayerName(
                    i,
                    TEXT_COLOR_TRANSPARENT,
                    TEXT_COLOR_RED,
                    TEXT_COLOR_LIGHT_RED,
                );
            }
        }
    }
}
pub(crate) fn DrawPlayerNameWindows() {
    let playersCount: i32 = GetNumPokeJumpPlayers() as i32;
    for i in 0..playersCount {
        PutWindowTilemap(crate::gl!((sPokemonJumpGfx.r()).nameWindowIds[i]) as u8);
    }
    CopyBgTilemapBufferToVram(BG_INTERFACE);
}
fn ShowBonus(bonusId: u8) {
    crate::gl!((sPokemonJumpGfx.r()).bonusTimer = 0);
    ChangeBgX(BG_BONUSES, bonusId as i32 / 2 * 256 * 256, BG_COORD_SET);
    ChangeBgY(
        BG_BONUSES,
        (bonusId as i32 % 2 * 256 - 40) * 256,
        BG_COORD_SET,
    );
    ShowBg(BG_BONUSES);
    CreateTask(Some(Task_UpdateBonus), 4);
}
fn UpdateBonus() -> u32 {
    if crate::gl!((sPokemonJumpGfx.r()).bonusTimer) >= 32 {
        return FALSE as u32;
    } else {
        ChangeBgY(BG_BONUSES, 128, BG_COORD_ADD);
        if ({
            crate::gl!((sPokemonJumpGfx.r()).bonusTimer += 1);
            crate::gl!((sPokemonJumpGfx.r()).bonusTimer)
        }) >= 32
        {
            HideBg(BG_BONUSES);
        }
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_UpdateBonus(taskId: u8) {
    if UpdateBonus() == 0 {
        DestroyTask(taskId);
    }
}
fn SendPacket_MonInfo(monInfo: &crate::global::Global<PokemonJump_MonInfo>) {
    let mut packet: MonInfoPacket = zeroed();
    packet.id = PACKET_MON_INFO;
    packet.species = crate::gl!(monInfo.species);
    packet.otId = crate::gl!(monInfo.otId);
    packet.personality = crate::gl!(monInfo.personality);
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_MonInfo(
    multiplayerId: i32,
    monInfo: &crate::global::Global<PokemonJump_MonInfo>,
) -> u32 {
    let mut packet: MonInfoPacket = zeroed();
    if crate::gl!(gRecvCmds[multiplayerId][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    memcpy(
        crate::global::Loan::of(&mut packet).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[multiplayerId][1])).cast(),
        12,
    );
    if packet.id == PACKET_MON_INFO {
        crate::gl!(monInfo.species = packet.species);
        crate::gl!(monInfo.otId = packet.otId);
        crate::gl!(monInfo.personality = packet.personality);
        return TRUE as u32;
    }
    FALSE as u32
}
fn SendPacket_Unused(data: u32) {
    let mut packet: UnusedPacket = zeroed();
    packet.id = PACKET_UNUSED;
    packet.data = data;
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn SendPacket_LeaderState(
    player: &crate::global::Global<PokemonJump_Player>,
    comm: &crate::global::Global<PokemonJump_CommData>,
) {
    let mut packet: LeaderStatePacket = zeroed();
    packet.id = PACKET_LEADER_STATE;
    packet.set_jumpScore(crate::gl!(comm.jumpScore));
    packet.set_receivedBonusFlags(crate::gl!(comm.receivedBonusFlags));
    packet.funcId = crate::gl!(comm.funcId);
    packet.vineTimer = crate::gl!(comm.data);
    packet.set_jumpsInRow(crate::gl!(comm.jumpsInRow) as u32);
    packet.monState = crate::gl!(player.monState) as u8;
    packet.set_jumpState(crate::gl!(player.jumpState) as u8);
    packet.jumpTimeStart = crate::gl!(player.jumpTimeStart);
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_LeaderState(
    player: &crate::global::Global<PokemonJump_Player>,
    comm: &crate::global::Global<PokemonJump_CommData>,
) -> u32 {
    let mut packet: LeaderStatePacket = zeroed();
    if crate::gl!(gRecvCmds[0][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    memcpy(
        crate::global::Loan::of(&mut packet).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[0][1])).cast(),
        12,
    );
    if packet.id != PACKET_LEADER_STATE {
        return FALSE as u32;
    }
    crate::gl!(comm.jumpScore = packet.jumpScore());
    crate::gl!(comm.receivedBonusFlags = packet.receivedBonusFlags());
    crate::gl!(comm.funcId = packet.funcId);
    crate::gl!(comm.data = packet.vineTimer);
    crate::gl!(comm.jumpsInRow = packet.jumpsInRow() as u16);
    crate::gl!(player.monState = packet.monState as u16);
    crate::gl!(player.jumpState = packet.jumpState() as i32);
    crate::gl!(player.jumpTimeStart = packet.jumpTimeStart);
    TRUE as u32
}
fn SendPacket_MemberState(
    player: &crate::global::Global<PokemonJump_Player>,
    funcId: u8,
    playAgainState: u16,
) {
    let mut packet: MemberStatePacket = zeroed();
    packet.id = PACKET_MEMBER_STATE;
    packet.monState = crate::gl!(player.monState) as u8;
    packet.jumpState = crate::gl!(player.jumpState) as u8;
    packet.funcFinished = crate::gl!(player.funcFinished) as u8;
    packet.jumpTimeStart = crate::gl!(player.jumpTimeStart);
    packet.funcId = funcId;
    packet.playAgainState = playAgainState;
    Rfu_SendPacket(crate::global::Loan::of(&mut packet).cast());
}
fn RecvPacket_MemberStateToLeader(
    player: &crate::global::Global<PokemonJump_Player>,
    multiplayerId: i32,
    mut funcId: crate::global::Loan<'_, u8>,
    mut playAgainState: crate::global::Loan<'_, u16>,
) -> u32 {
    let mut packet: MemberStatePacket = zeroed();
    if crate::gl!(gRecvCmds[multiplayerId][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    memcpy(
        crate::global::Loan::of(&mut packet).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[multiplayerId][1])).cast(),
        12,
    );
    if packet.id != PACKET_MEMBER_STATE {
        return FALSE as u32;
    }
    crate::gl!(player.monState = packet.monState as u16);
    crate::gl!(player.jumpState = packet.jumpState as i32);
    crate::gl!(player.funcFinished = packet.funcFinished as u32);
    crate::gl!(player.jumpTimeStart = packet.jumpTimeStart);
    *funcId = packet.funcId;
    *playAgainState = packet.playAgainState;
    TRUE as u32
}
fn RecvPacket_MemberStateToMember(
    player: &crate::global::Global<PokemonJump_Player>,
    multiplayerId: i32,
) -> u32 {
    let mut packet: MemberStatePacket = zeroed();
    if crate::gl!(gRecvCmds[multiplayerId][0]) as i32 & RFUCMD_MASK != RFUCMD_SEND_PACKET {
        return FALSE as u32;
    }
    memcpy(
        crate::global::Loan::of(&mut packet).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::link::gRecvCmds;[multiplayerId][1])).cast(),
        12,
    );
    if packet.id != PACKET_MEMBER_STATE {
        return FALSE as u32;
    }
    crate::gl!(player.monState = packet.monState as u16);
    crate::gl!(player.jumpState = packet.jumpState as i32);
    crate::gl!(player.funcFinished = packet.funcFinished as u32);
    crate::gl!(player.jumpTimeStart = packet.jumpTimeStart);
    TRUE as u32
}
fn GetPokeJumpRecords() -> crate::global::Link<PokemonJumpRecords> {
    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).pokeJump))
}
#[unsafe(no_mangle)]
pub fn ResetPokemonJumpRecords() {
    let records: &crate::global::Global<PokemonJumpRecords> = GetPokeJumpRecords().r();
    crate::gl!(records.jumpsInRow = 0);
    crate::gl!(records.bestJumpScore = 0);
    crate::gl!(records.excellentsInRow = 0);
    crate::gl!(records.gamesWithMaxPlayers = 0);
    crate::gl!(records.unused2 = 0);
    crate::gl!(records.unused1 = 0);
}
pub(crate) fn TryUpdateRecords(jumpScore: u32, jumpsInRow: u16, excellentsInRow: u16) -> u32 {
    let records: &crate::global::Global<PokemonJumpRecords> = GetPokeJumpRecords().r();
    let mut newRecord: u32 = FALSE as u32;
    if crate::gl!(records.bestJumpScore) < jumpScore && jumpScore <= MAX_JUMP_SCORE {
        crate::gl!(records.bestJumpScore = jumpScore);
        newRecord = TRUE as u32;
    }
    if crate::gl!(records.jumpsInRow) < jumpsInRow && jumpsInRow <= MAX_JUMPS {
        crate::gl!(records.jumpsInRow = jumpsInRow);
        newRecord = TRUE as u32;
    }
    if crate::gl!(records.excellentsInRow) < excellentsInRow && excellentsInRow <= MAX_JUMPS {
        crate::gl!(records.excellentsInRow = excellentsInRow);
        newRecord = TRUE as u32;
    }
    newRecord
}
fn IncrementGamesWithMaxPlayers() {
    let records: &crate::global::Global<PokemonJumpRecords> = GetPokeJumpRecords().r();
    if crate::gl!(records.gamesWithMaxPlayers) < 9999 {
        crate::gl!(records.gamesWithMaxPlayers += 1);
    }
}
#[unsafe(no_mangle)]
pub fn ShowPokemonJumpRecords() {
    let taskId: u8 = CreateTask(Some(Task_ShowPokemonJumpRecords), 0);
    Task_ShowPokemonJumpRecords(taskId);
}
pub(crate) fn Task_ShowPokemonJumpRecords(taskId: u8) {
    let mut window: WindowTemplate = zeroed();
    let mut width: i32 = 0;
    let mut widthCurr: i32 = 0;
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            window = *sWindowTemplate_Records;
            width = GetStringWidth(
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_PkmnJumpRecords),
                0,
            );
            for i in 0..3i32 {
                widthCurr = GetStringWidth(FONT_NORMAL, sRecordsTexts[i], 0) + 38;
                if widthCurr > width {
                    width = widthCurr;
                }
            }
            width = (width + 7) / 8;
            if width & 1 != 0 {
                width += 1;
            }
            window.tilemapLeft = ((30 - width) / 2) as u8;
            window.width = width as u8;
            *data.at(1) = AddWindow(&window) as i16;
            PrintRecordsText(*data.at(1) as u16, width);
            CopyWindowToVram(*data.at(1) as u8, COPYWIN_FULL);
            *data += 1;
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                *data += 1;
            }
        }
        2 => {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                rbox_fill_rectangle(*data.at(1) as u8);
                CopyWindowToVram(*data.at(1) as u8, COPYWIN_MAP);
                *data += 1;
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            RemoveWindow(*data.at(1) as u8);
            DestroyTask(taskId);
            ScriptContext_Enable();
        }
        _ => {}
    }
}
pub(crate) fn PrintRecordsText(windowId: u16, width: i32) {
    let mut x: i32 = 0;
    let mut recordNums: CArray<i32, 3> = zeroed();
    let records: &crate::global::Global<PokemonJumpRecords> = GetPokeJumpRecords().r();
    recordNums[0] = crate::gl!(records.jumpsInRow) as i32;
    recordNums[1] = crate::gl!(records.bestJumpScore) as i32;
    recordNums[2] = crate::gl!(records.excellentsInRow) as i32;
    LoadUserWindowBorderGfx_(windowId as u8, 0x21D, 208);
    DrawTextBorderOuter(windowId as u8, 0x21D, 13);
    FillWindowPixelBuffer(windowId as u8, 17);
    AddTextPrinterParameterized(
        windowId as u8,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_PkmnJumpRecords),
        GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Link::table(&crate::data::strings::gText_PkmnJumpRecords),
            width * 8,
        ) as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    for i in 0..3i32 {
        AddTextPrinterParameterized(
            windowId as u8,
            FONT_NORMAL,
            sRecordsTexts[i],
            0,
            25 + i as u8 * 16,
            TEXT_SKIP_DRAW,
            None,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            recordNums[i],
            STR_CONV_MODE_LEFT_ALIGN,
            5,
        );
        TruncateToFirstWordOnly(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        x = width * 8
            - GetStringWidth(
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                0,
            );
        AddTextPrinterParameterized(
            windowId as u8,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            x as u8,
            25 + i as u8 * 16,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    PutWindowTilemap(windowId as u8);
}
fn TruncateToFirstWordOnly(mut str: crate::global::Loan<'_, u8>) {
    while *str != EOS {
        if *str == CHAR_SPACE {
            *str = EOS;
            break;
        }
        str = str.at(1);
    }
}
