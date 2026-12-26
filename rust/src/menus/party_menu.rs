//! Translated from `src/party_menu.c` by tools/rustport/c2rs.py.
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
    clippy::manual_swap,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_anim_mons::{GetBattlerAtPosition, GetBattlerSide, IsDoubleBattle};
use crate::battle_controller_player::CB2_SetUpReshowBattleScreenAfterMenu;
use crate::battle_gfx_sfx_util::HandleBattleLowHpMusicChange;
use crate::battle_interface::{GetHPBarLevel, GetScaledHPFraction};
use crate::battle_main::gBattlerPartyIndexes;
use crate::battle_main::{
    gBattleStruct, gBattleTypeFlags, gBattlerInMenuId, gBattlersCount, gMoveToLearn,
    gMultiPartnerParty,
};
use crate::battle_pike::InBattlePike;
use crate::battle_pyramid::CurrentBattlePyramidLocation;
use crate::battle_pyramid_bag::{
    CB2_ReturnToPyramidBagMenu, GoToBattlePyramidBagMenu, gPyramidBagMenuState,
};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, FillBgTilemapBufferRect, FillBgTilemapBufferRect_Palette0,
    IsDma3ManagerBusyWithBgCopy, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::{GetContestEntryEligibility, gContestMonPartyIndex};
use crate::easy_chat::DoEasyChatScreen;
use crate::event_data::{FlagGet, VarGet};
use crate::evolution_scene::{BeginEvolutionScene, gCB2_AfterEvolution};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_Result};
use crate::field_control_avatar::TrySetDiveWarp;
use crate::field_effect::{FieldEffectStart, gFieldEffectArguments};
use crate::field_player_avatar::{
    GetXYCoordsOneStepInFrontOfPlayer, IsPlayerFacingSurfableFishableWater, IsPlayerSurfingNorth,
    PartyHasMonWithSurf, TestPlayerAvatarFlags,
};
use crate::field_screen_effect::{FadeInFromBlack, FieldCB_ContinueScriptHandleMusic};
use crate::field_specials::InMultiPartnerRoom;
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::fieldmap::{MapGridGetMetatileBehaviorAt, gMapHeader};
use crate::fldeff_softboiled::{ChooseMonForSoftboiled, Task_TryUseSoftboiledOnPartyMon};
use crate::gpu_regs::SetGpuReg;
use crate::international_string_util::ConvertInternationalPlayerName;
use crate::item::{
    AddBagItem, AddPCItem, CopyItemName, GetPocketByItemId, RemoveBagItem, RemovePCItem,
};
use crate::item_menu::{GoToBagMenu, gSpecialVar_ItemId};
use crate::item_use::CheckIfItemIsTMHMOrEvolutionStone;
use crate::link_rfu_2::GetHostRfuGameData;
use crate::mail::ReadMail;
use crate::mail_data::ItemIsMail;
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized3, AddTextPrinterParameterized4,
    ClearScheduledBgCopiesToVram, ClearStdWindowAndFrameToTransparent, CopyToBufferFromBgTilemap,
    CreateYesNoMenu, DoScheduledBgTilemapCopiesToVram, DrawStdFrameWithCustomTileAndPalette,
    GetPlayerTextSpeedDelay, InitMenuInUpperLeftCorner, InitMenuInUpperLeftCornerNormal,
    Menu_GetCursorPos, Menu_ProcessInput, Menu_ProcessInputNoWrapAround_other,
    Menu_ProcessInputNoWrapClearOnChoose, ProcessMenuInput_other, ScheduleBgCopyTilemapToVram,
    SetBgTilemapPalette, SetWindowTemplateFields, malloc_and_decompress,
};
use crate::menu_helpers::{
    GetLRKeysPressedAndHeld, MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv,
    ResetAllBgsCoordinates, ResetVramOamAndBgCntRegs, RunTextPrintersRetIsActive,
    SetVBlankHBlankCallbacksToNull,
};
use crate::menu_specialized::{DrawLevelUpWindowPg1, DrawLevelUpWindowPg2};
use crate::metatile_behavior::MetatileBehavior_IsWaterfall;
use crate::overworld::{
    CB2_ReturnToField, CB2_ReturnToFieldContinueScriptPlayMapMusic, CB2_ReturnToFieldWithOpenMenu,
    CleanupOverworldWindowsAndTilemaps, Overworld_GetMapHeaderByGroupAndId,
    Overworld_MapTypeAllowsTeleportAndFly, gFieldCallback, gFieldCallback2,
};
use crate::palette::gPlttBufferUnfaded;
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::player_pc::{Mailbox_ReturnToMailListAfterDeposit, gPlayerPCItemPageInfo};
use crate::pokemon::{
    AdjustFriendship, CalculatePlayerPartyCount, CanMonLearnTMHM, CheckPartyPokerus,
    ExecuteTableBasedItemEffect, GetEvolutionTargetSpecies, GetMonData2, GetMonData3, GetMonGender,
    GetNumberOfRelearnableMoves, GetPlayerFlankId, GetTrainerPartnerName, GiveMoveToMon,
    MonTryLearningNewMove, RemoveMonPPBonus, SetMonData, SetMonMoveSlot,
    SetMonPreventsSwitchingString, gEnemyParty, gPlayerParty, gPlayerPartyCount,
};
use crate::pokemon_icon::{
    CreateMonIcon, LoadMonIconPalettes, SetPartyHPBarSprite, SpriteCB_MonIcon, UpdateMonIconFrame,
};
use crate::pokemon_jump::IsSpeciesAllowedInPokemonJump;
use crate::pokemon_storage_system::AnyStorageMonWithMove;
use crate::pokemon_summary_screen::{
    GetMoveSlotToReplace, ShowPokemonSummaryScreen, ShowSelectMovePokemonSummaryScreen,
    gLastViewedMonIndex,
};
use crate::region_map::{CB2_OpenFlyMap, GetMapNameGeneric};
use crate::reshow_battle_screen::ReshowBattleScreenDummy;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::{
    IsFanfareTaskInactive, PlayFanfare, PlayFanfareByFanfareNum, PlaySE, WaitFanfare,
};
use crate::sprite::CreateSprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::start_menu::AppendToList;
use crate::string_util::StringGet_Nickname;
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks, SwitchTaskToFollowupFunc};
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::text::{DeactivateAllTextPrinters, GetFontAttribute, GetMenuCursorDimensionByFont};
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trade::{CanRegisterMonForTradingBoard, CanSpinTradeMon, GetUnionRoomTradeMessageId};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::{
    InUnionRoom, gRfuPartnerCompatibilityData, gUnionRoomOfferedSpecies, gUnionRoomRequestedMonType,
};
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    FreeAllWindowBuffers, GetWindowAttribute, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `BlitBitmapToWindow` with this module's view of its types.
#[inline]
fn BlitBitmapToWindow(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16, a4: u16, a5: u16) {
    crate::window::BlitBitmapToWindow(a0, a1.rom().cast(), a2, a3, a4, a5);
}
/// `ClearMail` with this module's view of its types.
#[inline]
fn ClearMail(a0: crate::global::Loan<'_, Mail>) {
    {
        crate::mail_data::ClearMail(a0.cast());
    }
}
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
/// `CopyRectToBgTilemapBufferRect` with this module's view of its types.
#[inline]
fn CopyRectToBgTilemapBufferRect(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
    a7: u8,
    a8: u8,
    a9: u8,
    a10: u8,
    a11: i16,
    a12: i16,
) {
    crate::bg::CopyRectToBgTilemapBufferRect(
        a0,
        a1.rom().cast(),
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        a10,
        a11,
        a12,
    );
}
/// `CopyToBgTilemapBufferRect_ChangePalette` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBufferRect_ChangePalette(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
) {
    {
        crate::bg::CopyToBgTilemapBufferRect_ChangePalette(a0, a1.rom().cast(), a2, a3, a4, a5, a6);
    }
}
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
/// `GiveMailToMon` with this module's view of its types.
#[inline]
fn GiveMailToMon(a0: &crate::global::Global<Pokemon>, a1: &crate::global::Global<Mail>) -> u8 {
    crate::mail_data::GiveMailToMon(
        crate::global::Loan::to(a0).cast(),
        crate::global::Loan::to(a1).cast(),
    )
}
/// `GiveMailToMonByItemId` with this module's view of its types.
#[inline]
fn GiveMailToMonByItemId(a0: &crate::global::Global<Pokemon>, a1: u16) -> u8 {
    crate::mail_data::GiveMailToMonByItemId(crate::global::Loan::to(a0).cast(), a1)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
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
/// `SetTaskFuncWithFollowupFunc` with this module's view of its types.
#[inline]
fn SetTaskFuncWithFollowupFunc(a0: u8, a1: Option<fn(u8)>, a2: Option<fn(u8)>) {
    crate::task::SetTaskFuncWithFollowupFunc(
        a0,
        a1.unwrap_or_else(|| crate::c::missing()),
        a2.unwrap_or_else(|| crate::c::missing()),
    );
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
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
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
/// `TakeMailFromMon` with this module's view of its types.
#[inline]
fn TakeMailFromMon(a0: &crate::global::Global<Pokemon>) {
    crate::mail_data::TakeMailFromMon(crate::global::Loan::to(a0).cast());
}
/// `TakeMailFromMonAndSave` with this module's view of its types.
#[inline]
fn TakeMailFromMonAndSave(a0: &crate::global::Global<Pokemon>) -> u8 {
    crate::mail_data::TakeMailFromMonAndSave(crate::global::Loan::to(a0).cast())
}
// The C's names for task and sprite data slots.
const tKeepOpen: usize = 0;
const tUsedOnSlot: usize = 0;
const tXPos: usize = 0;
const tHadEffect: usize = 1;
const tLastSlotUsed: usize = 2;
// Data tables (translate with cdata.py): gTutorMoves sTutorLearnsets sPartyMenuBgTemplates sPartyBoxInfoRects sPartyMenuSpriteCoords sConfirmButton_Tilemap sCancelButton_Tilemap sFontColorTable sSinglePartyMenuWindowTemplate sDoublePartyMenuWindowTemplate sMultiPartyMenuWindowTemplate sShowcaseMultiPartyMenuWindowTemplate sCancelButtonWindowTemplate sMultiCancelButtonWindowTemplate sConfirmButtonWindowTemplate sDefaultPartyMsgWindowTemplate sDoWhatWithMonMsgWindowTemplate sDoWhatWithItemMsgWindowTemplate sDoWhatWithMailMsgWindowTemplate sWhichMoveMsgWindowTemplate sAlreadyHoldingOneMsgWindowTemplate sItemGiveTakeWindowTemplate sMailReadTakeWindowTemplate sMoveSelectWindowTemplate sPartyMenuYesNoWindowTemplate sLevelUpStatsWindowTemplate sUnusedWindowTemplate1 sUnusedWindowTemplate2 sSlotTilemap_Main sSlotTilemap_MainNoHP sSlotTilemap_Wide sSlotTilemap_WideNoHP sSlotTilemap_WideEmpty sGenderPalOffsets sHPBarPalOffsets sPartyBoxPalOffsets1 sPartyBoxPalOffsets2 sPartyBoxNoMonPalOffsets sGenderMalePalIds sGenderFemalePalIds sHPBarGreenPalIds sHPBarYellowPalIds sHPBarRedPalIds sPartyBoxEmptySlotPalIds1 sPartyBoxMultiPalIds1 sPartyBoxFaintedPalIds1 sPartyBoxCurrSelectionPalIds1 sPartyBoxCurrSelectionMultiPalIds sPartyBoxCurrSelectionFaintedPalIds sPartyBoxSelectedForActionPalIds1 sPartyBoxEmptySlotPalIds2 sPartyBoxMultiPalIds2 sPartyBoxFaintedPalIds2 sPartyBoxCurrSelectionPalIds2 sPartyBoxSelectedForActionPalIds2 sPartyBoxNoMonPalIds sActionStringTable sDescriptionStringTable sUnusedData sCursorOptions sPartyMenuAction_SummarySwitchCancel sPartyMenuAction_ShiftSummaryCancel sPartyMenuAction_SendOutSummaryCancel sPartyMenuAction_SummaryCancel sPartyMenuAction_EnterSummaryCancel sPartyMenuAction_NoEntrySummaryCancel sPartyMenuAction_StoreSummaryCancel sPartyMenuAction_GiveTakeItemCancel sPartyMenuAction_ReadTakeMailCancel sPartyMenuAction_RegisterSummaryCancel sPartyMenuAction_TradeSummaryCancel1 sPartyMenuAction_TradeSummaryCancel2 sPartyMenuAction_TakeItemTossCancel sPartyMenuActions sPartyMenuActionCounts sFieldMoves sFieldMoveCursorCallbacks sUnionRoomTradeMessages sHeldItemGfx sHeldItemPalette sOamData_HeldItem sSpriteAnim_HeldItem sSpriteAnim_HeldMail sSpriteAnimTable_HeldItem sSpriteSheet_HeldItem sSpritePalette_HeldItem sSpriteTemplate_HeldItem sOamData_MenuPokeball sPokeballAnim_Closed sPokeballAnim_Open sSpriteAnimTable_MenuPokeball sSpriteSheet_MenuPokeball sSpritePalette_MenuPokeball sSpriteTemplate_MenuPokeball sOamData_MenuPokeballSmall sSmallPokeballAnim_Closed sSmallPokeballAnim_Open sSmallPokeballAnim_Blank1 sSmallPokeballAnim_Blank2 sSmallPokeballAnim_Blank3 sSmallPokeballAnim_Blank4 sSpriteAnimTable_MenuPokeballSmall sSpriteSheet_MenuPokeballSmall sSpriteTemplate_MenuPokeballSmall sOamData_StatusCondition sSpriteAnim_StatusPoison sSpriteAnim_StatusParalyzed sSpriteAnim_StatusSleep sSpriteAnim_StatusFrozen sSpriteAnim_StatusBurn sSpriteAnim_StatusPokerus sSpriteAnim_StatusFaint sSpriteAnim_Blank sSpriteTemplate_StatusCondition sSpriteSheet_StatusIcons sSpritePalette_StatusIcons sSpriteTemplate_StatusIcons sMultiBattlePartnersPartyMask sUnused_StatStrings sTMHMMoves

/// `struct PartyMenuInternal`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartyMenuInternal {
    pub task: Option<fn(u8)>,
    pub exitCallback: Option<fn()>,
    bits_8: u32,
    pub windowId: CArray<u8, 3>,
    pub actions: CArray<u8, 8>,
    pub numActions: u8,
    pub palBuffer: CArray<u16, 256>,
    pub data: CArray<i16, 16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PartyMenuInternal {}

impl PartyMenuInternal {
    #[inline(always)]
    pub fn chooseHalf(&self) -> u32 {
        self.bits_8 & 0x1
    }
    #[inline(always)]
    pub fn set_chooseHalf(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn lastSelectedSlot(&self) -> u32 {
        (self.bits_8 >> 1) & 0x7
    }
    #[inline(always)]
    pub fn set_lastSelectedSlot(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !(0x7 << 1)) | ((v & 0x7) << 1);
    }
    #[inline(always)]
    pub fn spriteIdConfirmPokeball(&self) -> u32 {
        (self.bits_8 >> 4) & 0x7f
    }
    #[inline(always)]
    pub fn set_spriteIdConfirmPokeball(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !(0x7f << 4)) | ((v & 0x7f) << 4);
    }
    #[inline(always)]
    pub fn spriteIdCancelPokeball(&self) -> u32 {
        (self.bits_8 >> 11) & 0x7f
    }
    #[inline(always)]
    pub fn set_spriteIdCancelPokeball(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !(0x7f << 11)) | ((v & 0x7f) << 11);
    }
    #[inline(always)]
    pub fn messageId(&self) -> u32 {
        (self.bits_8 >> 18) & 0x3fff
    }
    #[inline(always)]
    pub fn set_messageId(&mut self, v: u32) {
        self.bits_8 = (self.bits_8 & !(0x3fff << 18)) | ((v & 0x3fff) << 18);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for PartyMenuInternal {}

unsafe impl Sync for PartyMenuInternal {}

/// `struct PartyMenuBox`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartyMenuBox {
    pub infoRects: crate::global::Link<PartyMenuBoxInfoRects>,
    pub spriteCoords: crate::global::Link<u8>,
    pub windowId: u8,
    pub monSpriteId: u8,
    pub itemSpriteId: u8,
    pub pokeballSpriteId: u8,
    pub statusSpriteId: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PartyMenuBox {}

unsafe impl Sync for PartyMenuBox {}

/// `struct PartyMenuBoxInfoRects`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartyMenuBoxInfoRects {
    pub blitFunc: Option<fn(u8, u8, u8, u8, u8, u8)>,
    pub dimensions: CArray<u8, 24>,
    pub descTextLeft: u8,
    pub descTextTop: u8,
    pub descTextWidth: u8,
    pub descTextHeight: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PartyMenuBoxInfoRects {}

unsafe impl Sync for PartyMenuBoxInfoRects {}

/// `__typeof__(sCursorOptions[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sCursorOptions_0_t {
    pub text: crate::global::Link<u8>,
    pub func: Option<fn(u8)>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sCursorOptions_0_t {}

unsafe impl Sync for sCursorOptions_0_t {}

/// `__typeof__(sFieldMoveCursorCallbacks[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sFieldMoveCursorCallbacks_0_t {
    pub fieldMoveFunc: Option<fn() -> u8>,
    pub msgId: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sFieldMoveCursorCallbacks_0_t {}

unsafe impl Sync for sFieldMoveCursorCallbacks_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PartyMenuInternal>() == 568);
    assert!(offset_of!(PartyMenuInternal, task) == 0);
    assert!(offset_of!(PartyMenuInternal, exitCallback) == 4);
    assert!(offset_of!(PartyMenuInternal, bits_8) == 8);
    assert!(offset_of!(PartyMenuInternal, windowId) == 12);
    assert!(offset_of!(PartyMenuInternal, actions) == 15);
    assert!(offset_of!(PartyMenuInternal, numActions) == 23);
    assert!(offset_of!(PartyMenuInternal, palBuffer) == 24);
    assert!(offset_of!(PartyMenuInternal, data) == 536);
    assert!(size_of::<PartyMenuBox>() == 16);
    assert!(offset_of!(PartyMenuBox, infoRects) == 0);
    assert!(offset_of!(PartyMenuBox, spriteCoords) == 4);
    assert!(offset_of!(PartyMenuBox, windowId) == 8);
    assert!(offset_of!(PartyMenuBox, monSpriteId) == 9);
    assert!(offset_of!(PartyMenuBox, itemSpriteId) == 10);
    assert!(offset_of!(PartyMenuBox, pokeballSpriteId) == 11);
    assert!(offset_of!(PartyMenuBox, statusSpriteId) == 12);
    assert!(size_of::<PartyMenuBoxInfoRects>() == 32);
    assert!(offset_of!(PartyMenuBoxInfoRects, blitFunc) == 0);
    assert!(offset_of!(PartyMenuBoxInfoRects, dimensions) == 4);
    assert!(offset_of!(PartyMenuBoxInfoRects, descTextLeft) == 28);
    assert!(offset_of!(PartyMenuBoxInfoRects, descTextTop) == 29);
    assert!(offset_of!(PartyMenuBoxInfoRects, descTextWidth) == 30);
    assert!(offset_of!(PartyMenuBoxInfoRects, descTextHeight) == 31);
    assert!(size_of::<sCursorOptions_0_t>() == 8);
    assert!(offset_of!(sCursorOptions_0_t, text) == 0);
    assert!(offset_of!(sCursorOptions_0_t, func) == 4);
    assert!(size_of::<sFieldMoveCursorCallbacks_0_t>() == 8);
    assert!(offset_of!(sFieldMoveCursorCallbacks_0_t, fieldMoveFunc) == 0);
    assert!(offset_of!(sFieldMoveCursorCallbacks_0_t, msgId) == 4);
};

const ACTIONS_ENTER: u32 = 4;
const ACTIONS_ITEM: u8 = 8;
const ACTIONS_MAIL: u8 = 9;
const ACTIONS_NONE: u32 = 0;
const ACTIONS_NO_ENTRY: u32 = 5;
const ACTIONS_REGISTER: u32 = 10;
const ACTIONS_SEND_OUT: u8 = 3;
const ACTIONS_SHIFT: u8 = 2;
const ACTIONS_SPIN_TRADE: u32 = 12;
const ACTIONS_STORE: i32 = 6;
const ACTIONS_SUMMARY_ONLY: u32 = 7;
const ACTIONS_SWITCH: u32 = 1;
const ACTIONS_TAKEITEM_TOSS: u32 = 13;
const ACTIONS_TRADE: u32 = 11;
const ALREADY_KNOWS_MOVE: u8 = 2;
const CANNOT_LEARN_MOVE: u8 = 1;
const CANNOT_LEARN_MOVE_IS_EGG: u8 = 3;
const CAN_LEARN_MOVE: u8 = 0;
const FIELD_MOVES_COUNT: u16 = 14;
const FIELD_MOVE_DIG: u8 = 9;
const FIELD_MOVE_FLASH: u8 = 1;
const FIELD_MOVE_FLY: u8 = 5;
const FIELD_MOVE_MILK_DRINK: u8 = 11;
const FIELD_MOVE_SOFT_BOILED: u8 = 12;
const FIELD_MOVE_SURF: u8 = 4;
const FIELD_MOVE_TELEPORT: u8 = 8;
const FIELD_MOVE_WATERFALL: u8 = 7;
const MENU_CANCEL1: u8 = 2;
const MENU_DIR_DOWN: i8 = 1;
const MENU_DIR_LEFT: i8 = -2;
const MENU_DIR_RIGHT: i8 = 2;
const MENU_DIR_UP: i8 = -1;
const MENU_FIELD_MOVES: u8 = 19;
const MENU_ITEM: u8 = 3;
const MENU_MAIL: u8 = 6;
const MENU_SUMMARY: u8 = 0;
const MENU_SWITCH: u8 = 1;
const PARTY_BOX_LEFT_COLUMN: i32 = 0;
const PARTY_BOX_RIGHT_COLUMN: i32 = 1;
const PARTY_PAL_FAINTED: u8 = 2;
const PARTY_PAL_MULTI_ALT: u8 = 8;
const PARTY_PAL_NO_MON: u8 = 64;
const PARTY_PAL_SELECTED: i32 = 1;
const PARTY_PAL_SWITCHING: u8 = 16;
const PARTY_PAL_TO_SOFTBOIL: u8 = 32;
const PARTY_PAL_TO_SWITCH: u8 = 4;
const WIN_MSG: u8 = 6;

static gTutorMoves: Table<CArray<u16, 30>> =
    Table((&raw const crate::data::party_menu::gTutorMoves).cast());
static sActionStringTable: Table<CArray<crate::global::Link<u8>, 27>> =
    Table((&raw const crate::data::party_menu::sActionStringTable).cast());
static sAlreadyHoldingOneMsgWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sAlreadyHoldingOneMsgWindowTemplate).cast());
static sCancelButtonWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sCancelButtonWindowTemplate).cast());
static sCancelButton_Tilemap: Table<CArray<u32, 7>> =
    Table((&raw const crate::data::party_menu::sCancelButton_Tilemap).cast());
static sConfirmButtonWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sConfirmButtonWindowTemplate).cast());
static sConfirmButton_Tilemap: Table<CArray<u32, 7>> =
    Table((&raw const crate::data::party_menu::sConfirmButton_Tilemap).cast());
static sCursorOptions: Table<CArray<sCursorOptions_0_t, 33>> =
    Table((&raw const crate::data::party_menu::sCursorOptions).cast());
static sDefaultPartyMsgWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sDefaultPartyMsgWindowTemplate).cast());
static sDescriptionStringTable: Table<CArray<crate::global::Link<u8>, 13>> =
    Table((&raw const crate::data::party_menu::sDescriptionStringTable).cast());
static sDoWhatWithItemMsgWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sDoWhatWithItemMsgWindowTemplate).cast());
static sDoWhatWithMailMsgWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sDoWhatWithMailMsgWindowTemplate).cast());
static sDoWhatWithMonMsgWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sDoWhatWithMonMsgWindowTemplate).cast());
static sDoublePartyMenuWindowTemplate: Table<CArray<WindowTemplate, 8>> =
    Table((&raw const crate::data::party_menu::sDoublePartyMenuWindowTemplate).cast());
static sFieldMoveCursorCallbacks: Table<CArray<sFieldMoveCursorCallbacks_0_t, 14>> =
    Table((&raw const crate::data::party_menu::sFieldMoveCursorCallbacks).cast());
static sFieldMoves: Table<CArray<u16, 15>> =
    Table((&raw const crate::data::party_menu::sFieldMoves).cast());
static sFontColorTable: Table<CArray<CArray<u8, 3>, 6>> =
    Table((&raw const crate::data::party_menu::sFontColorTable).cast());
static sGenderFemalePalIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sGenderFemalePalIds).cast());
static sGenderMalePalIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sGenderMalePalIds).cast());
static sGenderPalOffsets: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sGenderPalOffsets).cast());
static sHPBarGreenPalIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sHPBarGreenPalIds).cast());
static sHPBarPalOffsets: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sHPBarPalOffsets).cast());
static sHPBarRedPalIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sHPBarRedPalIds).cast());
static sHPBarYellowPalIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::party_menu::sHPBarYellowPalIds).cast());
static sItemGiveTakeWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sItemGiveTakeWindowTemplate).cast());
static sLevelUpStatsWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sLevelUpStatsWindowTemplate).cast());
static sMailReadTakeWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sMailReadTakeWindowTemplate).cast());
static sMoveSelectWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sMoveSelectWindowTemplate).cast());
static sMultiBattlePartnersPartyMask: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::party_menu::sMultiBattlePartnersPartyMask).cast());
static sMultiCancelButtonWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sMultiCancelButtonWindowTemplate).cast());
static sMultiPartyMenuWindowTemplate: Table<CArray<WindowTemplate, 8>> =
    Table((&raw const crate::data::party_menu::sMultiPartyMenuWindowTemplate).cast());
static sPartyBoxCurrSelectionFaintedPalIds: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxCurrSelectionFaintedPalIds).cast());
static sPartyBoxCurrSelectionMultiPalIds: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxCurrSelectionMultiPalIds).cast());
static sPartyBoxCurrSelectionPalIds1: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxCurrSelectionPalIds1).cast());
static sPartyBoxCurrSelectionPalIds2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxCurrSelectionPalIds2).cast());
static sPartyBoxEmptySlotPalIds1: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxEmptySlotPalIds1).cast());
static sPartyBoxEmptySlotPalIds2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxEmptySlotPalIds2).cast());
static sPartyBoxFaintedPalIds1: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxFaintedPalIds1).cast());
static sPartyBoxFaintedPalIds2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxFaintedPalIds2).cast());
static sPartyBoxInfoRects: Table<CArray<PartyMenuBoxInfoRects, 2>> =
    Table((&raw const crate::data::party_menu::sPartyBoxInfoRects).cast());
static sPartyBoxMultiPalIds1: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxMultiPalIds1).cast());
static sPartyBoxMultiPalIds2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxMultiPalIds2).cast());
static sPartyBoxNoMonPalIds: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxNoMonPalIds).cast());
static sPartyBoxNoMonPalOffsets: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxNoMonPalOffsets).cast());
static sPartyBoxPalOffsets1: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxPalOffsets1).cast());
static sPartyBoxPalOffsets2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxPalOffsets2).cast());
static sPartyBoxSelectedForActionPalIds1: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxSelectedForActionPalIds1).cast());
static sPartyBoxSelectedForActionPalIds2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::party_menu::sPartyBoxSelectedForActionPalIds2).cast());
static sPartyMenuActionCounts: Table<CArray<u8, 14>> =
    Table((&raw const crate::data::party_menu::sPartyMenuActionCounts).cast());
static sPartyMenuActions: Table<CArray<crate::global::Link<u8>, 14>> =
    Table((&raw const crate::data::party_menu::sPartyMenuActions).cast());
static sPartyMenuBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::party_menu::sPartyMenuBgTemplates).cast());
static sPartyMenuSpriteCoords: Table<CArray<CArray<CArray<u8, 8>, 6>, 4>> =
    Table((&raw const crate::data::party_menu::sPartyMenuSpriteCoords).cast());
static sPartyMenuYesNoWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sPartyMenuYesNoWindowTemplate).cast());
static sShowcaseMultiPartyMenuWindowTemplate: Table<CArray<WindowTemplate, 7>> =
    Table((&raw const crate::data::party_menu::sShowcaseMultiPartyMenuWindowTemplate).cast());
static sSinglePartyMenuWindowTemplate: Table<CArray<WindowTemplate, 8>> =
    Table((&raw const crate::data::party_menu::sSinglePartyMenuWindowTemplate).cast());
static sSlotTilemap_Main: Table<CArray<u8, 70>> =
    Table((&raw const crate::data::party_menu::sSlotTilemap_Main).cast());
static sSlotTilemap_MainNoHP: Table<CArray<u8, 70>> =
    Table((&raw const crate::data::party_menu::sSlotTilemap_MainNoHP).cast());
static sSlotTilemap_Wide: Table<CArray<u8, 54>> =
    Table((&raw const crate::data::party_menu::sSlotTilemap_Wide).cast());
static sSlotTilemap_WideEmpty: Table<CArray<u8, 54>> =
    Table((&raw const crate::data::party_menu::sSlotTilemap_WideEmpty).cast());
static sSlotTilemap_WideNoHP: Table<CArray<u8, 54>> =
    Table((&raw const crate::data::party_menu::sSlotTilemap_WideNoHP).cast());
static sSpritePalette_HeldItem: Table<SpritePalette> =
    Table((&raw const crate::data::party_menu::sSpritePalette_HeldItem).cast());
static sSpritePalette_MenuPokeball: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::party_menu::sSpritePalette_MenuPokeball).cast());
static sSpritePalette_StatusIcons: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::party_menu::sSpritePalette_StatusIcons).cast());
static sSpriteSheet_HeldItem: Table<SpriteSheet> =
    Table((&raw const crate::data::party_menu::sSpriteSheet_HeldItem).cast());
static sSpriteSheet_MenuPokeball: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::party_menu::sSpriteSheet_MenuPokeball).cast());
static sSpriteSheet_MenuPokeballSmall: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::party_menu::sSpriteSheet_MenuPokeballSmall).cast());
static sSpriteSheet_StatusIcons: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::party_menu::sSpriteSheet_StatusIcons).cast());
static sSpriteTemplate_HeldItem: Table<SpriteTemplate> =
    Table((&raw const crate::data::party_menu::sSpriteTemplate_HeldItem).cast());
static sSpriteTemplate_MenuPokeball: Table<SpriteTemplate> =
    Table((&raw const crate::data::party_menu::sSpriteTemplate_MenuPokeball).cast());
static sSpriteTemplate_MenuPokeballSmall: Table<SpriteTemplate> =
    Table((&raw const crate::data::party_menu::sSpriteTemplate_MenuPokeballSmall).cast());
static sSpriteTemplate_StatusIcons: Table<SpriteTemplate> =
    Table((&raw const crate::data::party_menu::sSpriteTemplate_StatusIcons).cast());
static sTMHMMoves: Table<CArray<u16, 58>> =
    Table((&raw const crate::data::party_menu::sTMHMMoves).cast());
static sTutorLearnsets: Table<CArray<u32, 412>> =
    Table((&raw const crate::data::party_menu::sTutorLearnsets).cast());
static sUnionRoomTradeMessages: Table<CArray<crate::global::Link<u8>, 9>> =
    Table((&raw const crate::data::party_menu::sUnionRoomTradeMessages).cast());
static sWhichMoveMsgWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::party_menu::sWhichMoveMsgWindowTemplate).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPartyMenuInternal: crate::global::Slot<PartyMenuInternal> =
    crate::global::Slot::new();
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPartyMenu: crate::global::Global<PartyMenu> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPartyMenuBoxes: crate::global::Slot<PartyMenuBox> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPartyBgGfxTilemap: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPartyBgTilemapBuffer: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPartyMenuUseExitCallback: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSelectedMonPartyId: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPostMenuFieldCallback: crate::global::Global<Option<fn()>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSlot1TilemapBuffer: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSlot2TilemapBuffer: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSelectedOrderFromParty: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPartyMenuItemId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnused: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBattlePartyCurrentOrder: crate::global::Global<Aligned<CArray<u8, 3>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gItemUseCB: crate::global::Global<Option<fn(u8, Option<fn(u8)>)>> =
    crate::global::Global::new(None);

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
/// `GetOverworldTextboxPalettePtr` with this module's view of its types.
#[inline]
fn GetOverworldTextboxPalettePtr() -> crate::global::Link<u16> {
    // SAFETY: a table in ROM.
    crate::text_window::GetOverworldTextboxPalettePtr()
        .link()
        .cast()
}

fn InitPartyMenu(
    menuType: u8,
    layout: u8,
    partyAction: u8,
    keepCursorPos: u8,
    messageId: u8,
    task: Option<fn(u8)>,
    callback: Option<fn()>,
) {
    ResetPartyMenu();
    sPartyMenuInternal.alloc(568);
    if sPartyMenuInternal.link().is_null() {
        SetMainCallback2(callback);
    } else {
        crate::gl!(gPartyMenu.set_menuType(menuType));
        crate::gl!(gPartyMenu.exitCallback = callback);
        crate::gl!(gPartyMenu.action = partyAction);
        crate::gl!((sPartyMenuInternal.r()).set_messageId(messageId as u32));
        crate::gl!((sPartyMenuInternal.r()).task = task);
        crate::gl!((sPartyMenuInternal.r()).exitCallback = None);
        crate::gl!((sPartyMenuInternal.r()).set_lastSelectedSlot(0));
        crate::gl!((sPartyMenuInternal.r()).set_spriteIdConfirmPokeball(0x7F));
        crate::gl!((sPartyMenuInternal.r()).set_spriteIdCancelPokeball(0x7F));
        if menuType == PARTY_MENU_TYPE_CHOOSE_HALF {
            crate::gl!((sPartyMenuInternal.r()).set_chooseHalf(TRUE as u32));
        } else {
            crate::gl!((sPartyMenuInternal.r()).set_chooseHalf(FALSE as u32));
        }
        if layout != KEEP_PARTY_LAYOUT {
            crate::gl!(gPartyMenu.set_layout(layout));
        }
        for i in 0..16u16 {
            crate::gl!((sPartyMenuInternal.r()).data[i] = 0);
        }
        for i in 0..3u16 {
            crate::gl!((sPartyMenuInternal.r()).windowId[i] = WINDOW_NONE);
        }
        if keepCursorPos == 0 {
            crate::gl!(gPartyMenu.slotId = 0);
        } else if crate::gl!(gPartyMenu.slotId) > 5
            || GetMonData2(
                {
                    let gl_i0 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i0])
                },
                MON_DATA_SPECIES,
            ) == SPECIES_NONE as u32
        {
            crate::gl!(gPartyMenu.slotId = 0);
        }
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_autoScroll(0);
        CalculatePlayerPartyCount();
        SetMainCallback2(Some(CB2_InitPartyMenu));
    }
}
pub(crate) fn CB2_UpdatePartyMenu() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_PartyMenu() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_InitPartyMenu() {
    loop {
        if MenuHelpers_ShouldWaitForLinkRecv() == TRUE
            || ShowPartyMenu() == TRUE
            || MenuHelpers_IsLinkActive() == TRUE
        {
            break;
        }
    }
}
pub(crate) fn ShowPartyMenu() -> u8 {
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankHBlankCallbacksToNull();
            ResetVramOamAndBgCntRegs();
            ClearScheduledBgCopiesToVram();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ScanlineEffect_Stop();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            ResetPaletteFade();
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            crate::gl!(gMain.state += 1);
        }
        3 => {
            ResetSpriteData();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            FreeAllSpritePalettes();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            if MenuHelpers_IsLinkActive() == 0 {
                ResetTasks();
            }
            crate::gl!(gMain.state += 1);
        }
        6 => {
            SetPartyMonsAllowedInMinigame();
            crate::gl!(gMain.state += 1);
        }
        7 => {
            if AllocPartyMenuBg() == 0 {
                ExitPartyMenu();
                return TRUE;
            } else {
                crate::gl!((sPartyMenuInternal.r()).data[0] = 0);
                crate::gl!(gMain.state += 1);
            }
        }
        8 => {
            if AllocPartyMenuBgGfx() != 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        9 => {
            InitPartyMenuWindows(crate::gl!(gPartyMenu.layout()));
            crate::gl!(gMain.state += 1);
        }
        10 => {
            InitPartyMenuBoxes(crate::gl!(gPartyMenu.layout()));
            crate::gl!((sPartyMenuInternal.r()).data[0] = 0);
            crate::gl!(gMain.state += 1);
        }
        11 => {
            LoadHeldItemIcons();
            crate::gl!(gMain.state += 1);
        }
        12 => {
            LoadPartyMenuPokeballGfx();
            crate::gl!(gMain.state += 1);
        }
        13 => {
            LoadPartyMenuAilmentGfx();
            crate::gl!(gMain.state += 1);
        }
        14 => {
            LoadMonIconPalettes();
            crate::gl!(gMain.state += 1);
        }
        15 => {
            if CreatePartyMonSpritesLoop() != 0 {
                crate::gl!((sPartyMenuInternal.r()).data[0] = 0);
                crate::gl!(gMain.state += 1);
            }
        }
        16 => {
            if RenderPartyMenuBoxes() != 0 {
                crate::gl!((sPartyMenuInternal.r()).data[0] = 0);
                crate::gl!(gMain.state += 1);
            }
        }
        17 => {
            CreateCancelConfirmPokeballSprites();
            crate::gl!(gMain.state += 1);
        }
        18 => {
            CreateCancelConfirmWindows(crate::gl!((sPartyMenuInternal.r()).chooseHalf()) as u8);
            crate::gl!(gMain.state += 1);
        }
        19 => {
            crate::gl!(gMain.state += 1);
        }
        20 => {
            CreateTask(crate::gl!((sPartyMenuInternal.r()).task), 0);
            DisplayPartyMenuStdMessage(crate::gl!((sPartyMenuInternal.r()).messageId()));
            crate::gl!(gMain.state += 1);
        }
        21 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            crate::gl!(gMain.state += 1);
        }
        22 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gMain.state += 1);
        }
        _ => {
            SetVBlankCallback(Some(VBlankCB_PartyMenu));
            SetMainCallback2(Some(CB2_UpdatePartyMenu));
            return TRUE;
        }
    }
    FALSE
}
fn ExitPartyMenu() {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    CreateTask(Some(Task_ExitPartyMenu), 0);
    SetVBlankCallback(Some(VBlankCB_PartyMenu));
    SetMainCallback2(Some(CB2_UpdatePartyMenu));
}
pub(crate) fn Task_ExitPartyMenu(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(crate::gl!(gPartyMenu.exitCallback));
        FreePartyPointers();
        DestroyTask(taskId);
    }
}
fn ResetPartyMenu() {
    sPartyMenuInternal.clear();
    crate::gl!(sPartyBgTilemapBuffer = crate::global::Link::NULL);
    sPartyMenuBoxes.clear();
    crate::gl!(sPartyBgGfxTilemap = crate::global::Link::NULL);
}
fn AllocPartyMenuBg() -> u8 {
    crate::gl!(sPartyBgTilemapBuffer = Alloc(0x800));
    if sPartyBgTilemapBuffer.get().is_null() {
        return FALSE;
    }
    memset(crate::gl!(sPartyBgTilemapBuffer).cast(), 0, 0x800);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sPartyMenuBgTemplates), 3);
    SetBgTilemapBuffer(1, crate::gl!(sPartyBgTilemapBuffer).cast());
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(1);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    TRUE
}
fn AllocPartyMenuBgGfx() -> u8 {
    let mut sizeout: u32 = 0;
    match crate::gl!((sPartyMenuInternal.r()).data[0]) {
        0 => {
            crate::gl!(
                sPartyBgGfxTilemap = malloc_and_decompress(
                    {
                        crate::global::Link::<u32>::table(&crate::data::graphics::gPartyMenuBg_Gfx)
                            .cast()
                    },
                    crate::global::Loan::of(&mut sizeout),
                )
            );
            LoadBgTiles(1, crate::gl!(sPartyBgGfxTilemap).cast(), sizeout as u16, 0);
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gPartyMenuBg_Tilemap),
                    crate::gl!(sPartyBgTilemapBuffer).cast(),
                );
                crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
            }
        }
        2 => {
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gPartyMenuBg_Pal),
                0,
                352,
            );
            CpuSet(
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast(),
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).palBuffer[0])).cast(),
                176,
            );
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        3 => {
            PartyPaletteBufferCopy(4);
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        4 => {
            PartyPaletteBufferCopy(5);
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        5 => {
            PartyPaletteBufferCopy(6);
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        6 => {
            PartyPaletteBufferCopy(7);
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        7 => {
            PartyPaletteBufferCopy(8);
            crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        }
        _ => {
            return TRUE;
        }
    }
    FALSE
}
fn PartyPaletteBufferCopy(palNum: u8) {
    let offset: u8 = palNum * 16;
    CpuSet(
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[48])).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[offset]))
            .cast(),
        16,
    );
    CpuSet(
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[48])).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;[offset])).cast(),
        16,
    );
}
fn FreePartyPointers() {
    if !sPartyMenuInternal.link().is_null() {
        Free(sPartyMenuInternal.link().cast());
    }
    if !sPartyBgTilemapBuffer.get().is_null() {
        Free(crate::gl!(sPartyBgTilemapBuffer).cast());
    }
    if !sPartyBgGfxTilemap.get().is_null() {
        Free(crate::gl!(sPartyBgGfxTilemap).cast());
    }
    if !sPartyMenuBoxes.link().is_null() {
        Free(sPartyMenuBoxes.link().cast());
    }
    FreeAllWindowBuffers();
}
fn InitPartyMenuBoxes(layout: u8) {
    sPartyMenuBoxes.alloc(96);
    for i in 0..(PARTY_SIZE as u8) {
        (*sPartyMenuBoxes.link().at(i)).infoRects =
            crate::global::Rom::of(&sPartyBoxInfoRects[1]).link();
        (*sPartyMenuBoxes.link().at(i)).spriteCoords =
            crate::global::Link::first(&sPartyMenuSpriteCoords[layout][i]);
        (*sPartyMenuBoxes.link().at(i)).windowId = i;
        (*sPartyMenuBoxes.link().at(i)).monSpriteId = SPRITE_NONE;
        (*sPartyMenuBoxes.link().at(i)).itemSpriteId = SPRITE_NONE;
        (*sPartyMenuBoxes.link().at(i)).pokeballSpriteId = SPRITE_NONE;
        (*sPartyMenuBoxes.link().at(i)).statusSpriteId = SPRITE_NONE;
    }
    crate::gl!(
        (sPartyMenuBoxes.r()).infoRects = crate::global::Rom::of(&sPartyBoxInfoRects[0]).link()
    );
    if layout == PARTY_LAYOUT_MULTI_SHOWCASE {
        (*sPartyMenuBoxes.link().at(3)).infoRects =
            crate::global::Rom::of(&sPartyBoxInfoRects[0]).link();
    } else if layout != PARTY_LAYOUT_SINGLE {
        (*sPartyMenuBoxes.link().at(1)).infoRects =
            crate::global::Rom::of(&sPartyBoxInfoRects[0]).link();
    }
}
fn RenderPartyMenuBox(slot: u8) {
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MULTI_SHOWCASE
        && slot >= MULTI_PARTY_SIZE as u8
    {
        DisplayPartyPokemonDataForMultiBattle(slot);
        if {
            let gl_i0 = slot as i32 - MULTI_PARTY_SIZE;
            crate::gl!(gMultiPartnerParty[gl_i0].species)
        } == SPECIES_NONE
        {
            LoadPartyBoxPalette(sPartyMenuBoxes.link().at(slot).r(), PARTY_PAL_NO_MON);
        } else {
            LoadPartyBoxPalette(sPartyMenuBoxes.link().at(slot).r(), PARTY_PAL_MULTI_ALT);
        }
        CopyWindowToVram((*sPartyMenuBoxes.link().at(slot)).windowId, COPYWIN_GFX);
        PutWindowTilemap((*sPartyMenuBoxes.link().at(slot)).windowId);
        ScheduleBgCopyTilemapToVram(2);
    } else {
        if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_SPECIES) == SPECIES_NONE as u32 {
            DrawEmptySlot((*sPartyMenuBoxes.link().at(slot)).windowId);
            LoadPartyBoxPalette(sPartyMenuBoxes.link().at(slot).r(), PARTY_PAL_NO_MON);
            CopyWindowToVram((*sPartyMenuBoxes.link().at(slot)).windowId, COPYWIN_GFX);
        } else {
            if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MOVE_RELEARNER {
                DisplayPartyPokemonDataForRelearner(slot);
            } else if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_CONTEST {
                DisplayPartyPokemonDataForContest(slot);
            } else if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_CHOOSE_HALF {
                DisplayPartyPokemonDataForChooseHalf(slot);
            } else if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MINIGAME {
                DisplayPartyPokemonDataForWirelessMinigame(slot);
            } else if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_STORE_PYRAMID_HELD_ITEMS
            {
                DisplayPartyPokemonDataForBattlePyramidHeldItem(slot);
            } else if DisplayPartyPokemonDataForMoveTutorOrEvolutionItem(slot) == 0 {
                DisplayPartyPokemonData(slot);
            }
            if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MULTI_SHOWCASE {
                AnimatePartySlot(slot, 0);
            } else if crate::gl!(gPartyMenu.slotId) as i32 == slot as i32 {
                AnimatePartySlot(slot, 1);
            } else {
                AnimatePartySlot(slot, 0);
            }
        }
        PutWindowTilemap((*sPartyMenuBoxes.link().at(slot)).windowId);
        ScheduleBgCopyTilemapToVram(0);
    }
}
fn DisplayPartyPokemonData(slot: u8) {
    if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_IS_EGG) != 0 {
        (unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*(*(*sPartyMenuBoxes.as_ptr()).at(slot)).infoRects)
                .blitFunc
                .unwrap_or_else(|| crate::c::missing())
        })(
            (*sPartyMenuBoxes.link().at(slot)).windowId,
            0,
            0,
            0,
            0,
            TRUE,
        );
        DisplayPartyPokemonNickname(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            0,
        );
    } else {
        (unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*(*(*sPartyMenuBoxes.as_ptr()).at(slot)).infoRects)
                .blitFunc
                .unwrap_or_else(|| crate::c::missing())
        })((*sPartyMenuBoxes.link().at(slot)).windowId, 0, 0, 0, 0, 0);
        DisplayPartyPokemonNickname(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            0,
        );
        DisplayPartyPokemonLevelCheck(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            0,
        );
        DisplayPartyPokemonGenderNidoranCheck(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            0,
        );
        DisplayPartyPokemonHPCheck(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            0,
        );
        DisplayPartyPokemonMaxHPCheck(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            0,
        );
        DisplayPartyPokemonHPBarCheck(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
        );
    }
}
fn DisplayPartyPokemonDescriptionData(slot: u8, stringID: u8) {
    let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[slot]);
    (unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*(*(*sPartyMenuBoxes.as_ptr()).at(slot)).infoRects)
            .blitFunc
            .unwrap_or_else(|| crate::c::missing())
    })(
        (*sPartyMenuBoxes.link().at(slot)).windowId,
        0,
        0,
        0,
        0,
        TRUE,
    );
    DisplayPartyPokemonNickname(mon, sPartyMenuBoxes.link().at(slot).r(), 0);
    if GetMonData2(mon, MON_DATA_IS_EGG) == 0 {
        DisplayPartyPokemonLevelCheck(mon, sPartyMenuBoxes.link().at(slot).r(), 0);
        DisplayPartyPokemonGenderNidoranCheck(mon, sPartyMenuBoxes.link().at(slot).r(), 0);
    }
    DisplayPartyPokemonDescriptionText(stringID, sPartyMenuBoxes.link().at(slot).r(), 0);
}
fn DisplayPartyPokemonDataForChooseHalf(slot: u8) {
    let mut i: u8 = 0;
    let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[slot]);
    let order: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gSelectedOrderFromParty[0]));
    if GetBattleEntryEligibility(mon) == 0 {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_NOT_ABLE);
    } else {
        i = 0;
        while i < GetMaxBattleEntries() {
            if *order.at(i) != 0 && *order.at(i) as i32 - 1 == slot as i32 {
                DisplayPartyPokemonDescriptionData(slot, i + PARTYBOX_DESC_FIRST);
                return;
            }
            i += 1;
        }
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_ABLE_3);
    }
}
fn DisplayPartyPokemonDataForContest(slot: u8) {
    match GetContestEntryEligibility(crate::gl!(&gPlayerParty[slot])) {
        CANT_ENTER_CONTEST | CANT_ENTER_CONTEST_EGG | CANT_ENTER_CONTEST_FAINTED => {
            DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_NOT_ABLE);
        }
        CAN_ENTER_CONTEST_EQUAL_RANK | CAN_ENTER_CONTEST_HIGH_RANK => {
            DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_ABLE);
        }
        _ => {}
    }
}
fn DisplayPartyPokemonDataForRelearner(slot: u8) {
    if GetNumberOfRelearnableMoves(crate::gl!(&gPlayerParty[slot])) == 0 {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_NOT_ABLE_2);
    } else {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_ABLE_2);
    }
}
fn DisplayPartyPokemonDataForWirelessMinigame(slot: u8) {
    if IsMonAllowedInMinigame(slot) == TRUE {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_ABLE);
    } else {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_NOT_ABLE);
    }
}
fn DisplayPartyPokemonDataForBattlePyramidHeldItem(slot: u8) {
    if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_HELD_ITEM) != 0 {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_HAVE);
    } else {
        DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_DONT_HAVE);
    }
}
fn DisplayPartyPokemonDataForMoveTutorOrEvolutionItem(slot: u8) -> u8 {
    let currentPokemon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[slot]);
    let item: u16 = gSpecialVar_ItemId.get();
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_MOVE_TUTOR {
        gSpecialVar_Result.set(FALSE as u16);
        DisplayPartyPokemonDataToTeachMove(slot, 0, gSpecialVar_0x8005.get() as u8);
    } else {
        if crate::gl!(gPartyMenu.action) != PARTY_ACTION_USE_ITEM {
            return FALSE;
        }
        match CheckIfItemIsTMHMOrEvolutionStone(item) {
            ITEM_IS_TM_HM => {
                DisplayPartyPokemonDataToTeachMove(slot, item, 0);
            }
            ITEM_IS_EVOLUTION_STONE => {
                if GetMonData2(currentPokemon, MON_DATA_IS_EGG) == 0
                    && GetEvolutionTargetSpecies(currentPokemon, EVO_MODE_ITEM_CHECK, item)
                        != SPECIES_NONE
                {
                    return FALSE;
                }
                DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_NO_USE);
            }
            _ => {
                return FALSE;
            }
        }
    }
    TRUE
}
fn DisplayPartyPokemonDataToTeachMove(slot: u8, item: u16, tutor: u8) {
    match CanMonLearnTMTutor(crate::gl!(&gPlayerParty[slot]), item, tutor) {
        CANNOT_LEARN_MOVE | CANNOT_LEARN_MOVE_IS_EGG => {
            DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_NOT_ABLE_2);
        }
        ALREADY_KNOWS_MOVE => {
            DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_LEARNED);
        }
        _ => {
            DisplayPartyPokemonDescriptionData(slot, PARTYBOX_DESC_ABLE_2);
        }
    }
}
fn DisplayPartyPokemonDataForMultiBattle(slot: u8) {
    let menuBox: &crate::global::Global<PartyMenuBox> = sPartyMenuBoxes.link().at(slot).r();
    let actualSlot: u8 = slot - MULTI_PARTY_SIZE as u8;
    if crate::gl!(gMultiPartnerParty[actualSlot].species) == SPECIES_NONE {
        DrawEmptySlot(crate::gl!(menuBox.windowId));
    } else {
        (*crate::gl!(menuBox.infoRects))
            .blitFunc
            .unwrap_or_else(|| crate::c::missing())(
            crate::gl!(menuBox.windowId), 0, 0, 0, 0, 0
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&gMultiPartnerParty[actualSlot].nickname[0])),
        );
        StringGet_Nickname(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        ConvertInternationalPlayerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        DisplayPartyPokemonBarDetail(
            crate::gl!(menuBox.windowId),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            0,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((*crate::gl!(menuBox.infoRects)).dimensions.as_mut_ptr())
            },
        );
        DisplayPartyPokemonLevel(crate::gl!(gMultiPartnerParty[actualSlot].level), menuBox);
        DisplayPartyPokemonGender(
            crate::gl!(gMultiPartnerParty[actualSlot].gender),
            crate::gl!(gMultiPartnerParty[actualSlot].species),
            crate::global::Loan::to(crate::gl!(&gMultiPartnerParty[actualSlot].nickname[0])),
            menuBox,
        );
        DisplayPartyPokemonHP(crate::gl!(gMultiPartnerParty[actualSlot].hp), menuBox);
        DisplayPartyPokemonMaxHP(crate::gl!(gMultiPartnerParty[actualSlot].maxhp), menuBox);
        DisplayPartyPokemonHPBar(
            crate::gl!(gMultiPartnerParty[actualSlot].hp),
            crate::gl!(gMultiPartnerParty[actualSlot].maxhp),
            menuBox,
        );
    }
}
fn RenderPartyMenuBoxes() -> u8 {
    RenderPartyMenuBox(crate::gl!((sPartyMenuInternal.r()).data[0]) as u8);
    if ({
        crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        crate::gl!((sPartyMenuInternal.r()).data[0])
    }) == PARTY_SIZE as i16
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetPartyMenuBgTile(tileId: u16) -> crate::global::Link<u8> {
    sPartyBgGfxTilemap.get().at((tileId as i32) << 5)
}
fn CreatePartyMonSprites(slot: u8) {
    let mut actualSlot: u8 = 0;
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MULTI_SHOWCASE
        && slot >= MULTI_PARTY_SIZE as u8
    {
        let mut status: u8 = 0;
        actualSlot = slot - MULTI_PARTY_SIZE as u8;
        if crate::gl!(gMultiPartnerParty[actualSlot].species) != SPECIES_NONE {
            CreatePartyMonIconSpriteParameterized(
                crate::gl!(gMultiPartnerParty[actualSlot].species),
                crate::gl!(gMultiPartnerParty[actualSlot].personality),
                sPartyMenuBoxes.link().at(slot).r(),
                0,
                0,
            );
            CreatePartyMonHeldItemSpriteParameterized(
                crate::gl!(gMultiPartnerParty[actualSlot].species),
                crate::gl!(gMultiPartnerParty[actualSlot].heldItem),
                sPartyMenuBoxes.link().at(slot).r(),
            );
            CreatePartyMonPokeballSpriteParameterized(
                crate::gl!(gMultiPartnerParty[actualSlot].species),
                sPartyMenuBoxes.link().at(slot).r(),
            );
            if crate::gl!(gMultiPartnerParty[actualSlot].hp) == 0 {
                status = AILMENT_FNT;
            } else {
                status = GetAilmentFromStatus(crate::gl!(gMultiPartnerParty[actualSlot].status));
            }
            CreatePartyMonStatusSpriteParameterized(
                crate::gl!(gMultiPartnerParty[actualSlot].species),
                status,
                sPartyMenuBoxes.link().at(slot).r(),
            );
        }
    } else if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_SPECIES) != SPECIES_NONE as u32
    {
        CreatePartyMonIconSprite(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
            slot as u32,
        );
        CreatePartyMonHeldItemSprite(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
        );
        CreatePartyMonPokeballSprite(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
        );
        CreatePartyMonStatusSprite(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
        );
    }
}
fn CreatePartyMonSpritesLoop() -> u8 {
    CreatePartyMonSprites(crate::gl!((sPartyMenuInternal.r()).data[0]) as u8);
    if ({
        crate::gl!((sPartyMenuInternal.r()).data[0] += 1);
        crate::gl!((sPartyMenuInternal.r()).data[0])
    }) == PARTY_SIZE as i16
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CreateCancelConfirmPokeballSprites() {
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MULTI_SHOWCASE {
        FillBgTilemapBufferRect(1, 14, 23, 17, 7, 2, 1);
    } else {
        if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 {
            crate::gl!((sPartyMenuInternal.r())
                .set_spriteIdConfirmPokeball(CreateSmallPokeballButtonSprite(0xBF, 0x88) as u32));
            DrawCancelConfirmButtons();
            crate::gl!(
                (sPartyMenuInternal.r())
                    .set_spriteIdCancelPokeball(CreateSmallPokeballButtonSprite(0xBF, 0x98) as u32)
            );
        } else {
            crate::gl!(
                (sPartyMenuInternal.r())
                    .set_spriteIdCancelPokeball(CreatePokeballButtonSprite(198, 148) as u32)
            );
        }
        AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 1);
    }
}
#[unsafe(no_mangle)]
pub fn AnimatePartySlot(slot: u8, animNum: u8) {
    let mut spriteId: u8 = 0;
    match slot {
        6 => {
            if animNum == 0 {
                SetBgTilemapPalette(1, 23, 16, 7, 2, 1);
            } else {
                SetBgTilemapPalette(1, 23, 16, 7, 2, 2);
            }
            spriteId = crate::gl!((sPartyMenuInternal.r()).spriteIdConfirmPokeball()) as u8;
        }
        7 => {
            if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) == 0 {
                if animNum == 0 {
                    SetBgTilemapPalette(1, 23, 17, 7, 2, 1);
                } else {
                    SetBgTilemapPalette(1, 23, 17, 7, 2, 2);
                }
            } else if animNum == 0 {
                SetBgTilemapPalette(1, 23, 18, 7, 2, 1);
            } else {
                SetBgTilemapPalette(1, 23, 18, 7, 2, 2);
            }
            spriteId = crate::gl!((sPartyMenuInternal.r()).spriteIdCancelPokeball()) as u8;
        }
        _ => {
            if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_SPECIES) != SPECIES_NONE as u32
            {
                LoadPartyBoxPalette(
                    sPartyMenuBoxes.link().at(slot).r(),
                    GetPartyBoxPaletteFlags(slot, animNum),
                );
                AnimateSelectedPartyIcon((*sPartyMenuBoxes.link().at(slot)).monSpriteId, animNum);
                PartyMenuStartSpriteAnim(
                    (*sPartyMenuBoxes.link().at(slot)).pokeballSpriteId,
                    animNum,
                );
            }
            return;
        }
    }
    PartyMenuStartSpriteAnim(spriteId, animNum);
    ScheduleBgCopyTilemapToVram(1);
}
fn GetPartyBoxPaletteFlags(slot: u8, animNum: u8) -> u8 {
    let mut palFlags: u8 = 0;
    if animNum == 1 {
        palFlags |= PARTY_PAL_SELECTED as u8;
    }
    if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_HP) == 0 {
        palFlags |= PARTY_PAL_FAINTED;
    }
    if PartyBoxPal_ParnterOrDisqualifiedInArena(slot) == TRUE {
        palFlags |= PARTY_PAL_MULTI_ALT;
    }
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_SWITCHING {
        palFlags |= PARTY_PAL_SWITCHING;
    }
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_SWITCH
        && (slot as i32 == crate::gl!(gPartyMenu.slotId) as i32
            || slot as i32 == crate::gl!(gPartyMenu.slotId2) as i32)
    {
        palFlags |= PARTY_PAL_TO_SWITCH;
    }
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_SOFTBOILED
        && slot as i32 == crate::gl!(gPartyMenu.slotId) as i32
    {
        palFlags |= PARTY_PAL_TO_SOFTBOIL;
    }
    palFlags
}
fn PartyBoxPal_ParnterOrDisqualifiedInArena(slot: u8) -> u8 {
    if crate::gl!(gPartyMenu.layout()) == PARTY_LAYOUT_MULTI
        && (slot == 1 || slot == 4 || slot == 5)
    {
        return TRUE;
    }
    if slot < MULTI_PARTY_SIZE as u8
        && gBattleTypeFlags.get() & BATTLE_TYPE_ARENA != 0
        && crate::gl!(gMain.inBattle()) != 0
        && shr_i32(
            crate::gl!((gBattleStruct.r()).arenaLostPlayerMons) as i32,
            GetPartyIdFromBattleSlot(slot) as u32,
        ) & 1
            != 0
    {
        return TRUE;
    }
    FALSE
}
fn DrawCancelConfirmButtons() {
    CopyToBgTilemapBufferRect_ChangePalette(
        1,
        crate::global::Rom::of(&*sConfirmButton_Tilemap)
            .link()
            .cast(),
        23,
        16,
        7,
        2,
        17,
    );
    CopyToBgTilemapBufferRect_ChangePalette(
        1,
        crate::global::Rom::of(&*sCancelButton_Tilemap)
            .link()
            .cast(),
        23,
        18,
        7,
        2,
        17,
    );
    ScheduleBgCopyTilemapToVram(1);
}
pub fn IsMultiBattle() -> u8 {
    if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0
        && gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0
        && gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER != 0
        && crate::gl!(gMain.inBattle()) != 0
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SwapPartyPokemon(mon1: &crate::global::Global<Pokemon>, mon2: &crate::global::Global<Pokemon>) {
    let mut temp: crate::global::Loan<'_, Pokemon> = Alloc(100).cast();
    *temp = mon1.get();
    mon1.set(mon2.get());
    mon2.set(*temp);
    Free(temp.cast());
}
fn Task_ClosePartyMenu(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ClosePartyMenuAndSetCB2));
}
pub(crate) fn Task_ClosePartyMenuAndSetCB2(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_IN_BATTLE {
            UpdatePartyToFieldOrder();
        }
        if crate::gl!((sPartyMenuInternal.r()).exitCallback).is_some() {
            SetMainCallback2(crate::gl!((sPartyMenuInternal.r()).exitCallback));
        } else {
            SetMainCallback2(crate::gl!(gPartyMenu.exitCallback));
        }
        ResetSpriteData();
        FreePartyPointers();
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn GetCursorSelectionMonId() -> u8 {
    crate::gl!(gPartyMenu.slotId) as u8
}
pub fn GetPartyMenuType() -> u8 {
    crate::gl!(gPartyMenu.menuType())
}
#[unsafe(no_mangle)]
pub fn Task_HandleChooseMonInput(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 && MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        let slotPtr: crate::global::Loan<'_, i8> = GetCurrentPartySlotPtr();
        match PartyMenuButtonHandler(slotPtr) {
            1 => {
                HandleChooseMonSelection(taskId, slotPtr);
            }
            2 => {
                HandleChooseMonCancel(taskId, slotPtr);
            }
            8 if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 => {
                PlaySE(SE_SELECT);
                MoveCursorToConfirm();
            }
            _ => {}
        }
    }
}
fn GetCurrentPartySlotPtr() -> crate::global::Link<i8> {
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_SWITCH
        || crate::gl!(gPartyMenu.action) == PARTY_ACTION_SOFTBOILED
    {
        return crate::global::Loan::to(crate::gl!(&gPartyMenu.slotId2));
    } else {
        return crate::global::Loan::to(crate::gl!(&gPartyMenu.slotId));
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
fn HandleChooseMonSelection(taskId: u8, slotPtr: crate::global::Loan<'_, i8>) {
    if *slotPtr == PARTY_SIZE as i8 {
        crate::gl!(gPartyMenu.task).unwrap_or_else(|| crate::c::missing())(taskId);
    } else {
        match crate::gl!(gPartyMenu.action) {
            PARTY_ACTION_SOFTBOILED => {
                if IsSelectedMonNotEgg(slotPtr.cast()) != 0 {
                    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                        &(sPartyMenuInternal.r()).windowId[1]
                    )));
                    Task_TryUseSoftboiledOnPartyMon(taskId);
                }
            }
            PARTY_ACTION_USE_ITEM => {
                if IsSelectedMonNotEgg(slotPtr.cast()) != 0 {
                    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_IN_BATTLE {
                        crate::gl!(
                            (sPartyMenuInternal.r()).exitCallback =
                                Some(CB2_SetUpExitToBattleScreen)
                        );
                    }
                    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                        &(sPartyMenuInternal.r()).windowId[1]
                    )));
                    gItemUseCB.get().unwrap_or_else(|| crate::c::missing())(
                        taskId,
                        Some(Task_ClosePartyMenuAfterText),
                    );
                }
            }
            PARTY_ACTION_MOVE_TUTOR => {
                if IsSelectedMonNotEgg(slotPtr.cast()) != 0 {
                    PlaySE(SE_SELECT);
                    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                        &(sPartyMenuInternal.r()).windowId[1]
                    )));
                    TryTutorSelectedMon(taskId);
                }
            }
            PARTY_ACTION_GIVE_MAILBOX_MAIL => {
                if IsSelectedMonNotEgg(slotPtr.cast()) != 0 {
                    PlaySE(SE_SELECT);
                    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                        &(sPartyMenuInternal.r()).windowId[1]
                    )));
                    TryGiveMailToSelectedMon(taskId);
                }
            }
            PARTY_ACTION_GIVE_ITEM | PARTY_ACTION_GIVE_PC_ITEM => {
                if IsSelectedMonNotEgg(slotPtr.cast()) != 0 {
                    PlaySE(SE_SELECT);
                    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                        &(sPartyMenuInternal.r()).windowId[1]
                    )));
                    TryGiveItemOrMailToSelectedMon(taskId);
                }
            }
            PARTY_ACTION_SWITCH => {
                PlaySE(SE_SELECT);
                SwitchSelectedMons(taskId);
            }
            PARTY_ACTION_CHOOSE_AND_CLOSE => {
                PlaySE(SE_SELECT);
                Task_ClosePartyMenu(taskId);
            }
            PARTY_ACTION_MINIGAME => {
                if IsSelectedMonNotEgg(slotPtr.cast()) != 0 {
                    TryEnterMonForMinigame(taskId, *slotPtr as u8);
                }
            }
            _ => {
                PlaySE(SE_SELECT);
                Task_TryCreateSelectionWindow(taskId);
            }
        }
    }
}
fn IsSelectedMonNotEgg(slotPtr: crate::global::Loan<'_, u8>) -> u8 {
    if GetMonData2(
        {
            let gl_i1 = *slotPtr;
            crate::gl!(&gPlayerParty[gl_i1])
        },
        MON_DATA_IS_EGG,
    ) == TRUE as u32
    {
        PlaySE(SE_FAILURE);
        return FALSE;
    }
    TRUE
}
fn HandleChooseMonCancel(taskId: u8, mut slotPtr: crate::global::Loan<'_, i8>) {
    match crate::gl!(gPartyMenu.action) {
        PARTY_ACTION_SEND_OUT => {
            PlaySE(SE_FAILURE);
        }
        PARTY_ACTION_SWITCH | PARTY_ACTION_SOFTBOILED => {
            PlaySE(SE_SELECT);
            FinishTwoMonAction(taskId);
        }
        PARTY_ACTION_MINIGAME => {
            PlaySE(SE_SELECT);
            CancelParticipationPrompt(taskId);
        }
        _ => {
            PlaySE(SE_SELECT);
            if DisplayCancelChooseMonYesNo(taskId) != TRUE {
                if MenuHelpers_IsLinkActive() == 0 {
                    gSpecialVar_0x8004.set(7);
                }
                gPartyMenuUseExitCallback.set(FALSE);
                *slotPtr = 7;
                Task_ClosePartyMenu(taskId);
            }
        }
    }
}
fn DisplayCancelChooseMonYesNo(taskId: u8) -> u8 {
    let mut stringPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_CONTEST {
        stringPtr = crate::global::Link::table(&crate::data::strings::gText_CancelParticipation);
    } else if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_CHOOSE_HALF {
        stringPtr = GetFacilityCancelString();
    }
    if stringPtr.is_null() {
        return FALSE;
    }
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        stringPtr,
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    task_set_func(taskId, Some(Task_CancelChooseMonYesNo));
    TRUE
}
pub(crate) fn Task_CancelChooseMonYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleCancelChooseMonYesNoInput));
    }
}
pub(crate) fn Task_HandleCancelChooseMonYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            gPartyMenuUseExitCallback.set(FALSE);
            crate::gl!(gPartyMenu.slotId = 7);
            ClearSelectedPartyOrder();
            Task_ClosePartyMenu(taskId);
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            Task_ReturnToChooseMonAfterText(taskId);
            break 'l1;
        }
    }
}
fn PartyMenuButtonHandler(slotPtr: crate::global::Loan<'_, i8>) -> u16 {
    let mut movementDir: i8 = 0;
    match crate::gl!(gMain.newAndRepeatedKeys) {
        64 => {
            movementDir = MENU_DIR_UP;
        }
        128 => {
            movementDir = MENU_DIR_DOWN;
        }
        32 => {
            movementDir = MENU_DIR_LEFT;
        }
        16 => {
            movementDir = MENU_DIR_RIGHT;
        }
        _ => match GetLRKeysPressedAndHeld() {
            MENU_L_PRESSED => {
                movementDir = MENU_DIR_UP;
            }
            MENU_R_PRESSED => {
                movementDir = MENU_DIR_DOWN;
            }
            _ => {
                movementDir = 0;
            }
        },
    }
    if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
        return START_BUTTON as u16;
    }
    if movementDir != 0 {
        UpdateCurrentPartySelection(slotPtr, movementDir);
        return 0;
    }
    if crate::gl!(gMain.newKeys) as i32 & 0x0001 != 0 && *slotPtr == 7 {
        return B_BUTTON as u16;
    }
    crate::gl!(gMain.newKeys) & 3
}
fn UpdateCurrentPartySelection(slotPtr: crate::global::Loan<'_, i8>, movementDir: i8) {
    let newSlotId: i8 = *slotPtr;
    let layout: u8 = crate::gl!(gPartyMenu.layout());
    if layout == PARTY_LAYOUT_SINGLE {
        UpdatePartySelectionSingleLayout(slotPtr, movementDir);
    } else {
        UpdatePartySelectionDoubleLayout(slotPtr, movementDir);
    }
    if *slotPtr != newSlotId {
        PlaySE(SE_SELECT);
        AnimatePartySlot(newSlotId as u8, 0);
        AnimatePartySlot(*slotPtr as u8, 1);
    }
}
fn UpdatePartySelectionSingleLayout(mut slotPtr: crate::global::Loan<'_, i8>, movementDir: i8) {
    match movementDir {
        MENU_DIR_UP => {
            if *slotPtr == 0 {
                *slotPtr = 7;
            } else if *slotPtr == PARTY_SIZE as i8 {
                *slotPtr = gPlayerPartyCount.get() as i8 - 1;
            } else if *slotPtr == 7 {
                if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 {
                    *slotPtr = PARTY_SIZE as i8;
                } else {
                    *slotPtr = gPlayerPartyCount.get() as i8 - 1;
                }
            } else {
                *slotPtr -= 1;
            }
        }
        MENU_DIR_DOWN => {
            if *slotPtr == 7 {
                *slotPtr = 0;
            } else {
                if *slotPtr as i32 == gPlayerPartyCount.get() as i32 - 1 {
                    if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 {
                        *slotPtr = PARTY_SIZE as i8;
                    } else {
                        *slotPtr = 7;
                    }
                } else {
                    *slotPtr += 1;
                }
            }
        }
        MENU_DIR_RIGHT => {
            if gPlayerPartyCount.get() != 1 && *slotPtr == 0 {
                if crate::gl!((sPartyMenuInternal.r()).lastSelectedSlot()) == 0 {
                    *slotPtr = 1;
                } else {
                    *slotPtr = crate::gl!((sPartyMenuInternal.r()).lastSelectedSlot()) as i8;
                }
            }
        }
        MENU_DIR_LEFT if *slotPtr != 0 && *slotPtr != PARTY_SIZE as i8 && *slotPtr != 7 => {
            crate::gl!((sPartyMenuInternal.r()).set_lastSelectedSlot(*slotPtr as u32));
            *slotPtr = 0;
        }
        _ => {}
    }
}
fn UpdatePartySelectionDoubleLayout(mut slotPtr: crate::global::Loan<'_, i8>, movementDir: i8) {
    let mut newSlot: i8 = movementDir;
    'l1: {
        match movementDir {
            MENU_DIR_UP => {
                if *slotPtr == 0 {
                    *slotPtr = 7;
                    break 'l1;
                } else if *slotPtr == PARTY_SIZE as i8 {
                    *slotPtr = gPlayerPartyCount.get() as i8 - 1;
                    break 'l1;
                } else if *slotPtr == 7 {
                    if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 {
                        *slotPtr = PARTY_SIZE as i8;
                        break 'l1;
                    }
                    *slotPtr -= 1;
                }
                newSlot = GetNewSlotDoubleLayout(*slotPtr, newSlot);
                if newSlot != -1 {
                    *slotPtr = newSlot;
                }
            }
            MENU_DIR_DOWN => {
                if *slotPtr == PARTY_SIZE as i8 {
                    *slotPtr = 7;
                } else if *slotPtr == 7 {
                    *slotPtr = 0;
                } else {
                    newSlot = GetNewSlotDoubleLayout(*slotPtr, MENU_DIR_DOWN);
                    if newSlot == -1 {
                        if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 {
                            *slotPtr = PARTY_SIZE as i8;
                        } else {
                            *slotPtr = 7;
                        }
                    } else {
                        *slotPtr = newSlot;
                    }
                }
            }
            MENU_DIR_RIGHT => {
                if *slotPtr == 0 {
                    if crate::gl!((sPartyMenuInternal.r()).lastSelectedSlot()) == 3 {
                        if GetMonData2(crate::gl!(&gPlayerParty[3]), MON_DATA_SPECIES)
                            != SPECIES_NONE as u32
                        {
                            *slotPtr = 3;
                        }
                    } else if GetMonData2(crate::gl!(&gPlayerParty[2]), MON_DATA_SPECIES)
                        != SPECIES_NONE as u32
                    {
                        *slotPtr = 2;
                    }
                } else if *slotPtr == 1 {
                    if crate::gl!((sPartyMenuInternal.r()).lastSelectedSlot()) == 5 {
                        if GetMonData2(crate::gl!(&gPlayerParty[5]), MON_DATA_SPECIES)
                            != SPECIES_NONE as u32
                        {
                            *slotPtr = 5;
                        }
                    } else if GetMonData2(crate::gl!(&gPlayerParty[4]), MON_DATA_SPECIES)
                        != SPECIES_NONE as u32
                    {
                        *slotPtr = 4;
                    }
                }
            }
            MENU_DIR_LEFT => {
                if *slotPtr == 2 || *slotPtr == 3 {
                    crate::gl!((sPartyMenuInternal.r()).set_lastSelectedSlot(*slotPtr as u32));
                    *slotPtr = 0;
                } else if *slotPtr == 4 || *slotPtr == 5 {
                    crate::gl!((sPartyMenuInternal.r()).set_lastSelectedSlot(*slotPtr as u32));
                    *slotPtr = 1;
                }
            }
            _ => {}
        }
    }
}
fn GetNewSlotDoubleLayout(mut slotId: i8, movementDir: i8) -> i8 {
    loop {
        slotId += movementDir;
        if slotId as u8 >= PARTY_SIZE as u8 {
            return -1;
        }
        if GetMonData2(crate::gl!(&gPlayerParty[slotId]), MON_DATA_SPECIES) != SPECIES_NONE as u32 {
            return slotId;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn GetMonNickname<'a>(
    mon: &'a crate::global::Global<Pokemon>,
    dest: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    GetMonData3(mon, MON_DATA_NICKNAME, dest);
    StringGet_Nickname(dest)
}
#[unsafe(no_mangle)]
pub fn DisplayPartyMenuMessage(str: crate::global::Link<u8>, keepOpen: u8) -> u8 {
    PrintMessage(str);
    let taskId: u8 = CreateTask(Some(Task_PrintAndWaitForText), 1);
    task_set(taskId, tKeepOpen, keepOpen as i16);
    taskId
}
pub(crate) fn Task_PrintAndWaitForText(taskId: u8) {
    if RunTextPrintersRetIsActive(WIN_MSG) != TRUE as u16 {
        if task_get(taskId, tKeepOpen) == FALSE as i16 {
            ClearStdWindowAndFrameToTransparent(WIN_MSG, FALSE);
            ClearWindowTilemap(WIN_MSG);
        }
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn IsPartyMenuTextPrinterActive() -> u8 {
    FuncIsActiveTask(Some(Task_PrintAndWaitForText))
}
pub(crate) fn Task_WaitForLinkAndReturnToChooseMon(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
        task_set_func(taskId, Some(Task_HandleChooseMonInput));
    }
}
pub(crate) fn Task_ReturnToChooseMonAfterText(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        ClearStdWindowAndFrameToTransparent(WIN_MSG, FALSE);
        ClearWindowTilemap(WIN_MSG);
        if MenuHelpers_IsLinkActive() == TRUE {
            task_set_func(taskId, Some(Task_WaitForLinkAndReturnToChooseMon));
        } else {
            DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
            task_set_func(taskId, Some(Task_HandleChooseMonInput));
        }
    }
}
fn DisplayGaveHeldItemMessage(
    mon: &crate::global::Global<Pokemon>,
    item: u16,
    keepOpen: u8,
    unused: u8,
) {
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    CopyItemName(item, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnWasGivenItem),
    );
    DisplayPartyMenuMessage(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        keepOpen,
    );
    ScheduleBgCopyTilemapToVram(2);
}
fn DisplayTookHeldItemMessage(mon: &crate::global::Global<Pokemon>, item: u16, keepOpen: u8) {
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    CopyItemName(item, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ReceivedItemFromPkmn),
    );
    DisplayPartyMenuMessage(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        keepOpen,
    );
    ScheduleBgCopyTilemapToVram(2);
}
fn DisplayAlreadyHoldingItemSwitchMessage(
    mon: &crate::global::Global<Pokemon>,
    item: u16,
    keepOpen: u8,
) {
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    CopyItemName(item, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnAlreadyHoldingItemSwitch),
    );
    DisplayPartyMenuMessage(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        keepOpen,
    );
    ScheduleBgCopyTilemapToVram(2);
}
fn DisplaySwitchedHeldItemMessage(item: u16, item2: u16, keepOpen: u8) {
    CopyItemName(item, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    CopyItemName(item2, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_SwitchedPkmnItem),
    );
    DisplayPartyMenuMessage(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        keepOpen,
    );
    ScheduleBgCopyTilemapToVram(2);
}
pub(crate) fn GiveItemToMon(mon: crate::global::Loan<'_, Pokemon>, item: u16) {
    let mut itemBytes: CArray<u8, 2> = zeroed();
    if ItemIsMail(item) == TRUE && GiveMailToMonByItemId(mon.r(), item) == MAIL_NONE as u8 {
        return;
    }
    itemBytes[0] = item as u8;
    itemBytes[1] = (item >> 8) as u8;
    SetMonData(
        mon.r(),
        MON_DATA_HELD_ITEM,
        crate::global::Loan::items(&mut itemBytes).cast(),
    );
}
fn TryTakeMonItem(mon: &crate::global::Global<Pokemon>) -> u8 {
    let mut item: u16 = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16;
    if item == ITEM_NONE {
        return 0;
    }
    if AddBagItem(item, 1) == FALSE {
        return 1;
    }
    item = ITEM_NONE;
    SetMonData(
        mon,
        MON_DATA_HELD_ITEM,
        crate::global::Loan::of(&mut item).cast(),
    );
    2
}
fn BufferBagFullCantTakeItemMessage(itemUnused: u16) {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_BagFullCouldNotRemoveItem),
    );
}
pub(crate) fn Task_PartyMenuModifyHP(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data += *data.at(2);
    *data.at(3) -= 1;
    SetMonData(
        {
            let gl_i2 = *data.at(4);
            crate::gl!(&gPlayerParty[gl_i2])
        },
        MON_DATA_HP,
        data.cast(),
    );
    DisplayPartyPokemonHPCheck(
        {
            let gl_i3 = *data.at(4);
            crate::gl!(&gPlayerParty[gl_i3])
        },
        sPartyMenuBoxes.link().at(*data.at(4)).r(),
        1,
    );
    DisplayPartyPokemonHPBarCheck(
        {
            let gl_i4 = *data.at(4);
            crate::gl!(&gPlayerParty[gl_i4])
        },
        sPartyMenuBoxes.link().at(*data.at(4)).r(),
    );
    if *data.at(3) == 0 || *data == 0 || *data == *data.at(1) {
        if *data > *data.at(5) {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                *data as i32 - *data.at(5) as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                3,
            );
        }
        SwitchTaskToFollowupFunc(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn PartyMenuModifyHP(
    taskId: u8,
    slot: u8,
    hpIncrement: i8,
    hpDifference: i16,
    task: Option<fn(u8)>,
) {
    let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[slot]);
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data = GetMonData2(mon, MON_DATA_HP) as i16;
    *data.at(1) = GetMonData2(mon, MON_DATA_MAX_HP) as i16;
    *data.at(2) = hpIncrement as i16;
    *data.at(3) = hpDifference;
    *data.at(4) = slot as i16;
    *data.at(5) = *data;
    SetTaskFuncWithFollowupFunc(taskId, Some(Task_PartyMenuModifyHP), task);
}
fn ResetHPTaskData(taskId: u8, caseId: u8, hp: u32) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match caseId {
        0 => {
            *data = hp as i16;
            *data.at(5) = hp as i16;
        }
        1 => {
            *data.at(1) = hp as i16;
        }
        2 => {
            *data.at(2) = hp as i16;
        }
        3 => {
            *data.at(3) = hp as i16;
        }
        4 => {
            *data.at(4) = hp as i16;
        }
        5 => {
            SetTaskFuncWithFollowupFunc(taskId, Some(Task_PartyMenuModifyHP), unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<usize, Option<fn(u8)>>(hp as usize)
            });
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn GetAilmentFromStatus(status: u32) -> u8 {
    if status & STATUS1_PSN_ANY != 0 {
        return AILMENT_PSN;
    }
    if status & STATUS1_PARALYSIS != 0 {
        return AILMENT_PRZ;
    }
    if status & STATUS1_SLEEP != 0 {
        return AILMENT_SLP;
    }
    if status & STATUS1_FREEZE != 0 {
        return AILMENT_FRZ;
    }
    if status & STATUS1_BURN != 0 {
        return AILMENT_BRN;
    }
    AILMENT_NONE
}
pub fn GetMonAilment(mon: &crate::global::Global<Pokemon>) -> u8 {
    if GetMonData2(mon, MON_DATA_HP) == 0 {
        return AILMENT_FNT;
    }
    let ailment: u8 = GetAilmentFromStatus(GetMonData2(mon, MON_DATA_STATUS));
    if ailment != AILMENT_NONE {
        return ailment;
    }
    if CheckPartyPokerus(crate::global::Loan::to(mon), 0) != 0 {
        return AILMENT_PKRS;
    }
    AILMENT_NONE
}
fn SetPartyMonsAllowedInMinigame() {
    let mut ptr: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_MINIGAME {
        let mut i: u8 = 0;
        ptr = crate::global::Loan::to(crate::gl!(&gPartyMenu.data[0]));
        crate::gl!(gPartyMenu.data[0] = 0);
        if gSpecialVar_0x8005.get() == 0 {
            i = 0;
            while i < gPlayerPartyCount.get() {
                *ptr += shl_i32(
                    IsMonAllowedInPokemonJump(crate::gl!(&gPlayerParty[i])) as i32,
                    i as u32,
                ) as i16;
                i += 1;
            }
        } else {
            i = 0;
            while i < gPlayerPartyCount.get() {
                *ptr += shl_i32(
                    IsMonAllowedInDodrioBerryPicking(crate::gl!(&gPlayerParty[i])) as i32,
                    i as u32,
                ) as i16;
                i += 1;
            }
        }
    }
}
fn IsMonAllowedInPokemonJump(mon: &crate::global::Global<Pokemon>) -> u16 {
    if GetMonData2(mon, MON_DATA_IS_EGG) != TRUE as u32
        && IsSpeciesAllowedInPokemonJump(GetMonData2(mon, MON_DATA_SPECIES) as u16) != 0
    {
        return TRUE as u16;
    }
    FALSE as u16
}
fn IsMonAllowedInDodrioBerryPicking(mon: &crate::global::Global<Pokemon>) -> u16 {
    if GetMonData2(mon, MON_DATA_IS_EGG) != TRUE as u32
        && GetMonData2(mon, MON_DATA_SPECIES) == SPECIES_DODRIO
    {
        return TRUE as u16;
    }
    FALSE as u16
}
fn IsMonAllowedInMinigame(slot: u8) -> u8 {
    if shr_i32(crate::gl!(gPartyMenu.data[0]) as i32, slot as u32) & 1 == 0 {
        return FALSE;
    }
    TRUE
}
fn TryEnterMonForMinigame(taskId: u8, slot: u8) {
    if IsMonAllowedInMinigame(slot) == TRUE {
        PlaySE(SE_SELECT);
        gSpecialVar_0x8004.set(slot as u16);
        Task_ClosePartyMenu(taskId);
    } else {
        PlaySE(SE_FAILURE);
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_PkmnCantParticipate),
            FALSE,
        );
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
    }
}
fn CancelParticipationPrompt(taskId: u8) {
    DisplayPartyMenuMessage(
        crate::global::Link::table(&crate::data::strings::gText_CancelParticipation),
        TRUE,
    );
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_CancelParticipationYesNo));
}
pub(crate) fn Task_CancelParticipationYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleCancelParticipationYesNoInput));
    }
}
pub(crate) fn Task_HandleCancelParticipationYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            gSpecialVar_0x8004.set(7);
            Task_ClosePartyMenu(taskId);
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            break 'l1;
        }
    }
}
fn CanMonLearnTMTutor(mon: &crate::global::Global<Pokemon>, item: u16, tutor: u8) -> u8 {
    let mut r#move: u16 = 0;
    if GetMonData2(mon, MON_DATA_IS_EGG) != 0 {
        return CANNOT_LEARN_MOVE_IS_EGG;
    }
    if item >= ITEM_TM01 {
        if CanMonLearnTMHM(mon, item as u8 - ITEM_TM01 as u8) == 0 {
            return CANNOT_LEARN_MOVE;
        } else {
            r#move = ItemIdToBattleMoveId(item);
        }
    } else {
        if CanLearnTutorMove(GetMonData2(mon, MON_DATA_SPECIES) as u16, tutor) == 0 {
            return CANNOT_LEARN_MOVE;
        } else {
            r#move = GetTutorMove(tutor);
        }
    }
    if MonKnowsMove(mon, r#move) == TRUE {
        return ALREADY_KNOWS_MOVE;
    } else {
        return CAN_LEARN_MOVE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetTutorMove(tutor: u8) -> u16 {
    gTutorMoves[tutor]
}
fn CanLearnTutorMove(species: u16, tutor: u8) -> u8 {
    if sTutorLearnsets[species] & shl_i32(1, tutor as u32) as u32 != 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InitPartyMenuWindows(layout: u8) {
    match layout {
        PARTY_LAYOUT_SINGLE => {
            InitWindows(crate::global::Rom::of(&sSinglePartyMenuWindowTemplate[0]));
        }
        PARTY_LAYOUT_DOUBLE => {
            InitWindows(crate::global::Rom::of(&sDoublePartyMenuWindowTemplate[0]));
        }
        PARTY_LAYOUT_MULTI => {
            InitWindows(crate::global::Rom::of(&sMultiPartyMenuWindowTemplate[0]));
        }
        _ => {
            InitWindows(crate::global::Rom::of(
                &sShowcaseMultiPartyMenuWindowTemplate[0],
            ));
        }
    }
    DeactivateAllTextPrinters();
    for i in 0..(PARTY_SIZE as u8) {
        FillWindowPixelBuffer(i, 0);
    }
    LoadUserWindowBorderGfx(0, 0x4F, 208);
    LoadPalette(GetOverworldTextboxPalettePtr().cast(), 224, 32);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        32,
    );
}
fn CreateCancelConfirmWindows(chooseHalf: u8) {
    let mut confirmWindowId: u8 = 0;
    let mut cancelWindowId: u8 = 0;
    let mut offset: u8 = 0;
    let mut mainOffset: u8 = 0;
    if crate::gl!(gPartyMenu.menuType()) != PARTY_MENU_TYPE_MULTI_SHOWCASE {
        if chooseHalf == TRUE {
            confirmWindowId = AddWindow(&*sConfirmButtonWindowTemplate) as u8;
            FillWindowPixelBuffer(confirmWindowId, 0);
            mainOffset = GetStringCenterAlignXOffset(
                FONT_SMALL as i32,
                crate::global::Link::table(&crate::data::strings::gMenuText_Confirm),
                48,
            ) as u8;
            AddTextPrinterParameterized4(
                confirmWindowId,
                FONT_SMALL,
                mainOffset,
                1,
                0,
                0,
                crate::global::Link::first(&sFontColorTable[0]),
                TEXT_SKIP_DRAW as i8,
                crate::global::Link::table(&crate::data::strings::gMenuText_Confirm),
            );
            PutWindowTilemap(confirmWindowId);
            CopyWindowToVram(confirmWindowId, COPYWIN_GFX);
            cancelWindowId = AddWindow(&*sMultiCancelButtonWindowTemplate) as u8;
            offset = 0;
        } else {
            cancelWindowId = AddWindow(&*sCancelButtonWindowTemplate) as u8;
            offset = 3;
        }
        FillWindowPixelBuffer(cancelWindowId, 0);
        if crate::gl!(gPartyMenu.menuType()) != PARTY_MENU_TYPE_SPIN_TRADE {
            mainOffset = GetStringCenterAlignXOffset(
                FONT_SMALL as i32,
                crate::global::Link::table(&crate::data::strings::gText_Cancel),
                48,
            ) as u8;
            AddTextPrinterParameterized3(
                cancelWindowId,
                FONT_SMALL,
                mainOffset + offset,
                1,
                crate::global::Link::first(&sFontColorTable[0]),
                TEXT_SKIP_DRAW as i8,
                crate::global::Link::table(&crate::data::strings::gText_Cancel),
            );
        } else {
            mainOffset = GetStringCenterAlignXOffset(
                FONT_SMALL as i32,
                crate::global::Link::table(&crate::data::strings::gText_Cancel2),
                48,
            ) as u8;
            AddTextPrinterParameterized3(
                cancelWindowId,
                FONT_SMALL,
                mainOffset + offset,
                1,
                crate::global::Link::first(&sFontColorTable[0]),
                TEXT_SKIP_DRAW as i8,
                crate::global::Link::table(&crate::data::strings::gText_Cancel2),
            );
        }
        PutWindowTilemap(cancelWindowId);
        CopyWindowToVram(cancelWindowId, COPYWIN_GFX);
        ScheduleBgCopyTilemapToVram(0);
    }
}
fn GetPartyMenuPalBufferPtr(paletteId: u8) -> crate::global::Link<u16> {
    crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).palBuffer[paletteId]))
}
fn BlitBitmapToPartyWindow(
    windowId: u8,
    b: crate::global::Loan<'_, u8>,
    c: u8,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
) {
    let pixels: crate::global::Loan<'_, u8> =
        crate::global::Link::<u8>::alloc_zeroed(height as u32 * width as u32 * 32);
    if !pixels.is_null() {
        for i in 0..height {
            for j in 0..width {
                CpuSet(
                    {
                        (GetPartyMenuBgTile(
                            *b.at(x as i32 + j as i32 + (y as i32 + i as i32) * c as i32) as u16,
                        ))
                        .cast()
                    },
                    (pixels.at((i as i32 * width as i32 + j as i32) * 32)).cast(),
                    16,
                );
            }
        }
        BlitBitmapToWindow(
            windowId,
            pixels,
            x as u16 * 8,
            y as u16 * 8,
            width as u16 * 8,
            height as u16 * 8,
        );
        Free(pixels.cast());
    }
}
pub(crate) fn BlitBitmapToPartyWindow_LeftColumn(
    windowId: u8,
    x: u8,
    y: u8,
    mut width: u8,
    mut height: u8,
    hideHP: u8,
) {
    if width == 0 && height == 0 {
        width = 10;
        height = 7;
    }
    if hideHP == FALSE {
        BlitBitmapToPartyWindow(
            windowId,
            crate::global::Link::first(&sSlotTilemap_Main),
            10,
            x,
            y,
            width,
            height,
        );
    } else {
        BlitBitmapToPartyWindow(
            windowId,
            crate::global::Link::first(&sSlotTilemap_MainNoHP),
            10,
            x,
            y,
            width,
            height,
        );
    }
}
pub(crate) fn BlitBitmapToPartyWindow_RightColumn(
    windowId: u8,
    x: u8,
    y: u8,
    mut width: u8,
    mut height: u8,
    hideHP: u8,
) {
    if width == 0 && height == 0 {
        width = 18;
        height = 3;
    }
    if hideHP == FALSE {
        BlitBitmapToPartyWindow(
            windowId,
            crate::global::Link::first(&sSlotTilemap_Wide),
            18,
            x,
            y,
            width,
            height,
        );
    } else {
        BlitBitmapToPartyWindow(
            windowId,
            crate::global::Link::first(&sSlotTilemap_WideNoHP),
            18,
            x,
            y,
            width,
            height,
        );
    }
}
fn DrawEmptySlot(windowId: u8) {
    BlitBitmapToPartyWindow(
        windowId,
        crate::global::Link::first(&sSlotTilemap_WideEmpty),
        18,
        0,
        0,
        18,
        3,
    );
}
fn LoadPartyBoxPalette(menuBox: &crate::global::Global<PartyMenuBox>, palFlags: u8) {
    let palOffset: u8 =
        GetWindowAttribute(crate::gl!(menuBox.windowId), WINDOW_PALETTE_NUM) as u8 * 16;
    if palFlags as i32 & PARTY_PAL_NO_MON as i32 != 0 {
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxNoMonPalIds[0])).cast(),
            sPartyBoxNoMonPalOffsets[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxNoMonPalIds[1])).cast(),
            sPartyBoxNoMonPalOffsets[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxNoMonPalIds[2])).cast(),
            sPartyBoxNoMonPalOffsets[2] as u16 + palOffset as u16,
            2,
        );
    } else if palFlags as i32 & PARTY_PAL_TO_SOFTBOIL as i32 != 0 {
        if palFlags as i32 & PARTY_PAL_SELECTED != 0 {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        } else {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        }
    } else if palFlags as i32 & PARTY_PAL_SWITCHING as i32 != 0 {
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[0])).cast(),
            sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[1])).cast(),
            sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[2])).cast(),
            sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[0])).cast(),
            sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[1])).cast(),
            sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[2])).cast(),
            sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
            2,
        );
    } else if palFlags as i32 & PARTY_PAL_TO_SWITCH as i32 != 0 {
        if palFlags as i32 & PARTY_PAL_SELECTED != 0 {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        } else {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds1[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxSelectedForActionPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        }
    } else if palFlags as i32 & PARTY_PAL_FAINTED as i32 != 0 {
        if palFlags as i32 & PARTY_PAL_SELECTED != 0 {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionFaintedPalIds[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionFaintedPalIds[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionFaintedPalIds[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        } else {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxFaintedPalIds1[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxFaintedPalIds1[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxFaintedPalIds1[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxFaintedPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxFaintedPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxFaintedPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        }
    } else if palFlags as i32 & PARTY_PAL_MULTI_ALT as i32 != 0 {
        if palFlags as i32 & PARTY_PAL_SELECTED != 0 {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionMultiPalIds[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionMultiPalIds[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionMultiPalIds[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        } else {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxMultiPalIds1[0])).cast(),
                sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxMultiPalIds1[1])).cast(),
                sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxMultiPalIds1[2])).cast(),
                sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxMultiPalIds2[0])).cast(),
                sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxMultiPalIds2[1])).cast(),
                sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sPartyBoxMultiPalIds2[2])).cast(),
                sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
                2,
            );
        }
    } else if palFlags as i32 & PARTY_PAL_SELECTED != 0 {
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds1[0])).cast(),
            sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds1[1])).cast(),
            sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds1[2])).cast(),
            sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[0])).cast(),
            sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[1])).cast(),
            sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxCurrSelectionPalIds2[2])).cast(),
            sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
            2,
        );
    } else {
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxEmptySlotPalIds1[0])).cast(),
            sPartyBoxPalOffsets1[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxEmptySlotPalIds1[1])).cast(),
            sPartyBoxPalOffsets1[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxEmptySlotPalIds1[2])).cast(),
            sPartyBoxPalOffsets1[2] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxEmptySlotPalIds2[0])).cast(),
            sPartyBoxPalOffsets2[0] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxEmptySlotPalIds2[1])).cast(),
            sPartyBoxPalOffsets2[1] as u16 + palOffset as u16,
            2,
        );
        LoadPalette(
            (GetPartyMenuPalBufferPtr(sPartyBoxEmptySlotPalIds2[2])).cast(),
            sPartyBoxPalOffsets2[2] as u16 + palOffset as u16,
            2,
        );
    }
}
fn DisplayPartyPokemonBarDetail(
    windowId: u8,
    str: crate::global::Link<u8>,
    color: u8,
    align: crate::global::Link<u8>,
) {
    AddTextPrinterParameterized3(
        windowId,
        FONT_SMALL,
        *align,
        *align.at(1),
        crate::global::Link::first(&sFontColorTable[color]),
        0,
        str,
    );
}
fn DisplayPartyPokemonNickname(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
    c: u8,
) {
    let mut nickname: CArray<u8, 11> = zeroed();
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        if c == 1 {
            (*crate::gl!(menuBox.infoRects))
                .blitFunc
                .unwrap_or_else(|| crate::c::missing())(
                crate::gl!(menuBox.windowId),
                (*crate::gl!(menuBox.infoRects)).dimensions[0] >> 3,
                (*crate::gl!(menuBox.infoRects)).dimensions[1] >> 3,
                (*crate::gl!(menuBox.infoRects)).dimensions[2] >> 3,
                (*crate::gl!(menuBox.infoRects)).dimensions[3] >> 3,
                0,
            );
        }
        GetMonNickname(mon, crate::global::Loan::items(&mut nickname));
        DisplayPartyPokemonBarDetail(
            crate::gl!(menuBox.windowId),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(nickname.as_mut_ptr())
            },
            0,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((*crate::gl!(menuBox.infoRects)).dimensions.as_mut_ptr())
            },
        );
    }
}
fn DisplayPartyPokemonLevelCheck(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
    c: u8,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        let ailment: u8 = GetMonAilment(mon);
        if ailment == AILMENT_NONE || ailment == AILMENT_PKRS {
            if c != 0 {
                (*crate::gl!(menuBox.infoRects))
                    .blitFunc
                    .unwrap_or_else(|| crate::c::missing())(
                    crate::gl!(menuBox.windowId),
                    (*crate::gl!(menuBox.infoRects)).dimensions[4] >> 3,
                    ((*crate::gl!(menuBox.infoRects)).dimensions[5] >> 3) + 1,
                    (*crate::gl!(menuBox.infoRects)).dimensions[6] >> 3,
                    (*crate::gl!(menuBox.infoRects)).dimensions[7] >> 3,
                    FALSE,
                );
            }
            if c != 2 {
                DisplayPartyPokemonLevel(GetMonData2(mon, MON_DATA_LEVEL) as u8, menuBox);
            }
        }
    }
}
fn DisplayPartyPokemonLevel(level: u8, menuBox: &crate::global::Global<PartyMenuBox>) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        level as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Link::table(&crate::data::strings::gText_LevelSymbol),
    );
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    DisplayPartyPokemonBarDetail(
        crate::gl!(menuBox.windowId),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        0,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(&raw mut (*crate::gl!(menuBox.infoRects)).dimensions[4])
        },
    );
}
fn DisplayPartyPokemonGenderNidoranCheck(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
    c: u8,
) {
    let mut nickname: CArray<u8, 11> = zeroed();
    if c == 1 {
        (*crate::gl!(menuBox.infoRects))
            .blitFunc
            .unwrap_or_else(|| crate::c::missing())(
            crate::gl!(menuBox.windowId),
            (*crate::gl!(menuBox.infoRects)).dimensions[8] >> 3,
            ((*crate::gl!(menuBox.infoRects)).dimensions[9] >> 3) + 1,
            (*crate::gl!(menuBox.infoRects)).dimensions[10] >> 3,
            (*crate::gl!(menuBox.infoRects)).dimensions[11] >> 3,
            FALSE,
        );
    }
    GetMonNickname(mon, crate::global::Loan::items(&mut nickname));
    DisplayPartyPokemonGender(
        GetMonGender(mon),
        GetMonData2(mon, MON_DATA_SPECIES) as u16,
        crate::global::Loan::items(&mut nickname),
        menuBox,
    );
}
fn DisplayPartyPokemonGender(
    gender: u8,
    species: u16,
    nickname: crate::global::Loan<'_, u8>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    let palOffset: u8 =
        GetWindowAttribute(crate::gl!(menuBox.windowId), WINDOW_PALETTE_NUM) as u8 * 16;
    if species == SPECIES_NONE {
        return;
    }
    if (species == SPECIES_NIDORAN_M || species == SPECIES_NIDORAN_F)
        && StringCompare(
            nickname,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[species],
            ),
        ) == 0
    {
        return;
    }
    match gender {
        MON_MALE => {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sGenderMalePalIds[0])).cast(),
                sGenderPalOffsets[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sGenderMalePalIds[1])).cast(),
                sGenderPalOffsets[1] as u16 + palOffset as u16,
                2,
            );
            DisplayPartyPokemonBarDetail(
                crate::gl!(menuBox.windowId),
                crate::global::Link::table(&crate::data::strings::gText_MaleSymbol),
                2,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        &raw mut (*crate::gl!(menuBox.infoRects)).dimensions[8],
                    )
                },
            );
        }
        MON_FEMALE => {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sGenderFemalePalIds[0])).cast(),
                sGenderPalOffsets[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sGenderFemalePalIds[1])).cast(),
                sGenderPalOffsets[1] as u16 + palOffset as u16,
                2,
            );
            DisplayPartyPokemonBarDetail(
                crate::gl!(menuBox.windowId),
                crate::global::Link::table(&crate::data::strings::gText_FemaleSymbol),
                2,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        &raw mut (*crate::gl!(menuBox.infoRects)).dimensions[8],
                    )
                },
            );
        }
        _ => {}
    }
}
fn DisplayPartyPokemonHPCheck(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
    c: u8,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        if c != 0 {
            (*crate::gl!(menuBox.infoRects))
                .blitFunc
                .unwrap_or_else(|| crate::c::missing())(
                crate::gl!(menuBox.windowId),
                (*crate::gl!(menuBox.infoRects)).dimensions[12] >> 3,
                ((*crate::gl!(menuBox.infoRects)).dimensions[13] >> 3) + 1,
                (*crate::gl!(menuBox.infoRects)).dimensions[14] >> 3,
                (*crate::gl!(menuBox.infoRects)).dimensions[15] >> 3,
                FALSE,
            );
        }
        if c != 2 {
            DisplayPartyPokemonHP(GetMonData2(mon, MON_DATA_HP) as u16, menuBox);
        }
    }
}
fn DisplayPartyPokemonHP(hp: u16, menuBox: &crate::global::Global<PartyMenuBox>) {
    let mut strOut: crate::global::Loan<'_, u8> = ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        hp as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    *strOut = CHAR_SLASH;
    *strOut.at(1) = EOS;
    DisplayPartyPokemonBarDetail(
        crate::gl!(menuBox.windowId),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        0,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(&raw mut (*crate::gl!(menuBox.infoRects)).dimensions[12])
        },
    );
}
fn DisplayPartyPokemonMaxHPCheck(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
    c: u8,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        if c != 0 {
            (*crate::gl!(menuBox.infoRects))
                .blitFunc
                .unwrap_or_else(|| crate::c::missing())(
                crate::gl!(menuBox.windowId),
                ((*crate::gl!(menuBox.infoRects)).dimensions[16] >> 3) + 1,
                ((*crate::gl!(menuBox.infoRects)).dimensions[17] >> 3) + 1,
                (*crate::gl!(menuBox.infoRects)).dimensions[18] >> 3,
                (*crate::gl!(menuBox.infoRects)).dimensions[19] >> 3,
                FALSE,
            );
        }
        if c != 2 {
            DisplayPartyPokemonMaxHP(GetMonData2(mon, MON_DATA_MAX_HP) as u16, menuBox);
        }
    }
}
fn DisplayPartyPokemonMaxHP(maxhp: u16, menuBox: &crate::global::Global<PartyMenuBox>) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        maxhp as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Link::table(&crate::data::strings::gText_Slash),
    );
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    DisplayPartyPokemonBarDetail(
        crate::gl!(menuBox.windowId),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        0,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(&raw mut (*crate::gl!(menuBox.infoRects)).dimensions[16])
        },
    );
}
fn DisplayPartyPokemonHPBarCheck(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        DisplayPartyPokemonHPBar(
            GetMonData2(mon, MON_DATA_HP) as u16,
            GetMonData2(mon, MON_DATA_MAX_HP) as u16,
            menuBox,
        );
    }
}
fn DisplayPartyPokemonHPBar(hp: u16, maxhp: u16, menuBox: &crate::global::Global<PartyMenuBox>) {
    let palOffset: u8 =
        GetWindowAttribute(crate::gl!(menuBox.windowId), WINDOW_PALETTE_NUM) as u8 * 16;
    match GetHPBarLevel(hp as i16, maxhp as i16) {
        HP_BAR_GREEN | HP_BAR_FULL => {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sHPBarGreenPalIds[0])).cast(),
                sHPBarPalOffsets[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sHPBarGreenPalIds[1])).cast(),
                sHPBarPalOffsets[1] as u16 + palOffset as u16,
                2,
            );
        }
        HP_BAR_YELLOW => {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sHPBarYellowPalIds[0])).cast(),
                sHPBarPalOffsets[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sHPBarYellowPalIds[1])).cast(),
                sHPBarPalOffsets[1] as u16 + palOffset as u16,
                2,
            );
        }
        _ => {
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sHPBarRedPalIds[0])).cast(),
                sHPBarPalOffsets[0] as u16 + palOffset as u16,
                2,
            );
            LoadPalette(
                (GetPartyMenuPalBufferPtr(sHPBarRedPalIds[1])).cast(),
                sHPBarPalOffsets[1] as u16 + palOffset as u16,
                2,
            );
        }
    }
    let hpFraction: u8 = GetScaledHPFraction(
        hp as i16,
        maxhp as i16,
        (*crate::gl!(menuBox.infoRects)).dimensions[22],
    );
    FillWindowPixelRect(
        crate::gl!(menuBox.windowId),
        sHPBarPalOffsets[1],
        (*crate::gl!(menuBox.infoRects)).dimensions[20] as u16,
        (*crate::gl!(menuBox.infoRects)).dimensions[21] as u16,
        hpFraction as u16,
        1,
    );
    FillWindowPixelRect(
        crate::gl!(menuBox.windowId),
        sHPBarPalOffsets[0],
        (*crate::gl!(menuBox.infoRects)).dimensions[20] as u16,
        (*crate::gl!(menuBox.infoRects)).dimensions[21] as u16 + 1,
        hpFraction as u16,
        2,
    );
    if hpFraction != (*crate::gl!(menuBox.infoRects)).dimensions[22] {
        FillWindowPixelRect(
            crate::gl!(menuBox.windowId),
            0x0D,
            (*crate::gl!(menuBox.infoRects)).dimensions[20] as u16 + hpFraction as u16,
            (*crate::gl!(menuBox.infoRects)).dimensions[21] as u16,
            (*crate::gl!(menuBox.infoRects)).dimensions[22] as u16 - hpFraction as u16,
            1,
        );
        FillWindowPixelRect(
            crate::gl!(menuBox.windowId),
            0x02,
            (*crate::gl!(menuBox.infoRects)).dimensions[20] as u16 + hpFraction as u16,
            (*crate::gl!(menuBox.infoRects)).dimensions[21] as u16 + 1,
            (*crate::gl!(menuBox.infoRects)).dimensions[22] as u16 - hpFraction as u16,
            2,
        );
    }
    CopyWindowToVram(crate::gl!(menuBox.windowId), COPYWIN_GFX);
}
fn DisplayPartyPokemonDescriptionText(
    stringID: u8,
    menuBox: &crate::global::Global<PartyMenuBox>,
    c: u8,
) {
    if c != 0 {
        let width: i32 = ((*crate::gl!(menuBox.infoRects)).descTextLeft as i32 % 8
            + (*crate::gl!(menuBox.infoRects)).descTextWidth as i32
            + 7)
            / 8;
        let height: i32 = ((*crate::gl!(menuBox.infoRects)).descTextTop as i32 % 8
            + (*crate::gl!(menuBox.infoRects)).descTextHeight as i32
            + 7)
            / 8;
        (*crate::gl!(menuBox.infoRects))
            .blitFunc
            .unwrap_or_else(|| crate::c::missing())(
            crate::gl!(menuBox.windowId),
            (*crate::gl!(menuBox.infoRects)).descTextLeft >> 3,
            (*crate::gl!(menuBox.infoRects)).descTextTop >> 3,
            width as u8,
            height as u8,
            TRUE,
        );
    }
    if c != 2 {
        AddTextPrinterParameterized3(
            crate::gl!(menuBox.windowId),
            FONT_NORMAL,
            (*crate::gl!(menuBox.infoRects)).descTextLeft,
            (*crate::gl!(menuBox.infoRects)).descTextTop,
            crate::global::Link::first(&sFontColorTable[0]),
            0,
            sDescriptionStringTable[stringID],
        );
    }
}
fn PartyMenuRemoveWindow(mut ptr: crate::global::Loan<'_, u8>) {
    if *ptr != WINDOW_NONE {
        ClearStdWindowAndFrameToTransparent(*ptr, FALSE);
        RemoveWindow(*ptr);
        *ptr = WINDOW_NONE;
        ScheduleBgCopyTilemapToVram(2);
    }
}
#[unsafe(no_mangle)]
pub fn DisplayPartyMenuStdMessage(mut stringId: u32) {
    let mut windowPtr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).windowId[1]));
    if *windowPtr != WINDOW_NONE {
        PartyMenuRemoveWindow(windowPtr);
    }
    if stringId != PARTY_MSG_NONE as u32 {
        match stringId {
            PARTY_MSG_DO_WHAT_WITH_MON => {
                *windowPtr = AddWindow(&*sDoWhatWithMonMsgWindowTemplate) as u8;
            }
            PARTY_MSG_DO_WHAT_WITH_ITEM => {
                *windowPtr = AddWindow(&*sDoWhatWithItemMsgWindowTemplate) as u8;
            }
            PARTY_MSG_DO_WHAT_WITH_MAIL => {
                *windowPtr = AddWindow(&*sDoWhatWithMailMsgWindowTemplate) as u8;
            }
            PARTY_MSG_RESTORE_WHICH_MOVE | PARTY_MSG_BOOST_PP_WHICH_MOVE => {
                *windowPtr = AddWindow(&*sWhichMoveMsgWindowTemplate) as u8;
            }
            PARTY_MSG_ALREADY_HOLDING_ONE => {
                *windowPtr = AddWindow(&*sAlreadyHoldingOneMsgWindowTemplate) as u8;
            }
            _ => {
                *windowPtr = AddWindow(&*sDefaultPartyMsgWindowTemplate) as u8;
            }
        }
        if stringId == PARTY_MSG_CHOOSE_MON {
            if crate::gl!((sPartyMenuInternal.r()).chooseHalf()) != 0 {
                stringId = PARTY_MSG_CHOOSE_MON_AND_CONFIRM;
            } else if ShouldUseChooseMonText() == 0 {
                stringId = PARTY_MSG_CHOOSE_MON_OR_CANCEL;
            }
        }
        DrawStdFrameWithCustomTileAndPalette(*windowPtr, FALSE, 0x4F, 13);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sActionStringTable[stringId],
        );
        AddTextPrinterParameterized(
            *windowPtr,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            0,
            1,
            0,
            None,
        );
        ScheduleBgCopyTilemapToVram(2);
    }
}
fn ShouldUseChooseMonText() -> u8 {
    let party: crate::global::Loan<'_, Pokemon> =
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0]));
    let mut numAliveMons: u8 = 0;
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_SEND_OUT {
        return TRUE;
    }
    for i in 0..(PARTY_SIZE as u8) {
        if GetMonData2((party.at(i)).r(), MON_DATA_SPECIES) != 0
            && (GetMonData2((party.at(i)).r(), MON_DATA_HP) != 0
                || GetMonData2((party.at(i)).r(), MON_DATA_IS_EGG) != 0)
        {
            numAliveMons += 1;
        }
        if numAliveMons > 1 {
            return TRUE;
        }
    }
    FALSE
}
fn DisplaySelectionWindow(windowType: u8) -> u8 {
    let mut window: WindowTemplate = zeroed();
    match windowType {
        SELECTWINDOW_ACTIONS => {
            SetWindowTemplateFields(
                crate::global::lend(&mut window),
                2,
                19,
                19 - crate::gl!((sPartyMenuInternal.r()).numActions) * 2,
                10,
                crate::gl!((sPartyMenuInternal.r()).numActions) * 2,
                14,
                0x2E9,
            );
        }
        SELECTWINDOW_ITEM => {
            window = *sItemGiveTakeWindowTemplate;
        }
        SELECTWINDOW_MAIL => {
            window = *sMailReadTakeWindowTemplate;
        }
        _ => {
            window = *sMoveSelectWindowTemplate;
        }
    }
    crate::gl!((sPartyMenuInternal.r()).windowId[0] = AddWindow(&window) as u8);
    DrawStdFrameWithCustomTileAndPalette(
        crate::gl!((sPartyMenuInternal.r()).windowId[0]),
        0,
        0x4F,
        13,
    );
    if windowType == SELECTWINDOW_MOVES {
        return crate::gl!((sPartyMenuInternal.r()).windowId[0]);
    }
    let cursorDimension: u8 = GetMenuCursorDimensionByFont(FONT_NORMAL, 0);
    let letterSpacing: u8 = GetFontAttribute(FONT_NORMAL, FONTATTR_LETTER_SPACING);
    let mut i: u8 = 0;
    while i < crate::gl!((sPartyMenuInternal.r()).numActions) {
        let fontColorsId: u8 =
            (if crate::gl!((sPartyMenuInternal.r()).actions[i]) >= MENU_FIELD_MOVES {
                4
            } else {
                3
            }) as u8;
        AddTextPrinterParameterized4(
            crate::gl!((sPartyMenuInternal.r()).windowId[0]),
            FONT_NORMAL,
            cursorDimension,
            i * 16 + 1,
            letterSpacing,
            0,
            crate::global::Link::first(&sFontColorTable[fontColorsId]),
            0,
            sCursorOptions[crate::gl!((sPartyMenuInternal.r()).actions[i])].text,
        );
        i += 1;
    }
    InitMenuInUpperLeftCorner(
        crate::gl!((sPartyMenuInternal.r()).windowId[0]),
        crate::gl!((sPartyMenuInternal.r()).numActions),
        0,
        TRUE,
    );
    ScheduleBgCopyTilemapToVram(2);
    crate::gl!((sPartyMenuInternal.r()).windowId[0])
}
pub(crate) fn PrintMessage(text: crate::global::Link<u8>) {
    DrawStdFrameWithCustomTileAndPalette(WIN_MSG, FALSE, 0x4F, 13);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_canABSpeedUpPrint(TRUE);
    AddTextPrinterParameterized2(
        WIN_MSG,
        FONT_NORMAL,
        text,
        GetPlayerTextSpeedDelay(),
        None,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_WHITE,
        TEXT_COLOR_LIGHT_GRAY,
    );
}
fn PartyMenuDisplayYesNoMenu() {
    CreateYesNoMenu(
        crate::global::Rom::of(&*sPartyMenuYesNoWindowTemplate)
            .link()
            .r(),
        0x4F,
        13,
        0,
    );
}
fn CreateLevelUpStatsWindow() -> u8 {
    crate::gl!(
        (sPartyMenuInternal.r()).windowId[0] = AddWindow(&*sLevelUpStatsWindowTemplate) as u8
    );
    DrawStdFrameWithCustomTileAndPalette(
        crate::gl!((sPartyMenuInternal.r()).windowId[0]),
        0,
        0x4F,
        13,
    );
    crate::gl!((sPartyMenuInternal.r()).windowId[0])
}
fn RemoveLevelUpStatsWindow() {
    ClearWindowTilemap(crate::gl!((sPartyMenuInternal.r()).windowId[0]));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
}
fn SetPartyMonSelectionActions(mons: &crate::global::Global<Pokemon>, slotId: u8, action: u8) {
    let mut i: u8 = 0;
    if action == ACTIONS_NONE as u8 {
        SetPartyMonFieldSelectionActions(crate::global::Loan::to(mons), slotId);
    } else {
        crate::gl!((sPartyMenuInternal.r()).numActions = sPartyMenuActionCounts[action]);
        i = 0;
        while i < crate::gl!((sPartyMenuInternal.r()).numActions) {
            crate::gl!((sPartyMenuInternal.r()).actions[i] = *sPartyMenuActions[action].at(i));
            i += 1;
        }
    }
}
fn SetPartyMonFieldSelectionActions(mons: crate::global::Loan<'_, Pokemon>, slotId: u8) {
    let mut j: u8 = 0;
    crate::gl!((sPartyMenuInternal.r()).numActions = 0);
    AppendToList(
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).actions[0])),
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).numActions)),
        MENU_SUMMARY,
    );
    for i in 0..(MAX_MON_MOVES as u8) {
        j = 0;
        while sFieldMoves[j] != FIELD_MOVES_COUNT {
            if GetMonData2((mons.at(slotId)).r(), i as i32 + MON_DATA_MOVE1)
                == sFieldMoves[j] as u32
            {
                AppendToList(
                    crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).actions[0])),
                    crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).numActions)),
                    j + MENU_FIELD_MOVES,
                );
                break;
            }
            j += 1;
        }
    }
    if InBattlePike() == 0 {
        if GetMonData2((mons.at(1)).r(), MON_DATA_SPECIES) != SPECIES_NONE as u32 {
            AppendToList(
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).actions[0])),
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).numActions)),
                MENU_SWITCH,
            );
        }
        if ItemIsMail(GetMonData2((mons.at(slotId)).r(), MON_DATA_HELD_ITEM) as u16) != 0 {
            AppendToList(
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).actions[0])),
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).numActions)),
                MENU_MAIL,
            );
        } else {
            AppendToList(
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).actions[0])),
                crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).numActions)),
                MENU_ITEM,
            );
        }
    }
    AppendToList(
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).actions[0])),
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).numActions)),
        MENU_CANCEL1,
    );
}
fn GetPartyMenuActionsType(mon: &crate::global::Global<Pokemon>) -> u8 {
    let mut actionType: u32 = 0;
    match crate::gl!(gPartyMenu.menuType()) {
        PARTY_MENU_TYPE_FIELD => {
            if InMultiPartnerRoom() == TRUE || GetMonData2(mon, MON_DATA_IS_EGG) != 0 {
                actionType = ACTIONS_SWITCH;
            } else {
                actionType = ACTIONS_NONE;
            }
        }
        PARTY_MENU_TYPE_IN_BATTLE => {
            actionType = GetPartyMenuActionsTypeInBattle(mon) as u32;
        }
        PARTY_MENU_TYPE_CHOOSE_HALF => match GetPartySlotEntryStatus(crate::gl!(gPartyMenu.slotId))
        {
            0 => {
                actionType = ACTIONS_ENTER;
            }
            1 => {
                actionType = ACTIONS_NO_ENTRY;
            }
            _ => {
                actionType = ACTIONS_SUMMARY_ONLY;
            }
        },
        PARTY_MENU_TYPE_DAYCARE => {
            actionType = (if GetMonData2(mon, MON_DATA_IS_EGG) != 0 {
                ACTIONS_SUMMARY_ONLY as i32
            } else {
                ACTIONS_STORE
            }) as u32;
        }
        PARTY_MENU_TYPE_UNION_ROOM_REGISTER => {
            actionType = ACTIONS_REGISTER;
        }
        PARTY_MENU_TYPE_UNION_ROOM_TRADE => {
            actionType = ACTIONS_TRADE;
        }
        PARTY_MENU_TYPE_SPIN_TRADE => {
            actionType = ACTIONS_SPIN_TRADE;
        }
        PARTY_MENU_TYPE_STORE_PYRAMID_HELD_ITEMS => {
            actionType = ACTIONS_TAKEITEM_TOSS;
        }
        _ => {
            actionType = ACTIONS_NONE;
        }
    }
    actionType as u8
}
fn CreateSelectionWindow(taskId: u8) -> u8 {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i5 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i5])
    };
    let mut item: u16 = 0;
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    if crate::gl!(gPartyMenu.menuType()) != PARTY_MENU_TYPE_STORE_PYRAMID_HELD_ITEMS {
        SetPartyMonSelectionActions(
            crate::gl!(&gPlayerParty[0]),
            crate::gl!(gPartyMenu.slotId) as u8,
            GetPartyMenuActionsType(mon),
        );
        DisplaySelectionWindow(SELECTWINDOW_ACTIONS);
        DisplayPartyMenuStdMessage(PARTY_MSG_DO_WHAT_WITH_MON);
    } else {
        item = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16;
        if item != ITEM_NONE {
            SetPartyMonSelectionActions(
                crate::gl!(&gPlayerParty[0]),
                crate::gl!(gPartyMenu.slotId) as u8,
                GetPartyMenuActionsType(mon),
            );
            DisplaySelectionWindow(SELECTWINDOW_ITEM);
            CopyItemName(item, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
            DisplayPartyMenuStdMessage(PARTY_MSG_ALREADY_HOLDING_ONE);
        } else {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnNotHolding),
            );
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
            ScheduleBgCopyTilemapToVram(2);
            task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
            return FALSE;
        }
    }
    TRUE
}
pub(crate) fn Task_TryCreateSelectionWindow(taskId: u8) {
    if CreateSelectionWindow(taskId) != 0 {
        task_set(taskId, 0, 0xFF);
        task_set_func(taskId, Some(Task_HandleSelectionMenuInput));
    }
}
pub(crate) fn Task_HandleSelectionMenuInput(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 && MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        let mut input: i8 = 0;
        let mut data: crate::global::Loan<'_, i16> =
            crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
        if crate::gl!((sPartyMenuInternal.r()).numActions) <= 3 {
            input = Menu_ProcessInputNoWrapAround_other();
        } else {
            input = ProcessMenuInput_other();
        }
        *data = Menu_GetCursorPos() as i16;
        match input {
            MENU_NOTHING_CHOSEN => {}
            MENU_B_PRESSED => {
                PlaySE(SE_SELECT);
                PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                    &(sPartyMenuInternal.r()).windowId[2]
                )));
                sCursorOptions[crate::gl!(
                    (sPartyMenuInternal.r()).actions
                        [crate::gl!((sPartyMenuInternal.r()).numActions) as i32 - 1]
                )]
                .func
                .unwrap_or_else(|| crate::c::missing())(taskId);
            }
            _ => {
                PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                    &(sPartyMenuInternal.r()).windowId[2]
                )));
                sCursorOptions[crate::gl!((sPartyMenuInternal.r()).actions[input])]
                    .func
                    .unwrap_or_else(|| crate::c::missing())(taskId);
            }
        }
    }
}
pub(crate) fn CursorCb_Summary(taskId: u8) {
    PlaySE(SE_SELECT);
    crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_ShowPokemonSummaryScreen));
    Task_ClosePartyMenu(taskId);
}
pub(crate) fn CB2_ShowPokemonSummaryScreen() {
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_IN_BATTLE {
        UpdatePartyToBattleOrder();
        ShowPokemonSummaryScreen(
            SUMMARY_MODE_LOCK_MOVES,
            crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast(),
            crate::gl!(gPartyMenu.slotId) as u8,
            gPlayerPartyCount.get() - 1,
            Some(CB2_ReturnToPartyMenuFromSummaryScreen),
        );
    } else {
        ShowPokemonSummaryScreen(
            SUMMARY_MODE_NORMAL,
            crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast(),
            crate::gl!(gPartyMenu.slotId) as u8,
            gPlayerPartyCount.get() - 1,
            Some(CB2_ReturnToPartyMenuFromSummaryScreen),
        );
    }
}
pub(crate) fn CB2_ReturnToPartyMenuFromSummaryScreen() {
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
    crate::gl!(gPartyMenu.slotId = gLastViewedMonIndex.get() as i8);
    InitPartyMenu(
        crate::gl!(gPartyMenu.menuType()),
        KEEP_PARTY_LAYOUT,
        crate::gl!(gPartyMenu.action),
        TRUE,
        PARTY_MSG_DO_WHAT_WITH_MON as u8,
        Some(Task_TryCreateSelectionWindow),
        crate::gl!(gPartyMenu.exitCallback),
    );
}
pub(crate) fn CursorCb_Switch(taskId: u8) {
    PlaySE(SE_SELECT);
    crate::gl!(gPartyMenu.action = PARTY_ACTION_SWITCH);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    DisplayPartyMenuStdMessage(PARTY_MSG_MOVE_TO_WHERE);
    AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 1);
    crate::gl!(gPartyMenu.slotId2 = crate::gl!(gPartyMenu.slotId));
    task_set_func(taskId, Some(Task_HandleChooseMonInput));
}
fn SwitchSelectedMons(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut windowIds: CArray<u8, 2> = zeroed();
    if crate::gl!(gPartyMenu.slotId2) == crate::gl!(gPartyMenu.slotId) {
        FinishTwoMonAction(taskId);
    } else {
        windowIds[0] = (*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId))).windowId;
        *data = GetWindowAttribute(windowIds[0], WINDOW_TILEMAP_LEFT) as i16;
        *data.at(1) = GetWindowAttribute(windowIds[0], WINDOW_TILEMAP_TOP) as i16;
        *data.at(2) = GetWindowAttribute(windowIds[0], WINDOW_WIDTH) as i16;
        *data.at(3) = GetWindowAttribute(windowIds[0], WINDOW_HEIGHT) as i16;
        *data.at(8) = 0;
        if *data.at(2) == 10 {
            *data.at(10) = -1;
        } else {
            *data.at(10) = 1;
        }
        windowIds[1] = (*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId2))).windowId;
        *data.at(4) = GetWindowAttribute(windowIds[1], WINDOW_TILEMAP_LEFT) as i16;
        *data.at(5) = GetWindowAttribute(windowIds[1], WINDOW_TILEMAP_TOP) as i16;
        *data.at(6) = GetWindowAttribute(windowIds[1], WINDOW_WIDTH) as i16;
        *data.at(7) = GetWindowAttribute(windowIds[1], WINDOW_HEIGHT) as i16;
        *data.at(9) = 0;
        if *data.at(6) == 10 {
            *data.at(11) = -1;
        } else {
            *data.at(11) = 1;
        }
        crate::gl!(
            sSlot1TilemapBuffer = Alloc(*data.at(2) as u32 * ((*data.at(3) as u32) << 1)).cast()
        );
        crate::gl!(
            sSlot2TilemapBuffer = Alloc(*data.at(6) as u32 * ((*data.at(7) as u32) << 1)).cast()
        );
        CopyToBufferFromBgTilemap(
            0,
            crate::gl!(sSlot1TilemapBuffer),
            *data as u8,
            *data.at(1) as u8,
            *data.at(2) as u8,
            *data.at(3) as u8,
        );
        CopyToBufferFromBgTilemap(
            0,
            crate::gl!(sSlot2TilemapBuffer),
            *data.at(4) as u8,
            *data.at(5) as u8,
            *data.at(6) as u8,
            *data.at(7) as u8,
        );
        ClearWindowTilemap(windowIds[0]);
        ClearWindowTilemap(windowIds[1]);
        crate::gl!(gPartyMenu.action = PARTY_ACTION_SWITCHING);
        AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 1);
        AnimatePartySlot(crate::gl!(gPartyMenu.slotId2) as u8, 1);
        SlidePartyMenuBoxOneStep(taskId);
        task_set_func(taskId, Some(Task_SlideSelectedSlotsOffscreen));
    }
}
fn TryMovePartySlot(
    x: i16,
    width: i16,
    mut leftMove: crate::global::Loan<'_, u8>,
    mut newX: crate::global::Loan<'_, u8>,
    mut newWidth: crate::global::Loan<'_, u8>,
) -> u8 {
    if (x as i32 + width as i32) < 0 {
        return FALSE;
    }
    if x >= 32 {
        return FALSE;
    }
    if x < 0 {
        *leftMove = x as u8 * 255;
        *newX = 0;
        *newWidth = width as u8 + x as u8;
    } else {
        *leftMove = 0;
        *newX = x as u8;
        if x as i32 + width as i32 >= 32 {
            *newWidth = 32 - x as u8;
        } else {
            *newWidth = width as u8;
        }
    }
    TRUE
}
fn MoveAndBufferPartySlot(
    rectSrc: crate::global::Loan<'_, u8>,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
    dir: i16,
) {
    let mut srcX: u8 = 0;
    let mut newX: u8 = 0;
    let mut newWidth: u8 = 0;
    if TryMovePartySlot(
        x,
        width,
        crate::global::Loan::of(&mut srcX),
        crate::global::Loan::of(&mut newX),
        crate::global::Loan::of(&mut newWidth),
    ) != 0
    {
        FillBgTilemapBufferRect_Palette0(0, 0, newX, y as u8, newWidth, height as u8);
        if TryMovePartySlot(
            x + dir,
            width,
            crate::global::Loan::of(&mut srcX),
            crate::global::Loan::of(&mut newX),
            crate::global::Loan::of(&mut newWidth),
        ) != 0
        {
            CopyRectToBgTilemapBufferRect(
                0,
                rectSrc.cast(),
                srcX,
                0,
                width as u8,
                height as u8,
                newX,
                y as u8,
                newWidth,
                height as u8,
                17,
                0,
                0,
            );
        }
    }
}
fn MovePartyMenuBoxSprites(menuBox: &crate::global::Global<PartyMenuBox>, offset: i16) {
    {
        let gl_i6 = crate::gl!(menuBox.pokeballSpriteId);
        crate::gl!(gSprites[gl_i6].x2 += offset * 8)
    };
    {
        let gl_i7 = crate::gl!(menuBox.itemSpriteId);
        crate::gl!(gSprites[gl_i7].x2 += offset * 8)
    };
    {
        let gl_i8 = crate::gl!(menuBox.monSpriteId);
        crate::gl!(gSprites[gl_i8].x2 += offset * 8)
    };
    {
        let gl_i9 = crate::gl!(menuBox.statusSpriteId);
        crate::gl!(gSprites[gl_i9].x2 += offset * 8)
    };
}
fn SlidePartyMenuBoxSpritesOneStep(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(10) != 0 {
        MovePartyMenuBoxSprites(
            sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
            *data.at(10),
        );
    }
    if *data.at(11) != 0 {
        MovePartyMenuBoxSprites(
            sPartyMenuBoxes
                .link()
                .at(crate::gl!(gPartyMenu.slotId2))
                .r(),
            *data.at(11),
        );
    }
}
fn SlidePartyMenuBoxOneStep(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(10) != 0 {
        MoveAndBufferPartySlot(
            crate::gl!(sSlot1TilemapBuffer).cast(),
            *data + *data.at(8),
            *data.at(1),
            *data.at(2),
            *data.at(3),
            *data.at(10),
        );
    }
    if *data.at(11) != 0 {
        MoveAndBufferPartySlot(
            crate::gl!(sSlot2TilemapBuffer).cast(),
            *data.at(4) + *data.at(9),
            *data.at(5),
            *data.at(6),
            *data.at(7),
            *data.at(11),
        );
    }
    ScheduleBgCopyTilemapToVram(0);
}
pub(crate) fn Task_SlideSelectedSlotsOffscreen(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut slidingSlotPositions: CArray<u16, 2> = zeroed();
    SlidePartyMenuBoxOneStep(taskId);
    SlidePartyMenuBoxSpritesOneStep(taskId);
    *data.at(8) += *data.at(10);
    *data.at(9) += *data.at(11);
    slidingSlotPositions[0] = *data as u16 + *data.at(8) as u16;
    slidingSlotPositions[1] = *data.at(4) as u16 + *data.at(9) as u16;
    if slidingSlotPositions[0] > 33 && slidingSlotPositions[1] > 33 {
        *data.at(10) *= -1;
        *data.at(11) *= -1;
        SwitchPartyMon();
        DisplayPartyPokemonData(crate::gl!(gPartyMenu.slotId) as u8);
        DisplayPartyPokemonData(crate::gl!(gPartyMenu.slotId2) as u8);
        PutWindowTilemap((*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId))).windowId);
        PutWindowTilemap((*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId2))).windowId);
        CopyToBufferFromBgTilemap(
            0,
            crate::gl!(sSlot1TilemapBuffer),
            *data as u8,
            *data.at(1) as u8,
            *data.at(2) as u8,
            *data.at(3) as u8,
        );
        CopyToBufferFromBgTilemap(
            0,
            crate::gl!(sSlot2TilemapBuffer),
            *data.at(4) as u8,
            *data.at(5) as u8,
            *data.at(6) as u8,
            *data.at(7) as u8,
        );
        ClearWindowTilemap((*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId))).windowId);
        ClearWindowTilemap((*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId2))).windowId);
        task_set_func(taskId, Some(Task_SlideSelectedSlotsOnscreen));
    }
}
pub(crate) fn Task_SlideSelectedSlotsOnscreen(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    SlidePartyMenuBoxOneStep(taskId);
    SlidePartyMenuBoxSpritesOneStep(taskId);
    if *data.at(10) == 0 && *data.at(11) == 0 {
        PutWindowTilemap((*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId))).windowId);
        PutWindowTilemap((*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId2))).windowId);
        ScheduleBgCopyTilemapToVram(0);
        Free(crate::gl!(sSlot1TilemapBuffer).cast());
        Free(crate::gl!(sSlot2TilemapBuffer).cast());
        FinishTwoMonAction(taskId);
    } else {
        *data.at(8) += *data.at(10);
        *data.at(9) += *data.at(11);
        if *data.at(8) == 0 {
            *data.at(10) = 0;
        }
        if *data.at(9) == 0 {
            *data.at(11) = 0;
        }
    }
}
fn SwitchMenuBoxSprites(
    mut spriteIdPtr1: crate::global::Loan<'_, u8>,
    mut spriteIdPtr2: crate::global::Loan<'_, u8>,
) {
    let spriteIdBuffer: u8 = *spriteIdPtr1;
    *spriteIdPtr1 = *spriteIdPtr2;
    *spriteIdPtr2 = spriteIdBuffer;
    let xBuffer1: u16 = ({
        let gl_i10 = *spriteIdPtr1;
        crate::gl!(gSprites[gl_i10].x)
    }) as u16;
    let yBuffer1: u16 = ({
        let gl_i11 = *spriteIdPtr1;
        crate::gl!(gSprites[gl_i11].y)
    }) as u16;
    let xBuffer2: u16 = ({
        let gl_i12 = *spriteIdPtr1;
        crate::gl!(gSprites[gl_i12].x2)
    }) as u16;
    let yBuffer2: u16 = ({
        let gl_i13 = *spriteIdPtr1;
        crate::gl!(gSprites[gl_i13].y2)
    }) as u16;
    {
        let gl_i14 = *spriteIdPtr1;
        crate::gl!(
            gSprites[gl_i14].x = ({
                let gl_i15 = *spriteIdPtr2;
                crate::gl!(gSprites[gl_i15].x)
            })
        )
    };
    {
        let gl_i16 = *spriteIdPtr1;
        crate::gl!(
            gSprites[gl_i16].y = ({
                let gl_i17 = *spriteIdPtr2;
                crate::gl!(gSprites[gl_i17].y)
            })
        )
    };
    {
        let gl_i18 = *spriteIdPtr1;
        crate::gl!(
            gSprites[gl_i18].x2 = ({
                let gl_i19 = *spriteIdPtr2;
                crate::gl!(gSprites[gl_i19].x2)
            })
        )
    };
    {
        let gl_i20 = *spriteIdPtr1;
        crate::gl!(
            gSprites[gl_i20].y2 = ({
                let gl_i21 = *spriteIdPtr2;
                crate::gl!(gSprites[gl_i21].y2)
            })
        )
    };
    {
        let gl_i22 = *spriteIdPtr2;
        crate::gl!(gSprites[gl_i22].x = xBuffer1 as i16)
    };
    {
        let gl_i23 = *spriteIdPtr2;
        crate::gl!(gSprites[gl_i23].y = yBuffer1 as i16)
    };
    {
        let gl_i24 = *spriteIdPtr2;
        crate::gl!(gSprites[gl_i24].x2 = xBuffer2 as i16)
    };
    {
        let gl_i25 = *spriteIdPtr2;
        crate::gl!(gSprites[gl_i25].y2 = yBuffer2 as i16)
    };
}
fn SwitchPartyMon() {
    let mut menuBoxes: CArray<crate::global::Link<PartyMenuBox>, 2> = zeroed();
    menuBoxes[0] = sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId));
    menuBoxes[1] = sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId2));
    let mon1: &crate::global::Global<Pokemon> = {
        let gl_i26 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i26])
    };
    let mon2: &crate::global::Global<Pokemon> = {
        let gl_i27 = crate::gl!(gPartyMenu.slotId2);
        crate::gl!(&gPlayerParty[gl_i27])
    };
    let mut monBuffer: crate::global::Loan<'_, Pokemon> = Alloc(100).cast();
    *monBuffer = mon1.get();
    crate::gl!((crate::global::Loan::to(mon1).r()) = mon2.get());
    crate::gl!((crate::global::Loan::to(mon2).r()) = *monBuffer);
    Free(monBuffer.cast());
    SwitchMenuBoxSprites(
        crate::global::Loan::to(crate::gl!(&(menuBoxes[0].r()).pokeballSpriteId)),
        crate::global::Loan::to(crate::gl!(&(menuBoxes[1].r()).pokeballSpriteId)),
    );
    SwitchMenuBoxSprites(
        crate::global::Loan::to(crate::gl!(&(menuBoxes[0].r()).itemSpriteId)),
        crate::global::Loan::to(crate::gl!(&(menuBoxes[1].r()).itemSpriteId)),
    );
    SwitchMenuBoxSprites(
        crate::global::Loan::to(crate::gl!(&(menuBoxes[0].r()).monSpriteId)),
        crate::global::Loan::to(crate::gl!(&(menuBoxes[1].r()).monSpriteId)),
    );
    SwitchMenuBoxSprites(
        crate::global::Loan::to(crate::gl!(&(menuBoxes[0].r()).statusSpriteId)),
        crate::global::Loan::to(crate::gl!(&(menuBoxes[1].r()).statusSpriteId)),
    );
}
fn FinishTwoMonAction(taskId: u8) {
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    crate::gl!(gPartyMenu.action = PARTY_ACTION_CHOOSE_MON);
    AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 0);
    crate::gl!(gPartyMenu.slotId = crate::gl!(gPartyMenu.slotId2));
    AnimatePartySlot(crate::gl!(gPartyMenu.slotId2) as u8, 1);
    DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
    task_set_func(taskId, Some(Task_HandleChooseMonInput));
}
pub(crate) fn CursorCb_Cancel1(taskId: u8) {
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_DAYCARE {
        DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON_2);
    } else {
        DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
    }
    task_set_func(taskId, Some(Task_HandleChooseMonInput));
}
pub(crate) fn CursorCb_Item(taskId: u8) {
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    SetPartyMonSelectionActions(
        crate::gl!(&gPlayerParty[0]),
        crate::gl!(gPartyMenu.slotId) as u8,
        ACTIONS_ITEM,
    );
    DisplaySelectionWindow(SELECTWINDOW_ITEM);
    DisplayPartyMenuStdMessage(PARTY_MSG_DO_WHAT_WITH_ITEM);
    task_set(taskId, 0, 0xFF);
    task_set_func(taskId, Some(Task_HandleSelectionMenuInput));
}
pub(crate) fn CursorCb_Give(taskId: u8) {
    PlaySE(SE_SELECT);
    crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_SelectBagItemToGive));
    Task_ClosePartyMenu(taskId);
}
pub(crate) fn CB2_SelectBagItemToGive() {
    if (CurrentBattlePyramidLocation() != 0) as i32 == 0 {
        GoToBagMenu(
            ITEMMENULOCATION_PARTY,
            POCKETS_COUNT,
            Some(CB2_GiveHoldItem),
        );
    } else {
        GoToBattlePyramidBagMenu(PYRAMIDBAG_LOC_PARTY, Some(CB2_GiveHoldItem));
    }
}
pub(crate) fn CB2_GiveHoldItem() {
    if gSpecialVar_ItemId.get() == ITEM_NONE {
        InitPartyMenu(
            crate::gl!(gPartyMenu.menuType()),
            KEEP_PARTY_LAYOUT,
            crate::gl!(gPartyMenu.action),
            TRUE,
            PARTY_MSG_NONE,
            Some(Task_TryCreateSelectionWindow),
            crate::gl!(gPartyMenu.exitCallback),
        );
    } else {
        sPartyMenuItemId.set(GetMonData2(
            {
                let gl_i28 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i28])
            },
            MON_DATA_HELD_ITEM,
        ) as u16);
        if sPartyMenuItemId.get() != ITEM_NONE {
            InitPartyMenu(
                crate::gl!(gPartyMenu.menuType()),
                KEEP_PARTY_LAYOUT,
                crate::gl!(gPartyMenu.action),
                TRUE,
                PARTY_MSG_NONE,
                Some(Task_SwitchHoldItemsPrompt),
                crate::gl!(gPartyMenu.exitCallback),
            );
        } else if ItemIsMail(gSpecialVar_ItemId.get()) != 0 {
            RemoveBagItem(gSpecialVar_ItemId.get(), 1);
            GiveItemToMon(
                {
                    let gl_i29 = crate::gl!(gPartyMenu.slotId);
                    crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i29]))
                },
                gSpecialVar_ItemId.get(),
            );
            CB2_WriteMailToGiveMon();
        } else {
            InitPartyMenu(
                crate::gl!(gPartyMenu.menuType()),
                KEEP_PARTY_LAYOUT,
                crate::gl!(gPartyMenu.action),
                TRUE,
                PARTY_MSG_NONE,
                Some(Task_GiveHoldItem),
                crate::gl!(gPartyMenu.exitCallback),
            );
        }
    }
}
pub(crate) fn Task_GiveHoldItem(taskId: u8) {
    let mut item: u16 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        item = gSpecialVar_ItemId.get();
        DisplayGaveHeldItemMessage(
            {
                let gl_i30 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i30])
            },
            item,
            0,
            0,
        );
        GiveItemToMon(
            {
                let gl_i31 = crate::gl!(gPartyMenu.slotId);
                crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i31]))
            },
            item,
        );
        RemoveBagItem(item, 1);
        task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
    }
}
pub(crate) fn Task_SwitchHoldItemsPrompt(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DisplayAlreadyHoldingItemSwitchMessage(
            {
                let gl_i32 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i32])
            },
            sPartyMenuItemId.get(),
            TRUE,
        );
        task_set_func(taskId, Some(Task_SwitchItemsYesNo));
    }
}
pub(crate) fn Task_SwitchItemsYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleSwitchItemsYesNoInput));
    }
}
pub(crate) fn Task_HandleSwitchItemsYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            RemoveBagItem(gSpecialVar_ItemId.get(), 1);
            if AddBagItem(sPartyMenuItemId.get(), 1) == FALSE {
                AddBagItem(gSpecialVar_ItemId.get(), 1);
                BufferBagFullCantTakeItemMessage(sPartyMenuItemId.get());
                DisplayPartyMenuMessage(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    FALSE,
                );
                task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            } else if ItemIsMail(gSpecialVar_ItemId.get()) != 0 {
                GiveItemToMon(
                    {
                        let gl_i33 = crate::gl!(gPartyMenu.slotId);
                        crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i33]))
                    },
                    gSpecialVar_ItemId.get(),
                );
                task_set_func(taskId, Some(Task_WriteMailToGiveMonAfterText));
            } else {
                GiveItemToMon(
                    {
                        let gl_i34 = crate::gl!(gPartyMenu.slotId);
                        crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i34]))
                    },
                    gSpecialVar_ItemId.get(),
                );
                DisplaySwitchedHeldItemMessage(
                    gSpecialVar_ItemId.get(),
                    sPartyMenuItemId.get(),
                    TRUE,
                );
                task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
            }
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            break 'l1;
        }
    }
}
pub(crate) fn Task_WriteMailToGiveMonAfterText(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_WriteMailToGiveMon));
        Task_ClosePartyMenu(taskId);
    }
}
pub(crate) fn CB2_WriteMailToGiveMon() {
    let mail: u8 = GetMonData2(
        {
            let gl_i35 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i35])
        },
        MON_DATA_MAIL,
    ) as u8;
    DoEasyChatScreen(
        EASY_CHAT_TYPE_MAIL,
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).mail[mail].words[0]
        )),
        Some(CB2_ReturnToPartyMenuFromWritingMail),
        EASY_CHAT_PERSON_DISPLAY_NONE,
    );
}
pub(crate) fn CB2_ReturnToPartyMenuFromWritingMail() {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i36 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i36])
    };
    let item: u16 = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16;
    if gSpecialVar_Result.get() == FALSE as u16 {
        TakeMailFromMon(mon);
        SetMonData(
            mon,
            MON_DATA_HELD_ITEM,
            crate::global::Rom::of(&sPartyMenuItemId).link().cast(),
        );
        RemoveBagItem(sPartyMenuItemId.get(), 1);
        AddBagItem(item, 1);
        InitPartyMenu(
            crate::gl!(gPartyMenu.menuType()),
            KEEP_PARTY_LAYOUT,
            crate::gl!(gPartyMenu.action),
            TRUE,
            PARTY_MSG_CHOOSE_MON as u8,
            Some(Task_TryCreateSelectionWindow),
            crate::gl!(gPartyMenu.exitCallback),
        );
    } else {
        InitPartyMenu(
            crate::gl!(gPartyMenu.menuType()),
            KEEP_PARTY_LAYOUT,
            crate::gl!(gPartyMenu.action),
            TRUE,
            PARTY_MSG_NONE,
            Some(Task_DisplayGaveMailFromPartyMessage),
            crate::gl!(gPartyMenu.exitCallback),
        );
    }
}
pub(crate) fn Task_DisplayGaveMailFromPartyMessage(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if sPartyMenuItemId.get() == ITEM_NONE {
            DisplayGaveHeldItemMessage(
                {
                    let gl_i37 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i37])
                },
                gSpecialVar_ItemId.get(),
                0,
                0,
            );
        } else {
            DisplaySwitchedHeldItemMessage(gSpecialVar_ItemId.get(), sPartyMenuItemId.get(), FALSE);
        }
        task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
    }
}
pub(crate) fn Task_UpdateHeldItemSprite(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i38 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i38])
    };
    if IsPartyMenuTextPrinterActive() != TRUE {
        UpdatePartyMonHeldItemSprite(
            mon,
            sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
        );
        if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_STORE_PYRAMID_HELD_ITEMS {
            if GetMonData2(mon, MON_DATA_HELD_ITEM) != ITEM_NONE as u32 {
                DisplayPartyPokemonDescriptionText(
                    PARTYBOX_DESC_HAVE,
                    sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
                    1,
                );
            } else {
                DisplayPartyPokemonDescriptionText(
                    PARTYBOX_DESC_DONT_HAVE,
                    sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
                    1,
                );
            }
        }
        Task_ReturnToChooseMonAfterText(taskId);
    }
}
pub(crate) fn CursorCb_TakeItem(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i39 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i39])
    };
    let item: u16 = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16;
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    match TryTakeMonItem(mon) {
        0 => {
            GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnNotHolding),
            );
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        }
        1 => {
            BufferBagFullCantTakeItemMessage(item);
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        }
        _ => {
            DisplayTookHeldItemMessage(mon, item, TRUE);
        }
    }
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
}
pub(crate) fn CursorCb_Toss(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i40 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i40])
    };
    let item: u16 = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16;
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    if item == ITEM_NONE {
        GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PkmnNotHolding),
        );
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
    } else {
        CopyItemName(item, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_ThrowAwayItem),
        );
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        task_set_func(taskId, Some(Task_TossHeldItemYesNo));
    }
}
pub(crate) fn Task_TossHeldItemYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleTossHeldItemYesNoInput));
    }
}
pub(crate) fn Task_HandleTossHeldItemYesNoInput(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i41 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i41])
    };
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            CopyItemName(
                GetMonData2(mon, MON_DATA_HELD_ITEM) as u16,
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_ItemThrownAway),
            );
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), FALSE);
            task_set_func(taskId, Some(Task_TossHeldItem));
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            break 'l1;
        }
    }
}
pub(crate) fn Task_TossHeldItem(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i42 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i42])
    };
    if IsPartyMenuTextPrinterActive() != TRUE {
        let mut item: u16 = ITEM_NONE;
        SetMonData(
            mon,
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut item).cast(),
        );
        UpdatePartyMonHeldItemSprite(
            mon,
            sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
        );
        DisplayPartyPokemonDescriptionText(
            PARTYBOX_DESC_DONT_HAVE,
            sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
            1,
        );
        task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
    }
}
pub(crate) fn CursorCb_Mail(taskId: u8) {
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    SetPartyMonSelectionActions(
        crate::gl!(&gPlayerParty[0]),
        crate::gl!(gPartyMenu.slotId) as u8,
        ACTIONS_MAIL,
    );
    DisplaySelectionWindow(SELECTWINDOW_MAIL);
    DisplayPartyMenuStdMessage(PARTY_MSG_DO_WHAT_WITH_MAIL);
    task_set(taskId, 0, 0xFF);
    task_set_func(taskId, Some(Task_HandleSelectionMenuInput));
}
pub(crate) fn CursorCb_Read(taskId: u8) {
    PlaySE(SE_SELECT);
    crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_ReadHeldMail));
    Task_ClosePartyMenu(taskId);
}
pub(crate) fn CB2_ReadHeldMail() {
    ReadMail(
        crate::gl!(
            &(crate::save_blocks::save1()).mail[GetMonData2(
                {
                    let gl_i43 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i43])
                },
                MON_DATA_MAIL,
            )]
        ),
        Some(CB2_ReturnToPartyMenuFromReadingMail),
        TRUE,
    );
}
pub(crate) fn CB2_ReturnToPartyMenuFromReadingMail() {
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
    InitPartyMenu(
        crate::gl!(gPartyMenu.menuType()),
        KEEP_PARTY_LAYOUT,
        crate::gl!(gPartyMenu.action),
        TRUE,
        PARTY_MSG_DO_WHAT_WITH_MON as u8,
        Some(Task_TryCreateSelectionWindow),
        crate::gl!(gPartyMenu.exitCallback),
    );
}
pub(crate) fn CursorCb_TakeMail(taskId: u8) {
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    DisplayPartyMenuMessage(
        crate::global::Link::table(&crate::data::strings::gText_SendMailToPC),
        TRUE,
    );
    task_set_func(taskId, Some(Task_SendMailToPCYesNo));
}
pub(crate) fn Task_SendMailToPCYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleSendMailToPCYesNoInput));
    }
}
pub(crate) fn Task_HandleSendMailToPCYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            if TakeMailFromMonAndSave({
                let gl_i44 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i44])
            }) != MAIL_NONE as u8
            {
                DisplayPartyMenuMessage(
                    crate::global::Link::table(&crate::data::strings::gText_MailSentToPC),
                    FALSE,
                );
                task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
            } else {
                DisplayPartyMenuMessage(
                    crate::global::Link::table(&crate::data::strings::gText_PCMailboxFull),
                    FALSE,
                );
                task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            }
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            DisplayPartyMenuMessage(
                crate::global::Link::table(&crate::data::strings::gText_MailMessageWillBeLost),
                TRUE,
            );
            task_set_func(taskId, Some(Task_LoseMailMessageYesNo));
            break 'l1;
        }
    }
}
pub(crate) fn Task_LoseMailMessageYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleLoseMailMessageYesNoInput));
    }
}
pub(crate) fn Task_HandleLoseMailMessageYesNoInput(taskId: u8) {
    let mut item: u16 = 0;
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            item = GetMonData2(
                {
                    let gl_i45 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i45])
                },
                MON_DATA_HELD_ITEM,
            ) as u16;
            if AddBagItem(item, 1) == 1 {
                TakeMailFromMon({
                    let gl_i46 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i46])
                });
                DisplayPartyMenuMessage(
                    crate::global::Link::table(&crate::data::strings::gText_MailTakenFromPkmn),
                    FALSE,
                );
                task_set_func(taskId, Some(Task_UpdateHeldItemSprite));
            } else {
                BufferBagFullCantTakeItemMessage(item);
                DisplayPartyMenuMessage(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    FALSE,
                );
                task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            }
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
            break 'l1;
        }
    }
}
pub(crate) fn CursorCb_Cancel2(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i47 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i47])
    };
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    SetPartyMonSelectionActions(
        crate::gl!(&gPlayerParty[0]),
        crate::gl!(gPartyMenu.slotId) as u8,
        GetPartyMenuActionsType(mon),
    );
    if crate::gl!(gPartyMenu.menuType()) != PARTY_MENU_TYPE_STORE_PYRAMID_HELD_ITEMS {
        DisplaySelectionWindow(SELECTWINDOW_ACTIONS);
        DisplayPartyMenuStdMessage(PARTY_MSG_DO_WHAT_WITH_MON);
    } else {
        DisplaySelectionWindow(SELECTWINDOW_ITEM);
        CopyItemName(
            GetMonData2(mon, MON_DATA_HELD_ITEM) as u16,
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
        DisplayPartyMenuStdMessage(PARTY_MSG_ALREADY_HOLDING_ONE);
    }
    task_set(taskId, 0, 0xFF);
    task_set_func(taskId, Some(Task_HandleSelectionMenuInput));
}
pub(crate) fn CursorCb_SendMon(taskId: u8) {
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    if TrySwitchInPokemon() == TRUE {
        Task_ClosePartyMenu(taskId);
    } else {
        PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
            &(sPartyMenuInternal.r()).windowId[1]
        )));
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
    }
}
pub(crate) fn CursorCb_Enter(taskId: u8) {
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    let maxBattlers: u8 = GetMaxBattleEntries();
    for i in 0..maxBattlers {
        if crate::gl!(gSelectedOrderFromParty[i]) == 0 {
            PlaySE(SE_SELECT);
            crate::gl!(gSelectedOrderFromParty[i] = crate::gl!(gPartyMenu.slotId) as u8 + 1);
            DisplayPartyPokemonDescriptionText(
                i + PARTYBOX_DESC_FIRST,
                sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
                1,
            );
            if i as i32 == maxBattlers as i32 - 1 {
                MoveCursorToConfirm();
            }
            DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
            task_set_func(taskId, Some(Task_HandleChooseMonInput));
            return;
        }
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        maxBattlers as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        1,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_NoMoreThanVar1Pkmn),
    );
    PlaySE(SE_FAILURE);
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
}
fn MoveCursorToConfirm() {
    AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 0);
    crate::gl!(gPartyMenu.slotId = PARTY_SIZE as i8);
    AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 1);
}
pub(crate) fn CursorCb_NoEntry(taskId: u8) {
    let mut j: u8 = 0;
    PlaySE(SE_SELECT);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    let maxBattlers: u8 = GetMaxBattleEntries();
    for i in 0..maxBattlers {
        if crate::gl!(gSelectedOrderFromParty[i]) as i32 == crate::gl!(gPartyMenu.slotId) as i32 + 1
        {
            j = i;
            while (j as i32) < maxBattlers as i32 - 1 {
                crate::gl!(
                    gSelectedOrderFromParty[j] = {
                        let gl_i1 = j as i32 + 1;
                        crate::gl!(gSelectedOrderFromParty[gl_i1])
                    }
                );
                j += 1;
            }
            crate::gl!(gSelectedOrderFromParty[j] = 0);
            break;
        }
    }
    DisplayPartyPokemonDescriptionText(
        1,
        sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
        1,
    );
    let mut i: u8 = 0;
    while (i as i32) < maxBattlers as i32 - 1 {
        if crate::gl!(gSelectedOrderFromParty[i]) != 0 {
            DisplayPartyPokemonDescriptionText(
                i + PARTYBOX_DESC_FIRST,
                sPartyMenuBoxes
                    .link()
                    .at(crate::gl!(gSelectedOrderFromParty[i]) as i32 - 1)
                    .r(),
                1,
            );
        }
        i += 1;
    }
    DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
    task_set_func(taskId, Some(Task_HandleChooseMonInput));
}
pub(crate) fn CursorCb_Store(taskId: u8) {
    PlaySE(SE_SELECT);
    Task_ClosePartyMenu(taskId);
}
pub(crate) fn CursorCb_Register(taskId: u8) {
    let species2: u16 = GetMonData2(
        {
            let gl_i48 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i48])
        },
        MON_DATA_SPECIES_OR_EGG,
    ) as u16;
    let species: u16 = GetMonData2(
        {
            let gl_i49 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i49])
        },
        MON_DATA_SPECIES,
    ) as u16;
    let isModernFatefulEncounter: u8 = GetMonData2(
        {
            let gl_i50 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i50])
        },
        MON_DATA_MODERN_FATEFUL_ENCOUNTER,
    ) as u8;
    match CanRegisterMonForTradingBoard(
        *GetHostRfuGameData().cast::<RfuGameCompatibilityData>(),
        species2,
        species,
        isModernFatefulEncounter,
    ) {
        CANT_REGISTER_MON => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnCantBeTradedNow),
            );
        }
        CANT_REGISTER_EGG => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_EggCantBeTradedNow),
            );
        }
        _ => {
            PlaySE(SE_SELECT);
            Task_ClosePartyMenu(taskId);
            return;
        }
    }
    PlaySE(SE_FAILURE);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PauseUntilPress),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
}
pub(crate) fn CursorCb_Trade1(taskId: u8) {
    let species2: u16 = GetMonData2(
        {
            let gl_i51 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i51])
        },
        MON_DATA_SPECIES_OR_EGG,
    ) as u16;
    let species: u16 = GetMonData2(
        {
            let gl_i52 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i52])
        },
        MON_DATA_SPECIES,
    ) as u16;
    let isModernFatefulEncounter: u8 = GetMonData2(
        {
            let gl_i53 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i53])
        },
        MON_DATA_MODERN_FATEFUL_ENCOUNTER,
    ) as u8;
    let stringId: u32 = GetUnionRoomTradeMessageId(
        *GetHostRfuGameData().cast::<RfuGameCompatibilityData>(),
        crate::gl!(gRfuPartnerCompatibilityData),
        species2,
        gUnionRoomOfferedSpecies.get(),
        gUnionRoomRequestedMonType.get(),
        species,
        isModernFatefulEncounter,
    ) as u32;
    if stringId != UR_TRADE_MSG_NONE {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sUnionRoomTradeMessages[stringId - 1],
        );
        PlaySE(SE_FAILURE);
        PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
            &(sPartyMenuInternal.r()).windowId[0]
        )));
        PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
            &(sPartyMenuInternal.r()).windowId[1]
        )));
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PauseUntilPress),
        );
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
    } else {
        PlaySE(SE_SELECT);
        Task_ClosePartyMenu(taskId);
    }
}
pub(crate) fn CursorCb_Trade2(taskId: u8) {
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    match CanSpinTradeMon(
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0])),
        crate::gl!(gPartyMenu.slotId) as u16,
    ) {
        CANT_TRADE_LAST_MON => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_OnlyPkmnForBattle),
            );
        }
        CANT_TRADE_NATIONAL => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnCantBeTradedNow),
            );
        }
        CANT_TRADE_EGG_YET => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_EggCantBeTradedNow),
            );
        }
        _ => {
            PlaySE(SE_SELECT);
            GetMonNickname(
                {
                    let gl_i54 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i54])
                },
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(
                    &crate::data::strings::gJPText_AreYouSureYouWantToSpinTradeMon,
                ),
            );
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
            task_set_func(taskId, Some(Task_SpinTradeYesNo));
            return;
        }
    }
    PlaySE(SE_FAILURE);
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PauseUntilPress),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
}
pub(crate) fn Task_SpinTradeYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleSpinTradeYesNoInput));
    }
}
pub(crate) fn Task_HandleSpinTradeYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            Task_ClosePartyMenu(taskId);
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            Task_ReturnToChooseMonAfterText(taskId);
            break 'l1;
        }
    }
}
pub(crate) fn CursorCb_FieldMove(taskId: u8) {
    let fieldMove: u8 =
        crate::gl!((sPartyMenuInternal.r()).actions[Menu_GetCursorPos()]) - MENU_FIELD_MOVES;
    let mut mapHeader: &crate::global::Global<MapHeader> = crate::global::nothing();
    PlaySE(SE_SELECT);
    if sFieldMoveCursorCallbacks[fieldMove].fieldMoveFunc.is_none() {
        return;
    }
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[1]
    )));
    if MenuHelpers_IsLinkActive() == TRUE || InUnionRoom() == TRUE as u32 {
        if fieldMove == FIELD_MOVE_MILK_DRINK || fieldMove == FIELD_MOVE_SOFT_BOILED {
            DisplayPartyMenuStdMessage(PARTY_MSG_CANT_USE_HERE);
        } else {
            DisplayPartyMenuStdMessage(sFieldMoveCursorCallbacks[fieldMove].msgId as u32);
        }
        task_set_func(taskId, Some(Task_CancelAfterAorBPress));
    } else {
        if fieldMove <= FIELD_MOVE_WATERFALL
            && FlagGet(FLAG_BADGE01_GET as u16 + fieldMove as u16) != TRUE
        {
            DisplayPartyMenuMessage(
                crate::global::Link::table(&crate::data::strings::gText_CantUseUntilNewBadge),
                TRUE,
            );
            task_set_func(taskId, Some(Task_ReturnToChooseMonAfterText));
        } else if sFieldMoveCursorCallbacks[fieldMove]
            .fieldMoveFunc
            .unwrap_or_else(|| crate::c::missing())()
            == TRUE
        {
            match fieldMove {
                FIELD_MOVE_MILK_DRINK | FIELD_MOVE_SOFT_BOILED => {
                    ChooseMonForSoftboiled(taskId);
                }
                FIELD_MOVE_TELEPORT => {
                    mapHeader = (Overworld_GetMapHeaderByGroupAndId(
                        crate::gl!((crate::save_blocks::save1()).lastHealLocation.mapGroup) as u16,
                        crate::gl!((crate::save_blocks::save1()).lastHealLocation.mapNum) as u16,
                    ))
                    .r();
                    GetMapNameGeneric(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::gl!(mapHeader.regionMapSectionId) as u16,
                    );
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Link::table(
                            &crate::data::strings::gText_ReturnToHealingSpot,
                        ),
                    );
                    DisplayFieldMoveExitAreaMessage(taskId);
                    crate::gl!((sPartyMenuInternal.r()).data[0] = fieldMove as i16);
                }
                FIELD_MOVE_DIG => {
                    mapHeader = (Overworld_GetMapHeaderByGroupAndId(
                        crate::gl!((crate::save_blocks::save1()).escapeWarp.mapGroup) as u16,
                        crate::gl!((crate::save_blocks::save1()).escapeWarp.mapNum) as u16,
                    ))
                    .r();
                    GetMapNameGeneric(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::gl!(mapHeader.regionMapSectionId) as u16,
                    );
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Link::table(&crate::data::strings::gText_EscapeFromHere),
                    );
                    DisplayFieldMoveExitAreaMessage(taskId);
                    crate::gl!((sPartyMenuInternal.r()).data[0] = fieldMove as i16);
                }
                FIELD_MOVE_FLY => {
                    crate::gl!(gPartyMenu.exitCallback = Some(CB2_OpenFlyMap));
                    Task_ClosePartyMenu(taskId);
                }
                _ => {
                    crate::gl!(gPartyMenu.exitCallback = Some(CB2_ReturnToField));
                    Task_ClosePartyMenu(taskId);
                }
            }
        } else {
            match fieldMove {
                FIELD_MOVE_SURF => {
                    DisplayCantUseSurfMessage();
                }
                FIELD_MOVE_FLASH => {
                    DisplayCantUseFlashMessage();
                }
                _ => {
                    DisplayPartyMenuStdMessage(sFieldMoveCursorCallbacks[fieldMove].msgId as u32);
                }
            }
            task_set_func(taskId, Some(Task_CancelAfterAorBPress));
        }
    }
}
fn DisplayFieldMoveExitAreaMessage(taskId: u8) {
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    task_set_func(taskId, Some(Task_FieldMoveExitAreaYesNo));
}
pub(crate) fn Task_FieldMoveExitAreaYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleFieldMoveExitAreaYesNoInput));
    }
}
pub(crate) fn Task_HandleFieldMoveExitAreaYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            crate::gl!(gPartyMenu.exitCallback = Some(CB2_ReturnToField));
            Task_ClosePartyMenu(taskId);
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            crate::gl!(gFieldCallback2 = None);
            crate::gl!(gPostMenuFieldCallback = None);
            Task_ReturnToChooseMonAfterText(taskId);
            break 'l1;
        }
    }
}
#[unsafe(no_mangle)]
pub fn FieldCallback_PrepareFadeInFromMenu() -> u8 {
    FadeInFromBlack();
    CreateTask(Some(Task_FieldMoveWaitForFade), 8);
    TRUE
}
pub(crate) fn Task_FieldMoveWaitForFade(taskId: u8) {
    if IsWeatherNotFadingIn() == TRUE {
        crate::gl!(gFieldEffectArguments[0] = GetFieldMoveMonSpecies() as i32);
        gPostMenuFieldCallback
            .get()
            .unwrap_or_else(|| crate::c::missing())();
        DestroyTask(taskId);
    }
}
fn GetFieldMoveMonSpecies() -> u16 {
    GetMonData2(
        {
            let gl_i55 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i55])
        },
        MON_DATA_SPECIES,
    ) as u16
}
pub(crate) fn Task_CancelAfterAorBPress(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        CursorCb_Cancel1(taskId);
    }
}
fn DisplayCantUseFlashMessage() {
    if FlagGet(FLAG_SYS_USE_FLASH) == TRUE {
        DisplayPartyMenuStdMessage(PARTY_MSG_ALREADY_IN_USE);
    } else {
        DisplayPartyMenuStdMessage(PARTY_MSG_CANT_USE_HERE);
    }
}
pub(crate) fn FieldCallback_Surf() {
    crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
    FieldEffectStart(FLDEFF_USE_SURF);
}
pub(crate) fn SetUpFieldMove_Surf() -> u8 {
    if PartyHasMonWithSurf() == TRUE && IsPlayerFacingSurfableFishableWater() == TRUE {
        crate::gl!(gFieldCallback2 = Some(FieldCallback_PrepareFadeInFromMenu));
        crate::gl!(gPostMenuFieldCallback = Some(FieldCallback_Surf));
        return TRUE;
    }
    FALSE
}
fn DisplayCantUseSurfMessage() {
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0 {
        DisplayPartyMenuStdMessage(PARTY_MSG_ALREADY_SURFING);
    } else {
        DisplayPartyMenuStdMessage(PARTY_MSG_CANT_SURF_HERE);
    }
}
pub(crate) fn SetUpFieldMove_Fly() -> u8 {
    if Overworld_MapTypeAllowsTeleportAndFly(crate::gl!(gMapHeader.mapType)) == TRUE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn CB2_ReturnToPartyMenuFromFlyMap() {
    InitPartyMenu(
        0,
        0,
        0,
        TRUE,
        0,
        Some(Task_HandleChooseMonInput),
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
pub(crate) fn FieldCallback_Waterfall() {
    crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
    FieldEffectStart(FLDEFF_USE_WATERFALL);
}
pub(crate) fn SetUpFieldMove_Waterfall() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if MetatileBehavior_IsWaterfall(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8) == TRUE
        && IsPlayerSurfingNorth() == TRUE
    {
        crate::gl!(gFieldCallback2 = Some(FieldCallback_PrepareFadeInFromMenu));
        crate::gl!(gPostMenuFieldCallback = Some(FieldCallback_Waterfall));
        return TRUE;
    }
    FALSE
}
pub(crate) fn FieldCallback_Dive() {
    crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
    FieldEffectStart(FLDEFF_USE_DIVE);
}
pub(crate) fn SetUpFieldMove_Dive() -> u8 {
    crate::gl!(gFieldEffectArguments[1] = TrySetDiveWarp() as i32);
    if crate::gl!(gFieldEffectArguments[1]) != 0 {
        crate::gl!(gFieldCallback2 = Some(FieldCallback_PrepareFadeInFromMenu));
        crate::gl!(gPostMenuFieldCallback = Some(FieldCallback_Dive));
        return TRUE;
    }
    FALSE
}
fn CreatePartyMonIconSprite(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
    slot: u32,
) {
    let mut handleDeoxys: u32 = TRUE as u32;
    if IsMultiBattle() == TRUE && crate::gl!(gMain.inBattle()) != 0 {
        handleDeoxys = (if sMultiBattlePartnersPartyMask[slot] as u32 ^ handleDeoxys != 0 {
            TRUE as i32
        } else {
            FALSE as i32
        }) as u32;
    }
    let species2: u16 = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16;
    CreatePartyMonIconSpriteParameterized(
        species2,
        GetMonData2(mon, MON_DATA_PERSONALITY),
        menuBox,
        1,
        handleDeoxys,
    );
    UpdatePartyMonHPBar(crate::gl!(menuBox.monSpriteId), mon);
}
fn CreatePartyMonIconSpriteParameterized(
    species: u16,
    pid: u32,
    menuBox: &crate::global::Global<PartyMenuBox>,
    priority: u8,
    handleDeoxys: u32,
) {
    if species != SPECIES_NONE {
        crate::gl!(
            menuBox.monSpriteId = CreateMonIcon(
                species,
                Some(SpriteCB_MonIcon),
                *crate::gl!(menuBox.spriteCoords) as i16,
                *crate::gl!(menuBox.spriteCoords).at(1) as i16,
                4,
                pid,
                handleDeoxys,
            )
        );
        crate::gl!(
            gSprites[crate::gl!(menuBox.monSpriteId)]
                .oam
                .set_priority(priority as u16)
        );
    }
}
fn UpdateHPBar(spriteId: u8, hp: u16, maxhp: u16) {
    match GetHPBarLevel(hp as i16, maxhp as i16) {
        HP_BAR_FULL => {
            SetPartyHPBarSprite(crate::gl!(&gSprites[spriteId]), 0);
        }
        HP_BAR_GREEN => {
            SetPartyHPBarSprite(crate::gl!(&gSprites[spriteId]), 1);
        }
        HP_BAR_YELLOW => {
            SetPartyHPBarSprite(crate::gl!(&gSprites[spriteId]), 2);
        }
        HP_BAR_RED => {
            SetPartyHPBarSprite(crate::gl!(&gSprites[spriteId]), 3);
        }
        _ => {
            SetPartyHPBarSprite(crate::gl!(&gSprites[spriteId]), 4);
        }
    }
}
fn UpdatePartyMonHPBar(spriteId: u8, mon: &crate::global::Global<Pokemon>) {
    UpdateHPBar(
        spriteId,
        GetMonData2(mon, MON_DATA_HP) as u16,
        GetMonData2(mon, MON_DATA_MAX_HP) as u16,
    );
}
fn AnimateSelectedPartyIcon(spriteId: u8, animNum: u8) {
    crate::gl!(gSprites[spriteId].data[0] = 0);
    if animNum == 0 {
        if crate::gl!(gSprites[spriteId].x) == 16 {
            crate::gl!(gSprites[spriteId].x2 = 0);
            crate::gl!(gSprites[spriteId].y2 = -4);
        } else {
            crate::gl!(gSprites[spriteId].x2 = -4);
            crate::gl!(gSprites[spriteId].y2 = 0);
        }
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_UpdatePartyMonIcon));
    } else {
        crate::gl!(gSprites[spriteId].x2 = 0);
        crate::gl!(gSprites[spriteId].y2 = 0);
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_BouncePartyMonIcon));
    }
}
pub(crate) fn SpriteCB_BouncePartyMonIcon(sprite: &crate::global::Global<Sprite>) {
    let animCmd: u8 = UpdateMonIconFrame(sprite);
    if animCmd != 0 {
        if animCmd as i32 & 1 != 0 {
            crate::gl!(sprite.y2 = -3);
        } else {
            crate::gl!(sprite.y2 = 1);
        }
    }
}
pub(crate) fn SpriteCB_UpdatePartyMonIcon(sprite: &crate::global::Global<Sprite>) {
    UpdateMonIconFrame(sprite);
}
fn CreatePartyMonHeldItemSprite(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        crate::gl!(
            menuBox.itemSpriteId = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_HeldItem),
                *crate::gl!(menuBox.spriteCoords).at(2) as i16,
                *crate::gl!(menuBox.spriteCoords).at(3) as i16,
                0,
            )
        );
        UpdatePartyMonHeldItemSprite(mon, menuBox);
    }
}
fn CreatePartyMonHeldItemSpriteParameterized(
    species: u16,
    item: u16,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if species != SPECIES_NONE {
        crate::gl!(
            menuBox.itemSpriteId = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_HeldItem),
                *crate::gl!(menuBox.spriteCoords).at(2) as i16,
                *crate::gl!(menuBox.spriteCoords).at(3) as i16,
                0,
            )
        );
        crate::gl!(
            gSprites[crate::gl!(menuBox.itemSpriteId)]
                .oam
                .set_priority(0)
        );
        ShowOrHideHeldItemSprite(item, menuBox);
    }
}
fn UpdatePartyMonHeldItemSprite(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    ShowOrHideHeldItemSprite(GetMonData2(mon, MON_DATA_HELD_ITEM) as u16, menuBox);
}
fn ShowOrHideHeldItemSprite(item: u16, menuBox: &crate::global::Global<PartyMenuBox>) {
    if item == ITEM_NONE {
        crate::gl!(gSprites[crate::gl!(menuBox.itemSpriteId)].set_invisible(TRUE as u16));
    } else {
        if ItemIsMail(item) != 0 {
            StartSpriteAnim(
                {
                    let gl_i56 = crate::gl!(menuBox.itemSpriteId);
                    crate::gl!(&gSprites[gl_i56])
                },
                1,
            );
        } else {
            StartSpriteAnim(
                {
                    let gl_i57 = crate::gl!(menuBox.itemSpriteId);
                    crate::gl!(&gSprites[gl_i57])
                },
                0,
            );
        }
        crate::gl!(gSprites[crate::gl!(menuBox.itemSpriteId)].set_invisible(FALSE as u16));
    }
}
pub fn LoadHeldItemIcons() {
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_HeldItem).link());
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_HeldItem).link());
}
pub fn DrawHeldItemIconsForTrade(
    partyCounts: crate::global::Loan<'_, u8>,
    partySpriteIds: crate::global::Loan<'_, u8>,
    whichParty: u8,
) {
    let mut i: u16 = 0;
    let mut item: u16 = 0;
    match whichParty {
        TRADE_PLAYER => {
            i = 0;
            while i < *partyCounts as u16 {
                item = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HELD_ITEM) as u16;
                if item != ITEM_NONE {
                    CreateHeldItemSpriteForTrade(*partySpriteIds.at(i), ItemIsMail(item));
                }
                i += 1;
            }
        }
        TRADE_PARTNER => {
            i = 0;
            while i < *partyCounts.at(1) as u16 {
                item = GetMonData2(crate::gl!(&gEnemyParty[i]), MON_DATA_HELD_ITEM) as u16;
                if item != ITEM_NONE {
                    CreateHeldItemSpriteForTrade(
                        *partySpriteIds.at(i as i32 + PARTY_SIZE),
                        ItemIsMail(item),
                    );
                }
                i += 1;
            }
        }
        _ => {}
    }
}
fn CreateHeldItemSpriteForTrade(spriteId: u8, isMail: u8) {
    let subpriority: u8 = crate::gl!(gSprites[spriteId].subpriority);
    let newSpriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_HeldItem),
        250,
        170,
        subpriority - 1,
    );
    crate::gl!(gSprites[newSpriteId].x2 = 4);
    crate::gl!(gSprites[newSpriteId].y2 = 10);
    crate::gl!(gSprites[newSpriteId].callback = Some(SpriteCB_HeldItem));
    crate::gl!(gSprites[newSpriteId].data[7] = spriteId as i16);
    StartSpriteAnim(crate::gl!(&gSprites[newSpriteId]), isMail);
    crate::gl!(gSprites[newSpriteId].callback).unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gSprites[newSpriteId]
    ));
}
pub(crate) fn SpriteCB_HeldItem(sprite: &crate::global::Global<Sprite>) {
    let otherSpriteId: u8 = crate::gl!(sprite.data[7]) as u8;
    if crate::gl!(gSprites[otherSpriteId].invisible()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(
            sprite.x =
                crate::gl!(gSprites[otherSpriteId].x) + crate::gl!(gSprites[otherSpriteId].x2)
        );
        crate::gl!(
            sprite.y =
                crate::gl!(gSprites[otherSpriteId].y) + crate::gl!(gSprites[otherSpriteId].y2)
        );
    }
}
fn CreatePartyMonPokeballSprite(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        crate::gl!(
            menuBox.pokeballSpriteId = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_MenuPokeball),
                *crate::gl!(menuBox.spriteCoords).at(6) as i16,
                *crate::gl!(menuBox.spriteCoords).at(7) as i16,
                8,
            )
        );
    }
}
fn CreatePartyMonPokeballSpriteParameterized(
    species: u16,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if species != SPECIES_NONE {
        crate::gl!(
            menuBox.pokeballSpriteId = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_MenuPokeball),
                *crate::gl!(menuBox.spriteCoords).at(6) as i16,
                *crate::gl!(menuBox.spriteCoords).at(7) as i16,
                8,
            )
        );
        crate::gl!(
            gSprites[crate::gl!(menuBox.pokeballSpriteId)]
                .oam
                .set_priority(0)
        );
    }
}
fn CreatePokeballButtonSprite(x: u8, y: u8) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_MenuPokeball),
        x as i16,
        y as i16,
        8,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(2));
    spriteId
}
fn CreateSmallPokeballButtonSprite(x: u8, y: u8) -> u8 {
    CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_MenuPokeballSmall),
        x as i16,
        y as i16,
        8,
    )
}
fn PartyMenuStartSpriteAnim(spriteId: u8, animNum: u8) {
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), animNum);
}
fn SpriteCB_BounceConfirmCancelButton(spriteId: u8, spriteId2: u8, animNum: u8) {
    if animNum == 0 {
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 2);
        StartSpriteAnim(crate::gl!(&gSprites[spriteId2]), 4);
        crate::gl!(gSprites[spriteId].y2 = 0);
        crate::gl!(gSprites[spriteId2].y2 = 0);
    } else {
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 3);
        StartSpriteAnim(crate::gl!(&gSprites[spriteId2]), 5);
        crate::gl!(gSprites[spriteId].y2 = -4);
        crate::gl!(gSprites[spriteId2].y2 = 4);
    }
}
fn LoadPartyMenuPokeballGfx() {
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_MenuPokeball)
            .link()
            .r(),
    );
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_MenuPokeballSmall)
            .link()
            .r(),
    );
    LoadCompressedSpritePalette(
        crate::global::Rom::of(&*sSpritePalette_MenuPokeball)
            .link()
            .r(),
    );
}
fn CreatePartyMonStatusSprite(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
        crate::gl!(
            menuBox.statusSpriteId = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_StatusIcons),
                *crate::gl!(menuBox.spriteCoords).at(4) as i16,
                *crate::gl!(menuBox.spriteCoords).at(5) as i16,
                0,
            )
        );
        SetPartyMonAilmentGfx(mon, menuBox);
    }
}
fn CreatePartyMonStatusSpriteParameterized(
    species: u16,
    status: u8,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    if species != SPECIES_NONE {
        crate::gl!(
            menuBox.statusSpriteId = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_StatusIcons),
                *crate::gl!(menuBox.spriteCoords).at(4) as i16,
                *crate::gl!(menuBox.spriteCoords).at(5) as i16,
                0,
            )
        );
        UpdatePartyMonAilmentGfx(status, menuBox);
        crate::gl!(
            gSprites[crate::gl!(menuBox.statusSpriteId)]
                .oam
                .set_priority(0)
        );
    }
}
fn SetPartyMonAilmentGfx(
    mon: &crate::global::Global<Pokemon>,
    menuBox: &crate::global::Global<PartyMenuBox>,
) {
    UpdatePartyMonAilmentGfx(GetMonAilment(mon), menuBox);
}
fn UpdatePartyMonAilmentGfx(status: u8, menuBox: &crate::global::Global<PartyMenuBox>) {
    match status {
        AILMENT_NONE | AILMENT_PKRS => {
            crate::gl!(gSprites[crate::gl!(menuBox.statusSpriteId)].set_invisible(TRUE as u16));
        }
        _ => {
            StartSpriteAnim(
                {
                    let gl_i58 = crate::gl!(menuBox.statusSpriteId);
                    crate::gl!(&gSprites[gl_i58])
                },
                status - 1,
            );
            crate::gl!(gSprites[crate::gl!(menuBox.statusSpriteId)].set_invisible(FALSE as u16));
        }
    }
}
fn LoadPartyMenuAilmentGfx() {
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_StatusIcons)
            .link()
            .r(),
    );
    LoadCompressedSpritePalette(
        crate::global::Rom::of(&*sSpritePalette_StatusIcons)
            .link()
            .r(),
    );
}
pub fn CB2_ShowPartyMenuForItemUse() {
    let callback: Option<fn()> = Some(CB2_ReturnToBagMenu);
    let mut partyLayout: u8 = 0;
    let mut menuType: u8 = 0;
    let mut msgId: u8 = 0;
    let mut task: Option<fn(u8)> = None;
    if crate::gl!(gMain.inBattle()) != 0 {
        menuType = PARTY_MENU_TYPE_IN_BATTLE;
        partyLayout = GetPartyLayoutFromBattleType();
    } else {
        menuType = PARTY_MENU_TYPE_FIELD;
        partyLayout = PARTY_LAYOUT_SINGLE;
    }
    if GetItemEffectType(gSpecialVar_ItemId.get()) == ITEM_EFFECT_SACRED_ASH {
        crate::gl!(gPartyMenu.slotId = 0);
        for i in 0..(PARTY_SIZE as u8) {
            if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) != 0
                && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HP) == 0
            {
                crate::gl!(gPartyMenu.slotId = i as i8);
                break;
            }
        }
        task = Some(Task_SetSacredAshCB);
        msgId = PARTY_MSG_NONE;
    } else {
        if GetPocketByItemId(gSpecialVar_ItemId.get()) == POCKET_TM_HM {
            msgId = PARTY_MSG_TEACH_WHICH_MON;
        } else {
            msgId = PARTY_MSG_USE_ON_WHICH_MON;
        }
        task = Some(Task_HandleChooseMonInput);
    }
    InitPartyMenu(
        menuType,
        partyLayout,
        PARTY_ACTION_USE_ITEM,
        TRUE,
        msgId,
        task,
        callback,
    );
}
pub(crate) fn CB2_ReturnToBagMenu() {
    if (CurrentBattlePyramidLocation() != 0) as i32 == 0 {
        GoToBagMenu(ITEMMENULOCATION_LAST, POCKETS_COUNT, None);
    } else {
        GoToBattlePyramidBagMenu(
            PYRAMIDBAG_LOC_PREV,
            crate::gl!(gPyramidBagMenuState.exitCallback),
        );
    }
}
pub(crate) fn Task_SetSacredAshCB(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!(gPartyMenu.menuType()) == PARTY_MENU_TYPE_IN_BATTLE {
            crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_SetUpExitToBattleScreen));
        }
        gItemUseCB.get().unwrap_or_else(|| crate::c::missing())(
            taskId,
            Some(Task_ClosePartyMenuAfterText),
        );
    }
}
fn IsHPRecoveryItem(item: u16) -> u8 {
    let mut effect: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if item == ITEM_ENIGMA_BERRY {
        effect = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).enigmaBerry.itemEffect[0]
        ));
    } else {
        effect = crate::pokemon::gItemEffectTable[item as i32 - ITEM_POTION];
    }
    if *effect.at(4) as i32 & 0x4 != 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetMedicineItemEffectMessage(item: u16) {
    match GetItemEffectType(item) {
        ITEM_EFFECT_CURE_POISON => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnCuredOfPoison),
            );
        }
        ITEM_EFFECT_CURE_SLEEP => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnWokeUp2),
            );
        }
        ITEM_EFFECT_CURE_BURN => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBurnHealed),
            );
        }
        ITEM_EFFECT_CURE_FREEZE => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnThawedOut),
            );
        }
        ITEM_EFFECT_CURE_PARALYSIS => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnCuredOfParalysis),
            );
        }
        ITEM_EFFECT_CURE_CONFUSION => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnSnappedOutOfConfusion),
            );
        }
        ITEM_EFFECT_CURE_INFATUATION => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnGotOverInfatuation),
            );
        }
        ITEM_EFFECT_CURE_ALL_STATUS => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBecameHealthy),
            );
        }
        ITEM_EFFECT_HP_EV => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_HP3),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBaseVar2StatIncreased),
            );
        }
        ITEM_EFFECT_ATK_EV => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_Attack3),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBaseVar2StatIncreased),
            );
        }
        ITEM_EFFECT_DEF_EV => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_Defense3),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBaseVar2StatIncreased),
            );
        }
        ITEM_EFFECT_SPEED_EV => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_Speed2),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBaseVar2StatIncreased),
            );
        }
        ITEM_EFFECT_SPATK_EV => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_SpAtk3),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBaseVar2StatIncreased),
            );
        }
        ITEM_EFFECT_SPDEF_EV => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_SpDef3),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnBaseVar2StatIncreased),
            );
        }
        ITEM_EFFECT_PP_UP | ITEM_EFFECT_PP_MAX => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_MovesPPIncreased),
            );
        }
        ITEM_EFFECT_HEAL_PP => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PPWasRestored),
            );
        }
        _ => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
            );
        }
    }
}
fn NotUsingHPEVItemOnShedinja(mon: &crate::global::Global<Pokemon>, item: u16) -> u8 {
    if GetItemEffectType(item) == ITEM_EFFECT_HP_EV
        && GetMonData2(mon, MON_DATA_SPECIES) == SPECIES_SHEDINJA as u32
    {
        return FALSE;
    }
    TRUE
}
fn IsItemFlute(item: u16) -> u8 {
    if item == ITEM_BLUE_FLUTE || item == ITEM_RED_FLUTE || item == ITEM_YELLOW_FLUTE {
        return TRUE;
    }
    FALSE
}
fn ExecuteTableBasedItemEffect_(partyMonIndex: u8, item: u16, monMoveIndex: u8) -> u8 {
    if crate::gl!(gMain.inBattle()) != 0 {
        return ExecuteTableBasedItemEffect(
            crate::gl!(&gPlayerParty[partyMonIndex]),
            item,
            GetPartyIdFromBattleSlot(partyMonIndex),
            monMoveIndex,
        );
    } else {
        return ExecuteTableBasedItemEffect(
            crate::gl!(&gPlayerParty[partyMonIndex]),
            item,
            partyMonIndex,
            monMoveIndex,
        );
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ItemUseCB_Medicine(taskId: u8, task: Option<fn(u8)>) {
    let mut hp: u16 = 0;
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i59 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i59])
    };
    let item: u16 = gSpecialVar_ItemId.get();
    let mut canHeal: u8 = 0;
    let mut cannotUse: u8 = 0;
    if NotUsingHPEVItemOnShedinja(mon, item) == FALSE {
        cannotUse = TRUE;
    } else {
        canHeal = IsHPRecoveryItem(item);
        if canHeal == TRUE {
            hp = GetMonData2(mon, MON_DATA_HP) as u16;
            if hp as u32 == GetMonData2(mon, MON_DATA_MAX_HP) {
                canHeal = FALSE;
            }
        }
        cannotUse = ExecuteTableBasedItemEffect_(crate::gl!(gPartyMenu.slotId) as u8, item, 0);
    }
    if cannotUse != FALSE {
        gPartyMenuUseExitCallback.set(FALSE);
        PlaySE(SE_SELECT);
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
            TRUE,
        );
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, task);
    } else {
        gPartyMenuUseExitCallback.set(TRUE);
        if IsItemFlute(item) == 0 {
            PlaySE(SE_USE_ITEM);
            if crate::gl!(gPartyMenu.action) != PARTY_ACTION_REUSABLE_ITEM {
                RemoveBagItem(item, 1);
            }
        } else {
            PlaySE(SE_GLASS_FLUTE);
        }
        SetPartyMonAilmentGfx(
            mon,
            sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
        );
        if crate::gl!(
            gSprites[(*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId))).statusSpriteId]
                .invisible()
        ) != 0
        {
            DisplayPartyPokemonLevelCheck(
                mon,
                sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
                1,
            );
        }
        if canHeal == TRUE {
            if hp == 0 {
                AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 1);
            }
            PartyMenuModifyHP(
                taskId,
                crate::gl!(gPartyMenu.slotId) as u8,
                1,
                GetMonData2(mon, MON_DATA_HP) as i16 - hp as i16,
                Some(Task_DisplayHPRestoredMessage),
            );
            ResetHPTaskData(taskId, 0, hp as u32);
        } else {
            GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
            GetMedicineItemEffectMessage(item);
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
            ScheduleBgCopyTilemapToVram(2);
            task_set_func(taskId, task);
        }
    }
}
pub(crate) fn Task_DisplayHPRestoredMessage(taskId: u8) {
    GetMonNickname(
        {
            let gl_i60 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i60])
        },
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnHPRestoredByVar2),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), FALSE);
    ScheduleBgCopyTilemapToVram(2);
    HandleBattleLowHpMusicChange();
    task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
}
pub(crate) fn Task_ClosePartyMenuAfterText(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        if gPartyMenuUseExitCallback.get() == FALSE {
            crate::gl!((sPartyMenuInternal.r()).exitCallback = None);
        }
        Task_ClosePartyMenu(taskId);
    }
}
pub fn ItemUseCB_ReduceEV(taskId: u8, task: Option<fn(u8)>) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i61 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i61])
    };
    let item: u16 = gSpecialVar_ItemId.get();
    let effectType: u8 = GetItemEffectType(item);
    let friendship: u16 = GetMonData2(mon, MON_DATA_FRIENDSHIP) as u16;
    let ev: u16 = ItemEffectToMonEv(mon, effectType);
    let cannotUseEffect: u8 =
        ExecuteTableBasedItemEffect_(crate::gl!(gPartyMenu.slotId) as u8, item, 0);
    let newFriendship: u16 = GetMonData2(mon, MON_DATA_FRIENDSHIP) as u16;
    let newEv: u16 = ItemEffectToMonEv(mon, effectType);
    if cannotUseEffect != 0 || friendship == newFriendship && ev == newEv {
        gPartyMenuUseExitCallback.set(FALSE);
        PlaySE(SE_SELECT);
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
            TRUE,
        );
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, task);
    } else {
        gPartyMenuUseExitCallback.set(TRUE);
        PlaySE(SE_USE_ITEM);
        RemoveBagItem(item, 1);
        GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        ItemEffectToStatString(
            effectType,
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
        if friendship != newFriendship {
            if ev != newEv {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(
                        &crate::data::strings::gText_PkmnFriendlyBaseVar2Fell,
                    ),
                );
            } else {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(
                        &crate::data::strings::gText_PkmnFriendlyBaseVar2CantFall,
                    ),
                );
            }
        } else {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnAdoresBaseVar2Fell),
            );
        }
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, task);
    }
}
fn ItemEffectToMonEv(mon: &crate::global::Global<Pokemon>, effectType: u8) -> u16 {
    match effectType {
        ITEM_EFFECT_HP_EV => {
            if GetMonData2(mon, MON_DATA_SPECIES) != SPECIES_SHEDINJA as u32 {
                return GetMonData2(mon, MON_DATA_HP_EV) as u16;
            }
        }
        ITEM_EFFECT_ATK_EV => {
            return GetMonData2(mon, MON_DATA_ATK_EV) as u16;
        }
        ITEM_EFFECT_DEF_EV => {
            return GetMonData2(mon, MON_DATA_DEF_EV) as u16;
        }
        ITEM_EFFECT_SPEED_EV => {
            return GetMonData2(mon, MON_DATA_SPEED_EV) as u16;
        }
        ITEM_EFFECT_SPATK_EV => {
            return GetMonData2(mon, MON_DATA_SPATK_EV) as u16;
        }
        ITEM_EFFECT_SPDEF_EV => {
            return GetMonData2(mon, MON_DATA_SPDEF_EV) as u16;
        }
        _ => {}
    }
    0
}
fn ItemEffectToStatString(effectType: u8, dest: crate::global::Loan<'_, u8>) {
    match effectType {
        ITEM_EFFECT_HP_EV => {
            StringCopy(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_HP3),
            );
        }
        ITEM_EFFECT_ATK_EV => {
            StringCopy(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_Attack3),
            );
        }
        ITEM_EFFECT_DEF_EV => {
            StringCopy(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_Defense3),
            );
        }
        ITEM_EFFECT_SPEED_EV => {
            StringCopy(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_Speed2),
            );
        }
        ITEM_EFFECT_SPATK_EV => {
            StringCopy(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_SpAtk3),
            );
        }
        ITEM_EFFECT_SPDEF_EV => {
            StringCopy(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_SpDef3),
            );
        }
        _ => {}
    }
}
fn ShowMoveSelectWindow(slot: u8) {
    let mut moveCount: u8 = 0;
    let fontId: u8 = FONT_NORMAL;
    let windowId: u8 = DisplaySelectionWindow(SELECTWINDOW_MOVES);
    let mut r#move: u16 = 0;
    for i in 0..(MAX_MON_MOVES as u8) {
        r#move = GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_MOVE1 + i as i32) as u16;
        AddTextPrinterParameterized(
            windowId,
            fontId,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[r#move],
            ),
            8,
            i * 16 + 1,
            TEXT_SKIP_DRAW,
            None,
        );
        if r#move != MOVE_NONE {
            moveCount += 1;
        }
    }
    InitMenuInUpperLeftCornerNormal(windowId, moveCount, 0);
    ScheduleBgCopyTilemapToVram(2);
}
pub(crate) fn Task_HandleWhichMoveInput(taskId: u8) {
    let input: i8 = Menu_ProcessInput();
    if input != MENU_NOTHING_CHOSEN {
        if input == MENU_B_PRESSED {
            PlaySE(SE_SELECT);
            ReturnToUseOnWhichMon(taskId);
        } else {
            PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
                &(sPartyMenuInternal.r()).windowId[1]
            )));
            SetSelectedMoveForPPItem(taskId);
        }
    }
}
pub fn ItemUseCB_PPRecovery(taskId: u8, task: Option<fn(u8)>) {
    let mut effect: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let item: u16 = gSpecialVar_ItemId.get();
    if item == ITEM_ENIGMA_BERRY {
        effect = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).enigmaBerry.itemEffect[0]
        ));
    } else {
        effect = crate::pokemon::gItemEffectTable[item as i32 - ITEM_POTION];
    }
    if *effect.at(4) as i32 & ITEM4_HEAL_PP_ONE == 0 {
        crate::gl!(gPartyMenu.data[0] = 0);
        TryUsePPItem(taskId);
    } else {
        PlaySE(SE_SELECT);
        DisplayPartyMenuStdMessage(PARTY_MSG_RESTORE_WHICH_MOVE);
        ShowMoveSelectWindow(crate::gl!(gPartyMenu.slotId) as u8);
        task_set_func(taskId, Some(Task_HandleWhichMoveInput));
    }
}
fn SetSelectedMoveForPPItem(taskId: u8) {
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    crate::gl!(gPartyMenu.data[0] = Menu_GetCursorPos() as i16);
    TryUsePPItem(taskId);
}
fn ReturnToUseOnWhichMon(taskId: u8) {
    task_set_func(taskId, Some(Task_HandleChooseMonInput));
    crate::gl!((sPartyMenuInternal.r()).exitCallback = None);
    PartyMenuRemoveWindow(crate::global::Loan::to(crate::gl!(
        &(sPartyMenuInternal.r()).windowId[0]
    )));
    DisplayPartyMenuStdMessage(PARTY_MSG_USE_ON_WHICH_MON as u32);
}
fn TryUsePPItem(taskId: u8) {
    let mut r#move: u16 = MOVE_NONE;
    let moveSlot: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gPartyMenu.data[0]));
    let item: u16 = gSpecialVar_ItemId.get();
    let ptr: &crate::global::Global<PartyMenu> = crate::gl!(&gPartyMenu);
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    if ExecuteTableBasedItemEffect_(crate::gl!(ptr.slotId) as u8, item, *moveSlot as u8) != 0 {
        gPartyMenuUseExitCallback.set(FALSE);
        PlaySE(SE_SELECT);
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
            TRUE,
        );
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
    } else {
        gPartyMenuUseExitCallback.set(TRUE);
        mon = {
            let gl_i62 = crate::gl!(ptr.slotId);
            crate::gl!(&gPlayerParty[gl_i62])
        };
        PlaySE(SE_USE_ITEM);
        RemoveBagItem(item, 1);
        r#move = GetMonData2(mon, MON_DATA_MOVE1 + *moveSlot as i32) as u16;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[r#move],
            ),
        );
        GetMedicineItemEffectMessage(item);
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
    }
}
pub fn ItemUseCB_PPUp(taskId: u8, task: Option<fn(u8)>) {
    PlaySE(SE_SELECT);
    DisplayPartyMenuStdMessage(PARTY_MSG_BOOST_PP_WHICH_MOVE);
    ShowMoveSelectWindow(crate::gl!(gPartyMenu.slotId) as u8);
    task_set_func(taskId, Some(Task_HandleWhichMoveInput));
}
pub fn ItemIdToBattleMoveId(item: u16) -> u16 {
    let tmNumber: u16 = item - ITEM_TM01;
    sTMHMMoves[tmNumber]
}
pub fn IsMoveHm(r#move: u16) -> u8 {
    for i in 0..NUM_HIDDEN_MACHINES {
        if sTMHMMoves[i as i32 + NUM_TECHNICAL_MACHINES] == r#move {
            return TRUE;
        }
    }
    FALSE
}
pub fn MonKnowsMove(mon: &crate::global::Global<Pokemon>, r#move: u16) -> u8 {
    for i in 0..(MAX_MON_MOVES as u8) {
        if GetMonData2(mon, MON_DATA_MOVE1 + i as i32) == r#move as u32 {
            return TRUE;
        }
    }
    FALSE
}
fn DisplayLearnMoveMessage(str: crate::global::Loan<'_, u8>) {
    StringExpandPlaceholders(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), str);
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    ScheduleBgCopyTilemapToVram(2);
}
fn DisplayLearnMoveMessageAndClose(taskId: u8, str: crate::global::Loan<'_, u8>) {
    DisplayLearnMoveMessage(str);
    task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
}
pub fn ItemUseCB_TMHM(taskId: u8, task: Option<fn(u8)>) {
    PlaySE(SE_SELECT);
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i63 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i63])
    };
    let mut r#move: crate::global::Link<i16> =
        crate::global::Loan::to(crate::gl!(&gPartyMenu.data[0]));
    let item: u16 = gSpecialVar_ItemId.get();
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    *r#move = ItemIdToBattleMoveId(item) as i16;
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[*r#move],
        ),
    );
    *r#move.at(1) = 0;
    match CanMonLearnTMTutor(mon, item, 0) {
        CANNOT_LEARN_MOVE => {
            DisplayLearnMoveMessageAndClose(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_PkmnCantLearnMove),
            );
            return;
        }
        ALREADY_KNOWS_MOVE => {
            DisplayLearnMoveMessageAndClose(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_PkmnAlreadyKnows),
            );
            return;
        }
        _ => {}
    }
    if GiveMoveToMon(mon, *r#move as u16) != MON_HAS_MAX_MOVES {
        task_set_func(taskId, Some(Task_LearnedMove));
    } else {
        DisplayLearnMoveMessage(crate::global::Link::table(
            &crate::data::strings::gText_PkmnNeedsToReplaceMove,
        ));
        task_set_func(taskId, Some(Task_ReplaceMoveYesNo));
    }
}
pub(crate) fn Task_LearnedMove(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i64 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i64])
    };
    let r#move: crate::global::Link<i16> = crate::global::Loan::to(crate::gl!(&gPartyMenu.data[0]));
    let item: u16 = gSpecialVar_ItemId.get();
    if *r#move.at(1) == 0 {
        AdjustFriendship(mon, FRIENDSHIP_EVENT_LEARN_TMHM);
        if item < ITEM_HM01 {
            RemoveBagItem(item, 1);
        }
    }
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[*r#move],
        ),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnLearnedMove3),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_DoLearnedMoveFanfareAfterText));
}
pub(crate) fn Task_DoLearnedMoveFanfareAfterText(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PlayFanfare(MUS_LEVEL_UP);
        task_set_func(taskId, Some(Task_LearnNextMoveOrClosePartyMenu));
    }
}
pub(crate) fn Task_LearnNextMoveOrClosePartyMenu(taskId: u8) {
    if IsFanfareTaskInactive() != 0
        && (crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0)
    {
        if crate::gl!(gPartyMenu.data[1]) == 1 {
            Task_TryLearningNextMove(taskId);
        } else {
            if crate::gl!(gPartyMenu.data[1]) == 2 {
                gSpecialVar_Result.set(TRUE as u16);
            }
            Task_ClosePartyMenu(taskId);
        }
    }
}
pub(crate) fn Task_ReplaceMoveYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleReplaceMoveYesNoInput));
    }
}
pub(crate) fn Task_HandleReplaceMoveYesNoInput(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            DisplayPartyMenuMessage(
                crate::global::Link::table(&crate::data::strings::gText_WhichMoveToForget),
                TRUE,
            );
            task_set_func(taskId, Some(Task_ShowSummaryScreenToForgetMove));
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            StopLearningMovePrompt(taskId);
            break 'l1;
        }
    }
}
pub(crate) fn Task_ShowSummaryScreenToForgetMove(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_ShowSummaryScreenToForgetMove));
        Task_ClosePartyMenu(taskId);
    }
}
pub(crate) fn CB2_ShowSummaryScreenToForgetMove() {
    ShowSelectMovePokemonSummaryScreen(
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0])),
        crate::gl!(gPartyMenu.slotId) as u8,
        gPlayerPartyCount.get() - 1,
        Some(CB2_ReturnToPartyMenuWhileLearningMove),
        crate::gl!(gPartyMenu.data[0]) as u16,
    );
}
pub(crate) fn CB2_ReturnToPartyMenuWhileLearningMove() {
    InitPartyMenu(
        0,
        0,
        0,
        TRUE,
        PARTY_MSG_NONE,
        Some(Task_ReturnToPartyMenuWhileLearningMove),
        crate::gl!(gPartyMenu.exitCallback),
    );
}
pub(crate) fn Task_ReturnToPartyMenuWhileLearningMove(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if GetMoveSlotToReplace() != MAX_MON_MOVES as u8 {
            DisplayPartyMenuForgotMoveMessage(taskId);
        } else {
            StopLearningMovePrompt(taskId);
        }
    }
}
fn DisplayPartyMenuForgotMoveMessage(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i65 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i65])
    };
    let r#move: u16 = GetMonData2(mon, MON_DATA_MOVE1 + GetMoveSlotToReplace() as i32) as u16;
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[r#move],
        ),
    );
    DisplayLearnMoveMessage(crate::global::Link::table(
        &crate::data::strings::gText_12PoofForgotMove,
    ));
    task_set_func(taskId, Some(Task_PartyMenuReplaceMove));
}
pub(crate) fn Task_PartyMenuReplaceMove(taskId: u8) {
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    let mut r#move: u16 = 0;
    if IsPartyMenuTextPrinterActive() != TRUE {
        mon = {
            let gl_i66 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i66])
        };
        RemoveMonPPBonus(mon, GetMoveSlotToReplace());
        r#move = crate::gl!(gPartyMenu.data[0]) as u16;
        SetMonMoveSlot(mon, r#move, GetMoveSlotToReplace());
        Task_LearnedMove(taskId);
    }
}
fn StopLearningMovePrompt(taskId: u8) {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[crate::gl!(gPartyMenu.data[0])],
        ),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_StopLearningMove2),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_StopLearningMoveYesNo));
}
pub(crate) fn Task_StopLearningMoveYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleStopLearningMoveYesNoInput));
    }
}
pub(crate) fn Task_HandleStopLearningMoveYesNoInput(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i67 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i67])
    };
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!(gPartyMenu.data[0])],
                ),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_MoveNotLearned),
            );
            DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
            if crate::gl!(gPartyMenu.data[1]) == 1 {
                task_set_func(taskId, Some(Task_TryLearningNextMoveAfterText));
            } else {
                if crate::gl!(gPartyMenu.data[1]) == 2 {
                    gSpecialVar_Result.set(FALSE as u16);
                }
                task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
            }
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!(gPartyMenu.data[0])],
                ),
            );
            DisplayLearnMoveMessage(crate::global::Link::table(
                &crate::data::strings::gText_PkmnNeedsToReplaceMove,
            ));
            task_set_func(taskId, Some(Task_ReplaceMoveYesNo));
            break 'l1;
        }
    }
}
pub(crate) fn Task_TryLearningNextMoveAfterText(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        Task_TryLearningNextMove(taskId);
    }
}
pub fn ItemUseCB_RareCandy(taskId: u8, task: Option<fn(u8)>) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i68 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i68])
    };
    let ptr: &crate::global::Global<PartyMenuInternal> = sPartyMenuInternal.r();
    let arrayPtr: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(&ptr.data[0]));
    let itemPtr: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_ItemId);
    let mut cannotUseEffect: u8 = 0;
    if GetMonData2(mon, MON_DATA_LEVEL) != MAX_LEVEL {
        BufferMonStatsToTaskData(mon, arrayPtr);
        cannotUseEffect =
            ExecuteTableBasedItemEffect_(crate::gl!(gPartyMenu.slotId) as u8, *itemPtr, 0);
        BufferMonStatsToTaskData(mon, crate::global::Loan::to(crate::gl!(&ptr.data[6])));
    } else {
        cannotUseEffect = TRUE;
    }
    PlaySE(SE_SELECT);
    if cannotUseEffect != 0 {
        gPartyMenuUseExitCallback.set(FALSE);
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
            TRUE,
        );
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, task);
    } else {
        gPartyMenuUseExitCallback.set(TRUE);
        PlayFanfareByFanfareNum(FANFARE_LEVEL_UP);
        UpdateMonDisplayInfoAfterRareCandy(crate::gl!(gPartyMenu.slotId) as u8, mon);
        RemoveBagItem(gSpecialVar_ItemId.get(), 1);
        GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            GetMonData2(mon, MON_DATA_LEVEL) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PkmnElevatedToLvVar2),
        );
        DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, Some(Task_DisplayLevelUpStatsPg1));
    }
}
fn UpdateMonDisplayInfoAfterRareCandy(slot: u8, mon: &crate::global::Global<Pokemon>) {
    SetPartyMonAilmentGfx(mon, sPartyMenuBoxes.link().at(slot).r());
    if crate::gl!(gSprites[(*sPartyMenuBoxes.link().at(slot)).statusSpriteId].invisible()) != 0 {
        DisplayPartyPokemonLevelCheck(mon, sPartyMenuBoxes.link().at(slot).r(), 1);
    }
    DisplayPartyPokemonHPCheck(mon, sPartyMenuBoxes.link().at(slot).r(), 1);
    DisplayPartyPokemonMaxHPCheck(mon, sPartyMenuBoxes.link().at(slot).r(), 1);
    DisplayPartyPokemonHPBarCheck(mon, sPartyMenuBoxes.link().at(slot).r());
    UpdatePartyMonHPBar((*sPartyMenuBoxes.link().at(slot)).monSpriteId, mon);
    AnimatePartySlot(slot, 1);
    ScheduleBgCopyTilemapToVram(0);
}
pub(crate) fn Task_DisplayLevelUpStatsPg1(taskId: u8) {
    if WaitFanfare(FALSE) != 0
        && IsPartyMenuTextPrinterActive() != 1
        && (crate::gl!(gMain.newKeys) as i32 & 0x0001 != 0
            || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0)
    {
        PlaySE(SE_SELECT);
        DisplayLevelUpStatsPg1(taskId);
        task_set_func(taskId, Some(Task_DisplayLevelUpStatsPg2));
    }
}
pub(crate) fn Task_DisplayLevelUpStatsPg2(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        PlaySE(SE_SELECT);
        DisplayLevelUpStatsPg2(taskId);
        task_set_func(taskId, Some(Task_TryLearnNewMoves));
    }
}
fn DisplayLevelUpStatsPg1(taskId: u8) {
    let arrayPtr: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).data[0]));
    *arrayPtr.at(12) = CreateLevelUpStatsWindow() as i16;
    DrawLevelUpWindowPg1(
        *arrayPtr.at(12) as u16,
        arrayPtr.cast(),
        arrayPtr.at(6).cast(),
        TEXT_COLOR_WHITE,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_LIGHT_GRAY,
    );
    CopyWindowToVram(*arrayPtr.at(12) as u8, COPYWIN_GFX);
    ScheduleBgCopyTilemapToVram(2);
}
fn DisplayLevelUpStatsPg2(taskId: u8) {
    let arrayPtr: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&(sPartyMenuInternal.r()).data[0]));
    DrawLevelUpWindowPg2(
        *arrayPtr.at(12) as u16,
        arrayPtr.at(6).cast(),
        TEXT_COLOR_WHITE,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_LIGHT_GRAY,
    );
    CopyWindowToVram(*arrayPtr.at(12) as u8, COPYWIN_GFX);
    ScheduleBgCopyTilemapToVram(2);
}
pub(crate) fn Task_TryLearnNewMoves(taskId: u8) {
    let mut learnMove: u16 = 0;
    if WaitFanfare(FALSE) != 0
        && (crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0)
    {
        RemoveLevelUpStatsWindow();
        learnMove = MonTryLearningNewMove(
            {
                let gl_i69 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i69])
            },
            TRUE,
        );
        crate::gl!(gPartyMenu.data[1] = 1);
        match learnMove {
            0 => {
                PartyMenuTryEvolution(taskId);
            }
            MON_HAS_MAX_MOVES => {
                DisplayMonNeedsToReplaceMove(taskId);
            }
            MON_ALREADY_KNOWS_MOVE => {
                task_set_func(taskId, Some(Task_TryLearningNextMove));
            }
            _ => {
                DisplayMonLearnedMove(taskId, learnMove);
            }
        }
    }
}
pub(crate) fn Task_TryLearningNextMove(taskId: u8) {
    let result: u16 = MonTryLearningNewMove(
        {
            let gl_i70 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i70])
        },
        FALSE,
    );
    match result {
        0 => {
            PartyMenuTryEvolution(taskId);
        }
        MON_HAS_MAX_MOVES => {
            DisplayMonNeedsToReplaceMove(taskId);
        }
        MON_ALREADY_KNOWS_MOVE => {}
        _ => {
            DisplayMonLearnedMove(taskId, result);
        }
    }
}
fn PartyMenuTryEvolution(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i71 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i71])
    };
    let targetSpecies: u16 = GetEvolutionTargetSpecies(mon, EVO_MODE_NORMAL, ITEM_NONE);
    if targetSpecies != SPECIES_NONE {
        FreePartyPointers();
        crate::gl!(gCB2_AfterEvolution = crate::gl!(gPartyMenu.exitCallback));
        BeginEvolutionScene(
            mon,
            targetSpecies,
            TRUE,
            crate::gl!(gPartyMenu.slotId) as u8,
        );
        DestroyTask(taskId);
    } else {
        task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
    }
}
fn DisplayMonNeedsToReplaceMove(taskId: u8) {
    GetMonNickname(
        {
            let gl_i72 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i72])
        },
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[gMoveToLearn.get()],
        ),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnNeedsToReplaceMove),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    ScheduleBgCopyTilemapToVram(2);
    crate::gl!(gPartyMenu.data[0] = gMoveToLearn.get() as i16);
    task_set_func(taskId, Some(Task_ReplaceMoveYesNo));
}
fn DisplayMonLearnedMove(taskId: u8, r#move: u16) {
    GetMonNickname(
        {
            let gl_i73 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i73])
        },
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[r#move],
        ),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnLearnedMove3),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), TRUE);
    ScheduleBgCopyTilemapToVram(2);
    crate::gl!(gPartyMenu.data[0] = r#move as i16);
    task_set_func(taskId, Some(Task_DoLearnedMoveFanfareAfterText));
}
fn BufferMonStatsToTaskData(
    mon: &crate::global::Global<Pokemon>,
    mut data: crate::global::Loan<'_, i16>,
) {
    *data = GetMonData2(mon, MON_DATA_MAX_HP) as i16;
    *data.at(1) = GetMonData2(mon, MON_DATA_ATK) as i16;
    *data.at(2) = GetMonData2(mon, MON_DATA_DEF) as i16;
    *data.at(4) = GetMonData2(mon, MON_DATA_SPATK) as i16;
    *data.at(5) = GetMonData2(mon, MON_DATA_SPDEF) as i16;
    *data.at(3) = GetMonData2(mon, MON_DATA_SPEED) as i16;
}
pub fn ItemUseCB_SacredAsh(taskId: u8, task: Option<fn(u8)>) {
    crate::gl!((sPartyMenuInternal.r()).data[tUsedOnSlot] = FALSE as i16);
    crate::gl!((sPartyMenuInternal.r()).data[tHadEffect] = FALSE as i16);
    crate::gl!((sPartyMenuInternal.r()).data[tLastSlotUsed] = crate::gl!(gPartyMenu.slotId) as i16);
    UseSacredAsh(taskId);
}
fn UseSacredAsh(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i74 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i74])
    };
    if GetMonData2(mon, MON_DATA_SPECIES) == SPECIES_NONE as u32 {
        task_set_func(taskId, Some(Task_SacredAshLoop));
        return;
    }
    let hp: u16 = GetMonData2(mon, MON_DATA_HP) as u16;
    if ExecuteTableBasedItemEffect_(
        crate::gl!(gPartyMenu.slotId) as u8,
        gSpecialVar_ItemId.get(),
        0,
    ) != 0
    {
        task_set_func(taskId, Some(Task_SacredAshLoop));
        return;
    }
    PlaySE(SE_USE_ITEM);
    SetPartyMonAilmentGfx(
        mon,
        sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
    );
    if crate::gl!(
        gSprites[(*sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId))).statusSpriteId]
            .invisible()
    ) != 0
    {
        DisplayPartyPokemonLevelCheck(
            mon,
            sPartyMenuBoxes.link().at(crate::gl!(gPartyMenu.slotId)).r(),
            1,
        );
    }
    AnimatePartySlot(
        crate::gl!((sPartyMenuInternal.r()).data[tLastSlotUsed]) as u8,
        0,
    );
    AnimatePartySlot(crate::gl!(gPartyMenu.slotId) as u8, 1);
    PartyMenuModifyHP(
        taskId,
        crate::gl!(gPartyMenu.slotId) as u8,
        1,
        GetMonData2(mon, MON_DATA_HP) as i16 - hp as i16,
        Some(Task_SacredAshDisplayHPRestored),
    );
    ResetHPTaskData(taskId, 0, hp as u32);
    crate::gl!((sPartyMenuInternal.r()).data[tUsedOnSlot] = TRUE as i16);
    crate::gl!((sPartyMenuInternal.r()).data[tHadEffect] = TRUE as i16);
}
pub(crate) fn Task_SacredAshLoop(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        if crate::gl!((sPartyMenuInternal.r()).data[tUsedOnSlot]) == TRUE as i16 {
            crate::gl!((sPartyMenuInternal.r()).data[tUsedOnSlot] = FALSE as i16);
            crate::gl!(
                (sPartyMenuInternal.r()).data[tLastSlotUsed] = crate::gl!(gPartyMenu.slotId) as i16
            );
        }
        if ({
            crate::gl!(gPartyMenu.slotId += 1);
            crate::gl!(gPartyMenu.slotId)
        }) == PARTY_SIZE as i8
        {
            if crate::gl!((sPartyMenuInternal.r()).data[tHadEffect]) == FALSE as i16 {
                gPartyMenuUseExitCallback.set(FALSE);
                DisplayPartyMenuMessage(
                    crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
                    TRUE,
                );
                ScheduleBgCopyTilemapToVram(2);
            } else {
                gPartyMenuUseExitCallback.set(TRUE);
                RemoveBagItem(gSpecialVar_ItemId.get(), 1);
            }
            task_set_func(taskId, Some(Task_ClosePartyMenuAfterText));
            crate::gl!(gPartyMenu.slotId = 0);
        } else {
            UseSacredAsh(taskId);
        }
    }
}
pub(crate) fn Task_SacredAshDisplayHPRestored(taskId: u8) {
    GetMonNickname(
        {
            let gl_i75 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i75])
        },
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_PkmnHPRestoredByVar2),
    );
    DisplayPartyMenuMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), FALSE);
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_SacredAshLoop));
}
pub fn ItemUseCB_EvolutionStone(taskId: u8, task: Option<fn(u8)>) {
    PlaySE(SE_SELECT);
    crate::gl!(gCB2_AfterEvolution = crate::gl!(gPartyMenu.exitCallback));
    if ExecuteTableBasedItemEffect_(
        crate::gl!(gPartyMenu.slotId) as u8,
        gSpecialVar_ItemId.get(),
        0,
    ) != 0
    {
        gPartyMenuUseExitCallback.set(FALSE);
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
            TRUE,
        );
        ScheduleBgCopyTilemapToVram(2);
        task_set_func(taskId, task);
    } else {
        RemoveBagItem(gSpecialVar_ItemId.get(), 1);
        FreePartyPointers();
    }
}
pub fn GetItemEffectType(item: u16) -> u8 {
    let mut itemEffect: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if !(item >= ITEM_POTION as u16 && item <= ITEM_UNUSED_BERRY_3) {
        return ITEM_EFFECT_NONE;
    }
    if item == ITEM_ENIGMA_BERRY {
        itemEffect = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).enigmaBerry.itemEffect[0]
        ));
    } else {
        itemEffect = crate::pokemon::gItemEffectTable[item as i32 - ITEM_POTION];
    }
    if *itemEffect as i32 & 63 != 0
        || *itemEffect.at(1) != 0
        || *itemEffect.at(2) != 0
        || *itemEffect.at(3) as i32 & ITEM3_GUARD_SPEC != 0
    {
        return ITEM_EFFECT_X_ITEM;
    } else if *itemEffect as i32 & ITEM0_SACRED_ASH != 0 {
        return ITEM_EFFECT_SACRED_ASH;
    } else if *itemEffect.at(3) as i32 & ITEM3_LEVEL_UP != 0 {
        return ITEM_EFFECT_RAISE_LEVEL;
    }
    let statusCure: u32 = *itemEffect.at(3) as u32 & ITEM3_STATUS_ALL as u32;
    if statusCure != 0 || *itemEffect >> 7 != 0 {
        if statusCure == ITEM3_SLEEP as u32 {
            return ITEM_EFFECT_CURE_SLEEP;
        } else if statusCure == ITEM3_POISON as u32 {
            return ITEM_EFFECT_CURE_POISON;
        } else if statusCure == ITEM3_BURN as u32 {
            return ITEM_EFFECT_CURE_BURN;
        } else if statusCure == ITEM3_FREEZE as u32 {
            return ITEM_EFFECT_CURE_FREEZE;
        } else if statusCure == ITEM3_PARALYSIS as u32 {
            return ITEM_EFFECT_CURE_PARALYSIS;
        } else if statusCure == ITEM3_CONFUSION as u32 {
            return ITEM_EFFECT_CURE_CONFUSION;
        } else if *itemEffect >> 7 != 0 && statusCure == 0 {
            return ITEM_EFFECT_CURE_INFATUATION;
        } else {
            return ITEM_EFFECT_CURE_ALL_STATUS;
        }
    }
    if *itemEffect.at(4) as i32 & 68 != 0 {
        return ITEM_EFFECT_HEAL_HP;
    } else if *itemEffect.at(4) as i32 & ITEM4_EV_ATK != 0 {
        return ITEM_EFFECT_ATK_EV;
    } else if *itemEffect.at(4) as i32 & ITEM4_EV_HP != 0 {
        return ITEM_EFFECT_HP_EV;
    } else if *itemEffect.at(5) as i32 & ITEM5_EV_SPATK != 0 {
        return ITEM_EFFECT_SPATK_EV;
    } else if *itemEffect.at(5) as i32 & ITEM5_EV_SPDEF != 0 {
        return ITEM_EFFECT_SPDEF_EV;
    } else if *itemEffect.at(5) as i32 & ITEM5_EV_SPEED != 0 {
        return ITEM_EFFECT_SPEED_EV;
    } else if *itemEffect.at(5) as i32 & ITEM5_EV_DEF != 0 {
        return ITEM_EFFECT_DEF_EV;
    } else if *itemEffect.at(4) as i32 & ITEM4_EVO_STONE != 0 {
        return ITEM_EFFECT_EVO_STONE;
    } else if *itemEffect.at(4) as i32 & ITEM4_PP_UP != 0 {
        return ITEM_EFFECT_PP_UP;
    } else if *itemEffect.at(5) as i32 & ITEM5_PP_MAX != 0 {
        return ITEM_EFFECT_PP_MAX;
    } else if *itemEffect.at(4) as i32 & 24 != 0 {
        return ITEM_EFFECT_HEAL_PP;
    } else {
        return ITEM_EFFECT_NONE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TryTutorSelectedMon(taskId: u8) {
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    let mut r#move: crate::global::Link<i16> = crate::global::Link::NULL;
    if crate::gl!(gPaletteFade.active()) == 0 {
        mon = {
            let gl_i76 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i76])
        };
        r#move = crate::global::Loan::to(crate::gl!(&gPartyMenu.data[0]));
        GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
        crate::gl!(gPartyMenu.data[0] = GetTutorMove(gSpecialVar_0x8005.get() as u8) as i16);
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[crate::gl!(gPartyMenu.data[0])],
            ),
        );
        *r#move.at(1) = 2;
        match CanMonLearnTMTutor(mon, 0, gSpecialVar_0x8005.get() as u8) {
            CANNOT_LEARN_MOVE => {
                DisplayLearnMoveMessageAndClose(
                    taskId,
                    crate::global::Link::table(&crate::data::strings::gText_PkmnCantLearnMove),
                );
                return;
            }
            ALREADY_KNOWS_MOVE => {
                DisplayLearnMoveMessageAndClose(
                    taskId,
                    crate::global::Link::table(&crate::data::strings::gText_PkmnAlreadyKnows),
                );
                return;
            }
            _ => {
                if GiveMoveToMon(mon, crate::gl!(gPartyMenu.data[0]) as u16) != MON_HAS_MAX_MOVES {
                    Task_LearnedMove(taskId);
                    return;
                }
            }
        }
        DisplayLearnMoveMessage(crate::global::Link::table(
            &crate::data::strings::gText_PkmnNeedsToReplaceMove,
        ));
        task_set_func(taskId, Some(Task_ReplaceMoveYesNo));
    }
}
pub fn CB2_PartyMenuFromStartMenu() {
    InitPartyMenu(
        0,
        0,
        0,
        0,
        0,
        Some(Task_HandleChooseMonInput),
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
pub fn CB2_ChooseMonToGiveItem() {
    let callback: Option<fn()> = if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        Some(CB2_ReturnToBagMenu)
    } else {
        Some(CB2_ReturnToPyramidBagMenu)
    };
    InitPartyMenu(
        0,
        0,
        PARTY_ACTION_GIVE_ITEM,
        0,
        PARTY_MSG_GIVE_TO_WHICH_MON,
        Some(Task_HandleChooseMonInput),
        callback,
    );
    crate::gl!(gPartyMenu.bagItem = gSpecialVar_ItemId.get());
}
fn TryGiveItemOrMailToSelectedMon(taskId: u8) {
    sPartyMenuItemId.set(GetMonData2(
        {
            let gl_i77 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i77])
        },
        MON_DATA_HELD_ITEM,
    ) as u16);
    if sPartyMenuItemId.get() == ITEM_NONE {
        GiveItemOrMailToSelectedMon(taskId);
    } else if ItemIsMail(sPartyMenuItemId.get()) != 0 {
        DisplayItemMustBeRemovedFirstMessage(taskId);
    } else {
        DisplayAlreadyHoldingItemSwitchMessage(
            {
                let gl_i78 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i78])
            },
            sPartyMenuItemId.get(),
            TRUE,
        );
        task_set_func(taskId, Some(Task_SwitchItemsFromBagYesNo));
    }
}
fn GiveItemOrMailToSelectedMon(taskId: u8) {
    if ItemIsMail(crate::gl!(gPartyMenu.bagItem)) != 0 {
        RemoveItemToGiveFromBag(crate::gl!(gPartyMenu.bagItem));
        crate::gl!((sPartyMenuInternal.r()).exitCallback = Some(CB2_WriteMailToGiveMonFromBag));
        Task_ClosePartyMenu(taskId);
    } else {
        GiveItemToSelectedMon(taskId);
    }
}
fn GiveItemToSelectedMon(taskId: u8) {
    let mut item: u16 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        item = crate::gl!(gPartyMenu.bagItem);
        DisplayGaveHeldItemMessage(
            {
                let gl_i79 = crate::gl!(gPartyMenu.slotId);
                crate::gl!(&gPlayerParty[gl_i79])
            },
            item,
            FALSE,
            1,
        );
        GiveItemToMon(
            {
                let gl_i80 = crate::gl!(gPartyMenu.slotId);
                crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i80]))
            },
            item,
        );
        RemoveItemToGiveFromBag(item);
        task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
    }
}
pub(crate) fn Task_UpdateHeldItemSpriteAndClosePartyMenu(taskId: u8) {
    let slot: i8 = crate::gl!(gPartyMenu.slotId);
    if IsPartyMenuTextPrinterActive() != TRUE {
        UpdatePartyMonHeldItemSprite(
            crate::gl!(&gPlayerParty[slot]),
            sPartyMenuBoxes.link().at(slot).r(),
        );
        Task_ClosePartyMenu(taskId);
    }
}
pub(crate) fn CB2_WriteMailToGiveMonFromBag() {
    GiveItemToMon(
        {
            let gl_i81 = crate::gl!(gPartyMenu.slotId);
            crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i81]))
        },
        crate::gl!(gPartyMenu.bagItem),
    );
    let mail: u8 = GetMonData2(
        {
            let gl_i82 = crate::gl!(gPartyMenu.slotId);
            crate::gl!(&gPlayerParty[gl_i82])
        },
        MON_DATA_MAIL,
    ) as u8;
    DoEasyChatScreen(
        EASY_CHAT_TYPE_MAIL,
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).mail[mail].words[0]
        )),
        Some(CB2_ReturnToPartyOrBagMenuFromWritingMail),
        EASY_CHAT_PERSON_DISPLAY_NONE,
    );
}
pub(crate) fn CB2_ReturnToPartyOrBagMenuFromWritingMail() {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i83 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i83])
    };
    let item: u16 = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16;
    if gSpecialVar_Result.get() == FALSE as u16 {
        TakeMailFromMon(mon);
        SetMonData(
            mon,
            MON_DATA_HELD_ITEM,
            crate::global::Rom::of(&sPartyMenuItemId).link().cast(),
        );
        RemoveBagItem(sPartyMenuItemId.get(), 1);
        ReturnGiveItemToBagOrPC(item);
        SetMainCallback2(crate::gl!(gPartyMenu.exitCallback));
    } else {
        InitPartyMenu(
            crate::gl!(gPartyMenu.menuType()),
            KEEP_PARTY_LAYOUT,
            crate::gl!(gPartyMenu.action),
            TRUE,
            PARTY_MSG_NONE,
            Some(Task_DisplayGaveMailFromBagMessage),
            crate::gl!(gPartyMenu.exitCallback),
        );
    }
}
pub(crate) fn Task_DisplayGaveMailFromBagMessage(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if sPartyMenuItemId.get() != ITEM_NONE {
            DisplaySwitchedHeldItemMessage(
                crate::gl!(gPartyMenu.bagItem),
                sPartyMenuItemId.get(),
                FALSE,
            );
        } else {
            DisplayGaveHeldItemMessage(
                {
                    let gl_i84 = crate::gl!(gPartyMenu.slotId);
                    crate::gl!(&gPlayerParty[gl_i84])
                },
                crate::gl!(gPartyMenu.bagItem),
                FALSE,
                1,
            );
        }
        task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
    }
}
pub(crate) fn Task_SwitchItemsFromBagYesNo(taskId: u8) {
    if IsPartyMenuTextPrinterActive() != TRUE {
        PartyMenuDisplayYesNoMenu();
        task_set_func(taskId, Some(Task_HandleSwitchItemsFromBagYesNoInput));
    }
}
pub(crate) fn Task_HandleSwitchItemsFromBagYesNoInput(taskId: u8) {
    let mut item: u16 = 0;
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let mut fall = false;
        if sw1 == 0 {
            item = crate::gl!(gPartyMenu.bagItem);
            RemoveItemToGiveFromBag(item);
            if AddBagItem(sPartyMenuItemId.get(), 1) == FALSE {
                ReturnGiveItemToBagOrPC(item);
                BufferBagFullCantTakeItemMessage(sPartyMenuItemId.get());
                DisplayPartyMenuMessage(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    FALSE,
                );
                task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
            } else if ItemIsMail(item) != 0 {
                crate::gl!(
                    (sPartyMenuInternal.r()).exitCallback = Some(CB2_WriteMailToGiveMonFromBag)
                );
                Task_ClosePartyMenu(taskId);
            } else {
                GiveItemToMon(
                    {
                        let gl_i85 = crate::gl!(gPartyMenu.slotId);
                        crate::global::Loan::to(crate::gl!(&gPlayerParty[gl_i85]))
                    },
                    item,
                );
                DisplaySwitchedHeldItemMessage(item, sPartyMenuItemId.get(), TRUE);
                task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
            }
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
            break 'l1;
        }
    }
}
fn DisplayItemMustBeRemovedFirstMessage(taskId: u8) {
    DisplayPartyMenuMessage(
        crate::global::Link::table(&crate::data::strings::gText_RemoveMailBeforeItem),
        TRUE,
    );
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
}
fn RemoveItemToGiveFromBag(item: u16) {
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_GIVE_PC_ITEM {
        RemovePCItem(item as u8, 1);
    } else {
        RemoveBagItem(item, 1);
    }
}
fn ReturnGiveItemToBagOrPC(item: u16) -> u8 {
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_GIVE_ITEM {
        return AddBagItem(item, 1);
    } else {
        return AddPCItem(item, 1);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ChooseMonToGiveMailFromMailbox() {
    InitPartyMenu(
        0,
        0,
        PARTY_ACTION_GIVE_MAILBOX_MAIL,
        0,
        PARTY_MSG_GIVE_TO_WHICH_MON,
        Some(Task_HandleChooseMonInput),
        Some(Mailbox_ReturnToMailListAfterDeposit),
    );
}
fn TryGiveMailToSelectedMon(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i86 = crate::gl!(gPartyMenu.slotId);
        crate::gl!(&gPlayerParty[gl_i86])
    };
    let mut mail: &crate::global::Global<Mail> = crate::global::nothing();
    gPartyMenuUseExitCallback.set(FALSE);
    mail = crate::gl!(
        &(crate::save_blocks::save1()).mail[crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as i32
            + PARTY_SIZE
            + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32]
    );
    if GetMonData2(mon, MON_DATA_HELD_ITEM) != ITEM_NONE as u32 {
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_PkmnHoldingItemCantHoldMail),
            TRUE,
        );
    } else {
        GiveMailToMon(mon, mail);
        ClearMail(crate::global::Loan::to(mail));
        DisplayPartyMenuMessage(
            crate::global::Link::table(&crate::data::strings::gText_MailTransferredFromMailbox),
            TRUE,
        );
    }
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_UpdateHeldItemSpriteAndClosePartyMenu));
}
#[unsafe(no_mangle)]
pub fn InitChooseHalfPartyForBattle(unused: u8) {
    ClearSelectedPartyOrder();
    InitPartyMenu(
        PARTY_MENU_TYPE_CHOOSE_HALF,
        0,
        0,
        0,
        0,
        Some(Task_HandleChooseMonInput),
        crate::gl!(gMain.savedCallback),
    );
    crate::gl!(gPartyMenu.task = Some(Task_ValidateChosenHalfParty));
}
pub fn ClearSelectedPartyOrder() {
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&gSelectedOrderFromParty[0])).cast::<u8>(),
        0,
        4,
    );
}
fn GetPartySlotEntryStatus(slot: i8) -> u8 {
    if GetBattleEntryEligibility(crate::gl!(&gPlayerParty[slot])) == FALSE {
        return 2;
    }
    if HasPartySlotAlreadyBeenSelected(slot as u8 + 1) == 1 {
        return 1;
    }
    0
}
fn GetBattleEntryEligibility(mon: &crate::global::Global<Pokemon>) -> u8 {
    let mut i: u16 = 0;
    let mut species: u16 = 0;
    if GetMonData2(mon, MON_DATA_IS_EGG) != 0
        || GetMonData2(mon, MON_DATA_LEVEL) > GetBattleEntryLevelCap() as u32
        || crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
            && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 25
            && GetMonData2(mon, MON_DATA_HELD_ITEM) != ITEM_NONE as u32
    {
        return FALSE;
    }
    match VarGet(VAR_FRONTIER_FACILITY) {
        FACILITY_MULTI_OR_EREADER => {
            if GetMonData2(mon, MON_DATA_HP) != 0 {
                return TRUE;
            }
            return FALSE;
        }
        FACILITY_UNION_ROOM => {
            return TRUE;
        }
        _ => {
            species = GetMonData2(mon, MON_DATA_SPECIES) as u16;
            while (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::frontier_util::gFrontierBannedSpecies,
            ))[i]
                != 0xFFFF
            {
                if (*crate::c::view::<CArray<u16, 0>, _>(
                    &crate::data::frontier_util::gFrontierBannedSpecies,
                ))[i]
                    == species
                {
                    return FALSE;
                }
                i += 1;
            }
            return TRUE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CheckBattleEntriesAndGetMessage() -> u8 {
    let party: crate::global::Loan<'_, Pokemon> =
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0]));
    let minBattlers: u8 = GetMinBattleEntries();
    let order: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gSelectedOrderFromParty[0]));
    if *order.at(minBattlers as i32 - 1) == 0 {
        if minBattlers == 1 {
            return PARTY_MSG_NO_MON_FOR_BATTLE;
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            minBattlers as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            1,
        );
        return PARTY_MSG_X_MONS_ARE_NEEDED;
    }
    let facility: u8 = VarGet(VAR_FRONTIER_FACILITY) as u8;
    if facility == FACILITY_UNION_ROOM as u8 || facility == FACILITY_MULTI_OR_EREADER as u8 {
        return 0xFF;
    }
    let maxBattlers: u8 = GetMaxBattleEntries();
    let mut i: u8 = 0;
    while (i as i32) < maxBattlers as i32 - 1 {
        let species: u16 =
            GetMonData2((party.at(*order.at(i) as i32 - 1)).r(), MON_DATA_SPECIES) as u16;
        let item: u16 =
            GetMonData2((party.at(*order.at(i) as i32 - 1)).r(), MON_DATA_HELD_ITEM) as u16;
        for j in (i + 1)..maxBattlers {
            if species as u32
                == GetMonData2((party.at(*order.at(j) as i32 - 1)).r(), MON_DATA_SPECIES)
            {
                return PARTY_MSG_MONS_CANT_BE_SAME;
            }
            if item != ITEM_NONE
                && item as u32
                    == GetMonData2((party.at(*order.at(j) as i32 - 1)).r(), MON_DATA_HELD_ITEM)
            {
                return PARTY_MSG_NO_SAME_HOLD_ITEMS;
            }
        }
        i += 1;
    }
    0xFF
}
fn HasPartySlotAlreadyBeenSelected(slot: u8) -> u8 {
    for i in 0..4u8 {
        if crate::gl!(gSelectedOrderFromParty[i]) == slot {
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn Task_ValidateChosenHalfParty(taskId: u8) {
    let msgId: u8 = CheckBattleEntriesAndGetMessage();
    if msgId != 0xFF {
        PlaySE(SE_FAILURE);
        DisplayPartyMenuStdMessage(msgId as u32);
        task_set_func(taskId, Some(Task_ContinueChoosingHalfParty));
    } else {
        PlaySE(SE_SELECT);
        Task_ClosePartyMenu(taskId);
    }
}
pub(crate) fn Task_ContinueChoosingHalfParty(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        PlaySE(SE_SELECT);
        DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON);
        task_set_func(taskId, Some(Task_HandleChooseMonInput));
    }
}
fn GetMaxBattleEntries() -> u8 {
    match VarGet(VAR_FRONTIER_FACILITY) {
        FACILITY_MULTI_OR_EREADER => {
            return MULTI_PARTY_SIZE as u8;
        }
        FACILITY_UNION_ROOM => {
            return UNION_ROOM_PARTY_SIZE;
        }
        _ => {
            return gSpecialVar_0x8005.get() as u8;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetMinBattleEntries() -> u8 {
    match VarGet(VAR_FRONTIER_FACILITY) {
        FACILITY_MULTI_OR_EREADER => {
            return 1;
        }
        FACILITY_UNION_ROOM => {
            return UNION_ROOM_PARTY_SIZE;
        }
        _ => {
            return gSpecialVar_0x8005.get() as u8;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetBattleEntryLevelCap() -> u8 {
    match VarGet(VAR_FRONTIER_FACILITY) {
        FACILITY_MULTI_OR_EREADER => {
            return MAX_LEVEL as u8;
        }
        FACILITY_UNION_ROOM => {
            return UNION_ROOM_MAX_LEVEL;
        }
        _ => {
            if gSpecialVar_0x8004.get() == FRONTIER_LVL_50 as u16 {
                return FRONTIER_MAX_LEVEL_50;
            }
            return FRONTIER_MAX_LEVEL_OPEN;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetFacilityCancelString() -> crate::global::Link<u8> {
    let facilityNum: u8 = VarGet(VAR_FRONTIER_FACILITY) as u8;
    if !(facilityNum != FACILITY_UNION_ROOM as u8 && facilityNum != FACILITY_MULTI_OR_EREADER as u8)
    {
        return crate::global::Link::table(&crate::data::strings::gText_CancelBattle);
    } else if facilityNum == FRONTIER_FACILITY_DOME as u8 && gSpecialVar_0x8005.get() == 2 {
        return crate::global::Link::table(&crate::data::strings::gText_ReturnToWaitingRoom);
    } else {
        return crate::global::Link::table(&crate::data::strings::gText_CancelChallenge);
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn ChooseMonForTradingBoard(menuType: u8, callback: Option<fn()>) {
    InitPartyMenu(
        menuType,
        0,
        0,
        0,
        0,
        Some(Task_HandleChooseMonInput),
        callback,
    );
}
#[unsafe(no_mangle)]
pub fn ChooseMonForMoveTutor() {
    InitPartyMenu(
        0,
        0,
        PARTY_ACTION_MOVE_TUTOR,
        0,
        PARTY_MSG_TEACH_WHICH_MON,
        Some(Task_HandleChooseMonInput),
        Some(CB2_ReturnToFieldContinueScriptPlayMapMusic),
    );
}
#[unsafe(no_mangle)]
pub fn ChooseMonForWirelessMinigame() {
    InitPartyMenu(
        PARTY_MENU_TYPE_MINIGAME,
        0,
        PARTY_ACTION_MINIGAME,
        0,
        PARTY_MSG_CHOOSE_MON_OR_CANCEL as u8,
        Some(Task_HandleChooseMonInput),
        Some(CB2_ReturnToFieldContinueScriptPlayMapMusic),
    );
}
fn GetPartyLayoutFromBattleType() -> u8 {
    if IsDoubleBattle() == FALSE {
        return PARTY_LAYOUT_SINGLE;
    }
    if IsMultiBattle() == TRUE {
        return PARTY_LAYOUT_MULTI;
    }
    PARTY_LAYOUT_DOUBLE
}
pub fn OpenPartyMenuInBattle(partyAction: u8) {
    InitPartyMenu(
        PARTY_MENU_TYPE_IN_BATTLE,
        GetPartyLayoutFromBattleType(),
        partyAction,
        0,
        0,
        Some(Task_HandleChooseMonInput),
        Some(CB2_SetUpReshowBattleScreenAfterMenu),
    );
    ReshowBattleScreenDummy();
    UpdatePartyToBattleOrder();
}
pub fn ChooseMonForInBattleItem() {
    InitPartyMenu(
        PARTY_MENU_TYPE_IN_BATTLE,
        GetPartyLayoutFromBattleType(),
        PARTY_ACTION_USE_ITEM,
        FALSE,
        PARTY_MSG_USE_ON_WHICH_MON,
        Some(Task_HandleChooseMonInput),
        Some(CB2_ReturnToBagMenu),
    );
    ReshowBattleScreenDummy();
    UpdatePartyToBattleOrder();
}
fn GetPartyMenuActionsTypeInBattle(mon: &crate::global::Global<Pokemon>) -> u8 {
    if GetMonData2(crate::gl!(&gPlayerParty[1]), MON_DATA_SPECIES) != 0
        && GetMonData2(mon, MON_DATA_IS_EGG) == 0
    {
        if crate::gl!(gPartyMenu.action) == PARTY_ACTION_SEND_OUT {
            return ACTIONS_SEND_OUT;
        }
        if gBattleTypeFlags.get() & BATTLE_TYPE_ARENA == 0 {
            return ACTIONS_SHIFT;
        }
    }
    ACTIONS_SUMMARY_ONLY as u8
}
fn TrySwitchInPokemon() -> u8 {
    let slot: u8 = GetCursorSelectionMonId();
    if IsMultiBattle() == 1 && (slot == 1 || slot == 4 || slot == 5) {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            GetTrainerPartnerName(),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_CantSwitchWithAlly),
        );
        return FALSE;
    }
    if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_HP) == 0 {
        GetMonNickname(
            crate::gl!(&gPlayerParty[slot]),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PkmnHasNoEnergy),
        );
        return FALSE;
    }
    let mut i: u8 = 0;
    while i < gBattlersCount.get() {
        if GetBattlerSide(i) == B_SIDE_PLAYER
            && GetPartyIdFromBattleSlot(slot) as u16 == crate::gl!(gBattlerPartyIndexes[i])
        {
            GetMonNickname(
                crate::gl!(&gPlayerParty[slot]),
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_PkmnAlreadyInBattle),
            );
            return FALSE;
        }
        i += 1;
    }
    if GetMonData2(crate::gl!(&gPlayerParty[slot]), MON_DATA_IS_EGG) != 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_EggCantBattle),
        );
        return FALSE;
    }
    if GetPartyIdFromBattleSlot(slot) == crate::gl!((gBattleStruct.r()).prevSelectedPartySlot) {
        GetMonNickname(
            crate::gl!(&gPlayerParty[slot]),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PkmnAlreadySelected),
        );
        return FALSE;
    }
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_ABILITY_PREVENTS {
        SetMonPreventsSwitchingString();
        return FALSE;
    }
    if crate::gl!(gPartyMenu.action) == PARTY_ACTION_CANT_SWITCH {
        let currBattler: u8 = gBattlerInMenuId.get();
        GetMonNickname(
            crate::gl!(
                &gPlayerParty[GetPartyIdFromBattlePartyId(crate::gl!(
                    gBattlerPartyIndexes[currBattler]
                ) as u8)]
            ),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PkmnCantSwitchOut),
        );
        return FALSE;
    }
    gSelectedMonPartyId.set(GetPartyIdFromBattleSlot(slot));
    gPartyMenuUseExitCallback.set(TRUE);
    let newSlot: u8 = GetPartyIdFromBattlePartyId(
        ({
            let gl_i87 = gBattlerInMenuId.get();
            crate::gl!(gBattlerPartyIndexes[gl_i87])
        }) as u8,
    );
    SwitchPartyMonSlots(newSlot, slot);
    SwapPartyPokemon(
        crate::gl!(&gPlayerParty[newSlot]),
        crate::gl!(&gPlayerParty[slot]),
    );
    TRUE
}
pub fn BufferBattlePartyCurrentOrder() {
    BufferBattlePartyOrder(
        crate::global::Loan::to(crate::gl!(&gBattlePartyCurrentOrder[0])),
        GetPlayerFlankId(),
    );
}
fn BufferBattlePartyOrder(mut partyBattleOrder: crate::global::Loan<'_, u8>, flankId: u8) {
    let mut partyIds: CArray<u8, 6> = zeroed();
    let mut j: i32 = 0;
    if IsMultiBattle() == TRUE {
        if flankId != 0 {
            *partyBattleOrder = 48;
            *partyBattleOrder.at(1) = 69;
            *partyBattleOrder.at(2) = 18;
        } else {
            *partyBattleOrder = 3;
            *partyBattleOrder.at(1) = 18;
            *partyBattleOrder.at(2) = 69;
        }
        return;
    } else if IsDoubleBattle() == FALSE {
        j = 1;
        partyIds[0] = ({
            let gl_i88 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            crate::gl!(gBattlerPartyIndexes[gl_i88])
        }) as u8;
        for i in 0..PARTY_SIZE {
            if i != partyIds[0] as i32 {
                partyIds[j] = i as u8;
                j += 1;
            }
        }
    } else {
        j = 2;
        partyIds[0] = ({
            let gl_i89 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            crate::gl!(gBattlerPartyIndexes[gl_i89])
        }) as u8;
        partyIds[1] = ({
            let gl_i90 = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
            crate::gl!(gBattlerPartyIndexes[gl_i90])
        }) as u8;
        for i in 0..PARTY_SIZE {
            if i != partyIds[0] as i32 && i != partyIds[1] as i32 {
                partyIds[j] = i as u8;
                j += 1;
            }
        }
    }
    for i in 0..3i32 {
        *partyBattleOrder.at(i) = partyIds[i * 2] << 4 | partyIds[1 + i * 2];
    }
}
pub fn BufferBattlePartyCurrentOrderBySide(battler: u8, flankId: u8) {
    BufferBattlePartyOrderBySide(
        crate::global::Loan::to(crate::gl!(
            &(gBattleStruct.r()).battlerPartyOrders[battler][0]
        )),
        flankId,
        battler,
    );
}
fn BufferBattlePartyOrderBySide(
    mut partyBattleOrder: crate::global::Loan<'_, u8>,
    flankId: u8,
    battler: u8,
) {
    let mut partyIndexes: CArray<u8, 6> = zeroed();
    let mut j: i32 = 0;
    let mut leftBattler: u8 = 0;
    let mut rightBattler: u8 = 0;
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        leftBattler = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
        rightBattler = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
    } else {
        leftBattler = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
        rightBattler = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
    }
    if IsMultiBattle() == TRUE {
        if flankId != 0 {
            *partyBattleOrder = 48;
            *partyBattleOrder.at(1) = 69;
            *partyBattleOrder.at(2) = 18;
        } else {
            *partyBattleOrder = 3;
            *partyBattleOrder.at(1) = 18;
            *partyBattleOrder.at(2) = 69;
        }
        return;
    } else if IsDoubleBattle() == FALSE {
        j = 1;
        partyIndexes[0] = crate::gl!(gBattlerPartyIndexes[leftBattler]) as u8;
        for i in 0..PARTY_SIZE {
            if i != partyIndexes[0] as i32 {
                partyIndexes[j] = i as u8;
                j += 1;
            }
        }
    } else {
        j = 2;
        partyIndexes[0] = crate::gl!(gBattlerPartyIndexes[leftBattler]) as u8;
        partyIndexes[1] = crate::gl!(gBattlerPartyIndexes[rightBattler]) as u8;
        for i in 0..PARTY_SIZE {
            if i != partyIndexes[0] as i32 && i != partyIndexes[1] as i32 {
                partyIndexes[j] = i as u8;
                j += 1;
            }
        }
    }
    for i in 0..3i32 {
        *partyBattleOrder.at(i) = partyIndexes[i * 2] << 4 | partyIndexes[1 + i * 2];
    }
}
pub fn SwitchPartyOrderLinkMulti(battler: u8, slot: u8, slot2: u8) {
    let mut partyIds: CArray<u8, 6> = zeroed();
    let mut tempSlot: u8 = 0;
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut partyBattleOrder: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut partyIdBuffer: u8 = 0;
    if IsMultiBattle() != 0 {
        partyBattleOrder = crate::global::Loan::to(crate::gl!(
            &(gBattleStruct.r()).battlerPartyOrders[battler][0]
        ));
        for i in {
            j = 0;
            j
        }..3
        {
            partyIds[j] = *partyBattleOrder.at(i) >> 4;
            j += 1;
            partyIds[j] = *partyBattleOrder.at(i) & 0xF;
            j += 1;
        }
        partyIdBuffer = partyIds[slot2];
        i = 0;
        while i < PARTY_SIZE {
            if partyIds[i] == slot {
                tempSlot = partyIds[i];
                partyIds[i] = partyIdBuffer;
                break;
            }
            i += 1;
        }
        if i != PARTY_SIZE {
            partyIds[slot2] = tempSlot;
            *partyBattleOrder = partyIds[0] << 4 | partyIds[1];
            *partyBattleOrder.at(1) = partyIds[2] << 4 | partyIds[3];
            *partyBattleOrder.at(2) = partyIds[4] << 4 | partyIds[5];
        }
    }
}
fn GetPartyIdFromBattleSlot(mut slot: u8) -> u8 {
    let modResult: u8 = slot & 1;
    let mut retVal: u8 = 0;
    slot = (slot as i32 / 2) as u8;
    if modResult != 0 {
        retVal = crate::gl!(gBattlePartyCurrentOrder[slot]) & 0xF;
    } else {
        retVal = crate::gl!(gBattlePartyCurrentOrder[slot]) >> 4;
    }
    retVal
}
fn SetPartyIdAtBattleSlot(mut slot: u8, setVal: u8) {
    let modResult: u32 = slot as u32 & 1;
    slot = (slot as i32 / 2) as u8;
    if modResult != 0 {
        crate::gl!(
            gBattlePartyCurrentOrder[slot] =
                crate::gl!(gBattlePartyCurrentOrder[slot]) & 0xF0 | setVal
        );
    } else {
        crate::gl!(
            gBattlePartyCurrentOrder[slot] =
                crate::gl!(gBattlePartyCurrentOrder[slot]) & 0xF | setVal << 4
        );
    }
}
#[unsafe(no_mangle)]
pub fn SwitchPartyMonSlots(slot: u8, slot2: u8) {
    let partyId: u8 = GetPartyIdFromBattleSlot(slot);
    SetPartyIdAtBattleSlot(slot, GetPartyIdFromBattleSlot(slot2));
    SetPartyIdAtBattleSlot(slot2, partyId);
}
#[unsafe(no_mangle)]
pub fn GetPartyIdFromBattlePartyId(battlePartyId: u8) -> u8 {
    let mut i: u8 = 0;
    let mut j: u8 = {
        i = 0;
        i
    };
    while i < 3 {
        if crate::gl!(gBattlePartyCurrentOrder[i]) >> 4 != battlePartyId {
            j += 1;
            if crate::gl!(gBattlePartyCurrentOrder[i]) as i32 & 0xF == battlePartyId as i32 {
                return j;
            }
        } else {
            return j;
        }
        j += 1;
        i += 1;
    }
    0
}
fn UpdatePartyToBattleOrder() {
    let partyBuffer: crate::global::Loan<'_, Pokemon> = Alloc(600).cast();
    crate::c::copy(
        partyBuffer.cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast::<u8>(),
        600,
    );
    for i in 0..(PARTY_SIZE as u8) {
        memcpy(
            {
                crate::global::Loan::to({
                    let gl_i91 = GetPartyIdFromBattlePartyId(i);
                    crate::gl!(&gPlayerParty[gl_i91])
                })
                .cast::<u8>()
            },
            (partyBuffer.at(i)).cast(),
            100,
        );
    }
    Free(partyBuffer.cast());
}
fn UpdatePartyToFieldOrder() {
    let partyBuffer: crate::global::Loan<'_, Pokemon> = Alloc(600).cast();
    crate::c::copy(
        partyBuffer.cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast::<u8>(),
        600,
    );
    for i in 0..(PARTY_SIZE as u8) {
        memcpy(
            {
                crate::global::Loan::to({
                    let gl_i92 = GetPartyIdFromBattleSlot(i);
                    crate::gl!(&gPlayerParty[gl_i92])
                })
                .cast::<u8>()
            },
            (partyBuffer.at(i)).cast(),
            100,
        );
    }
    Free(partyBuffer.cast());
}
fn SwitchAliveMonIntoLeadSlot() {
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    let mut partyId: u8 = 0;
    for i in 1..(PARTY_SIZE as u8) {
        mon = {
            let gl_i93 = GetPartyIdFromBattleSlot(i);
            crate::gl!(&gPlayerParty[gl_i93])
        };
        if GetMonData2(mon, MON_DATA_SPECIES) != 0 && GetMonData2(mon, MON_DATA_HP) != 0 {
            partyId = GetPartyIdFromBattleSlot(0);
            SwitchPartyMonSlots(0, i);
            SwapPartyPokemon(crate::gl!(&gPlayerParty[partyId]), mon);
            break;
        }
    }
}
pub(crate) fn CB2_SetUpExitToBattleScreen() {
    SetMainCallback2(Some(CB2_SetUpReshowBattleScreenAfterMenu));
}
pub fn ShowPartyMenuToShowcaseMultiBattleParty() {
    InitPartyMenu(
        PARTY_MENU_TYPE_MULTI_SHOWCASE,
        PARTY_LAYOUT_MULTI_SHOWCASE,
        0,
        0,
        PARTY_MSG_NONE,
        Some(Task_InitMultiPartnerPartySlideIn),
        crate::gl!(gMain.savedCallback),
    );
}
pub(crate) fn Task_InitMultiPartnerPartySlideIn(taskId: u8) {
    task_set(taskId, tXPos, 256);
    SlideMultiPartyMenuBoxSpritesOneStep(taskId);
    ChangeBgX(2, 0x10000, BG_COORD_SET);
    task_set_func(taskId, Some(Task_MultiPartnerPartySlideIn));
}
pub(crate) fn Task_MultiPartnerPartySlideIn(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        *data -= 8;
        SlideMultiPartyMenuBoxSpritesOneStep(taskId);
        if *data == 0 {
            for i in (MULTI_PARTY_SIZE as u8)..(PARTY_SIZE as u8) {
                if {
                    let gl_i2 = i as i32 - MULTI_PARTY_SIZE;
                    crate::gl!(gMultiPartnerParty[gl_i2].species)
                } != SPECIES_NONE
                {
                    AnimateSelectedPartyIcon((*sPartyMenuBoxes.link().at(i)).monSpriteId, 0);
                }
            }
            PlaySE(SE_M_HARDEN);
            task_set_func(taskId, Some(Task_WaitAfterMultiPartnerPartySlideIn));
        }
    }
}
pub(crate) fn Task_WaitAfterMultiPartnerPartySlideIn(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if ({
        *data += 1;
        *data
    }) == 256
    {
        Task_ClosePartyMenu(taskId);
    }
}
fn MoveMultiPartyMenuBoxSprite(spriteId: u8, x: i16) {
    if x >= 0 {
        crate::gl!(gSprites[spriteId].x2 = x);
    }
}
fn SlideMultiPartyMenuBoxSpritesOneStep(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    for i in (MULTI_PARTY_SIZE as u8)..(PARTY_SIZE as u8) {
        if {
            let gl_i3 = i as i32 - MULTI_PARTY_SIZE;
            crate::gl!(gMultiPartnerParty[gl_i3].species)
        } != SPECIES_NONE
        {
            MoveMultiPartyMenuBoxSprite((*sPartyMenuBoxes.link().at(i)).monSpriteId, *data - 8);
            MoveMultiPartyMenuBoxSprite((*sPartyMenuBoxes.link().at(i)).itemSpriteId, *data - 8);
            MoveMultiPartyMenuBoxSprite(
                (*sPartyMenuBoxes.link().at(i)).pokeballSpriteId,
                *data - 8,
            );
            MoveMultiPartyMenuBoxSprite((*sPartyMenuBoxes.link().at(i)).statusSpriteId, *data - 8);
        }
    }
    ChangeBgX(2, 0x800, BG_COORD_ADD);
}
pub fn ChooseMonForDaycare() {
    InitPartyMenu(
        PARTY_MENU_TYPE_DAYCARE,
        0,
        0,
        0,
        PARTY_MSG_CHOOSE_MON_2 as u8,
        Some(Task_HandleChooseMonInput),
        Some(BufferMonSelection),
    );
}
fn ChoosePartyMonByMenuType(menuType: u8) {
    crate::gl!(gFieldCallback2 = Some(CB2_FadeFromPartyMenu));
    InitPartyMenu(
        menuType,
        0,
        PARTY_ACTION_CHOOSE_AND_CLOSE,
        0,
        0,
        Some(Task_HandleChooseMonInput),
        Some(CB2_ReturnToField),
    );
}
pub(crate) fn BufferMonSelection() {
    gSpecialVar_0x8004.set(GetCursorSelectionMonId() as u16);
    if gSpecialVar_0x8004.get() >= PARTY_SIZE as u16 {
        gSpecialVar_0x8004.set(PARTY_NOTHING_CHOSEN);
    }
    crate::gl!(gFieldCallback2 = Some(CB2_FadeFromPartyMenu));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub fn CB2_FadeFromPartyMenu() -> u8 {
    FadeInFromBlack();
    CreateTask(Some(Task_PartyMenuWaitForFade), 10);
    TRUE
}
pub(crate) fn Task_PartyMenuWaitForFade(taskId: u8) {
    if IsWeatherNotFadingIn() != 0 {
        DestroyTask(taskId);
        UnlockPlayerFieldControls();
        ScriptContext_Enable();
    }
}
pub fn ChooseContestMon() {
    LockPlayerFieldControls();
    FadeScreen(FADE_TO_BLACK, 0);
    CreateTask(Some(Task_ChooseContestMon), 10);
}
pub(crate) fn Task_ChooseContestMon(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        InitPartyMenu(
            PARTY_MENU_TYPE_CONTEST,
            0,
            PARTY_ACTION_CHOOSE_AND_CLOSE,
            0,
            0,
            Some(Task_HandleChooseMonInput),
            Some(CB2_ChooseContestMon),
        );
        DestroyTask(taskId);
    }
}
pub(crate) fn CB2_ChooseContestMon() {
    gContestMonPartyIndex.set(GetCursorSelectionMonId());
    if gContestMonPartyIndex.get() >= PARTY_SIZE as u8 {
        gContestMonPartyIndex.set(PARTY_NOTHING_CHOSEN as u8);
    }
    gSpecialVar_0x8004.set(gContestMonPartyIndex.get() as u16);
    crate::gl!(gFieldCallback2 = Some(CB2_FadeFromPartyMenu));
    SetMainCallback2(Some(CB2_ReturnToField));
}
#[unsafe(no_mangle)]
pub fn ChoosePartyMon() {
    LockPlayerFieldControls();
    FadeScreen(FADE_TO_BLACK, 0);
    CreateTask(Some(Task_ChoosePartyMon), 10);
}
pub(crate) fn Task_ChoosePartyMon(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        InitPartyMenu(
            PARTY_MENU_TYPE_CHOOSE_MON,
            0,
            PARTY_ACTION_CHOOSE_AND_CLOSE,
            0,
            0,
            Some(Task_HandleChooseMonInput),
            Some(BufferMonSelection),
        );
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn ChooseMonForMoveRelearner() {
    LockPlayerFieldControls();
    FadeScreen(FADE_TO_BLACK, 0);
    CreateTask(Some(Task_ChooseMonForMoveRelearner), 10);
}
pub(crate) fn Task_ChooseMonForMoveRelearner(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        InitPartyMenu(
            PARTY_MENU_TYPE_MOVE_RELEARNER,
            0,
            PARTY_ACTION_CHOOSE_AND_CLOSE,
            0,
            0,
            Some(Task_HandleChooseMonInput),
            Some(CB2_ChooseMonForMoveRelearner),
        );
        DestroyTask(taskId);
    }
}
pub(crate) fn CB2_ChooseMonForMoveRelearner() {
    gSpecialVar_0x8004.set(GetCursorSelectionMonId() as u16);
    if gSpecialVar_0x8004.get() >= PARTY_SIZE as u16 {
        gSpecialVar_0x8004.set(PARTY_NOTHING_CHOSEN);
    } else {
        gSpecialVar_0x8005.set(GetNumberOfRelearnableMoves({
            let gl_i94 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i94])
        }) as u16);
    }
    crate::gl!(gFieldCallback2 = Some(CB2_FadeFromPartyMenu));
    SetMainCallback2(Some(CB2_ReturnToField));
}
#[unsafe(no_mangle)]
pub fn DoBattlePyramidMonsHaveHeldItem() {
    gSpecialVar_Result.set(FALSE as u16);
    for i in 0..(FRONTIER_PARTY_SIZE as u8) {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HELD_ITEM) != ITEM_NONE as u32 {
            gSpecialVar_Result.set(TRUE as u16);
            break;
        }
    }
}
#[unsafe(no_mangle)]
pub fn BattlePyramidChooseMonHeldItems() {
    LockPlayerFieldControls();
    FadeScreen(FADE_TO_BLACK, 0);
    CreateTask(Some(Task_BattlePyramidChooseMonHeldItems), 10);
}
pub(crate) fn Task_BattlePyramidChooseMonHeldItems(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        InitPartyMenu(
            PARTY_MENU_TYPE_STORE_PYRAMID_HELD_ITEMS,
            0,
            0,
            0,
            0,
            Some(Task_HandleChooseMonInput),
            Some(BufferMonSelection),
        );
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn MoveDeleterChooseMoveToForget() {
    ShowPokemonSummaryScreen(
        SUMMARY_MODE_SELECT_MOVE,
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast(),
        gSpecialVar_0x8004.get() as u8,
        gPlayerPartyCount.get() - 1,
        Some(CB2_ReturnToField),
    );
    crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
}
#[unsafe(no_mangle)]
pub fn GetNumMovesSelectedMonHas() {
    gSpecialVar_Result.set(0);
    for i in 0..(MAX_MON_MOVES as u8) {
        if GetMonData2(
            {
                let gl_i95 = crate::ffi::gSpecialVar_0x8004.get();
                crate::gl!(&gPlayerParty[gl_i95])
            },
            MON_DATA_MOVE1 + i as i32,
        ) != MOVE_NONE as u32
        {
            gSpecialVar_Result.set(gSpecialVar_Result.get() + (1));
        }
    }
}
#[unsafe(no_mangle)]
pub fn BufferMoveDeleterNicknameAndMove() {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i96 = crate::ffi::gSpecialVar_0x8004.get();
        crate::gl!(&gPlayerParty[gl_i96])
    };
    let r#move: u16 = GetMonData2(mon, MON_DATA_MOVE1 + gSpecialVar_0x8005.get() as i32) as u16;
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[r#move],
        ),
    );
}
#[unsafe(no_mangle)]
pub fn MoveDeleterForgetMove() {
    SetMonMoveSlot(
        {
            let gl_i97 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i97])
        },
        MOVE_NONE,
        gSpecialVar_0x8005.get() as u8,
    );
    RemoveMonPPBonus(
        {
            let gl_i98 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i98])
        },
        gSpecialVar_0x8005.get() as u8,
    );
    for i in gSpecialVar_0x8005.get()..3 {
        ShiftMoveSlot(
            {
                let gl_i99 = crate::ffi::gSpecialVar_0x8004.get();
                crate::gl!(&gPlayerParty[gl_i99])
            },
            i as u8,
            i as u8 + 1,
        );
    }
}
fn ShiftMoveSlot(mon: &crate::global::Global<Pokemon>, slotTo: u8, slotFrom: u8) {
    let mut move1: u16 = GetMonData2(mon, MON_DATA_MOVE1 + slotTo as i32) as u16;
    let mut move0: u16 = GetMonData2(mon, MON_DATA_MOVE1 + slotFrom as i32) as u16;
    let mut pp1: u8 = GetMonData2(mon, MON_DATA_PP1 + slotTo as i32) as u8;
    let mut pp0: u8 = GetMonData2(mon, MON_DATA_PP1 + slotFrom as i32) as u8;
    let mut ppBonuses: u8 = GetMonData2(mon, MON_DATA_PP_BONUSES) as u8;
    let ppBonusMask1: u8 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gPPUpGetMask))[slotTo];
    let ppBonusMove1: u8 = shr_i32(ppBonuses as i32 & ppBonusMask1 as i32, slotTo as u32 * 2) as u8;
    let ppBonusMask2: u8 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gPPUpGetMask))[slotFrom];
    let ppBonusMove2: u8 =
        shr_i32(ppBonuses as i32 & ppBonusMask2 as i32, slotFrom as u32 * 2) as u8;
    ppBonuses &= !ppBonusMask1;
    ppBonuses &= !ppBonusMask2;
    ppBonuses |= shl_i32(ppBonusMove1 as i32, slotFrom as u32 * 2) as u8
        + shl_i32(ppBonusMove2 as i32, slotTo as u32 * 2) as u8;
    SetMonData(
        mon,
        MON_DATA_MOVE1 + slotTo as i32,
        crate::global::Loan::of(&mut move0).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_MOVE1 + slotFrom as i32,
        crate::global::Loan::of(&mut move1).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_PP1 + slotTo as i32,
        crate::global::Loan::of(&mut pp0).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_PP1 + slotFrom as i32,
        crate::global::Loan::of(&mut pp1).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_PP_BONUSES,
        crate::global::Loan::of(&mut ppBonuses).cast(),
    );
}
#[unsafe(no_mangle)]
pub fn IsSelectedMonEgg() {
    if GetMonData2(
        {
            let gl_i100 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i100])
        },
        MON_DATA_IS_EGG,
    ) != 0
    {
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn IsLastMonThatKnowsSurf() {
    let mut i: u32 = 0;
    gSpecialVar_Result.set(FALSE as u16);
    let r#move: u16 = GetMonData2(
        {
            let gl_i101 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i101])
        },
        MON_DATA_MOVE1 + gSpecialVar_0x8005.get() as i32,
    ) as u16;
    if r#move == MOVE_SURF {
        i = 0;
        while i < CalculatePlayerPartyCount() as u32 {
            if i != gSpecialVar_0x8004.get() as u32 {
                for j in 0..(MAX_MON_MOVES as u32) {
                    if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_MOVE1 + j as i32)
                        == MOVE_SURF as u32
                    {
                        return;
                    }
                }
            }
            i += 1;
        }
        if AnyStorageMonWithMove(r#move) != TRUE as u32 {
            gSpecialVar_Result.set(TRUE as u16);
        }
    }
}
