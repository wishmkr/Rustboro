//! Translated from `src/trade.c` by tools/rustport/c2rs.py.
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
    clippy::too_many_arguments,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::AgbRfu_LinkManager::lman;
use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetVBlankCallback, gSoftResetDisabled};
use crate::battle_anim_mons::{StoreSpriteCallbackInData6, Trade_MoveSelectedMonToTarget};
use crate::battle_gfx_sfx_util::{AllocateMonSpritesGfx, FreeMonSpritesGfx};
use crate::battle_interface::GetHPBarLevel;
use crate::battle_main::gMonSpritesGfxPtr;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::cable_club::Task_WaitForLinkPlayerConnection;
#[allow(unused_imports)]
use crate::consts::*;
use crate::daycare::NameHasGenderSymbol;
use crate::event_data::{FlagSet, IsNationalPokedexEnabled};
use crate::evolution_scene::{TradeEvolutionScene, gCB2_AfterEvolution};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005};
use crate::field_screen_effect::FieldCB_ContinueScriptHandleMusic;
use crate::gpu_regs::{ClearGpuRegBits, GetGpuReg, SetGpuReg, SetGpuRegBits};
use crate::international_string_util::PadNameString;
use crate::librfu_rfu::{gRfuSlotStatusNI, rfu_NI_setSendData, rfu_clearSlot};
use crate::link::{
    BitmaskAllOtherLinkPlayers, CB2_LinkError, CheckShouldAdvanceLinkState, CloseLink,
    GetBlockReceivedStatus, GetLinkPlayerCount, GetLinkPlayerCount_2, GetMultiplayerId,
    GetSavedPlayerCount, HasLinkErrorOccurred, IsLinkMaster, IsLinkPlayerDataExchangeComplete,
    IsLinkTaskFinished, OpenLink, ResetBlockReceivedFlag, ResetBlockReceivedFlags, SendBlock,
    SendBlockRequest, SetCloseLinkCallback, SetCloseLinkCallbackAndType, SetLinkStandbyCallback,
    SetWirelessCommType1, gLinkPlayers, gLinkType, gReceivedRemoteLinkPlayers, gWirelessCommType,
};
use crate::link::{gBlockRecvBuffer, gBlockSendBuffer};
use crate::link_rfu_2::{
    CreateTask_RfuIdle, DestroyTask_RfuIdle, IsLinkRfuTaskFinished, Rfu_GetIndexOfNewestChild,
    Rfu_SetLinkRecovery,
};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, DestroyWirelessStatusIndicatorSprite,
    LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::load_save::{ClearContinueGameWarpStatus2, SetContinueGameWarpStatusToDynamicWarp};
use crate::mail_data::ItemIsMail;
use crate::menu::{
    AddTextPrinterParameterized3, AddTextPrinterParameterized4, CreateYesNoMenu,
    DecompressAndLoadBgGfxUsingHeap, InitMenuInUpperLeftCornerNormal, Menu_ProcessInputNoWrap,
    Menu_ProcessInputNoWrapClearOnChoose, PrintMenuTable, RunTextPrintersAndIsPrinter0Active,
};
use crate::mystery_gift::MysteryGift_TryIncrementStat;
use crate::overworld::{
    CB2_ReturnToField, CB2_ReturnToFieldFromMultiplayer, IncrementGameStat, gFieldCallback,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::party_menu::{DrawHeldItemIconsForTrade, LoadHeldItemIcons};
use crate::pokeball::{CreatePokeballSpriteToReleaseMon, CreateTradePokeballSprite};
use crate::pokedex::GetSetPokedexFlag;
use crate::pokemon::{
    CalculateEnemyPartyCount, CalculateMonStats, CalculatePlayerPartyCount, CreateMon,
    GetEvolutionTargetSpecies, GetMonData2, GetMonData3, GetMonGender, GetMonSpritePalStruct,
    HandleSetPokedexFlag, IsMonSpriteNotFlipped, IsSpeciesInHoennDex, SetMonData,
    SetMultiuseSpriteTemplateToPokemon, SpeciesToNationalPokedexNum, gEnemyParty, gEnemyPartyCount,
    gMultiuseSpriteTemplate, gPlayerParty, gPlayerPartyCount,
};
use crate::pokemon_icon::{
    CreateMonIcon, LoadMonIconPalettes, SetPartyHPBarSprite, SpriteCB_MonIcon,
};
use crate::pokemon_storage_system::DrawTextWindowAndBufferTiles;
use crate::pokemon_summary_screen::{ShowPokemonSummaryScreen, gLastViewedMonIndex};
use crate::random::Random;
use crate::save::{
    LinkFullSave_Init, LinkFullSave_ReplaceLastSector, LinkFullSave_SetLastSectorSignature,
    LinkFullSave_WriteSector,
};
use crate::script::LockPlayerFieldControls;
use crate::sound::{
    FadeOutBGM, GetCurrentMapMusic, IsBGMStopped, IsCryFinished, PlayBGM, PlayCry_Normal,
    PlayFanfare, PlayNewMapMusic, PlaySE,
};
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_set};
use crate::text::{DeactivateAllTextPrinters, GetFontAttribute, RunTextPrinters};
use crate::text_window::{
    DrawTextBorderOuter, LoadUserWindowBorderGfx, LoadUserWindowBorderGfx_, rbox_fill_rectangle,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::{InUnionRoom, gPlayerCurrActivity};
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ClearMail` with this module's view of its types.
#[inline]
fn ClearMail(a0: crate::global::Loan<'_, Mail>) {
    {
        crate::mail_data::ClearMail(a0.cast());
    }
}
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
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
/// `DoBgAffineSet` with this module's view of its types.
#[inline]
fn DoBgAffineSet(
    a0: &crate::global::Global<BgAffineDstData>,
    a1: u32,
    a2: u32,
    a3: i16,
    a4: i16,
    a5: i16,
    a6: i16,
    a7: u16,
) {
    crate::util::DoBgAffineSet(
        crate::global::Loan::to(a0).cast(),
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
    );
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
/// `GiveMailToMon` with this module's view of its types.
#[inline]
fn GiveMailToMon(a0: &crate::global::Global<Pokemon>, a1: &crate::global::Global<Mail>) -> u8 {
    crate::mail_data::GiveMailToMon(
        crate::global::Loan::to(a0).cast(),
        crate::global::Loan::to(a1).cast(),
    )
}
/// `HandleLoadSpecialPokePic_2` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic_2(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic_2(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `HandleLoadSpecialPokePic_DontHandleDeoxys` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic_DontHandleDeoxys(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic_DontHandleDeoxys(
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
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadBgTilemap` with this module's view of its types.
#[inline]
fn LoadBgTilemap(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTilemap(a0, a1.rom().cast(), a2, a3)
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
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCompareWithoutExtCtrlCodes` with this module's view of its types.
#[inline]
fn StringCompareWithoutExtCtrlCodes(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
) -> i32 {
    crate::string_util::StringCompareWithoutExtCtrlCodes(a0.rom().cast(), a1.rom().cast())
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy_Nickname` with this module's view of its types.
#[inline]
fn StringCopy_Nickname<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy_Nickname(a0 as _, a1.rom().cast()).cast()
}
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const tSignalComingBack: usize = 2;
// Data tables (translate with cdata.py): sUnusedStructSizes sTradeMovesBoxTilemap sTradePartyBoxTilemap sTradeStripesBG2Tilemap sTradeStripesBG3Tilemap sText_EmptyString sText_UnusedTextFormat gText_MaleSymbol4 gText_FemaleSymbol4 gText_GenderlessSymbol sText_SpaceMove sText_NewLine sText_Slash sText_Lv sText_ThreeDashes sText_FourQuestionMarks sText_UnusedEmpty sText_IsThisTradeOkay sText_Cancel sText_ChooseAPkmn sText_Summary sText_Trade sText_CancelTrade sJPText_PressBButtonToQuit sText_Summary2 sText_Trade2 sText_CommunicationStandby sText_TheTradeHasBeenCanceled sText_OnlyPkmnForBattle sText_WaitingForYourFriend sText_YourFriendWantsToTrade sOamData_MenuText sOamData_Cursor sAnim_Cursor_Normal sAnim_Cursor_OnCancel sAnims_Cursor sCursor_SpriteSheet sCursor_SpritePalette sAnim_MenuText_0 sAnim_MenuText_1 sAnim_MenuText_2 sAnim_MenuText_3 sAnim_MenuText_4 sAnim_MenuText_5 sAnims_MenuText sSpriteTemplate_Cursor sSpriteTemplate_MenuText sMenuText_Pal sSpritePalette_MenuText sCursorMoveDestinations sTradeMonSpriteCoords sTradeMonLevelCoords sTradeMonBoxCoords sUnusedCoords sActionTexts sSelectTradeMonActions sMessages sTradeTextColors sBgTemplates sWindowTemplates sTradeYesNoWindowTemplate sText_ShedinjaJP sSelectedMonLevelGenderCoords sPokeball_Pal sPokeball_Gfx sPokeballSymbol_Gfx sCableCloseup_Map sPokeballSymbol_Map sUnusedPal1 sGba_Pal sUnusedPal2 sWirelessSignalNone_Pal_Unused sLinkMon_Pal sLinkMonGlow_Gfx sLinkMonShadow_Gfx sCableEnd_Gfx sGbaScreen_Gfx gTradePlatform_Tilemap sGbaAffine_Gfx sEmptyGfx sGbaAffineMapCable sGbaAffineMapWireless sGbaMapWireless sGbaMapCable sWirelessCloseup_Map sWirelessSignalSend_Pal sWirelessSignalRecv_Pal sWirelessSignalNone_Pal sWirelessSignal_Gfx sWirelessSignal_Tilemap sOamData_Pokeball sAnim_Pokeball_SpinOnce sAnim_Pokeball_SpinTwice sAnims_Pokeball sAffineAnim_Pokeball_Normal sAffineAnim_Pokeball_Squish sAffineAnim_Pokeball_Unsquish sAffineAnims_Pokeball sPokeBallSpriteSheet sPokeBallSpritePalette sSpriteTemplate_Pokeball sOamData_LinkMonGlow sAnim_LinkMonGlow sAnims_LinkMonGlow sAffineAnim_LinkMonGlow sAffineAnims_LinkMonGlow sSpriteSheet_LinkMonGlow sSpritePalette_LinkMon sSpritePalette_Gba sSpriteTemplate_LinkMonGlow sOamData_LinkMonShadow sAnim_LinkMonShadow_Big sAnim_LinkMonShadow_Small sAnims_LinkMonShadow sSpriteSheet_LinkMonShadow sSpriteTemplate_LinkMonShadow sOamData_CableEnd sAnim_CableEnd sAnims_CableEnd sSpriteSheet_CableEnd sSpriteTemplate_CableEnd sOamData_GbaScreen sAnim_GbaScreen_Long sAnim_GbaScreen_Short sAnims_GbaScreen_Long sAnims_GbaScreen_Short sSpriteSheet_GbaScreen sSpriteTemplate_GbaScreenFlash_Long sSpriteTemplate_GbaScreenFlash_Short sLinkMonShadow_Pal sAffineAnim_CrossingMonPic sAffineAnims_CrossingMonPics sIngameTrades sIngameTradeMail sTradeSequenceWindowTemplates gTradeEvolutionSceneYesNoWindowTemplate sTradeSequenceBgTemplates sTradeBallVerticalVelocityTable sWirelessSignalAnimParams

/// `__typeof__(*((__typeof__(sTradeMenu))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sTradeMenu_0_t {
    pub bg2hofs: u8,
    pub bg3hofs: u8,
    pub filler_2: CArray<u8, 38>,
    pub partySpriteIds: CArray<CArray<u8, 6>, 2>,
    pub cursorSpriteId: u8,
    pub cursorPosition: u8,
    pub partyCounts: CArray<u8, 2>,
    pub optionsActive: CArray<u8, 13>,
    pub isLiveMon: CArray<CArray<u8, 6>, 2>,
    pub isEgg: CArray<CArray<u8, 6>, 2>,
    pub hpBarLevels: CArray<CArray<u8, 6>, 2>,
    pub bufferPartyState: u8,
    pub filler_6A: CArray<u8, 5>,
    pub callbackId: u8,
    pub neverRead_70: u8,
    pub bottomTextTileStart: u16,
    pub drawSelectedMonState: CArray<u8, 2>,
    pub selectedMonIdx: CArray<u8, 2>,
    pub playerSelectStatus: u8,
    pub partnerSelectStatus: u8,
    pub playerConfirmStatus: u8,
    pub partnerConfirmStatus: u8,
    pub filler_7C: CArray<u8, 2>,
    pub partnerCursorPosition: u8,
    pub linkData: CArray<u16, 20>,
    pub timer: u8,
    pub giftRibbons: CArray<u8, 11>,
    pub filler_B4: CArray<u8, 2076>,
    pub queuedActions: CArray<typeof___sTradeMenu_0_t_queuedActions, 4>,
    pub tilemapBuffer: CArray<u16, 1024>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sTradeMenu_0_t {}

unsafe impl Sync for typeof___sTradeMenu_0_t {}

/// `__typeof__(*((__typeof__(sTradeAnim))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sTradeAnim_0_t {
    pub tempMon: Pokemon,
    pub timer: u32,
    pub monPersonalities: CArray<u32, 2>,
    pub filler_70: CArray<u8, 2>,
    pub playerFinishStatus: u8,
    pub partnerFinishStatus: u8,
    pub linkData: CArray<u16, 10>,
    pub linkTimeoutZero1: u8,
    pub linkTimeoutZero2: u8,
    pub linkTimeoutTimer: u16,
    pub neverRead_8C: u16,
    pub monSpriteIds: CArray<u8, 2>,
    pub connectionSpriteId1: u8,
    pub connectionSpriteId2: u8,
    pub cableEndSpriteId: u8,
    pub scheduleLinkTransfer: u8,
    pub state: u16,
    pub filler_96: CArray<u8, 60>,
    pub releasePokeballSpriteId: u8,
    pub bouncingPokeballSpriteId: u8,
    pub texX: u16,
    pub texY: u16,
    pub neverRead_D8: u16,
    pub neverRead_DA: u16,
    pub scrX: u16,
    pub scrY: u16,
    pub bg1vofs: i16,
    pub bg1hofs: i16,
    pub bg2vofs: i16,
    pub bg2hofs: i16,
    pub sXY: u16,
    pub gbaScale: u16,
    pub alpha: u16,
    pub isLinkTrade: u8,
    pub monSpecies: CArray<u16, 2>,
    pub cachedMapMusic: u16,
    pub textColors: CArray<u8, 3>,
    pub filler_F9: u8,
    pub isCableTrade: u8,
    pub wirelessWinLeft: u8,
    pub wirelessWinTop: u8,
    pub wirelessWinRight: u8,
    pub wirelessWinBottom: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sTradeAnim_0_t {}

unsafe impl Sync for typeof___sTradeAnim_0_t {}

/// `struct InGameTrade`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InGameTrade {
    pub nickname: CArray<u8, 11>,
    pub species: u16,
    pub ivs: CArray<u8, 6>,
    pub abilityNum: u8,
    pub otId: u32,
    pub conditions: CArray<u8, 5>,
    pub personality: u32,
    pub heldItem: u16,
    pub mailNum: u8,
    pub otName: CArray<u8, 11>,
    pub otGender: u8,
    pub sheen: u8,
    pub requestedSpecies: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for InGameTrade {}

unsafe impl Sync for InGameTrade {}

/// The anonymous type of `typeof___sTradeMenu_0_t::queuedActions`.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct typeof___sTradeMenu_0_t_queuedActions {
    pub active: u8,
    pub delay: u16,
    pub actionId: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sTradeMenu_0_t_queuedActions {}

unsafe impl Sync for typeof___sTradeMenu_0_t_queuedActions {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<typeof___sTradeMenu_0_t>() == 4336);
    assert!(offset_of!(typeof___sTradeMenu_0_t, bg2hofs) == 0);
    assert!(offset_of!(typeof___sTradeMenu_0_t, bg3hofs) == 1);
    assert!(offset_of!(typeof___sTradeMenu_0_t, filler_2) == 2);
    assert!(offset_of!(typeof___sTradeMenu_0_t, partySpriteIds) == 40);
    assert!(offset_of!(typeof___sTradeMenu_0_t, cursorSpriteId) == 52);
    assert!(offset_of!(typeof___sTradeMenu_0_t, cursorPosition) == 53);
    assert!(offset_of!(typeof___sTradeMenu_0_t, partyCounts) == 54);
    assert!(offset_of!(typeof___sTradeMenu_0_t, optionsActive) == 56);
    assert!(offset_of!(typeof___sTradeMenu_0_t, isLiveMon) == 69);
    assert!(offset_of!(typeof___sTradeMenu_0_t, isEgg) == 81);
    assert!(offset_of!(typeof___sTradeMenu_0_t, hpBarLevels) == 93);
    assert!(offset_of!(typeof___sTradeMenu_0_t, bufferPartyState) == 105);
    assert!(offset_of!(typeof___sTradeMenu_0_t, filler_6A) == 106);
    assert!(offset_of!(typeof___sTradeMenu_0_t, callbackId) == 111);
    assert!(offset_of!(typeof___sTradeMenu_0_t, neverRead_70) == 112);
    assert!(offset_of!(typeof___sTradeMenu_0_t, bottomTextTileStart) == 114);
    assert!(offset_of!(typeof___sTradeMenu_0_t, drawSelectedMonState) == 116);
    assert!(offset_of!(typeof___sTradeMenu_0_t, selectedMonIdx) == 118);
    assert!(offset_of!(typeof___sTradeMenu_0_t, playerSelectStatus) == 120);
    assert!(offset_of!(typeof___sTradeMenu_0_t, partnerSelectStatus) == 121);
    assert!(offset_of!(typeof___sTradeMenu_0_t, playerConfirmStatus) == 122);
    assert!(offset_of!(typeof___sTradeMenu_0_t, partnerConfirmStatus) == 123);
    assert!(offset_of!(typeof___sTradeMenu_0_t, filler_7C) == 124);
    assert!(offset_of!(typeof___sTradeMenu_0_t, partnerCursorPosition) == 126);
    assert!(offset_of!(typeof___sTradeMenu_0_t, linkData) == 128);
    assert!(offset_of!(typeof___sTradeMenu_0_t, timer) == 168);
    assert!(offset_of!(typeof___sTradeMenu_0_t, giftRibbons) == 169);
    assert!(offset_of!(typeof___sTradeMenu_0_t, filler_B4) == 180);
    assert!(offset_of!(typeof___sTradeMenu_0_t, queuedActions) == 2256);
    assert!(offset_of!(typeof___sTradeMenu_0_t, tilemapBuffer) == 2288);
    assert!(size_of::<typeof___sTradeAnim_0_t>() == 256);
    assert!(offset_of!(typeof___sTradeAnim_0_t, tempMon) == 0);
    assert!(offset_of!(typeof___sTradeAnim_0_t, timer) == 100);
    assert!(offset_of!(typeof___sTradeAnim_0_t, monPersonalities) == 104);
    assert!(offset_of!(typeof___sTradeAnim_0_t, filler_70) == 112);
    assert!(offset_of!(typeof___sTradeAnim_0_t, playerFinishStatus) == 114);
    assert!(offset_of!(typeof___sTradeAnim_0_t, partnerFinishStatus) == 115);
    assert!(offset_of!(typeof___sTradeAnim_0_t, linkData) == 116);
    assert!(offset_of!(typeof___sTradeAnim_0_t, linkTimeoutZero1) == 136);
    assert!(offset_of!(typeof___sTradeAnim_0_t, linkTimeoutZero2) == 137);
    assert!(offset_of!(typeof___sTradeAnim_0_t, linkTimeoutTimer) == 138);
    assert!(offset_of!(typeof___sTradeAnim_0_t, neverRead_8C) == 140);
    assert!(offset_of!(typeof___sTradeAnim_0_t, monSpriteIds) == 142);
    assert!(offset_of!(typeof___sTradeAnim_0_t, connectionSpriteId1) == 144);
    assert!(offset_of!(typeof___sTradeAnim_0_t, connectionSpriteId2) == 145);
    assert!(offset_of!(typeof___sTradeAnim_0_t, cableEndSpriteId) == 146);
    assert!(offset_of!(typeof___sTradeAnim_0_t, scheduleLinkTransfer) == 147);
    assert!(offset_of!(typeof___sTradeAnim_0_t, state) == 148);
    assert!(offset_of!(typeof___sTradeAnim_0_t, filler_96) == 150);
    assert!(offset_of!(typeof___sTradeAnim_0_t, releasePokeballSpriteId) == 210);
    assert!(offset_of!(typeof___sTradeAnim_0_t, bouncingPokeballSpriteId) == 211);
    assert!(offset_of!(typeof___sTradeAnim_0_t, texX) == 212);
    assert!(offset_of!(typeof___sTradeAnim_0_t, texY) == 214);
    assert!(offset_of!(typeof___sTradeAnim_0_t, neverRead_D8) == 216);
    assert!(offset_of!(typeof___sTradeAnim_0_t, neverRead_DA) == 218);
    assert!(offset_of!(typeof___sTradeAnim_0_t, scrX) == 220);
    assert!(offset_of!(typeof___sTradeAnim_0_t, scrY) == 222);
    assert!(offset_of!(typeof___sTradeAnim_0_t, bg1vofs) == 224);
    assert!(offset_of!(typeof___sTradeAnim_0_t, bg1hofs) == 226);
    assert!(offset_of!(typeof___sTradeAnim_0_t, bg2vofs) == 228);
    assert!(offset_of!(typeof___sTradeAnim_0_t, bg2hofs) == 230);
    assert!(offset_of!(typeof___sTradeAnim_0_t, sXY) == 232);
    assert!(offset_of!(typeof___sTradeAnim_0_t, gbaScale) == 234);
    assert!(offset_of!(typeof___sTradeAnim_0_t, alpha) == 236);
    assert!(offset_of!(typeof___sTradeAnim_0_t, isLinkTrade) == 238);
    assert!(offset_of!(typeof___sTradeAnim_0_t, monSpecies) == 240);
    assert!(offset_of!(typeof___sTradeAnim_0_t, cachedMapMusic) == 244);
    assert!(offset_of!(typeof___sTradeAnim_0_t, textColors) == 246);
    assert!(offset_of!(typeof___sTradeAnim_0_t, filler_F9) == 249);
    assert!(offset_of!(typeof___sTradeAnim_0_t, isCableTrade) == 250);
    assert!(offset_of!(typeof___sTradeAnim_0_t, wirelessWinLeft) == 251);
    assert!(offset_of!(typeof___sTradeAnim_0_t, wirelessWinTop) == 252);
    assert!(offset_of!(typeof___sTradeAnim_0_t, wirelessWinRight) == 253);
    assert!(offset_of!(typeof___sTradeAnim_0_t, wirelessWinBottom) == 254);
    assert!(size_of::<InGameTrade>() == 60);
    assert!(offset_of!(InGameTrade, nickname) == 0);
    assert!(offset_of!(InGameTrade, species) == 12);
    assert!(offset_of!(InGameTrade, ivs) == 14);
    assert!(offset_of!(InGameTrade, abilityNum) == 20);
    assert!(offset_of!(InGameTrade, otId) == 24);
    assert!(offset_of!(InGameTrade, conditions) == 28);
    assert!(offset_of!(InGameTrade, personality) == 36);
    assert!(offset_of!(InGameTrade, heldItem) == 40);
    assert!(offset_of!(InGameTrade, mailNum) == 42);
    assert!(offset_of!(InGameTrade, otName) == 43);
    assert!(offset_of!(InGameTrade, otGender) == 54);
    assert!(offset_of!(InGameTrade, sheen) == 55);
    assert!(offset_of!(InGameTrade, requestedSpecies) == 56);
    assert!(size_of::<typeof___sTradeMenu_0_t_queuedActions>() == 8);
    assert!(offset_of!(typeof___sTradeMenu_0_t_queuedActions, active) == 0);
    assert!(offset_of!(typeof___sTradeMenu_0_t_queuedActions, delay) == 2);
    assert!(offset_of!(typeof___sTradeMenu_0_t_queuedActions, actionId) == 4);
};

const ANIM_LINKMON_SMALL: u8 = 1;
const CB_CANCEL_TRADE_PROMPT: u8 = 4;
const CB_CONFIRM_TRADE_PROMPT: u8 = 3;
const CB_EXIT_CANCELED_TRADE: u8 = 12;
const CB_FADE_TO_START_TRADE: u8 = 9;
const CB_HANDLE_TRADE_CANCELED: u8 = 8;
const CB_IDLE: u8 = 100;
const CB_INIT_CONFIRM_TRADE_PROMPT: u8 = 14;
const CB_INIT_EXIT_CANCELED_TRADE: u8 = 11;
const CB_MAIN_MENU: u8 = 0;
const CB_PARTNER_MON_INVALID: u8 = 17;
const CB_PRINT_IS_THIS_OKAY: u8 = 7;
const CB_SELECTED_MON: u8 = 1;
const CB_SET_SELECTED_MONS: u8 = 6;
const CB_SHOW_MON_SUMMARY: u8 = 2;
const CB_START_LINK_TRADE: u8 = 13;
const CB_UNUSED_CLOSE_MSG: u8 = 15;
const CB_WAIT_TO_START_RFU_TRADE: u8 = 16;
const CB_WAIT_TO_START_TRADE: u8 = 10;
const CURSOR_ANIM_NORMAL: u8 = 0;
const CURSOR_ANIM_ON_CANCEL: u8 = 1;
const DRAW_SELECTED_FINISH: u8 = 5;
const GFXTAG_CANCEL_L: u16 = 6;
const GFXTAG_CANCEL_R: u16 = 7;
const GFXTAG_CHOOSE_PKMN_EMPTY_1: u8 = 11;
const GFXTAG_CHOOSE_PKMN_EMPTY_2: u8 = 12;
const GFXTAG_CHOOSE_PKMN_EMPTY_3: u8 = 13;
const GFXTAG_CHOOSE_PKMN_L: u16 = 8;
const GFXTAG_CHOOSE_PKMN_M: u8 = 9;
const GFXTAG_CHOOSE_PKMN_R: u8 = 10;
const GFXTAG_MENU_TEXT: u16 = 200;
const GFXTAG_PARTNER_NAME_L: u16 = 3;
const GFXTAG_PARTNER_NAME_M: u8 = 4;
const GFXTAG_PARTNER_NAME_R: u8 = 5;
const GFXTAG_PLAYER_NAME_L: u16 = 0;
const GFXTAG_PLAYER_NAME_M: u8 = 1;
const GFXTAG_PLAYER_NAME_R: u8 = 2;
const MSG_CANCELED: u8 = 1;
const MSG_EGG_CANT_BE_TRADED: u8 = 7;
const MSG_FRIENDS_MON_CANT_BE_TRADED: u8 = 8;
const MSG_FRIEND_WANTS_TO_TRADE: u8 = 5;
const MSG_MON_CANT_BE_TRADED: u8 = 6;
const MSG_ONLY_MON1: u8 = 2;
const MSG_ONLY_MON2: u8 = 3;
const MSG_STANDBY: u8 = 0;
const MSG_WAITING_FOR_FRIEND: u8 = 4;
const NUM_MENU_TEXT_SPRITES: u8 = 14;
const QUEUE_DELAY_DATA: u16 = 5;
const QUEUE_DELAY_MSG: u16 = 3;
const QUEUE_EGG_CANT_BE_TRADED: u8 = 7;
const QUEUE_FRIENDS_MON_CANT_BE_TRADED: u8 = 8;
const QUEUE_MON_CANT_BE_TRADED: u8 = 6;
const QUEUE_ONLY_MON1: u8 = 2;
const QUEUE_ONLY_MON2: u8 = 3;
const QUEUE_SEND_DATA: u8 = 0;
const QUEUE_STANDBY: u8 = 1;
const QUEUE_UNUSED1: u8 = 4;
const QUEUE_UNUSED2: u8 = 5;
const STATE_AFTER_NEW_MON_DELAY: u16 = 69;
const STATE_BYE_BYE: u16 = 11;
const STATE_CHECK_RIBBONS: u16 = 70;
const STATE_CREATE_LINK_MON_ARRIVING: u16 = 40;
const STATE_CREATE_LINK_MON_LEAVING: u16 = 27;
const STATE_CROSSING_BLEND_WHITE_1: u16 = 34;
const STATE_CROSSING_BLEND_WHITE_2: u16 = 35;
const STATE_CROSSING_BLEND_WHITE_3: u16 = 36;
const STATE_CROSSING_CREATE_MON_PICS: u16 = 37;
const STATE_CROSSING_LINK_MONS_ENTER: u16 = 33;
const STATE_CROSSING_LINK_MONS_EXIT: u16 = 39;
const STATE_CROSSING_MON_PICS_MOVE: u16 = 38;
const STATE_DELAY_FOR_MON_ANIM: u16 = 167;
const STATE_DESTROY_LINK_MON: u16 = 45;
const STATE_DESTROY_LINK_MON_WIRELESS: u16 = 145;
const STATE_END_LINK_TRADE: u16 = 71;
const STATE_FADE_IN_TO_CROSSING: u16 = 31;
const STATE_FADE_IN_TO_GBA_SEND: u16 = 21;
const STATE_FADE_IN_TO_NEW_MON: u16 = 61;
const STATE_FADE_OUT_END: u16 = 73;
const STATE_FADE_OUT_TO_CROSSING: u16 = 29;
const STATE_FADE_OUT_TO_GBA_RECV: u16 = 41;
const STATE_FADE_OUT_TO_GBA_SEND: u16 = 14;
const STATE_FADE_OUT_TO_NEW_MON: u16 = 52;
const STATE_FADE_POKEBALL_TO_NORMAL: u16 = 64;
const STATE_GBA_FLASH_RECV: u16 = 48;
const STATE_GBA_FLASH_SEND: u16 = 24;
const STATE_GBA_FLASH_SEND_WIRELESS: u16 = 124;
const STATE_GBA_STOP_FLASH_RECV: u16 = 50;
const STATE_GBA_STOP_FLASH_SEND: u16 = 25;
const STATE_GBA_STOP_FLASH_SEND_WIRELESS: u16 = 125;
const STATE_GBA_ZOOM_IN: u16 = 51;
const STATE_GBA_ZOOM_OUT: u16 = 23;
const STATE_LINK_MON_ARRIVED_DELAY: u16 = 46;
const STATE_LINK_MON_TRAVEL_IN: u16 = 43;
const STATE_LINK_MON_TRAVEL_OFFSCREEN: u16 = 200;
const STATE_LINK_MON_TRAVEL_OUT: u16 = 28;
const STATE_MON_SLIDE_IN: u16 = 1;
const STATE_MOVE_GBA_TO_CENTER: u16 = 47;
const STATE_NEW_MON_MSG: u16 = 67;
const STATE_PAN_AWAY_GBA: u16 = 26;
const STATE_PAN_TO_GBA: u16 = 44;
const STATE_PAN_TO_GBA_WIRELESS: u16 = 144;
const STATE_POKEBALL_ARRIVE: u16 = 63;
const STATE_POKEBALL_ARRIVE_WAIT: u16 = 65;
const STATE_POKEBALL_DEPART: u16 = 12;
const STATE_POKEBALL_DEPART_WAIT: u16 = 13;
const STATE_SEND_MSG: u16 = 10;
const STATE_SHOW_NEW_MON: u16 = 66;
const STATE_START: u16 = 0;
const STATE_TAKE_CARE_OF_MON: u16 = 68;
const STATE_TRY_EVOLUTION: u16 = 72;
const STATE_WAIT_FADE_IN_TO_CROSSING: u16 = 32;
const STATE_WAIT_FADE_IN_TO_GBA_SEND: u16 = 22;
const STATE_WAIT_FADE_IN_TO_NEW_MON: u16 = 62;
const STATE_WAIT_FADE_OUT_END: u16 = 74;
const STATE_WAIT_FADE_OUT_TO_CROSSING: u16 = 30;
const STATE_WAIT_FADE_OUT_TO_GBA_RECV: u16 = 42;
const STATE_WAIT_FADE_OUT_TO_GBA_SEND: u16 = 20;
const STATE_WAIT_FADE_OUT_TO_NEW_MON: u16 = 60;
const STATE_WAIT_FOR_MON_CRY: u16 = 267;
const STATE_WAIT_WIRELESS_SIGNAL_RECV: u16 = 146;
const STATE_WAIT_WIRELESS_SIGNAL_SEND: u16 = 126;
const STATUS_CANCEL: u8 = 2;
const STATUS_NONE: u8 = 0;
const STATUS_READY: u8 = 1;
const TEXT_CANCEL: i32 = 0;
const TEXT_CANCEL_TRADE: i32 = 4;
const TEXT_CHOOSE_MON: i32 = 1;

static gTradePlatform_Tilemap: Table<CArray<u16, 2048>> =
    Table((&raw const crate::data::trade::gTradePlatform_Tilemap).cast());
static sActionTexts: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::trade::sActionTexts).cast());
static sAffineAnims_CrossingMonPics: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::trade::sAffineAnims_CrossingMonPics).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::trade::sBgTemplates).cast());
static sCableCloseup_Map: Table<CArray<u16, 1024>> =
    Table((&raw const crate::data::trade::sCableCloseup_Map).cast());
static sCursorMoveDestinations: Table<CArray<CArray<CArray<u8, 6>, 4>, 13>> =
    Table((&raw const crate::data::trade::sCursorMoveDestinations).cast());
static sCursor_SpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::trade::sCursor_SpritePalette).cast());
static sCursor_SpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::trade::sCursor_SpriteSheet).cast());
static sGbaAffineMapCable: Table<CArray<u8, 256>> =
    Table((&raw const crate::data::trade::sGbaAffineMapCable).cast());
static sGbaAffineMapWireless: Table<CArray<u8, 256>> =
    Table((&raw const crate::data::trade::sGbaAffineMapWireless).cast());
static sGbaAffine_Gfx: Table<CArray<u8, 10240>> =
    Table((&raw const crate::data::trade::sGbaAffine_Gfx).cast());
static sGbaMapCable: Table<CArray<u16, 2048>> =
    Table((&raw const crate::data::trade::sGbaMapCable).cast());
static sGbaMapWireless: Table<CArray<u16, 2048>> =
    Table((&raw const crate::data::trade::sGbaMapWireless).cast());
static sIngameTradeMail: Table<CArray<CArray<u16, 10>, 3>> =
    Table((&raw const crate::data::trade::sIngameTradeMail).cast());
static sIngameTrades: Table<CArray<InGameTrade, 4>> =
    Table((&raw const crate::data::trade::sIngameTrades).cast());
static sLinkMonShadow_Pal: Table<CArray<u16, 12>> =
    Table((&raw const crate::data::trade::sLinkMonShadow_Pal).cast());
static sMessages: Table<CArray<crate::global::Link<u8>, 9>> =
    Table((&raw const crate::data::trade::sMessages).cast());
static sPokeBallSpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::trade::sPokeBallSpritePalette).cast());
static sPokeBallSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::trade::sPokeBallSpriteSheet).cast());
static sSelectTradeMonActions: Table<CArray<MenuAction, 2>> =
    Table((&raw const crate::data::trade::sSelectTradeMonActions).cast());
static sSelectedMonLevelGenderCoords: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::trade::sSelectedMonLevelGenderCoords).cast());
static sSpritePalette_Gba: Table<SpritePalette> =
    Table((&raw const crate::data::trade::sSpritePalette_Gba).cast());
static sSpritePalette_LinkMon: Table<SpritePalette> =
    Table((&raw const crate::data::trade::sSpritePalette_LinkMon).cast());
static sSpritePalette_MenuText: Table<SpritePalette> =
    Table((&raw const crate::data::trade::sSpritePalette_MenuText).cast());
static sSpriteSheet_CableEnd: Table<SpriteSheet> =
    Table((&raw const crate::data::trade::sSpriteSheet_CableEnd).cast());
static sSpriteSheet_GbaScreen: Table<SpriteSheet> =
    Table((&raw const crate::data::trade::sSpriteSheet_GbaScreen).cast());
static sSpriteSheet_LinkMonGlow: Table<SpriteSheet> =
    Table((&raw const crate::data::trade::sSpriteSheet_LinkMonGlow).cast());
static sSpriteSheet_LinkMonShadow: Table<SpriteSheet> =
    Table((&raw const crate::data::trade::sSpriteSheet_LinkMonShadow).cast());
static sSpriteTemplate_CableEnd: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_CableEnd).cast());
static sSpriteTemplate_Cursor: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_Cursor).cast());
static sSpriteTemplate_GbaScreenFlash_Long: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_GbaScreenFlash_Long).cast());
static sSpriteTemplate_GbaScreenFlash_Short: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_GbaScreenFlash_Short).cast());
static sSpriteTemplate_LinkMonGlow: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_LinkMonGlow).cast());
static sSpriteTemplate_LinkMonShadow: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_LinkMonShadow).cast());
static sSpriteTemplate_MenuText: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_MenuText).cast());
static sSpriteTemplate_Pokeball: Table<SpriteTemplate> =
    Table((&raw const crate::data::trade::sSpriteTemplate_Pokeball).cast());
static sText_EmptyString: Table<CArray<u8, 1>> =
    Table((&raw const crate::data::trade::sText_EmptyString).cast());
static sText_FourQuestionMarks: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::trade::sText_FourQuestionMarks).cast());
static sText_IsThisTradeOkay: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::trade::sText_IsThisTradeOkay).cast());
static sText_NewLine: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::trade::sText_NewLine).cast());
static sText_ShedinjaJP: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::trade::sText_ShedinjaJP).cast());
static sTradeBallVerticalVelocityTable: Table<CArray<i8, 108>> =
    Table((&raw const crate::data::trade::sTradeBallVerticalVelocityTable).cast());
static sTradeMonBoxCoords: Table<CArray<CArray<u8, 2>, 12>> =
    Table((&raw const crate::data::trade::sTradeMonBoxCoords).cast());
static sTradeMonLevelCoords: Table<CArray<CArray<u8, 2>, 12>> =
    Table((&raw const crate::data::trade::sTradeMonLevelCoords).cast());
static sTradeMonSpriteCoords: Table<CArray<CArray<u8, 2>, 13>> =
    Table((&raw const crate::data::trade::sTradeMonSpriteCoords).cast());
static sTradeMovesBoxTilemap: Table<CArray<u16, 255>> =
    Table((&raw const crate::data::trade::sTradeMovesBoxTilemap).cast());
static sTradePartyBoxTilemap: Table<CArray<u16, 255>> =
    Table((&raw const crate::data::trade::sTradePartyBoxTilemap).cast());
static sTradeSequenceBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::trade::sTradeSequenceBgTemplates).cast());
static sTradeSequenceWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::trade::sTradeSequenceWindowTemplates).cast());
static sTradeStripesBG2Tilemap: Table<CArray<u8, 2048>> =
    Table((&raw const crate::data::trade::sTradeStripesBG2Tilemap).cast());
static sTradeStripesBG3Tilemap: Table<CArray<u8, 2048>> =
    Table((&raw const crate::data::trade::sTradeStripesBG3Tilemap).cast());
static sTradeTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::trade::sTradeTextColors).cast());
static sTradeYesNoWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::trade::sTradeYesNoWindowTemplate).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 19>> =
    Table((&raw const crate::data::trade::sWindowTemplates).cast());
static sWirelessCloseup_Map: Table<CArray<u32, 64>> =
    Table((&raw const crate::data::trade::sWirelessCloseup_Map).cast());
static sWirelessSignalAnimParams: Table<CArray<CArray<u8, 2>, 34>> =
    Table((&raw const crate::data::trade::sWirelessSignalAnimParams).cast());
static sWirelessSignalNone_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trade::sWirelessSignalNone_Pal).cast());
static sWirelessSignalRecv_Pal: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::trade::sWirelessSignalRecv_Pal).cast());
static sWirelessSignalSend_Pal: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::trade::sWirelessSignalSend_Pal).cast());
static sWirelessSignal_Gfx: Table<CArray<u32, 420>> =
    Table((&raw const crate::data::trade::sWirelessSignal_Gfx).cast());
static sWirelessSignal_Tilemap: Table<CArray<u32, 445>> =
    Table((&raw const crate::data::trade::sWirelessSignal_Tilemap).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMenuTextTileBuffer: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMenuTextTileBuffers: crate::global::Global<CArray<crate::global::Link<u8>, 14>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gTradeMail: crate::global::Global<CArray<Mail, 6>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSelectedTradeMonPositions: crate::global::Global<Aligned<CArray<u8, 2>>> =
    crate::global::Global::new(Aligned(zeroed()));
pub(crate) static sTradeMenu: crate::global::Slot<typeof___sTradeMenu_0_t> =
    crate::global::Slot::new();
pub(crate) static sTradeAnim: crate::global::Slot<typeof___sTradeAnim_0_t> =
    crate::global::Slot::new();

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
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

fn SendLinkData(linkData: crate::global::Link<u8>, size: u32) -> u8 {
    if gPlayerCurrActivity.get() == ACTIVITY_29 {
        rfu_NI_setSendData(crate::gl!(lman.acceptSlot_flag), 84, linkData, size);
        return TRUE;
    } else {
        return SendBlock(0, linkData, size as u16);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn RequestLinkData(r#type: u8) {
    SendBlockRequest(r#type);
}
fn IsLinkTradeTaskFinished() -> u32 {
    if gPlayerCurrActivity.get() == ACTIVITY_29 {
        if {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!(
                gRfuSlotStatusNI[Rfu_GetIndexOfNewestChild(crate::gl!(lman.acceptSlot_flag))]
            ))
            .send
            .state
        } == 0
        {
            return TRUE as u32;
        } else {
            return FALSE as u32;
        }
    } else {
        return IsLinkTaskFinished() as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn _GetBlockReceivedStatus() -> u32 {
    GetBlockReceivedStatus() as u32
}
fn TradeResetReceivedFlags() {
    if IsWirelessTrade() != 0 {
        rfu_clearSlot(12, crate::gl!(lman.acceptSlot_flag));
    } else {
        ResetBlockReceivedFlags();
    }
}
fn TradeResetReceivedFlag(who: u32) {
    if IsWirelessTrade() != 0 {
        rfu_clearSlot(12, crate::gl!(lman.acceptSlot_flag));
    } else {
        ResetBlockReceivedFlag(who as u8);
    }
}
fn IsWirelessTrade() -> u32 {
    if gWirelessCommType.get() != 0 && gPlayerCurrActivity.get() == ACTIVITY_29 {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetTradeLinkStandbyCallback(unused: u8) {
    SetLinkStandbyCallback();
}
fn _IsLinkTaskFinished() -> u32 {
    IsLinkTaskFinished() as u32
}
fn InitTradeMenu() {
    ResetSpriteData();
    FreeAllSpritePalettes();
    ResetTasks();
    ResetPaletteFade();
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
    SetVBlankCallback(Some(VBlankCB_TradeMenu));
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        20,
    );
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        208,
        20,
    );
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).tilemapBuffer[0])).cast(),
    );
    if InitWindows(crate::global::Rom::of(&sWindowTemplates[0])) != 0 {
        DeactivateAllTextPrinters();
        for i in 0..18u32 {
            ClearWindowTilemap(i as u8);
            FillWindowPixelBuffer(i as u8, 0);
        }
        FillBgTilemapBufferRect(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT, 15);
        LoadUserWindowBorderGfx_(0, 20, 192);
        LoadUserWindowBorderGfx(2, 1, 224);
        LoadMonIconPalettes();
        crate::gl!((sTradeMenu.r()).bufferPartyState = 0);
        crate::gl!((sTradeMenu.r()).callbackId = CB_MAIN_MENU);
        crate::gl!((sTradeMenu.r()).neverRead_70 = 0);
        crate::gl!((sTradeMenu.r()).drawSelectedMonState[0] = 0);
        crate::gl!((sTradeMenu.r()).drawSelectedMonState[1] = 0);
        crate::gl!((sTradeMenu.r()).playerConfirmStatus = STATUS_NONE);
        crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_NONE);
        crate::gl!((sTradeMenu.r()).timer = 0);
    }
}
pub fn CB2_StartCreateTradeMenu() {
    SetMainCallback2(Some(CB2_CreateTradeMenu));
    crate::gl!(gMain.callback1 = None);
    gEnemyPartyCount.set(0);
}
pub(crate) fn CB2_CreateTradeMenu() {
    let mut i: i32 = 0;
    let mut temp: SpriteTemplate = zeroed();
    let mut id: u8 = 0;
    let mut xPos: u32 = 0;
    'l1: {
        let sw1: u8 = crate::gl!(gMain.state);
        let mut fall = false;
        if sw1 == 0 {
            sTradeMenu.alloc_zeroed(4336);
            InitTradeMenu();
            crate::gl!(sMenuTextTileBuffer = crate::global::Link::<u8>::alloc_zeroed(3584));
            for i in 0..(NUM_MENU_TEXT_SPRITES as i32) {
                crate::gl!(sMenuTextTileBuffers[i] = sMenuTextTileBuffer.get().at(i * 256));
            }
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 1 {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            for i in 0..PARTY_SIZE {
                CreateMon(
                    crate::gl!(&gEnemyParty[i]),
                    0,
                    0,
                    USE_RANDOM_IVS,
                    0,
                    0,
                    0,
                    0,
                );
            }
            PrintTradeMessage(MSG_STANDBY);
            ShowBg(0);
            if gReceivedRemoteLinkPlayers.get() == 0 {
                gLinkType.set(LINKTYPE_TRADE_CONNECTING);
                crate::gl!((sTradeMenu.r()).timer = 0);
                if gWirelessCommType.get() != 0 {
                    SetWirelessCommType1();
                    OpenLink();
                    CreateTask_RfuIdle();
                } else {
                    OpenLink();
                    crate::gl!(gMain.state += 1);
                    CreateTask(Some(Task_WaitForLinkPlayerConnection), 1);
                }
            } else {
                crate::gl!(gMain.state = 4);
            }
            break 'l1;
        }
        if sw1 == 2 {
            crate::gl!((sTradeMenu.r()).timer += 1);
            if crate::gl!((sTradeMenu.r()).timer) > 11 {
                crate::gl!((sTradeMenu.r()).timer = 0);
                crate::gl!(gMain.state += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if GetLinkPlayerCount_2() >= GetSavedPlayerCount() {
                if IsLinkMaster() != 0 {
                    if ({
                        crate::gl!((sTradeMenu.r()).timer += 1);
                        crate::gl!((sTradeMenu.r()).timer)
                    }) > 30
                    {
                        CheckShouldAdvanceLinkState();
                        crate::gl!(gMain.state += 1);
                    }
                } else {
                    crate::gl!(gMain.state += 1);
                }
            }
            break 'l1;
        }
        if sw1 == 4 {
            if gReceivedRemoteLinkPlayers.get() == TRUE
                && IsLinkPlayerDataExchangeComplete() == TRUE
            {
                DestroyTask_RfuIdle();
                CalculatePlayerPartyCount();
                crate::gl!(gMain.state += 1);
                crate::gl!((sTradeMenu.r()).timer = 0);
                if gWirelessCommType.get() != 0 {
                    Rfu_SetLinkRecovery(TRUE as u32);
                    SetLinkStandbyCallback();
                }
            }
            break 'l1;
        }
        if sw1 == 5 {
            if gWirelessCommType.get() != 0 {
                if IsLinkRfuTaskFinished() != 0 {
                    crate::gl!(gMain.state += 1);
                    LoadWirelessStatusIndicatorSpriteGfx();
                    CreateWirelessStatusIndicatorSprite(0, 0);
                }
            } else {
                crate::gl!(gMain.state += 1);
            }
            break 'l1;
        }
        if sw1 == 6 {
            if BufferTradeParties() != 0 {
                SaveTradeGiftRibbons();
                crate::gl!(gMain.state += 1);
            }
            break 'l1;
        }
        if sw1 == 7 {
            CalculateEnemyPartyCount();
            SetGpuReg(0x0, 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            crate::gl!((sTradeMenu.r()).partyCounts[0] = gPlayerPartyCount.get());
            crate::gl!((sTradeMenu.r()).partyCounts[1] = gEnemyPartyCount.get());
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[0]) as i32 {
                let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[i]);
                crate::gl!(
                    (sTradeMenu.r()).partySpriteIds[0][i] = CreateMonIcon(
                        GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16,
                        Some(SpriteCB_MonIcon),
                        sTradeMonSpriteCoords[i][0] as i16 * 8 + 14,
                        sTradeMonSpriteCoords[i][1] as i16 * 8 - 12,
                        1,
                        GetMonData2(mon, MON_DATA_PERSONALITY),
                        TRUE as u32,
                    )
                );
                i += 1;
            }
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[1]) as i32 {
                let mon: &crate::global::Global<Pokemon> = crate::gl!(&gEnemyParty[i]);
                crate::gl!(
                    (sTradeMenu.r()).partySpriteIds[1][i] = CreateMonIcon(
                        GetMonData3(mon, MON_DATA_SPECIES_OR_EGG, crate::global::Link::NULL) as u16,
                        Some(SpriteCB_MonIcon),
                        sTradeMonSpriteCoords[i + PARTY_SIZE][0] as i16 * 8 + 14,
                        sTradeMonSpriteCoords[i + PARTY_SIZE][1] as i16 * 8 - 12,
                        1,
                        GetMonData2(mon, MON_DATA_PERSONALITY),
                        FALSE as u32,
                    )
                );
                i += 1;
            }
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 8 {
            LoadHeldItemIcons();
            DrawHeldItemIconsForTrade(
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partyCounts[0])),
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partySpriteIds[0][0])),
                0,
            );
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 9 {
            DrawHeldItemIconsForTrade(
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partyCounts[0])),
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partySpriteIds[0][0])),
                TRADE_PARTNER,
            );
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 10 {
            DrawTextWindowAndBufferTiles(
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
                crate::gl!(sMenuTextTileBuffers[0]).cast(),
                0,
                0,
                3,
            );
            id = GetMultiplayerId();
            DrawTextWindowAndBufferTiles(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[id as i32 ^ 1].name[0])),
                crate::gl!(sMenuTextTileBuffers[3]).cast(),
                0,
                0,
                3,
            );
            DrawTextWindowAndBufferTiles(
                sActionTexts[0],
                crate::gl!(sMenuTextTileBuffers[6]).cast(),
                0,
                0,
                2,
            );
            DrawBottomRowText(sActionTexts[1], crate::gl!(sMenuTextTileBuffers[8]), 24);
            crate::gl!(gMain.state += 1);
            crate::gl!((sTradeMenu.r()).timer = 0);
            break 'l1;
        }
        if sw1 == 11 {
            if LoadUISpriteGfx() != 0 {
                crate::gl!(gMain.state += 1);
            }
            break 'l1;
        }
        if sw1 == 12 {
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
                120,
            ) as u32;
            for i in 0..3i32 {
                temp = *sSpriteTemplate_MenuText;
                temp.tileTag += i as u16 + GFXTAG_PLAYER_NAME_L;
                CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const temp)
                    },
                    xPos as i16 + i as i16 * 32 + 16,
                    10,
                    1,
                );
            }
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[GetMultiplayerId() as i32 ^ 1].name[0]
                )),
                120,
            ) as u32;
            for i in 0..3i32 {
                temp = *sSpriteTemplate_MenuText;
                temp.tileTag += i as u16 + GFXTAG_PARTNER_NAME_L;
                CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const temp)
                    },
                    xPos as i16 + i as i16 * 32 + 136,
                    10,
                    1,
                );
            }
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 13 {
            temp = *sSpriteTemplate_MenuText;
            temp.tileTag += GFXTAG_CANCEL_L;
            CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const temp)
                },
                215,
                152,
                1,
            );
            temp = *sSpriteTemplate_MenuText;
            temp.tileTag += GFXTAG_CANCEL_R;
            CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const temp)
                },
                247,
                152,
                1,
            );
            for i in 0..6i32 {
                temp = *sSpriteTemplate_MenuText;
                temp.tileTag += i as u16 + GFXTAG_CHOOSE_PKMN_L;
                CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const temp)
                    },
                    i as i16 * 32 + 24,
                    150,
                    1,
                );
            }
            crate::gl!(
                (sTradeMenu.r()).cursorSpriteId = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_Cursor),
                    sTradeMonSpriteCoords[0][0] as i16 * 8 + 32,
                    sTradeMonSpriteCoords[0][1] as i16 * 8,
                    2,
                )
            );
            crate::gl!((sTradeMenu.r()).cursorPosition = 0);
            crate::gl!(gMain.state += 1);
            rbox_fill_rectangle(0);
            break 'l1;
        }
        if sw1 == 14 {
            ComputePartyTradeableFlags(TRADE_PLAYER);
            PrintPartyNicknames(TRADE_PLAYER);
            crate::gl!((sTradeMenu.r()).bg2hofs = 0);
            crate::gl!((sTradeMenu.r()).bg3hofs = 0);
            SetActiveMenuOptions();
            crate::gl!(gMain.state += 1);
            PlayBGM(MUS_SCHOOL);
            break 'l1;
        }
        if sw1 == 15 {
            fall = true;
            ComputePartyTradeableFlags(TRADE_PARTNER);
            PrintPartyNicknames(TRADE_PARTNER);
            crate::gl!(gMain.state += 1);
        }
        if fall || sw1 == 16 {
            LoadTradeBgGfx(0);
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 17 {
            LoadTradeBgGfx(1);
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 18 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 19 {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            LoadTradeBgGfx(2);
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 20 {
            ComputePartyHPBarLevels(TRADE_PLAYER);
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 21 {
            ComputePartyHPBarLevels(TRADE_PARTNER);
            SetTradePartyHPBarSprites();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 22 {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!(gMain.callback1 = Some(CB1_UpdateLink));
                SetMainCallback2(Some(CB2_TradeMenu));
            }
            break 'l1;
        }
    }
    RunTextPrinters();
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn CB2_ReturnToTradeMenu() {
    let mut i: i32 = 0;
    let mut temp: SpriteTemplate = zeroed();
    let mut id: u8 = 0;
    let mut xPos: u32 = 0;
    match crate::gl!(gMain.state) {
        0 => {
            InitTradeMenu();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            crate::gl!(gMain.state += 1);
            crate::gl!((sTradeMenu.r()).timer = 0);
        }
        2 => {
            crate::gl!(gMain.state += 1);
        }
        3 => {
            crate::gl!(gMain.state += 1);
        }
        4 => {
            CalculatePlayerPartyCount();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            if gWirelessCommType.get() != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
            }
            crate::gl!(gMain.state += 1);
        }
        6 => {
            crate::gl!(gMain.state += 1);
        }
        7 => {
            CalculateEnemyPartyCount();
            crate::gl!((sTradeMenu.r()).partyCounts[0] = gPlayerPartyCount.get());
            crate::gl!((sTradeMenu.r()).partyCounts[1] = gEnemyPartyCount.get());
            ClearWindowTilemap(0);
            PrintPartyNicknames(TRADE_PLAYER);
            PrintPartyNicknames(TRADE_PARTNER);
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[0]) as i32 {
                let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[i]);
                crate::gl!(
                    (sTradeMenu.r()).partySpriteIds[0][i] = CreateMonIcon(
                        GetMonData3(mon, MON_DATA_SPECIES_OR_EGG, crate::global::Link::NULL) as u16,
                        Some(SpriteCB_MonIcon),
                        sTradeMonSpriteCoords[i][0] as i16 * 8 + 14,
                        sTradeMonSpriteCoords[i][1] as i16 * 8 - 12,
                        1,
                        GetMonData2(mon, MON_DATA_PERSONALITY),
                        TRUE as u32,
                    )
                );
                i += 1;
            }
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[1]) as i32 {
                let mon: &crate::global::Global<Pokemon> = crate::gl!(&gEnemyParty[i]);
                crate::gl!(
                    (sTradeMenu.r()).partySpriteIds[1][i] = CreateMonIcon(
                        GetMonData3(mon, MON_DATA_SPECIES_OR_EGG, crate::global::Link::NULL) as u16,
                        Some(SpriteCB_MonIcon),
                        sTradeMonSpriteCoords[i + PARTY_SIZE][0] as i16 * 8 + 14,
                        sTradeMonSpriteCoords[i + PARTY_SIZE][1] as i16 * 8 - 12,
                        1,
                        GetMonData2(mon, MON_DATA_PERSONALITY),
                        FALSE as u32,
                    )
                );
                i += 1;
            }
            crate::gl!(gMain.state += 1);
        }
        8 => {
            LoadHeldItemIcons();
            DrawHeldItemIconsForTrade(
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partyCounts[0])),
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partySpriteIds[0][0])),
                0,
            );
            crate::gl!(gMain.state += 1);
        }
        9 => {
            DrawHeldItemIconsForTrade(
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partyCounts[0])),
                crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).partySpriteIds[0][0])),
                TRADE_PARTNER,
            );
            crate::gl!(gMain.state += 1);
        }
        10 => {
            DrawTextWindowAndBufferTiles(
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
                crate::gl!(sMenuTextTileBuffers[0]).cast(),
                0,
                0,
                3,
            );
            id = GetMultiplayerId();
            DrawTextWindowAndBufferTiles(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[id as i32 ^ 1].name[0])),
                crate::gl!(sMenuTextTileBuffers[3]).cast(),
                0,
                0,
                3,
            );
            DrawTextWindowAndBufferTiles(
                sActionTexts[0],
                crate::gl!(sMenuTextTileBuffers[6]).cast(),
                0,
                0,
                2,
            );
            DrawBottomRowText(sActionTexts[1], crate::gl!(sMenuTextTileBuffers[8]), 24);
            crate::gl!(gMain.state += 1);
            crate::gl!((sTradeMenu.r()).timer = 0);
        }
        11 => {
            if LoadUISpriteGfx() != 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        12 => {
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
                120,
            ) as u32;
            for i in 0..3i32 {
                temp = *sSpriteTemplate_MenuText;
                temp.tileTag += i as u16 + GFXTAG_PLAYER_NAME_L;
                CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const temp)
                    },
                    xPos as i16 + i as i16 * 32 + 16,
                    10,
                    1,
                );
            }
            xPos = GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(
                    &gLinkPlayers[GetMultiplayerId() as i32 ^ 1].name[0]
                )),
                120,
            ) as u32;
            for i in 0..3i32 {
                temp = *sSpriteTemplate_MenuText;
                temp.tileTag += i as u16 + GFXTAG_PARTNER_NAME_L;
                CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const temp)
                    },
                    xPos as i16 + i as i16 * 32 + 136,
                    10,
                    1,
                );
            }
            crate::gl!(gMain.state += 1);
        }
        13 => {
            temp = *sSpriteTemplate_MenuText;
            temp.tileTag += GFXTAG_CANCEL_L;
            CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const temp)
                },
                215,
                152,
                1,
            );
            temp = *sSpriteTemplate_MenuText;
            temp.tileTag += GFXTAG_CANCEL_R;
            CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const temp)
                },
                247,
                152,
                1,
            );
            for i in 0..6i32 {
                temp = *sSpriteTemplate_MenuText;
                temp.tileTag += i as u16 + GFXTAG_CHOOSE_PKMN_L;
                CreateSprite(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(&raw const temp)
                    },
                    i as i16 * 32 + 24,
                    150,
                    1,
                );
            }
            if crate::gl!((sTradeMenu.r()).cursorPosition) < PARTY_SIZE as u8 {
                crate::gl!((sTradeMenu.r()).cursorPosition = gLastViewedMonIndex.get());
            } else {
                crate::gl!(
                    (sTradeMenu.r()).cursorPosition = gLastViewedMonIndex.get() + PARTY_SIZE as u8
                );
            }
            crate::gl!(
                (sTradeMenu.r()).cursorSpriteId = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_Cursor),
                    sTradeMonSpriteCoords[crate::gl!((sTradeMenu.r()).cursorPosition)][0] as i16
                        * 8
                        + 32,
                    sTradeMonSpriteCoords[crate::gl!((sTradeMenu.r()).cursorPosition)][1] as i16
                        * 8,
                    2,
                )
            );
            crate::gl!(gMain.state = 16);
        }
        16 => {
            LoadTradeBgGfx(0);
            crate::gl!(gMain.state += 1);
        }
        17 => {
            LoadTradeBgGfx(1);
            crate::gl!((sTradeMenu.r()).bg2hofs = 0);
            crate::gl!((sTradeMenu.r()).bg3hofs = 0);
            SetActiveMenuOptions();
            crate::gl!(gMain.state += 1);
        }
        18 => {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            BlendPalettes(PALETTES_ALL, 16, 0);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gMain.state += 1);
        }
        19 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            LoadTradeBgGfx(2);
            crate::gl!(gMain.state += 1);
        }
        20 => {
            crate::gl!(gMain.state += 1);
        }
        21 => {
            SetTradePartyHPBarSprites();
            crate::gl!(gMain.state += 1);
        }
        22 if crate::gl!(gPaletteFade.active()) == 0 => {
            SetMainCallback2(Some(CB2_TradeMenu));
        }
        _ => {}
    }
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_TradeMenu() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn CB_FadeToStartTrade() {
    if ({
        crate::gl!((sTradeMenu.r()).timer += 1);
        crate::gl!((sTradeMenu.r()).timer)
    }) > 15
    {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        crate::gl!((sTradeMenu.r()).callbackId = CB_WAIT_TO_START_TRADE);
    }
}
fn CB_WaitToStartTrade() {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(gSelectedTradeMonPositions[0] = crate::gl!((sTradeMenu.r()).cursorPosition));
        crate::gl!(
            gSelectedTradeMonPositions[1] = crate::gl!((sTradeMenu.r()).partnerCursorPosition)
        );
        if gWirelessCommType.get() != 0 {
            crate::gl!((sTradeMenu.r()).callbackId = CB_WAIT_TO_START_RFU_TRADE);
        } else {
            SetCloseLinkCallbackAndType(32);
            crate::gl!((sTradeMenu.r()).callbackId = CB_START_LINK_TRADE);
        }
    }
}
fn CB_StartLinkTrade() {
    crate::gl!(gMain.savedCallback = Some(CB2_StartCreateTradeMenu));
    if gWirelessCommType.get() != 0 {
        if IsLinkRfuTaskFinished() != 0 {
            Free(crate::gl!(sMenuTextTileBuffer).cast());
            FreeAllWindowBuffers();
            Free(sTradeMenu.link().cast());
            crate::gl!(gMain.callback1 = None);
            DestroyWirelessStatusIndicatorSprite();
            SetMainCallback2(Some(CB2_LinkTrade));
        }
    } else {
        if gReceivedRemoteLinkPlayers.get() == 0 {
            Free(crate::gl!(sMenuTextTileBuffer).cast());
            FreeAllWindowBuffers();
            Free(sTradeMenu.link().cast());
            crate::gl!(gMain.callback1 = None);
            SetMainCallback2(Some(CB2_LinkTrade));
        }
    }
}
pub(crate) fn CB2_TradeMenu() {
    RunTradeMenuCallback();
    DoQueuedActions();
    DrawSelectedMonScreen(TRADE_PLAYER);
    DrawSelectedMonScreen(TRADE_PARTNER);
    SetGpuReg(
        REG_OFFSET_BG2HOFS,
        ({
            let t1 = crate::gl!((sTradeMenu.r()).bg2hofs);
            crate::gl!((sTradeMenu.r()).bg2hofs += 1);
            t1
        }) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG3HOFS,
        ({
            let t2 = crate::gl!((sTradeMenu.r()).bg3hofs);
            crate::gl!((sTradeMenu.r()).bg3hofs -= 1);
            t2
        }) as u16,
    );
    RunTextPrintersAndIsPrinter0Active();
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn LoadTradeBgGfx(state: u8) {
    match state {
        0 => {
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(&crate::data::graphics::gTradeMenu_Pal).cast()
                },
                0,
                96,
            );
            LoadBgTiles(
                1,
                crate::global::Link::<u8>::table(&crate::data::graphics::gTradeMenu_Gfx).cast(),
                0x1280,
                0,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                {
                    crate::global::Link::<u16>::table(&crate::data::graphics::gTradeMenu_Tilemap)
                        .cast()
                },
                0,
                0,
                32,
                20,
                0,
            );
            LoadBgTilemap(
                2,
                crate::global::Rom::of(&*sTradeStripesBG2Tilemap)
                    .link()
                    .cast(),
                0x800,
                0,
            );
        }
        1 => {
            LoadBgTilemap(
                3,
                crate::global::Rom::of(&*sTradeStripesBG3Tilemap)
                    .link()
                    .cast(),
                0x800,
                0,
            );
            PrintPartyLevelsAndGenders(TRADE_PLAYER);
            PrintPartyLevelsAndGenders(TRADE_PARTNER);
            CopyBgTilemapBufferToVram(1);
        }
        2 => {
            for i in 0..4i32 {
                SetGpuReg(REG_OFFSET_BG0HOFS + i as u8 * 2, 0);
            }
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
        }
        _ => {}
    }
}
fn SetActiveMenuOptions() {
    for i in 0..PARTY_SIZE {
        if i < crate::gl!((sTradeMenu.r()).partyCounts[0]) as i32 {
            crate::gl!(
                gSprites[crate::gl!((sTradeMenu.r()).partySpriteIds[0][i])].set_invisible(0)
            );
            crate::gl!((sTradeMenu.r()).optionsActive[i] = TRUE);
        } else {
            crate::gl!((sTradeMenu.r()).optionsActive[i] = FALSE);
        }
        if i < crate::gl!((sTradeMenu.r()).partyCounts[1]) as i32 {
            crate::gl!(
                gSprites[crate::gl!((sTradeMenu.r()).partySpriteIds[1][i])]
                    .set_invisible(FALSE as u16)
            );
            crate::gl!((sTradeMenu.r()).optionsActive[i + PARTY_SIZE] = TRUE);
        } else {
            crate::gl!((sTradeMenu.r()).optionsActive[i + PARTY_SIZE] = FALSE);
        }
    }
    crate::gl!((sTradeMenu.r()).optionsActive[12] = TRUE);
}
fn Trade_Memcpy(dest: crate::global::Loan<'_, u8>, src: crate::global::Loan<'_, u8>, size: u32) {
    let mut _dest: crate::global::Loan<'_, u8> = dest;
    let mut _src: crate::global::Loan<'_, u8> = src;
    for i in 0..size {
        *_dest.at(i) = *_src.at(i);
    }
}
fn BufferTradeParties() -> u8 {
    let id: u8 = GetMultiplayerId();
    let mut mon: crate::global::Loan<'_, Pokemon> = crate::global::Link::NULL;
    match crate::gl!((sTradeMenu.r()).bufferPartyState) {
        0 => {
            Trade_Memcpy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast(),
                200,
            );
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            crate::gl!((sTradeMenu.r()).timer = 0);
        }
        1 => {
            if IsLinkTradeTaskFinished() != 0 {
                if _GetBlockReceivedStatus() == 0 {
                    crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
                } else {
                    TradeResetReceivedFlags();
                    crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
                }
            }
        }
        3 => {
            if id == 0 {
                RequestLinkData(BLOCK_REQ_SIZE_200);
            }
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        4 => {
            if _GetBlockReceivedStatus() == 3 {
                Trade_Memcpy(
                    crate::global::Loan::to(crate::gl!(&gEnemyParty[0])).cast(),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[id as i32 ^ 1][0])).cast(),
                    200,
                );
                TradeResetReceivedFlags();
                crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            }
        }
        5 => {
            Trade_Memcpy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                crate::global::Loan::to(crate::gl!(&gPlayerParty[2])).cast(),
                200,
            );
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        7 => {
            if id == 0 {
                RequestLinkData(BLOCK_REQ_SIZE_200);
            }
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        8 => {
            if _GetBlockReceivedStatus() == 3 {
                Trade_Memcpy(
                    crate::global::Loan::to(crate::gl!(&gEnemyParty[2])).cast(),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[id as i32 ^ 1][0])).cast(),
                    200,
                );
                TradeResetReceivedFlags();
                crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            }
        }
        9 => {
            Trade_Memcpy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                crate::global::Loan::to(crate::gl!(&gPlayerParty[4])).cast(),
                200,
            );
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        11 => {
            if id == 0 {
                RequestLinkData(BLOCK_REQ_SIZE_200);
            }
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        12 => {
            if _GetBlockReceivedStatus() == 3 {
                Trade_Memcpy(
                    crate::global::Loan::to(crate::gl!(&gEnemyParty[4])).cast(),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[id as i32 ^ 1][0])).cast(),
                    200,
                );
                TradeResetReceivedFlags();
                crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            }
        }
        13 => {
            Trade_Memcpy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mail[0])).cast(),
                220,
            );
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        15 => {
            if id == 0 {
                RequestLinkData(BLOCK_REQ_SIZE_220);
            }
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        16 => {
            if _GetBlockReceivedStatus() == 3 {
                Trade_Memcpy(
                    crate::global::Loan::to(crate::gl!(&gTradeMail[0])).cast(),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[id as i32 ^ 1][0])).cast(),
                    216,
                );
                TradeResetReceivedFlags();
                crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            }
        }
        17 => {
            Trade_Memcpy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).giftRibbons[0]))
                    .cast(),
                11,
            );
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        19 => {
            if id == 0 {
                RequestLinkData(BLOCK_REQ_SIZE_40);
            }
            crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
        }
        20 => {
            if _GetBlockReceivedStatus() == 3 {
                Trade_Memcpy(
                    crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).giftRibbons[0])).cast(),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[id as i32 ^ 1][0])).cast(),
                    11,
                );
                TradeResetReceivedFlags();
                crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            }
        }
        21 => {
            mon = crate::global::Loan::to(crate::gl!(&gEnemyParty[0]));
            for i in 0..PARTY_SIZE {
                let mut name: CArray<u8, 11> = zeroed();
                let species: u16 = GetMonData2(mon.r(), MON_DATA_SPECIES) as u16;
                if species != SPECIES_NONE
                    && species == SPECIES_SHEDINJA
                    && GetMonData2(mon.r(), MON_DATA_LANGUAGE) != LANGUAGE_JAPANESE as u32
                {
                    GetMonData3(
                        mon.r(),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut name),
                    );
                    if StringCompareWithoutExtCtrlCodes(
                        unsafe {
                            /* SAFETY: a local, which `StringCompareWithoutExtCtrlCodes` doesn't keep. */
                            crate::global::Link::new(name.as_mut_ptr())
                        },
                        crate::global::Link::first(&sText_ShedinjaJP),
                    ) == 0
                    {
                        SetMonData(mon.r(), MON_DATA_NICKNAME, {
                            crate::global::Link::first(
                                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                                    &crate::data::data_tables::gSpeciesNames,
                                ))[303],
                            )
                            .cast()
                        });
                    }
                }
                mon = mon.at(1);
            }
            return TRUE;
        }
        2 | 6 | 10 | 14 | 18 => {
            crate::gl!((sTradeMenu.r()).timer += 1);
            if crate::gl!((sTradeMenu.r()).timer) > 10 {
                crate::gl!((sTradeMenu.r()).timer = 0);
                crate::gl!((sTradeMenu.r()).bufferPartyState += 1);
            }
        }
        _ => {}
    }
    FALSE
}
fn PrintIsThisTradeOkay() {
    DrawBottomRowText(
        crate::global::Link::first(&sText_IsThisTradeOkay),
        crate::global::Link::<u8>::video(
            ((OBJ_VRAM0 + crate::gl!((sTradeMenu.r()).bottomTextTileStart) as i32 * 32) as usize
                as *mut c_void) as usize,
        ),
        24,
    );
}
fn Leader_ReadLinkBuffer(mpId: u8, status: u8) {
    if status as i32 & 1 != 0 {
        match crate::gl!(gBlockRecvBuffer[0][0]) {
            LINKCMD_REQUEST_CANCEL => {
                crate::gl!((sTradeMenu.r()).playerSelectStatus = STATUS_CANCEL);
            }
            LINKCMD_READY_TO_TRADE => {
                crate::gl!((sTradeMenu.r()).playerSelectStatus = STATUS_READY);
            }
            LINKCMD_INIT_BLOCK => {
                crate::gl!((sTradeMenu.r()).playerConfirmStatus = STATUS_READY);
            }
            LINKCMD_READY_CANCEL_TRADE => {
                crate::gl!((sTradeMenu.r()).playerConfirmStatus = STATUS_CANCEL);
            }
            _ => {}
        }
        TradeResetReceivedFlag(0);
    }
    if status as i32 & 2 != 0 {
        match crate::gl!(gBlockRecvBuffer[1][0]) {
            LINKCMD_REQUEST_CANCEL => {
                crate::gl!((sTradeMenu.r()).partnerSelectStatus = STATUS_CANCEL);
            }
            LINKCMD_READY_TO_TRADE => {
                crate::gl!(
                    (sTradeMenu.r()).partnerCursorPosition =
                        crate::gl!(gBlockRecvBuffer[1][1]) as u8 + PARTY_SIZE as u8
                );
                crate::gl!((sTradeMenu.r()).partnerSelectStatus = STATUS_READY);
            }
            LINKCMD_INIT_BLOCK => {
                crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_READY);
            }
            LINKCMD_READY_CANCEL_TRADE => {
                crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_CANCEL);
            }
            _ => {}
        }
        TradeResetReceivedFlag(1);
    }
}
fn Follower_ReadLinkBuffer(mpId: u8, status: u8) {
    if status as i32 & 1 != 0 {
        match crate::gl!(gBlockRecvBuffer[0][0]) {
            LINKCMD_BOTH_CANCEL_TRADE => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                PrintTradeMessage(MSG_WAITING_FOR_FRIEND);
                crate::gl!((sTradeMenu.r()).callbackId = CB_INIT_EXIT_CANCELED_TRADE);
            }
            LINKCMD_PARTNER_CANCEL_TRADE => {
                PrintTradeMessage(MSG_FRIEND_WANTS_TO_TRADE);
                crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
            }
            LINKCMD_SET_MONS_TO_TRADE => {
                crate::gl!(
                    (sTradeMenu.r()).partnerCursorPosition =
                        crate::gl!(gBlockRecvBuffer[0][1]) as u8 + PARTY_SIZE as u8
                );
                rbox_fill_rectangle(0);
                SetSelectedMon(crate::gl!((sTradeMenu.r()).cursorPosition));
                SetSelectedMon(crate::gl!((sTradeMenu.r()).partnerCursorPosition));
                crate::gl!((sTradeMenu.r()).callbackId = CB_PRINT_IS_THIS_OKAY);
            }
            LINKCMD_START_TRADE => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                crate::gl!((sTradeMenu.r()).callbackId = CB_WAIT_TO_START_TRADE);
            }
            LINKCMD_PLAYER_CANCEL_TRADE => {
                PrintTradeMessage(MSG_CANCELED);
                crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
            }
            _ => {}
        }
        TradeResetReceivedFlag(0);
    }
    if status as i32 & 2 != 0 {
        TradeResetReceivedFlag(1);
    }
}
fn Leader_HandleCommunication() {
    if crate::gl!((sTradeMenu.r()).playerSelectStatus) != STATUS_NONE
        && crate::gl!((sTradeMenu.r()).partnerSelectStatus) != STATUS_NONE
    {
        if crate::gl!((sTradeMenu.r()).playerSelectStatus) == STATUS_READY
            && crate::gl!((sTradeMenu.r()).partnerSelectStatus) == STATUS_READY
        {
            crate::gl!((sTradeMenu.r()).callbackId = CB_SET_SELECTED_MONS);
            crate::gl!((sTradeMenu.r()).linkData[0] = LINKCMD_SET_MONS_TO_TRADE);
            crate::gl!(
                (sTradeMenu.r()).linkData[1] = crate::gl!((sTradeMenu.r()).cursorPosition) as u16
            );
            QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
            crate::gl!(
                (sTradeMenu.r()).playerSelectStatus = {
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus = STATUS_NONE);
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus)
                }
            );
        } else if crate::gl!((sTradeMenu.r()).playerSelectStatus) == STATUS_READY
            && crate::gl!((sTradeMenu.r()).partnerSelectStatus) == STATUS_CANCEL
        {
            PrintTradeMessage(MSG_CANCELED);
            crate::gl!((sTradeMenu.r()).linkData[0] = LINKCMD_PARTNER_CANCEL_TRADE);
            crate::gl!((sTradeMenu.r()).linkData[1] = 0);
            QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
            crate::gl!(
                (sTradeMenu.r()).playerConfirmStatus = {
                    crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_NONE);
                    crate::gl!((sTradeMenu.r()).partnerConfirmStatus)
                }
            );
            crate::gl!(
                (sTradeMenu.r()).playerSelectStatus = {
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus = STATUS_NONE);
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus)
                }
            );
            crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
        } else if crate::gl!((sTradeMenu.r()).playerSelectStatus) == STATUS_CANCEL
            && crate::gl!((sTradeMenu.r()).partnerSelectStatus) == STATUS_READY
        {
            PrintTradeMessage(MSG_FRIEND_WANTS_TO_TRADE);
            crate::gl!((sTradeMenu.r()).linkData[0] = LINKCMD_PLAYER_CANCEL_TRADE);
            crate::gl!((sTradeMenu.r()).linkData[1] = 0);
            QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
            crate::gl!(
                (sTradeMenu.r()).playerConfirmStatus = {
                    crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_NONE);
                    crate::gl!((sTradeMenu.r()).partnerConfirmStatus)
                }
            );
            crate::gl!(
                (sTradeMenu.r()).playerSelectStatus = {
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus = STATUS_NONE);
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus)
                }
            );
            crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
        } else if crate::gl!((sTradeMenu.r()).playerSelectStatus) == STATUS_CANCEL
            && crate::gl!((sTradeMenu.r()).partnerSelectStatus) == STATUS_CANCEL
        {
            crate::gl!((sTradeMenu.r()).linkData[0] = LINKCMD_BOTH_CANCEL_TRADE);
            crate::gl!((sTradeMenu.r()).linkData[1] = 0);
            QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!(
                (sTradeMenu.r()).playerSelectStatus = {
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus = STATUS_NONE);
                    crate::gl!((sTradeMenu.r()).partnerSelectStatus)
                }
            );
            crate::gl!((sTradeMenu.r()).callbackId = CB_INIT_EXIT_CANCELED_TRADE);
        }
    }
    if crate::gl!((sTradeMenu.r()).playerConfirmStatus) != STATUS_NONE
        && crate::gl!((sTradeMenu.r()).partnerConfirmStatus) != STATUS_NONE
    {
        if crate::gl!((sTradeMenu.r()).playerConfirmStatus) == STATUS_READY
            && crate::gl!((sTradeMenu.r()).partnerConfirmStatus) == STATUS_READY
        {
            crate::gl!((sTradeMenu.r()).linkData[0] = LINKCMD_START_TRADE);
            crate::gl!((sTradeMenu.r()).linkData[1] = 0);
            QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
            crate::gl!((sTradeMenu.r()).playerConfirmStatus = STATUS_NONE);
            crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_NONE);
            crate::gl!((sTradeMenu.r()).callbackId = CB_FADE_TO_START_TRADE);
        }
        if crate::gl!((sTradeMenu.r()).playerConfirmStatus) == STATUS_CANCEL
            || crate::gl!((sTradeMenu.r()).partnerConfirmStatus) == STATUS_CANCEL
        {
            PrintTradeMessage(MSG_CANCELED);
            crate::gl!((sTradeMenu.r()).linkData[0] = LINKCMD_PLAYER_CANCEL_TRADE);
            crate::gl!((sTradeMenu.r()).linkData[1] = 0);
            QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
            crate::gl!((sTradeMenu.r()).playerConfirmStatus = STATUS_NONE);
            crate::gl!((sTradeMenu.r()).partnerConfirmStatus = STATUS_NONE);
            crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
        }
    }
}
fn _SetLinkData(mut linkData: crate::global::Loan<'_, u16>, linkCmd: u16, cursorPosition: u16) {
    *linkData = linkCmd;
    *linkData.at(1) = cursorPosition;
    QueueAction(QUEUE_DELAY_DATA, QUEUE_SEND_DATA);
}
fn SetLinkData(linkCmd: u16, cursorPosition: u16) {
    _SetLinkData(
        crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).linkData[0])),
        linkCmd,
        cursorPosition,
    );
}
pub(crate) fn CB1_UpdateLink() {
    let mpId: u8 = GetMultiplayerId();
    let mut status: u8 = 0;
    if ({
        status = _GetBlockReceivedStatus() as u8;
        status
    }) != 0
    {
        if mpId == 0 {
            Leader_ReadLinkBuffer(mpId, status);
        } else {
            Follower_ReadLinkBuffer(mpId, status);
        }
    }
    if mpId == 0 {
        Leader_HandleCommunication();
    }
}
fn GetNewCursorPosition(oldPosition: u8, direction: u8) -> u8 {
    let mut newPosition: u8 = 0;
    for i in 0..PARTY_SIZE {
        if crate::gl!(
            (sTradeMenu.r()).optionsActive[sCursorMoveDestinations[oldPosition][direction][i]]
        ) == TRUE
        {
            newPosition = sCursorMoveDestinations[oldPosition][direction][i];
            break;
        }
    }
    newPosition
}
fn TradeMenuMoveCursor(mut cursorPosition: crate::global::Loan<'_, u8>, direction: u8) {
    let newPosition: u8 = GetNewCursorPosition(*cursorPosition, direction);
    if newPosition == 12 {
        StartSpriteAnim(
            {
                let gl_i0 = crate::gl!((sTradeMenu.r()).cursorSpriteId);
                crate::gl!(&gSprites[gl_i0])
            },
            CURSOR_ANIM_ON_CANCEL,
        );
        {
            let gl_i1 = crate::gl!((sTradeMenu.r()).cursorSpriteId);
            crate::gl!(gSprites[gl_i1].x = 224)
        };
        {
            let gl_i2 = crate::gl!((sTradeMenu.r()).cursorSpriteId);
            crate::gl!(gSprites[gl_i2].y = DISPLAY_HEIGHT as i16)
        };
    } else {
        StartSpriteAnim(
            {
                let gl_i3 = crate::gl!((sTradeMenu.r()).cursorSpriteId);
                crate::gl!(&gSprites[gl_i3])
            },
            CURSOR_ANIM_NORMAL,
        );
        {
            let gl_i4 = crate::gl!((sTradeMenu.r()).cursorSpriteId);
            crate::gl!(gSprites[gl_i4].x = sTradeMonSpriteCoords[newPosition][0] as i16 * 8 + 32)
        };
        {
            let gl_i5 = crate::gl!((sTradeMenu.r()).cursorSpriteId);
            crate::gl!(gSprites[gl_i5].y = sTradeMonSpriteCoords[newPosition][1] as i16 * 8)
        };
    }
    if *cursorPosition != newPosition {
        PlaySE(SE_SELECT);
    }
    *cursorPosition = newPosition;
}
fn SetReadyToTrade() {
    PrintTradeMessage(MSG_STANDBY);
    crate::gl!((sTradeMenu.r()).callbackId = CB_IDLE);
    if GetMultiplayerId() == 1 {
        SetLinkData(
            LINKCMD_READY_TO_TRADE,
            crate::gl!((sTradeMenu.r()).cursorPosition) as u16,
        );
    } else {
        crate::gl!((sTradeMenu.r()).playerSelectStatus = STATUS_READY);
    }
}
fn CB_ProcessMenuInput() {
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        TradeMenuMoveCursor(
            crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).cursorPosition)),
            0,
        );
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        TradeMenuMoveCursor(
            crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).cursorPosition)),
            1,
        );
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
        TradeMenuMoveCursor(
            crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).cursorPosition)),
            2,
        );
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
        TradeMenuMoveCursor(
            crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).cursorPosition)),
            3,
        );
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        if crate::gl!((sTradeMenu.r()).cursorPosition) < PARTY_SIZE as u8 {
            DrawTextBorderOuter(1, 1, 14);
            FillWindowPixelBuffer(1, 17);
            PrintMenuTable(1, 2, crate::global::Link::first(&sSelectTradeMonActions));
            InitMenuInUpperLeftCornerNormal(1, 2, 0);
            PutWindowTilemap(1);
            CopyWindowToVram(1, COPYWIN_FULL);
            crate::gl!((sTradeMenu.r()).callbackId = CB_SELECTED_MON);
        } else if crate::gl!((sTradeMenu.r()).cursorPosition) < 12 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeMenu.r()).callbackId = CB_SHOW_MON_SUMMARY);
        } else if crate::gl!((sTradeMenu.r()).cursorPosition) == 12 {
            CreateYesNoMenu(
                crate::global::Rom::of(&*sTradeYesNoWindowTemplate)
                    .link()
                    .r(),
                1,
                14,
                0,
            );
            crate::gl!((sTradeMenu.r()).callbackId = CB_CANCEL_TRADE_PROMPT);
            DrawBottomRowText(
                sActionTexts[4],
                crate::global::Link::<u8>::video(
                    ((OBJ_VRAM0 + crate::gl!((sTradeMenu.r()).bottomTextTileStart) as i32 * 32)
                        as usize as *mut c_void) as usize,
                ),
                24,
            );
        }
    }
}
fn RedrawChooseAPokemonWindow() {
    PrintTradePartnerPartyNicknames();
    crate::gl!((sTradeMenu.r()).callbackId = CB_MAIN_MENU);
    crate::gl!(gSprites[crate::gl!((sTradeMenu.r()).cursorSpriteId)].set_invisible(FALSE as u16));
    DrawBottomRowText(
        sActionTexts[1],
        crate::global::Link::<u8>::video(
            ((OBJ_VRAM0 + crate::gl!((sTradeMenu.r()).bottomTextTileStart) as i32 * 32) as usize
                as *mut c_void) as usize,
        ),
        24,
    );
}
fn CB_ProcessSelectedMonInput() {
    match Menu_ProcessInputNoWrap() {
        MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            RedrawChooseAPokemonWindow();
        }
        MENU_NOTHING_CHOSEN => {}
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeMenu.r()).callbackId = CB_SHOW_MON_SUMMARY);
        }
        1 => {
            match CanTradeSelectedMon(
                crate::global::Loan::to(crate::gl!(&gPlayerParty[0])),
                gPlayerPartyCount.get() as i32,
                crate::gl!((sTradeMenu.r()).cursorPosition) as i32,
            ) {
                CAN_TRADE_MON => {
                    SetReadyToTrade();
                    crate::gl!(
                        gSprites[crate::gl!((sTradeMenu.r()).cursorSpriteId)]
                            .set_invisible(TRUE as u16)
                    );
                }
                1 => {
                    QueueAction(QUEUE_DELAY_MSG, QUEUE_ONLY_MON2);
                    crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
                }
                2 | CANT_TRADE_INVALID_MON => {
                    QueueAction(QUEUE_DELAY_MSG, QUEUE_MON_CANT_BE_TRADED);
                    crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
                }
                3 | CANT_TRADE_PARTNER_EGG_YET => {
                    QueueAction(QUEUE_DELAY_MSG, QUEUE_EGG_CANT_BE_TRADED);
                    crate::gl!((sTradeMenu.r()).callbackId = CB_HANDLE_TRADE_CANCELED);
                }
                _ => {}
            }
        }
        _ => {}
    }
}
fn CB_ChooseMonAfterButtonPress() {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        PlaySE(SE_SELECT);
        RedrawChooseAPokemonWindow();
    }
}
fn CB_ShowTradeMonSummaryScreen() {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!((sTradeMenu.r()).cursorPosition) < PARTY_SIZE as u8 {
            ShowPokemonSummaryScreen(
                SUMMARY_MODE_LOCK_MOVES,
                crate::global::Loan::to(crate::gl!(&gPlayerParty[0])).cast(),
                crate::gl!((sTradeMenu.r()).cursorPosition),
                crate::gl!((sTradeMenu.r()).partyCounts[0]) - 1,
                Some(CB2_ReturnToTradeMenu),
            );
        } else {
            ShowPokemonSummaryScreen(
                SUMMARY_MODE_LOCK_MOVES,
                crate::global::Loan::to(crate::gl!(&gEnemyParty[0])).cast(),
                crate::gl!((sTradeMenu.r()).cursorPosition) - PARTY_SIZE as u8,
                crate::gl!((sTradeMenu.r()).partyCounts[1]) - 1,
                Some(CB2_ReturnToTradeMenu),
            );
        }
        FreeAllWindowBuffers();
    }
}
fn CheckValidityOfTradeMons(
    aliveMons: crate::global::Loan<'_, u8>,
    playerPartyCount: u8,
    playerMonIdx: u8,
    mut partnerMonIdx: u8,
) -> u8 {
    let mut hasLiveMon: u8 = 0;
    for i in 0..(playerPartyCount as i32) {
        if playerMonIdx as i32 != i {
            hasLiveMon += *aliveMons.at(i);
        }
    }
    partnerMonIdx = (partnerMonIdx as i32 % 6) as u8;
    let partnerSpecies: u16 =
        GetMonData2(crate::gl!(&gEnemyParty[partnerMonIdx]), MON_DATA_SPECIES) as u16;
    if (partnerSpecies == SPECIES_DEOXYS as u16 || partnerSpecies == SPECIES_MEW as u16)
        && GetMonData2(
            crate::gl!(&gEnemyParty[partnerMonIdx]),
            MON_DATA_MODERN_FATEFUL_ENCOUNTER,
        ) == 0
    {
        return PARTNER_MON_INVALID;
    }
    if IsNationalPokedexEnabled() == 0
        && (crate::gl!((sTradeMenu.r()).isEgg[1][partnerMonIdx]) != 0
            || IsSpeciesInHoennDex(partnerSpecies) == 0)
    {
        return PARTNER_MON_INVALID;
    }
    if hasLiveMon != 0 {
        hasLiveMon = BOTH_MONS_VALID;
    }
    hasLiveMon
}
fn CheckMonsBeforeTrade() -> u32 {
    let mut aliveMons: CArray<u8, 12> = zeroed();
    for i in 0..(crate::gl!((sTradeMenu.r()).partyCounts[0]) as i32) {
        aliveMons[i] = crate::gl!((sTradeMenu.r()).isLiveMon[0][i]);
    }
    match CheckValidityOfTradeMons(
        crate::global::Loan::items(&mut aliveMons),
        crate::gl!((sTradeMenu.r()).partyCounts[0]),
        crate::gl!((sTradeMenu.r()).cursorPosition),
        crate::gl!((sTradeMenu.r()).partnerCursorPosition),
    ) {
        PLAYER_MON_INVALID => {
            QueueAction(QUEUE_DELAY_MSG, QUEUE_ONLY_MON2);
            SetLinkData(LINKCMD_READY_CANCEL_TRADE, 0);
        }
        BOTH_MONS_VALID => {
            QueueAction(QUEUE_DELAY_MSG, QUEUE_STANDBY);
            SetLinkData(LINKCMD_INIT_BLOCK, 0);
        }
        PARTNER_MON_INVALID => {
            QueueAction(QUEUE_DELAY_MSG, QUEUE_FRIENDS_MON_CANT_BE_TRADED);
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn CB_ProcessConfirmTradeInput() {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            if CheckMonsBeforeTrade() == 0 {
                crate::gl!((sTradeMenu.r()).callbackId = CB_IDLE);
            } else {
                crate::gl!((sTradeMenu.r()).callbackId = CB_PARTNER_MON_INVALID);
            }
            PutWindowTilemap(17);
        }
        1 | MENU_B_PRESSED => {
            QueueAction(QUEUE_DELAY_MSG, QUEUE_STANDBY);
            if IsLinkTradeTaskFinished() != 0 {
                SetLinkData(LINKCMD_READY_CANCEL_TRADE, 0);
            }
            crate::gl!((sTradeMenu.r()).callbackId = CB_IDLE);
            PutWindowTilemap(17);
        }
        _ => {}
    }
}
fn RestoreNicknamesCoveredByYesNo() {
    let mut i: i32 = 0;
    while i < crate::gl!((sTradeMenu.r()).partyCounts[1]) as i32 - 4 {
        PutWindowTilemap(i as u8 + 12);
        CopyWindowToVram(i as u8 + 12, COPYWIN_MAP);
        i += 1;
    }
}
fn CB_ProcessCancelTradeInput() {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            PrintTradeMessage(MSG_WAITING_FOR_FRIEND);
            SetLinkData(LINKCMD_REQUEST_CANCEL, 0);
            crate::gl!(
                gSprites[crate::gl!((sTradeMenu.r()).cursorSpriteId)].set_invisible(TRUE as u16)
            );
            crate::gl!((sTradeMenu.r()).callbackId = CB_IDLE);
            RestoreNicknamesCoveredByYesNo();
        }
        1 | MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            RedrawChooseAPokemonWindow();
        }
        _ => {}
    }
}
fn CB_SetSelectedMons() {
    if GetMultiplayerId() == 0 {
        rbox_fill_rectangle(0);
        SetSelectedMon(crate::gl!((sTradeMenu.r()).cursorPosition));
        SetSelectedMon(crate::gl!((sTradeMenu.r()).partnerCursorPosition));
    }
    crate::gl!((sTradeMenu.r()).callbackId = CB_PRINT_IS_THIS_OKAY);
}
fn CB_PrintIsThisTradeOkay() {
    if crate::gl!((sTradeMenu.r()).drawSelectedMonState[0]) == DRAW_SELECTED_FINISH
        && crate::gl!((sTradeMenu.r()).drawSelectedMonState[1]) == DRAW_SELECTED_FINISH
    {
        PrintIsThisTradeOkay();
        crate::gl!((sTradeMenu.r()).callbackId = CB_INIT_CONFIRM_TRADE_PROMPT);
    }
}
fn CB_InitConfirmTradePrompt() {
    crate::gl!((sTradeMenu.r()).timer += 1);
    if crate::gl!((sTradeMenu.r()).timer) > 120 {
        CreateYesNoMenu(
            crate::global::Rom::of(&*sTradeYesNoWindowTemplate)
                .link()
                .r(),
            1,
            14,
            0,
        );
        crate::gl!((sTradeMenu.r()).timer = 0);
        crate::gl!((sTradeMenu.r()).callbackId = CB_CONFIRM_TRADE_PROMPT);
    }
}
fn CB_HandleTradeCanceled() {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        rbox_fill_rectangle(0);
        rbox_fill_rectangle(1);
        for i in 0..4i32 {
            FillWindowPixelBuffer(i as u8 + 14, 0);
            rbox_fill_rectangle(i as u8 + 14);
        }
        RedrawPartyWindow(TRADE_PLAYER);
        RedrawPartyWindow(TRADE_PARTNER);
        crate::gl!((sTradeMenu.r()).callbackId = CB_MAIN_MENU);
        crate::gl!(
            gSprites[crate::gl!((sTradeMenu.r()).cursorSpriteId)].set_invisible(FALSE as u16)
        );
    }
}
fn CB_InitExitCanceledTrade() {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if gWirelessCommType.get() != 0 {
            SetLinkStandbyCallback();
        } else {
            SetCloseLinkCallbackAndType(12);
        }
        crate::gl!((sTradeMenu.r()).callbackId = CB_EXIT_CANCELED_TRADE);
    }
}
fn CB_ExitCanceledTrade() {
    if gWirelessCommType.get() != 0 {
        if IsLinkTradeTaskFinished() != 0 && GetNumQueuedActions() == 0 {
            Free(crate::gl!(sMenuTextTileBuffer).cast());
            Free(sTradeMenu.link().cast());
            FreeAllWindowBuffers();
            DestroyWirelessStatusIndicatorSprite();
            SetMainCallback2(Some(CB2_ReturnToFieldFromMultiplayer));
        }
    } else {
        if gReceivedRemoteLinkPlayers.get() == 0 {
            Free(crate::gl!(sMenuTextTileBuffer).cast());
            Free(sTradeMenu.link().cast());
            FreeAllWindowBuffers();
            SetMainCallback2(Some(CB2_ReturnToFieldFromMultiplayer));
        }
    }
}
fn CB_WaitToStartRfuTrade() {
    if Rfu_SetLinkRecovery(0) == 0 && GetNumQueuedActions() == 0 {
        SetLinkStandbyCallback();
        crate::gl!((sTradeMenu.r()).callbackId = CB_START_LINK_TRADE);
    }
}
fn CB_PartnersMonWasInvalid() {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        SetLinkData(LINKCMD_READY_CANCEL_TRADE, 0);
        crate::gl!((sTradeMenu.r()).callbackId = CB_IDLE);
    }
}
fn RunTradeMenuCallback() {
    match crate::gl!((sTradeMenu.r()).callbackId) {
        CB_MAIN_MENU => {
            CB_ProcessMenuInput();
        }
        CB_SELECTED_MON => {
            CB_ProcessSelectedMonInput();
        }
        CB_SHOW_MON_SUMMARY => {
            CB_ShowTradeMonSummaryScreen();
        }
        CB_CONFIRM_TRADE_PROMPT => {
            CB_ProcessConfirmTradeInput();
        }
        CB_CANCEL_TRADE_PROMPT => {
            CB_ProcessCancelTradeInput();
        }
        CB_SET_SELECTED_MONS => {
            CB_SetSelectedMons();
        }
        CB_PRINT_IS_THIS_OKAY => {
            CB_PrintIsThisTradeOkay();
        }
        CB_HANDLE_TRADE_CANCELED => {
            CB_HandleTradeCanceled();
        }
        CB_FADE_TO_START_TRADE => {
            CB_FadeToStartTrade();
        }
        CB_WAIT_TO_START_TRADE => {
            CB_WaitToStartTrade();
        }
        CB_INIT_EXIT_CANCELED_TRADE => {
            CB_InitExitCanceledTrade();
        }
        CB_EXIT_CANCELED_TRADE => {
            CB_ExitCanceledTrade();
        }
        CB_START_LINK_TRADE => {
            CB_StartLinkTrade();
        }
        CB_INIT_CONFIRM_TRADE_PROMPT => {
            CB_InitConfirmTradePrompt();
        }
        CB_UNUSED_CLOSE_MSG => {
            CB_ChooseMonAfterButtonPress();
        }
        CB_WAIT_TO_START_RFU_TRADE => {
            CB_WaitToStartRfuTrade();
        }
        CB_PARTNER_MON_INVALID => {
            CB_PartnersMonWasInvalid();
        }
        _ => {}
    }
}
fn SetSelectedMon(cursorPosition: u8) {
    let whichParty: u8 = (cursorPosition as i32 / 6) as u8;
    if crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty]) == 0 {
        crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty] = 1);
        crate::gl!((sTradeMenu.r()).selectedMonIdx[whichParty] = cursorPosition);
    }
}
fn DrawSelectedMonScreen(whichParty: u8) {
    let mut nickname: CArray<u8, 20> = zeroed();
    let mut movesString: CArray<u8, 56> = zeroed();
    let mut i: u8 = 0;
    let selectedMonIdx: u8 = crate::gl!((sTradeMenu.r()).selectedMonIdx[whichParty]);
    let mut selectedMonParty: u8 = TRADE_PARTNER;
    if crate::gl!((sTradeMenu.r()).selectedMonIdx[whichParty]) < PARTY_SIZE as u8 {
        selectedMonParty = TRADE_PLAYER;
    }
    let partyIdx: u8 = (selectedMonIdx as i32 % 6) as u8;
    let mut nameStringWidth: i8 = 0;
    match crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty]) {
        1 => {
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[whichParty]) {
                crate::gl!(
                    gSprites[crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][i])]
                        .set_invisible(TRUE as u16)
                );
                i += 1;
            }
            for i in 0..(PARTY_SIZE as u8) {
                ClearWindowTilemap(i + (whichParty * PARTY_SIZE as u8 + 2));
            }
            crate::gl!(
                gSprites[crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx])]
                    .set_invisible(FALSE as u16)
            );
            {
                let gl_i6 = crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(gSprites[gl_i6].data[0] = 20)
            };
            {
                let gl_i7 = crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(
                    gSprites[gl_i7].data[2] =
                        ((sTradeMonSpriteCoords[selectedMonParty as i32 * PARTY_SIZE][0] as i32
                            + sTradeMonSpriteCoords[selectedMonParty as i32 * PARTY_SIZE + 1][0]
                                as i32)
                            / 2) as i16
                            * 8
                            + 14
                )
            };
            {
                let gl_i8 = crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(
                    gSprites[gl_i8].data[4] =
                        sTradeMonSpriteCoords[selectedMonParty as i32 * PARTY_SIZE][1] as i16 * 8
                            - 12
                )
            };
            StoreSpriteCallbackInData6(
                {
                    let gl_i9 =
                        crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                    crate::gl!(&gSprites[gl_i9])
                },
                Some(SpriteCB_MonIcon),
            );
            crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty] += 1);
            Trade_MoveSelectedMonToTarget({
                let gl_i10 =
                    crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(&gSprites[gl_i10])
            });
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::global::Rom::of(&*sTradePartyBoxTilemap)
                    .link()
                    .cast(),
                whichParty * 15,
                0,
                15,
                17,
                0,
            );
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(0);
            if selectedMonParty == TRADE_PLAYER {
                PrintTradePartnerPartyNicknames();
            }
        }
        2 => {
            if ({
                let gl_i11 =
                    crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(gSprites[gl_i11].callback)
            }) == Some(SpriteCB_MonIcon as fn(crate::global::Ref<Sprite>))
            {
                crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty] = 3);
            }
        }
        3 => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::global::Rom::of(&*sTradeMovesBoxTilemap)
                    .link()
                    .cast(),
                selectedMonParty * 15,
                0,
                15,
                17,
                0,
            );
            CopyBgTilemapBufferToVram(1);
            {
                let gl_i12 =
                    crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(
                    gSprites[gl_i12].x =
                        ((sTradeMonSpriteCoords[selectedMonParty as i32 * PARTY_SIZE][0] as i32
                            + sTradeMonSpriteCoords[selectedMonParty as i32 * PARTY_SIZE + 1][0]
                                as i32)
                            / 2) as i16
                            * 8
                            + 14
                )
            };
            {
                let gl_i13 =
                    crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(
                    gSprites[gl_i13].y =
                        sTradeMonSpriteCoords[selectedMonParty as i32 * PARTY_SIZE][1] as i16 * 8
                            - 12
                )
            };
            {
                let gl_i14 =
                    crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(gSprites[gl_i14].x2 = 0)
            };
            {
                let gl_i15 =
                    crate::gl!((sTradeMenu.r()).partySpriteIds[selectedMonParty][partyIdx]);
                crate::gl!(gSprites[gl_i15].y2 = 0)
            };
            nameStringWidth = GetMonNicknameWidth(
                crate::global::Loan::items(&mut nickname),
                selectedMonParty,
                partyIdx,
            ) as i8;
            AddTextPrinterParameterized3(
                whichParty * 2 + 14,
                FONT_SMALL,
                ((80 - nameStringWidth as i32) / 2) as u8,
                4,
                crate::global::Link::first(&sTradeTextColors),
                0,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(nickname.as_mut_ptr())
                },
            );
            BufferMovesString(
                crate::global::Loan::items(&mut movesString),
                selectedMonParty,
                partyIdx,
            );
            AddTextPrinterParameterized4(
                whichParty * 2 + 15,
                FONT_NORMAL,
                0,
                0,
                0,
                0,
                crate::global::Link::first(&sTradeTextColors),
                0,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(movesString.as_mut_ptr())
                },
            );
            PutWindowTilemap(whichParty * 2 + 14);
            CopyWindowToVram(whichParty * 2 + 14, COPYWIN_FULL);
            PutWindowTilemap(whichParty * 2 + 15);
            CopyWindowToVram(whichParty * 2 + 15, COPYWIN_FULL);
            crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty] += 1);
        }
        4 => {
            PrintLevelAndGender(
                whichParty,
                partyIdx,
                sSelectedMonLevelGenderCoords[whichParty][0] + 4,
                sSelectedMonLevelGenderCoords[whichParty][1] + 1,
                sSelectedMonLevelGenderCoords[whichParty][0],
                sSelectedMonLevelGenderCoords[whichParty][1],
            );
            crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty] += 1);
        }
        _ => {}
    }
}
fn GetMonNicknameWidth(str: crate::global::Loan<'_, u8>, whichParty: u8, partyIdx: u8) -> u8 {
    let mut nickname: CArray<u8, 11> = zeroed();
    if whichParty == TRADE_PLAYER {
        GetMonData3(
            crate::gl!(&gPlayerParty[partyIdx]),
            MON_DATA_NICKNAME,
            crate::global::Loan::items(&mut nickname),
        );
    } else {
        GetMonData3(
            crate::gl!(&gEnemyParty[partyIdx]),
            MON_DATA_NICKNAME,
            crate::global::Loan::items(&mut nickname),
        );
    }
    StringCopy_Nickname(str, crate::global::Loan::items(&mut nickname));
    GetStringWidth(
        FONT_SMALL,
        str,
        GetFontAttribute(FONT_SMALL, FONTATTR_LETTER_SPACING) as i16,
    ) as u8
}
fn BufferMovesString(str: crate::global::Loan<'_, u8>, whichParty: u8, partyIdx: u8) {
    let mut moves: CArray<u16, 4> = zeroed();
    let mut i: u16 = 0;
    if crate::gl!((sTradeMenu.r()).isEgg[whichParty][partyIdx]) == 0 {
        i = 0;
        while i < MAX_MON_MOVES as u16 {
            if whichParty == TRADE_PLAYER {
                moves[i] = GetMonData3(
                    crate::gl!(&gPlayerParty[partyIdx]),
                    i as i32 + MON_DATA_MOVE1,
                    crate::global::Link::NULL,
                ) as u16;
            } else {
                moves[i] = GetMonData3(
                    crate::gl!(&gEnemyParty[partyIdx]),
                    i as i32 + MON_DATA_MOVE1,
                    crate::global::Link::NULL,
                ) as u16;
            }
            i += 1;
        }
        StringCopy(str, crate::global::Link::first(&sText_EmptyString));
        for i in 0..(MAX_MON_MOVES as u16) {
            if moves[i] != MOVE_NONE {
                StringAppend(
                    str,
                    crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                            &crate::data::data_tables::gMoveNames,
                        ))[moves[i]],
                    ),
                );
            }
            StringAppend(str, crate::global::Link::first(&sText_NewLine));
        }
    } else {
        StringCopy(str, crate::global::Link::first(&sText_EmptyString));
        StringAppend(str, crate::global::Link::first(&sText_FourQuestionMarks));
    }
}
fn PrintPartyMonNickname(whichParty: u8, mut windowId: u8, nickname: crate::global::Link<u8>) {
    windowId += whichParty * PARTY_SIZE as u8 + 2;
    let xPos: u8 = GetStringCenterAlignXOffset(FONT_SMALL as i32, nickname, 64) as u8;
    AddTextPrinterParameterized3(
        windowId,
        FONT_SMALL,
        xPos,
        4,
        crate::global::Link::first(&sTradeTextColors),
        0,
        nickname,
    );
    PutWindowTilemap(windowId);
    CopyWindowToVram(windowId, COPYWIN_FULL);
}
fn PrintPartyNicknames(whichParty: u8) {
    let mut nickname: CArray<u8, 20> = zeroed();
    let mut str: CArray<u8, 32> = zeroed();
    let party: crate::global::Loan<'_, Pokemon> = if whichParty == TRADE_PLAYER {
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0]))
    } else {
        crate::global::Loan::to(crate::gl!(&gEnemyParty[0]))
    };
    let mut i: u8 = 0;
    while i < crate::gl!((sTradeMenu.r()).partyCounts[whichParty]) {
        GetMonData3(
            (party.at(i)).r(),
            MON_DATA_NICKNAME,
            crate::global::Loan::items(&mut nickname),
        );
        StringCopy_Nickname(
            unsafe {
                /* SAFETY: a local, which `StringCopy_Nickname` doesn't keep. */
                crate::global::Link::new(str.as_mut_ptr())
            },
            crate::global::Loan::items(&mut nickname),
        );
        PrintPartyMonNickname(whichParty, i, unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        });
        i += 1;
    }
}
fn PrintLevelAndGender(whichParty: u8, monIdx: u8, x: u8, y: u8, width: u8, height: u8) {
    let mut level: u8 = 0;
    let mut symbolTile: u32 = 0;
    let mut gender: u8 = 0;
    let mut nickname: CArray<u8, 11> = zeroed();
    CopyToBgTilemapBufferRect_ChangePalette(
        1,
        {
            crate::global::Link::<u16>::table(&crate::data::graphics::gTradeMenuMonBox_Tilemap)
                .cast()
        },
        width,
        height,
        6,
        3,
        0,
    );
    CopyBgTilemapBufferToVram(1);
    if whichParty == TRADE_PLAYER {
        level = GetMonData3(
            crate::gl!(&gPlayerParty[monIdx]),
            MON_DATA_LEVEL,
            crate::global::Link::NULL,
        ) as u8;
    } else {
        level = GetMonData3(
            crate::gl!(&gEnemyParty[monIdx]),
            MON_DATA_LEVEL,
            crate::global::Link::NULL,
        ) as u8;
    }
    if crate::gl!((sTradeMenu.r()).isEgg[whichParty][monIdx]) == 0 {
        if level as i32 / 10 != 0 {
            crate::gl!(
                (sTradeMenu.r()).tilemapBuffer[x as i32 + y as i32 * 32] =
                    (level as i32 / 10) as u16 + 0x60
            );
        }
        crate::gl!(
            (sTradeMenu.r()).tilemapBuffer[x as i32 + y as i32 * 32 + 1] =
                (level as i32 % 10) as u16 + 0x70
        );
    } else {
        crate::gl!(
            (sTradeMenu.r()).tilemapBuffer[x as i32 + y as i32 * 32 - 32] =
                crate::gl!((sTradeMenu.r()).tilemapBuffer[x as i32 + y as i32 * 32 - 33])
        );
        crate::gl!(
            (sTradeMenu.r()).tilemapBuffer[x as i32 + y as i32 * 32 - 31] =
                crate::gl!((sTradeMenu.r()).tilemapBuffer[x as i32 + y as i32 * 32 - 36]) | 0x400
        );
    }
    if crate::gl!((sTradeMenu.r()).isEgg[whichParty][monIdx]) != 0 {
        symbolTile = 0x480;
    } else {
        if whichParty == TRADE_PLAYER {
            gender = GetMonGender(crate::gl!(&gPlayerParty[monIdx]));
            GetMonData3(
                crate::gl!(&gPlayerParty[monIdx]),
                MON_DATA_NICKNAME,
                crate::global::Loan::items(&mut nickname),
            );
        } else {
            gender = GetMonGender(crate::gl!(&gEnemyParty[monIdx]));
            GetMonData3(
                crate::gl!(&gEnemyParty[monIdx]),
                MON_DATA_NICKNAME,
                crate::global::Loan::items(&mut nickname),
            );
        }
        match gender {
            MON_MALE => {
                symbolTile =
                    (if NameHasGenderSymbol(crate::global::Loan::items(&mut nickname), MON_MALE)
                        == 0
                    {
                        0x84
                    } else {
                        0x83
                    }) as u32;
            }
            MON_FEMALE => {
                symbolTile =
                    (if NameHasGenderSymbol(crate::global::Loan::items(&mut nickname), MON_FEMALE)
                        == 0
                    {
                        0x85
                    } else {
                        0x83
                    }) as u32;
            }
            _ => {
                symbolTile = 0x83;
            }
        }
    }
    crate::gl!(
        (sTradeMenu.r()).tilemapBuffer[(y as i32 - 1) * 32 + x as i32 + 1] = symbolTile as u16
    );
}
fn PrintPartyLevelsAndGenders(whichParty: u8) {
    let mut i: i32 = 0;
    while i < crate::gl!((sTradeMenu.r()).partyCounts[whichParty]) as i32 {
        let j: i32 = i + PARTY_SIZE * whichParty as i32;
        PrintLevelAndGender(
            whichParty,
            i as u8,
            sTradeMonLevelCoords[j][0],
            sTradeMonLevelCoords[j][1],
            sTradeMonBoxCoords[j][0],
            sTradeMonBoxCoords[j][1],
        );
        i += 1;
    }
}
fn ShowTradePartyMonIcons(whichParty: u8) {
    let mut i: i32 = 0;
    while i < crate::gl!((sTradeMenu.r()).partyCounts[whichParty]) as i32 {
        crate::gl!(
            gSprites[crate::gl!((sTradeMenu.r()).partySpriteIds[whichParty][i])]
                .set_invisible(FALSE as u16)
        );
        {
            let gl_i16 = crate::gl!((sTradeMenu.r()).partySpriteIds[whichParty][i]);
            crate::gl!(
                gSprites[gl_i16].x =
                    sTradeMonSpriteCoords[whichParty as i32 * PARTY_SIZE + i][0] as i16 * 8 + 14
            )
        };
        {
            let gl_i17 = crate::gl!((sTradeMenu.r()).partySpriteIds[whichParty][i]);
            crate::gl!(
                gSprites[gl_i17].y =
                    sTradeMonSpriteCoords[whichParty as i32 * PARTY_SIZE + i][1] as i16 * 8 - 12
            )
        };
        {
            let gl_i18 = crate::gl!((sTradeMenu.r()).partySpriteIds[whichParty][i]);
            crate::gl!(gSprites[gl_i18].x2 = 0)
        };
        {
            let gl_i19 = crate::gl!((sTradeMenu.r()).partySpriteIds[whichParty][i]);
            crate::gl!(gSprites[gl_i19].y2 = 0)
        };
        i += 1;
    }
}
fn PrintTradePartnerPartyNicknames() {
    rbox_fill_rectangle(1);
    PrintPartyNicknames(TRADE_PARTNER);
}
fn RedrawPartyWindow(whichParty: u8) {
    CopyToBgTilemapBufferRect_ChangePalette(
        1,
        crate::global::Rom::of(&*sTradePartyBoxTilemap)
            .link()
            .cast(),
        whichParty * 15,
        0,
        15,
        17,
        0,
    );
    CopyBgTilemapBufferToVram(1);
    PrintPartyLevelsAndGenders(whichParty);
    PrintPartyNicknames(whichParty);
    ShowTradePartyMonIcons(whichParty);
    DrawBottomRowText(
        sActionTexts[1],
        crate::global::Link::<u8>::video(
            ((OBJ_VRAM0 + crate::gl!((sTradeMenu.r()).bottomTextTileStart) as i32 * 32) as usize
                as *mut c_void) as usize,
        ),
        24,
    );
    crate::gl!((sTradeMenu.r()).drawSelectedMonState[whichParty] = 0);
}
pub(crate) fn Task_DrawSelectionSummary(taskId: u8) {
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
    CopyBgTilemapBufferToVram(0);
}
pub(crate) fn Task_DrawSelectionTrade(taskId: u8) {
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
    CopyBgTilemapBufferToVram(0);
}
fn QueueAction(delay: u16, actionId: u8) {
    for i in 0..4i32 {
        if crate::gl!((sTradeMenu.r()).queuedActions[i].active) == 0 {
            crate::gl!((sTradeMenu.r()).queuedActions[i].delay = delay);
            crate::gl!((sTradeMenu.r()).queuedActions[i].actionId = actionId);
            crate::gl!((sTradeMenu.r()).queuedActions[i].active = TRUE);
            break;
        }
    }
}
fn GetNumQueuedActions() -> u32 {
    let mut numActions: u32 = 0;
    for i in 0..4i32 {
        numActions += crate::gl!((sTradeMenu.r()).queuedActions[i].active) as u32;
    }
    numActions
}
fn DoQueuedActions() {
    for i in 0..4i32 {
        if crate::gl!((sTradeMenu.r()).queuedActions[i].active) != 0 {
            if crate::gl!((sTradeMenu.r()).queuedActions[i].delay) != 0 {
                crate::gl!((sTradeMenu.r()).queuedActions[i].delay -= 1);
            } else {
                match crate::gl!((sTradeMenu.r()).queuedActions[i].actionId) {
                    QUEUE_SEND_DATA => {
                        SendLinkData(
                            crate::global::Loan::to(crate::gl!(&(sTradeMenu.r()).linkData[0]))
                                .cast(),
                            20,
                        );
                    }
                    QUEUE_STANDBY => {
                        PrintTradeMessage(MSG_STANDBY);
                    }
                    QUEUE_ONLY_MON1 => {
                        PrintTradeMessage(MSG_ONLY_MON1);
                    }
                    QUEUE_ONLY_MON2 | QUEUE_UNUSED1 | QUEUE_UNUSED2 => {
                        PrintTradeMessage(MSG_ONLY_MON2);
                    }
                    QUEUE_MON_CANT_BE_TRADED => {
                        PrintTradeMessage(MSG_MON_CANT_BE_TRADED);
                    }
                    QUEUE_EGG_CANT_BE_TRADED => {
                        PrintTradeMessage(MSG_EGG_CANT_BE_TRADED);
                    }
                    QUEUE_FRIENDS_MON_CANT_BE_TRADED => {
                        PrintTradeMessage(MSG_FRIENDS_MON_CANT_BE_TRADED);
                    }
                    _ => {}
                }
                crate::gl!((sTradeMenu.r()).queuedActions[i].active = FALSE);
            }
        }
    }
}
fn PrintTradeMessage(messageId: u8) {
    FillWindowPixelBuffer(0, 17);
    AddTextPrinterParameterized(
        0,
        FONT_NORMAL,
        sMessages[messageId],
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    DrawTextBorderOuter(0, 20, 12);
    PutWindowTilemap(0);
    CopyWindowToVram(0, COPYWIN_FULL);
}
fn LoadUISpriteGfx() -> u8 {
    let mut sheet: SpriteSheet = zeroed();
    if crate::gl!((sTradeMenu.r()).timer) < NUM_MENU_TEXT_SPRITES {
        sheet.data = crate::gl!(sMenuTextTileBuffers[crate::gl!((sTradeMenu.r()).timer)]).cast();
        sheet.size = 0x100;
        sheet.tag = GFXTAG_MENU_TEXT + crate::gl!((sTradeMenu.r()).timer) as u16;
    }
    match crate::gl!((sTradeMenu.r()).timer) {
        0
        | GFXTAG_PLAYER_NAME_M
        | GFXTAG_PLAYER_NAME_R
        | 3
        | GFXTAG_PARTNER_NAME_M
        | GFXTAG_PARTNER_NAME_R
        | 6
        | 7 => {
            LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
            crate::gl!((sTradeMenu.r()).timer += 1);
        }
        8 => {
            crate::gl!(
                (sTradeMenu.r()).bottomTextTileStart =
                    LoadSpriteSheet(crate::global::Loan::of(&mut sheet))
            );
            crate::gl!((sTradeMenu.r()).timer += 1);
        }
        GFXTAG_CHOOSE_PKMN_M
        | GFXTAG_CHOOSE_PKMN_R
        | GFXTAG_CHOOSE_PKMN_EMPTY_1
        | GFXTAG_CHOOSE_PKMN_EMPTY_2
        | GFXTAG_CHOOSE_PKMN_EMPTY_3 => {
            LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
            crate::gl!((sTradeMenu.r()).timer += 1);
        }
        NUM_MENU_TEXT_SPRITES => {
            LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_MenuText).link());
            crate::gl!((sTradeMenu.r()).timer += 1);
        }
        15 => {
            LoadSpritePalette(crate::global::Rom::of(&*sCursor_SpritePalette).link());
            crate::gl!((sTradeMenu.r()).timer += 1);
        }
        16 => {
            LoadSpriteSheet(crate::global::Rom::of(&*sCursor_SpriteSheet).link());
            crate::gl!((sTradeMenu.r()).timer += 1);
        }
        17 => {
            crate::gl!((sTradeMenu.r()).timer = 0);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
fn DrawBottomRowText(str: crate::global::Link<u8>, dest: crate::global::Link<u8>, unused: u8) {
    DrawTextWindowAndBufferTiles(str, dest.cast(), 0, 0, 6);
}
fn ComputePartyTradeableFlags(whichParty: u8) {
    let mut i: i32 = 0;
    match whichParty {
        TRADE_PLAYER => {
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[whichParty]) as i32 {
                if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == TRUE as u32 {
                    crate::gl!((sTradeMenu.r()).isLiveMon[whichParty][i] = FALSE);
                    crate::gl!((sTradeMenu.r()).isEgg[whichParty][i] = TRUE);
                } else if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HP) == 0 {
                    crate::gl!((sTradeMenu.r()).isLiveMon[whichParty][i] = FALSE);
                    crate::gl!((sTradeMenu.r()).isEgg[whichParty][i] = FALSE);
                } else {
                    crate::gl!((sTradeMenu.r()).isLiveMon[whichParty][i] = TRUE);
                    crate::gl!((sTradeMenu.r()).isEgg[whichParty][i] = FALSE);
                }
                i += 1;
            }
        }
        TRADE_PARTNER => {
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[whichParty]) as i32 {
                if GetMonData2(crate::gl!(&gEnemyParty[i]), MON_DATA_IS_EGG) == TRUE as u32 {
                    crate::gl!((sTradeMenu.r()).isLiveMon[whichParty][i] = FALSE);
                    crate::gl!((sTradeMenu.r()).isEgg[whichParty][i] = TRUE);
                } else if GetMonData2(crate::gl!(&gEnemyParty[i]), MON_DATA_HP) == 0 {
                    crate::gl!((sTradeMenu.r()).isLiveMon[whichParty][i] = FALSE);
                    crate::gl!((sTradeMenu.r()).isEgg[whichParty][i] = FALSE);
                } else {
                    crate::gl!((sTradeMenu.r()).isLiveMon[whichParty][i] = TRUE);
                    crate::gl!((sTradeMenu.r()).isEgg[whichParty][i] = FALSE);
                }
                i += 1;
            }
        }
        _ => {}
    }
}
fn ComputePartyHPBarLevels(whichParty: u8) {
    let mut i: u16 = 0;
    let mut curHp: u16 = 0;
    let mut maxHp: u16 = 0;
    match whichParty {
        TRADE_PLAYER => {
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[0]) as u16 {
                curHp = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HP) as u16;
                maxHp = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_MAX_HP) as u16;
                crate::gl!(
                    (sTradeMenu.r()).hpBarLevels[0][i] = GetHPBarLevel(curHp as i16, maxHp as i16)
                );
                i += 1;
            }
        }
        TRADE_PARTNER => {
            i = 0;
            while i < crate::gl!((sTradeMenu.r()).partyCounts[1]) as u16 {
                curHp = GetMonData2(crate::gl!(&gEnemyParty[i]), MON_DATA_HP) as u16;
                maxHp = GetMonData2(crate::gl!(&gEnemyParty[i]), MON_DATA_MAX_HP) as u16;
                crate::gl!(
                    (sTradeMenu.r()).hpBarLevels[1][i] = GetHPBarLevel(curHp as i16, maxHp as i16)
                );
                i += 1;
            }
        }
        _ => {}
    }
}
fn SetTradePartyHPBarSprites() {
    let mut j: i32 = 0;
    for i in 0..2i32 {
        j = 0;
        while j < crate::gl!((sTradeMenu.r()).partyCounts[i]) as i32 {
            SetPartyHPBarSprite(
                {
                    let gl_i20 = crate::gl!((sTradeMenu.r()).partySpriteIds[i][j]);
                    crate::gl!(&gSprites[gl_i20])
                },
                4 - crate::gl!((sTradeMenu.r()).hpBarLevels[i][j]),
            );
            j += 1;
        }
    }
}
fn SaveTradeGiftRibbons() {
    for i in 0..11i32 {
        if crate::gl!((crate::save_blocks::save1()).giftRibbons[i]) == 0
            && crate::gl!((sTradeMenu.r()).giftRibbons[i]) != 0
            && crate::gl!((sTradeMenu.r()).giftRibbons[i]) < MAX_GIFT_RIBBON
        {
            crate::gl!(
                (crate::save_blocks::save1()).giftRibbons[i] =
                    crate::gl!((sTradeMenu.r()).giftRibbons[i])
            );
        }
    }
}
fn CanTradeSelectedMon(
    playerParty: crate::global::Loan<'_, Pokemon>,
    partyCount: i32,
    monIdx: i32,
) -> u32 {
    let mut species: CArray<u32, 6> = zeroed();
    let mut species2: CArray<u32, 6> = zeroed();
    for i in 0..partyCount {
        species2[i] = GetMonData2((playerParty.at(i)).r(), MON_DATA_SPECIES_OR_EGG);
        species[i] = GetMonData2((playerParty.at(i)).r(), MON_DATA_SPECIES);
    }
    if IsNationalPokedexEnabled() == 0 {
        if species2[monIdx] == SPECIES_EGG {
            return CANT_TRADE_EGG_YET as u32;
        }
        if IsSpeciesInHoennDex(species2[monIdx] as u16) == 0 {
            return CANT_TRADE_NATIONAL as u32;
        }
    }
    let partner: &crate::global::Global<LinkPlayer> = {
        let gl_i21 = GetMultiplayerId() as i32 ^ 1;
        crate::gl!(&gLinkPlayers[gl_i21])
    };
    if crate::gl!(partner.version) as i32 & 0xFF != VERSION_RUBY
        && crate::gl!(partner.version) as i32 & 0xFF != VERSION_SAPPHIRE
        && crate::gl!(partner.progressFlagsCopy) as i32 & 0xF == 0
    {
        if species2[monIdx] == SPECIES_EGG {
            return CANT_TRADE_PARTNER_EGG_YET;
        }
        if IsSpeciesInHoennDex(species2[monIdx] as u16) == 0 {
            return CANT_TRADE_INVALID_MON;
        }
    }
    if (species[monIdx] == SPECIES_DEOXYS || species[monIdx] == SPECIES_MEW)
        && GetMonData2(
            (playerParty.at(monIdx)).r(),
            MON_DATA_MODERN_FATEFUL_ENCOUNTER,
        ) == 0
    {
        return CANT_TRADE_INVALID_MON;
    }
    let mut i: i32 = 0;
    while i < partyCount {
        if species2[i] == SPECIES_EGG {
            species2[i] = SPECIES_NONE as u32;
        }
        i += 1;
    }
    let mut numMonsLeft: i32 = 0;
    for i in 0..partyCount {
        if i != monIdx {
            numMonsLeft += species2[i] as i32;
        }
    }
    if numMonsLeft != 0 {
        return CAN_TRADE_MON;
    } else {
        return CANT_TRADE_LAST_MON as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetGameProgressForLinkTrade() -> i32 {
    let mut versionId: i32 = 0;
    let mut version: u16 = 0;
    if gReceivedRemoteLinkPlayers.get() != 0 {
        versionId = 0;
        version = ({
            let gl_i22 = GetMultiplayerId() as i32 ^ 1;
            crate::gl!(gLinkPlayers[gl_i22].version)
        }) & 0xFF;
        if version == VERSION_RUBY as u16
            || version == VERSION_SAPPHIRE as u16
            || version == VERSION_EMERALD as u16
        {
            versionId = 0;
        } else if version == VERSION_FIRE_RED as u16 || version == VERSION_LEAF_GREEN as u16 {
            versionId = 2;
        }
        if versionId > 0 {
            if ({
                let gl_i23 = GetMultiplayerId();
                crate::gl!(gLinkPlayers[gl_i23].progressFlagsCopy)
            }) as i32
                & 0xF0
                != 0
            {
                if versionId == 2 {
                    if ({
                        let gl_i24 = GetMultiplayerId() as i32 ^ 1;
                        crate::gl!(gLinkPlayers[gl_i24].progressFlagsCopy)
                    }) as i32
                        & 0xF0
                        != 0
                    {
                        return TRADE_BOTH_PLAYERS_READY;
                    } else {
                        return TRADE_PARTNER_NOT_READY;
                    }
                }
            } else {
                return TRADE_PLAYER_NOT_READY;
            }
        }
    }
    TRADE_BOTH_PLAYERS_READY
}
fn IsDeoxysOrMewUntradable(species: u16, isModernFatefulEncounter: u8) -> u32 {
    if (species == SPECIES_DEOXYS as u16 || species == SPECIES_MEW as u16)
        && isModernFatefulEncounter == 0
    {
        return TRUE as u32;
    }
    FALSE as u32
}
pub fn GetUnionRoomTradeMessageId(
    player: RfuGameCompatibilityData,
    partner: RfuGameCompatibilityData,
    playerSpecies2: u16,
    partnerSpecies: u16,
    requestedType: u8,
    playerSpecies: u16,
    isModernFatefulEncounter: u8,
) -> i32 {
    let playerHasNationalDex: u8 = player.hasNationalDex() as u8;
    let playerCanLinkNationally: u8 = player.canLinkNationally() as u8;
    let partnerHasNationalDex: u8 = partner.hasNationalDex() as u8;
    let partnerCanLinkNationally: u8 = partner.canLinkNationally() as u8;
    let partnerVersion: u8 = partner.version() as u8;
    if partnerVersion != VERSION_EMERALD {
        if playerCanLinkNationally == 0 {
            return UR_TRADE_MSG_CANT_TRADE_WITH_PARTNER_1;
        } else if partnerCanLinkNationally == 0 {
            return UR_TRADE_MSG_CANT_TRADE_WITH_PARTNER_2;
        }
    }
    if IsDeoxysOrMewUntradable(playerSpecies, isModernFatefulEncounter) != 0 {
        return UR_TRADE_MSG_MON_CANT_BE_TRADED_2;
    }
    if partnerSpecies == SPECIES_EGG as u16 {
        if playerSpecies2 != partnerSpecies {
            return UR_TRADE_MSG_NOT_EGG;
        }
    } else {
        if (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [playerSpecies2]
            .types[0]
            != requestedType
            && (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [playerSpecies2]
                .types[1]
                != requestedType
        {
            return UR_TRADE_MSG_NOT_MON_PARTNER_WANTS;
        }
    }
    if playerSpecies2 == SPECIES_EGG as u16 && playerSpecies2 != partnerSpecies {
        return UR_TRADE_MSG_MON_CANT_BE_TRADED_1;
    }
    if playerHasNationalDex == 0 {
        if playerSpecies2 == SPECIES_EGG as u16 {
            return UR_TRADE_MSG_EGG_CANT_BE_TRADED;
        }
        if IsSpeciesInHoennDex(playerSpecies2) == 0 {
            return UR_TRADE_MSG_MON_CANT_BE_TRADED_2;
        }
        if IsSpeciesInHoennDex(partnerSpecies) == 0 {
            return UR_TRADE_MSG_PARTNERS_MON_CANT_BE_TRADED;
        }
    }
    if partnerHasNationalDex == 0 && IsSpeciesInHoennDex(playerSpecies2) == 0 {
        return UR_TRADE_MSG_PARTNER_CANT_ACCEPT_MON;
    }
    UR_TRADE_MSG_NONE as i32
}
pub fn CanRegisterMonForTradingBoard(
    player: RfuGameCompatibilityData,
    species2: u16,
    species: u16,
    isModernFatefulEncounter: u8,
) -> i32 {
    let hasNationalDex: u8 = player.hasNationalDex() as u8;
    if IsDeoxysOrMewUntradable(species, isModernFatefulEncounter) != 0 {
        return CANT_REGISTER_MON;
    }
    if hasNationalDex != 0 {
        return CAN_REGISTER_MON;
    }
    if species2 == SPECIES_EGG as u16 {
        return CANT_REGISTER_EGG;
    }
    if IsSpeciesInHoennDex(species2) != 0 {
        return CAN_REGISTER_MON;
    }
    CANT_REGISTER_MON
}
pub fn CanSpinTradeMon(mon: crate::global::Loan<'_, Pokemon>, monIdx: u16) -> i32 {
    let mut version: i32 = 0;
    let mut speciesArray: CArray<i32, 6> = zeroed();
    let mut i: i32 = 0;
    while i < gPlayerPartyCount.get() as i32 {
        speciesArray[i] = GetMonData2((mon.at(i)).r(), MON_DATA_SPECIES_OR_EGG) as i32;
        if speciesArray[i] == SPECIES_EGG as i32 {
            speciesArray[i] = SPECIES_NONE as i32;
        }
        i += 1;
    }
    let mut versions: i32 = 0;
    let mut canTradeAnyMon: i32 = TRUE as i32;
    i = 0;
    while i < GetLinkPlayerCount() as i32 {
        version = crate::gl!(gLinkPlayers[i].version) as i32 & 0xFF;
        if version == VERSION_FIRE_RED || version == VERSION_LEAF_GREEN {
            versions = 0;
        } else {
            versions |= 1;
        }
        i += 1;
    }
    i = 0;
    while i < GetLinkPlayerCount() as i32 {
        let player: &crate::global::Global<LinkPlayer> = crate::gl!(&gLinkPlayers[i]);
        if crate::gl!(player.progressFlags) as i32 & 0xF == 0 {
            canTradeAnyMon = FALSE as i32;
        }
        if versions != 0 && crate::gl!(player.progressFlags) as i32 / 16 != 0 {
            canTradeAnyMon = FALSE as i32;
        }
        i += 1;
    }
    if canTradeAnyMon == FALSE as i32 {
        if IsSpeciesInHoennDex(speciesArray[monIdx] as u16) == 0 {
            return CANT_TRADE_NATIONAL;
        }
        if speciesArray[monIdx] == SPECIES_NONE as i32 {
            return CANT_TRADE_EGG_YET;
        }
    }
    let mut numMonsLeft: i32 = 0;
    for i in 0..(gPlayerPartyCount.get() as i32) {
        if monIdx as i32 != i {
            numMonsLeft += speciesArray[i];
        }
    }
    if numMonsLeft == 0 {
        return CANT_TRADE_LAST_MON;
    } else {
        return CAN_TRADE_MON as i32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn SpriteCB_LinkMonGlow(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 10
    {
        PlaySE(SE_BALL);
        crate::gl!(sprite.data[0] = 0);
    }
}
pub(crate) fn SpriteCB_LinkMonGlowWireless(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.invisible()) == 0
        && ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) == 10
    {
        PlaySE(SE_M_SWAGGER2);
        crate::gl!(sprite.data[0] = 0);
    }
}
pub(crate) fn SpriteCB_LinkMonShadow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 0 {
        if ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) == 12
        {
            crate::gl!(sprite.data[0] = 0);
        }
        LoadPalette(
            unsafe {
                crate::global::Link::new(
                    ((&raw const sLinkMonShadow_Pal[crate::gl!(sprite.data[0])]).cast_mut()
                        as *mut c_void)
                        .cast(),
                )
            },
            (crate::gl!(sprite.oam.paletteNum()) + 16) * 16 + 4,
            2,
        );
    }
}
pub(crate) fn SpriteCB_CableEndSending(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.y2 += 1);
    if crate::gl!(sprite.data[0]) == 10 {
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_CableEndReceiving(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.y2 -= 1);
    if crate::gl!(sprite.data[0]) == 10 {
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_GbaScreen(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 15
    {
        PlaySE(SE_M_MINIMIZE);
        crate::gl!(sprite.data[0] = 0);
    }
}
fn SetTradeBGAffine() {
    let mut affine: BgAffineDstData = zeroed();
    DoBgAffineSet(
        crate::global::lend(&mut affine),
        crate::gl!((sTradeAnim.r()).texX) as u32 * 0x100,
        crate::gl!((sTradeAnim.r()).texY) as u32 * 0x100,
        crate::gl!((sTradeAnim.r()).scrX) as i16,
        crate::gl!((sTradeAnim.r()).scrY) as i16,
        crate::gl!((sTradeAnim.r()).sXY) as i16,
        crate::gl!((sTradeAnim.r()).sXY) as i16,
        crate::gl!((sTradeAnim.r()).alpha),
    );
    SetGpuReg(REG_OFFSET_BG2PA, affine.pa as u16);
    SetGpuReg(REG_OFFSET_BG2PB, affine.pb as u16);
    SetGpuReg(REG_OFFSET_BG2PC, affine.pc as u16);
    SetGpuReg(REG_OFFSET_BG2PD, affine.pd as u16);
    SetGpuReg(REG_OFFSET_BG2X_L, affine.dx as u16);
    SetGpuReg(REG_OFFSET_BG2X_H, (affine.dx >> 16) as u16);
    SetGpuReg(REG_OFFSET_BG2Y_L, affine.dy as u16);
    SetGpuReg(REG_OFFSET_BG2Y_H, (affine.dy >> 16) as u16);
}
fn SetTradeGpuRegs() {
    SetGpuReg(
        REG_OFFSET_BG1VOFS,
        crate::gl!((sTradeAnim.r()).bg1vofs) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG1HOFS,
        crate::gl!((sTradeAnim.r()).bg1hofs) as u16,
    );
    let dispcnt: u16 = GetGpuReg(REG_OFFSET_DISPCNT);
    if dispcnt as i32 & 7 == DISPCNT_MODE_0 {
        SetGpuReg(
            REG_OFFSET_BG2VOFS,
            crate::gl!((sTradeAnim.r()).bg2vofs) as u16,
        );
        SetGpuReg(
            REG_OFFSET_BG2HOFS,
            crate::gl!((sTradeAnim.r()).bg2hofs) as u16,
        );
    } else {
        SetTradeBGAffine();
    }
}
pub(crate) fn VBlankCB_TradeAnim() {
    SetTradeGpuRegs();
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn ClearLinkTimeoutTimer() {
    crate::gl!((sTradeAnim.r()).linkTimeoutTimer = 0);
    crate::gl!((sTradeAnim.r()).linkTimeoutZero1 = 0);
    crate::gl!((sTradeAnim.r()).linkTimeoutZero2 = 0);
}
fn CheckForLinkTimeout() {
    if crate::gl!((sTradeAnim.r()).linkTimeoutZero1)
        == crate::gl!((sTradeAnim.r()).linkTimeoutZero2)
    {
        crate::gl!((sTradeAnim.r()).linkTimeoutTimer += 1);
    } else {
        crate::gl!((sTradeAnim.r()).linkTimeoutTimer = 0);
    }
    if crate::gl!((sTradeAnim.r()).linkTimeoutTimer) > 300 {
        CloseLink();
        SetMainCallback2(Some(CB2_LinkError));
        crate::gl!((sTradeAnim.r()).linkTimeoutTimer = 0);
        crate::gl!((sTradeAnim.r()).linkTimeoutZero2 = 0);
        crate::gl!((sTradeAnim.r()).linkTimeoutZero1 = 0);
    }
    crate::gl!((sTradeAnim.r()).linkTimeoutZero2 = crate::gl!((sTradeAnim.r()).linkTimeoutZero1));
}
fn TradeGetMultiplayerId() -> u32 {
    if gReceivedRemoteLinkPlayers.get() != 0 {
        return GetMultiplayerId() as u32;
    }
    0
}
fn LoadTradeMonPic(whichParty: u8, state: u8) {
    let mut pos: i32 = 0;
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    if whichParty == TRADE_PLAYER {
        mon = {
            let gl_i25 = crate::gl!(gSelectedTradeMonPositions[0]);
            crate::gl!(&gPlayerParty[gl_i25])
        };
        pos = B_POSITION_OPPONENT_LEFT as i32;
    }
    if whichParty == TRADE_PARTNER {
        mon = {
            let gl_i26 = crate::gl!(gSelectedTradeMonPositions[1]) as i32 % 6;
            crate::gl!(&gEnemyParty[gl_i26])
        };
        pos = B_POSITION_OPPONENT_RIGHT as i32;
    }
    match state {
        0 => {
            species = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16;
            personality = GetMonData2(mon, MON_DATA_PERSONALITY);
            if whichParty == TRADE_PLAYER {
                HandleLoadSpecialPokePic_2(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::data_tables::gMonFrontPicTable,
                        ))[species],
                    )
                    .link()
                    .r(),
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
                    species as i32,
                    personality,
                );
            } else {
                HandleLoadSpecialPokePic_DontHandleDeoxys(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::data_tables::gMonFrontPicTable,
                        ))[species],
                    )
                    .link()
                    .r(),
                    crate::gl!(
                        (gMonSpritesGfxPtr.r()).sprites.ptr
                            [whichParty as i32 * 2 + B_POSITION_OPPONENT_LEFT as i32]
                    ),
                    species as i32,
                    personality,
                );
            }
            LoadCompressedSpritePalette((GetMonSpritePalStruct(mon)).r());
            crate::gl!((sTradeAnim.r()).monSpecies[whichParty] = species);
            crate::gl!((sTradeAnim.r()).monPersonalities[whichParty] = personality);
        }
        1 => {
            SetMultiuseSpriteTemplateToPokemon((*GetMonSpritePalStruct(mon)).tag, pos as u8);
            crate::gl!(
                (sTradeAnim.r()).monSpriteIds[whichParty] = CreateSprite(
                    crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                    120,
                    60,
                    6
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[whichParty])]
                    .set_invisible(TRUE as u16)
            );
            {
                let gl_i27 = crate::gl!((sTradeAnim.r()).monSpriteIds[whichParty]);
                crate::gl!(gSprites[gl_i27].callback = Some(SpriteCallbackDummy))
            };
        }
        _ => {}
    }
}
pub fn CB2_LinkTrade() {
    match crate::gl!(gMain.state) {
        0 => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                gLinkType.set(LINKTYPE_TRADE_DISCONNECTED);
                CloseLink();
            }
            sTradeAnim.alloc_zeroed(256);
            AllocateMonSpritesGfx();
            ResetTasks();
            ResetSpriteData();
            FreeAllSpritePalettes();
            SetVBlankCallback(Some(VBlankCB_TradeAnim));
            TradeAnimInit_LoadGfx();
            ClearLinkTimeoutTimer();
            crate::gl!(gMain.state += 1);
            crate::gl!((sTradeAnim.r()).neverRead_8C = 0);
            crate::gl!((sTradeAnim.r()).state = 0);
            crate::gl!((sTradeAnim.r()).isLinkTrade = TRUE);
            crate::gl!((sTradeAnim.r()).texX = 64);
            crate::gl!((sTradeAnim.r()).texY = 64);
            crate::gl!((sTradeAnim.r()).neverRead_D8 = 0);
            crate::gl!((sTradeAnim.r()).neverRead_DA = 0);
            crate::gl!((sTradeAnim.r()).scrX = 120);
            crate::gl!((sTradeAnim.r()).scrY = 80);
            crate::gl!((sTradeAnim.r()).sXY = 256);
            crate::gl!((sTradeAnim.r()).alpha = 0);
        }
        1 => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                crate::gl!((sTradeAnim.r()).isCableTrade = TRUE);
                OpenLink();
                crate::gl!(gMain.state += 1);
                crate::gl!((sTradeAnim.r()).timer = 0);
            } else {
                crate::gl!(gMain.state = 4);
            }
        }
        2 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 60
            {
                crate::gl!((sTradeAnim.r()).timer = 0);
                crate::gl!(gMain.state += 1);
            }
        }
        3 => {
            if IsLinkMaster() != 0 {
                if GetLinkPlayerCount_2() >= GetSavedPlayerCount() {
                    if ({
                        crate::gl!((sTradeAnim.r()).timer += 1);
                        crate::gl!((sTradeAnim.r()).timer)
                    }) > 30
                    {
                        CheckShouldAdvanceLinkState();
                        crate::gl!(gMain.state += 1);
                    }
                } else {
                    CheckForLinkTimeout();
                }
            } else {
                crate::gl!(gMain.state += 1);
            }
        }
        4 => {
            CheckForLinkTimeout();
            if gReceivedRemoteLinkPlayers.get() == TRUE
                && IsLinkPlayerDataExchangeComplete() == TRUE
            {
                crate::gl!(gMain.state += 1);
            }
        }
        5 => {
            crate::gl!((sTradeAnim.r()).playerFinishStatus = 0);
            crate::gl!((sTradeAnim.r()).partnerFinishStatus = 0);
            crate::gl!((sTradeAnim.r()).scheduleLinkTransfer = 0);
            LoadTradeMonPic(0, 0);
            crate::gl!(gMain.state += 1);
        }
        6 => {
            LoadTradeMonPic(TRADE_PLAYER, 1);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            LoadTradeMonPic(TRADE_PARTNER, 0);
            crate::gl!(gMain.state += 1);
        }
        8 => {
            LoadTradeMonPic(1, 1);
            LinkTradeDrawWindow();
            crate::gl!(gMain.state += 1);
        }
        9 => {
            LoadTradeSequenceSpriteSheetsAndPalettes();
            LoadSpriteSheet(crate::global::Rom::of(&*sPokeBallSpriteSheet).link());
            LoadSpritePalette(crate::global::Rom::of(&*sPokeBallSpritePalette).link());
            crate::gl!(gMain.state += 1);
        }
        10 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            ShowBg(0);
            crate::gl!(gMain.state += 1);
        }
        11 => {
            InitTradeSequenceBgGpuRegs();
            BufferTradeSceneStrings();
            crate::gl!(gMain.state += 1);
        }
        12 if crate::gl!(gPaletteFade.active()) == 0 => {
            if gWirelessCommType.get() != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
            }
            SetMainCallback2(Some(CB2_UpdateLinkTrade));
        }
        _ => {}
    }
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub fn InitTradeSequenceBgGpuRegs() {
    SetTradeSequenceBgGpuRegs(5);
    SetTradeSequenceBgGpuRegs(0);
}
pub fn LinkTradeDrawWindow() {
    FillWindowPixelBuffer(0, 255);
    PutWindowTilemap(0);
    CopyWindowToVram(0, COPYWIN_FULL);
}
fn TradeAnimInit_LoadGfx() {
    SetGpuReg(0x0, 0);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sTradeSequenceBgTemplates), 4);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    SetBgTilemapBuffer(0, Alloc(BG_SCREEN_SIZE).cast());
    SetBgTilemapBuffer(1, Alloc(BG_SCREEN_SIZE).cast());
    SetBgTilemapBuffer(3, Alloc(BG_SCREEN_SIZE).cast());
    DeactivateAllTextPrinters();
    DecompressAndLoadBgGfxUsingHeap(
        0,
        crate::global::Link::<u32>::table(&crate::data::graphics::gBattleTextboxTiles).cast(),
        0,
        0,
        0,
    );
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gBattleTextboxTilemap),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    CopyToBgTilemapBuffer(
        0,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        BG_SCREEN_SIZE as u16,
        0,
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gBattleTextboxPalette),
        0,
        32,
    );
    InitWindows(crate::global::Rom::of(&sTradeSequenceWindowTemplates[0]));
    DecompressAndLoadBgGfxUsingHeap(
        0,
        crate::global::Link::<u32>::table(&crate::data::graphics::gBattleTextboxTiles).cast(),
        0,
        0,
        0,
    );
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gBattleTextboxTilemap),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    CopyToBgTilemapBuffer(
        0,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        BG_SCREEN_SIZE as u16,
        0,
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gBattleTextboxPalette),
        0,
        32,
    );
}
pub(crate) fn CB2_InitInGameTrade() {
    let mut otName: CArray<u8, 11> = zeroed();
    match crate::gl!(gMain.state) {
        0 => {
            crate::gl!(gSelectedTradeMonPositions[0] = gSpecialVar_0x8005.get() as u8);
            crate::gl!(gSelectedTradeMonPositions[1] = PARTY_SIZE as u8);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[0].name[0])),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            );
            GetMonData3(
                crate::gl!(&gEnemyParty[0]),
                MON_DATA_OT_NAME,
                crate::global::Loan::items(&mut otName),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                crate::global::Loan::items(&mut otName),
            );
            crate::gl!(gLinkPlayers[0].language = GAME_LANGUAGE as u16);
            crate::gl!(
                gLinkPlayers[1].language =
                    GetMonData2(crate::gl!(&gEnemyParty[0]), MON_DATA_LANGUAGE) as u16
            );
            sTradeAnim.alloc_zeroed(256);
            AllocateMonSpritesGfx();
            ResetTasks();
            ResetSpriteData();
            FreeAllSpritePalettes();
            SetVBlankCallback(Some(VBlankCB_TradeAnim));
            TradeAnimInit_LoadGfx();
            crate::gl!((sTradeAnim.r()).isLinkTrade = FALSE);
            crate::gl!((sTradeAnim.r()).neverRead_8C = 0);
            crate::gl!((sTradeAnim.r()).state = 0);
            crate::gl!((sTradeAnim.r()).texX = 64);
            crate::gl!((sTradeAnim.r()).texY = 64);
            crate::gl!((sTradeAnim.r()).neverRead_D8 = 0);
            crate::gl!((sTradeAnim.r()).neverRead_DA = 0);
            crate::gl!((sTradeAnim.r()).scrX = 120);
            crate::gl!((sTradeAnim.r()).scrY = 80);
            crate::gl!((sTradeAnim.r()).sXY = 256);
            crate::gl!((sTradeAnim.r()).alpha = 0);
            crate::gl!((sTradeAnim.r()).timer = 0);
            crate::gl!(gMain.state = 5);
        }
        5 => {
            LoadTradeMonPic(0, 0);
            crate::gl!(gMain.state += 1);
        }
        6 => {
            LoadTradeMonPic(TRADE_PLAYER, 1);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            LoadTradeMonPic(TRADE_PARTNER, 0);
            ShowBg(0);
            crate::gl!(gMain.state += 1);
        }
        8 => {
            LoadTradeMonPic(1, 1);
            FillWindowPixelBuffer(0, 255);
            PutWindowTilemap(0);
            CopyWindowToVram(0, COPYWIN_FULL);
            crate::gl!(gMain.state += 1);
        }
        9 => {
            LoadTradeSequenceSpriteSheetsAndPalettes();
            LoadSpriteSheet(crate::global::Rom::of(&*sPokeBallSpriteSheet).link());
            LoadSpritePalette(crate::global::Rom::of(&*sPokeBallSpritePalette).link());
            crate::gl!(gMain.state += 1);
        }
        10 => {
            ShowBg(0);
            crate::gl!(gMain.state += 1);
        }
        11 => {
            SetTradeSequenceBgGpuRegs(5);
            SetTradeSequenceBgGpuRegs(0);
            BufferTradeSceneStrings();
            crate::gl!(gMain.state += 1);
        }
        12 => {
            SetMainCallback2(Some(CB2_InGameTrade));
        }
        _ => {}
    }
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn UpdatePokedexForReceivedMon(partyIdx: u8) {
    let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[partyIdx]);
    if GetMonData2(mon, MON_DATA_IS_EGG) == 0 {
        let mut species: u16 = GetMonData3(mon, MON_DATA_SPECIES, crate::global::Link::NULL) as u16;
        let personality: u32 = GetMonData3(mon, MON_DATA_PERSONALITY, crate::global::Link::NULL);
        species = SpeciesToNationalPokedexNum(species);
        GetSetPokedexFlag(species, FLAG_SET_SEEN);
        HandleSetPokedexFlag(species, FLAG_SET_CAUGHT, personality);
    }
}
fn TryEnableNationalDexFromLinkPartner() {
    let mpId: u8 = GetMultiplayerId();
}
fn TradeMons(playerPartyIdx: u8, partnerPartyIdx: u8) {
    let playerMon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[playerPartyIdx]);
    let playerMail: u16 = GetMonData2(playerMon, MON_DATA_MAIL) as u16;
    let partnerMon: &crate::global::Global<Pokemon> = crate::gl!(&gEnemyParty[partnerPartyIdx]);
    let partnerMail: u16 = GetMonData2(partnerMon, MON_DATA_MAIL) as u16;
    if playerMail != MAIL_NONE as u16 {
        ClearMail(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).mail[playerMail]
        )));
    }
    crate::gl!((sTradeAnim.r()).tempMon = playerMon.get());
    playerMon.set(partnerMon.get());
    partnerMon.set(crate::gl!((sTradeAnim.r()).tempMon));
    let mut friendship: u8 = 70;
    if GetMonData2(playerMon, MON_DATA_IS_EGG) == 0 {
        SetMonData(
            playerMon,
            MON_DATA_FRIENDSHIP,
            crate::global::Loan::of(&mut friendship).cast(),
        );
    }
    if partnerMail != MAIL_NONE as u16 {
        GiveMailToMon(playerMon, crate::gl!(&gTradeMail[partnerMail]));
    }
    UpdatePokedexForReceivedMon(playerPartyIdx);
    if gReceivedRemoteLinkPlayers.get() != 0 {
        TryEnableNationalDexFromLinkPartner();
    }
}
fn HandleLinkDataSend() {
    'l1: {
        let sw1: u8 = crate::gl!((sTradeAnim.r()).scheduleLinkTransfer);
        let mut fall = false;
        if sw1 == 1 {
            fall = true;
            if IsLinkTaskFinished() != 0 {
                SendBlock(
                    BitmaskAllOtherLinkPlayers(),
                    crate::global::Loan::to(crate::gl!(&(sTradeAnim.r()).linkData[0])).cast(),
                    20,
                );
                crate::gl!((sTradeAnim.r()).scheduleLinkTransfer += 1);
            }
        }
        if fall || sw1 == 2 {
            crate::gl!((sTradeAnim.r()).scheduleLinkTransfer = 0);
            break 'l1;
        }
    }
}
pub(crate) fn CB2_InGameTrade() {
    DoTradeAnim();
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn SetTradeSequenceBgGpuRegs(state: u8) {
    match state {
        0 => {
            crate::gl!((sTradeAnim.r()).bg2vofs = 0);
            crate::gl!((sTradeAnim.r()).bg2hofs = 180);
            SetGpuReg(0x0, 5440);
            SetGpuReg(REG_OFFSET_BG2CNT, 20998);
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(&crate::data::graphics::gTradeGba2_Pal).cast()
                },
                16,
                96,
            );
            {
                let mut _src: crate::global::Loan<'_, u8> = {
                    crate::global::Link::<u8>::table(&crate::data::graphics::gTradeGba_Gfx).cast()
                };
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6004000);
                let mut _size: u32 = 0x1420;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x80000800);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    { crate::global::Link::first(&*gTradePlatform_Tilemap).cast() };
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6009000);
                let mut _size: u32 = 0x1000;
                {
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(_src.addr() as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
        1 => {
            crate::gl!((sTradeAnim.r()).bg1hofs = 0);
            crate::gl!((sTradeAnim.r()).bg1vofs = 348);
            SetGpuReg(REG_OFFSET_BG1VOFS, 348);
            SetGpuReg(REG_OFFSET_BG1CNT, 34050);
            SetGpuReg(REG_OFFSET_BG2CNT, 37382);
            if crate::gl!((sTradeAnim.r()).isCableTrade) != 0 {
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sGbaMapCable).link().cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6002800);
                    let mut _size: u32 = 0x1000;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            } else {
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sGbaMapWireless).link().cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6002800);
                    let mut _size: u32 = 0x1000;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            }
            {
                let mut _src: crate::global::Loan<'_, u8> = {
                    crate::global::Link::<u8>::table(&crate::data::graphics::gTradeGba_Gfx).cast()
                };
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6000000);
                let mut _size: u32 = 0x1420;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x80000800);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
            SetGpuReg(0x0, 4672);
        }
        2 => {
            crate::gl!((sTradeAnim.r()).bg1vofs = 0);
            crate::gl!((sTradeAnim.r()).bg1hofs = 0);
            if crate::gl!((sTradeAnim.r()).isCableTrade) == 0 {
                SetGpuReg(REG_OFFSET_DISPCNT, 4673);
                LZ77UnCompVram(
                    crate::global::Link::first(&sWirelessCloseup_Map),
                    crate::global::Link::<u8>::vram(0x6002800),
                );
                BlendPalettes(0x8, 16, 0);
            } else {
                SetGpuReg(REG_OFFSET_DISPCNT, 4673);
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sCableCloseup_Map).link().cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6002800);
                    let mut _size: u32 = 0x800;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                BlendPalettes(0x1, 16, 0);
            }
        }
        3 => {
            LoadPalette(
                crate::global::Rom::of(&*sWirelessSignalNone_Pal)
                    .link()
                    .cast(),
                48,
                32,
            );
            LZ77UnCompVram(
                crate::global::Link::first(&sWirelessSignal_Gfx),
                crate::global::Link::<u8>::vram(0x6004000),
            );
            LZ77UnCompVram(
                crate::global::Link::first(&sWirelessSignal_Tilemap),
                crate::global::Link::<u8>::vram(0x6009000),
            );
            crate::gl!((sTradeAnim.r()).bg2vofs = 80);
            SetGpuReg(0x0, 5696);
        }
        4 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 5185);
            SetGpuReg(REG_OFFSET_BG2CNT, 4743);
            crate::gl!((sTradeAnim.r()).texX = 64);
            crate::gl!((sTradeAnim.r()).texY = 92);
            crate::gl!((sTradeAnim.r()).sXY = 32);
            crate::gl!((sTradeAnim.r()).gbaScale = 1024);
            crate::gl!((sTradeAnim.r()).alpha = 0);
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    crate::global::Rom::of(&*sGbaAffine_Gfx).link().cast();
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6004000);
                let mut _size: u32 = 0x2840;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x80000800);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
            if crate::gl!((sTradeAnim.r()).isCableTrade) != 0 {
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sGbaAffineMapCable).link().cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6009000);
                    let mut _size: u32 = 0x100;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            } else {
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sGbaAffineMapWireless)
                            .link()
                            .cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6009000);
                    let mut _size: u32 = 0x100;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            }
        }
        5 => {
            crate::gl!((sTradeAnim.r()).bg1vofs = 0);
            crate::gl!((sTradeAnim.r()).bg1hofs = 0);
        }
        6 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 5185);
            SetGpuReg(REG_OFFSET_BG2CNT, 4743);
            crate::gl!((sTradeAnim.r()).texX = 64);
            crate::gl!((sTradeAnim.r()).texY = 92);
            crate::gl!((sTradeAnim.r()).sXY = 256);
            crate::gl!((sTradeAnim.r()).gbaScale = 128);
            crate::gl!((sTradeAnim.r()).scrX = 120);
            crate::gl!((sTradeAnim.r()).scrY = 80);
            crate::gl!((sTradeAnim.r()).alpha = 0);
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    crate::global::Rom::of(&*sGbaAffine_Gfx).link().cast();
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6004000);
                let mut _size: u32 = 0x2840;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x80000800);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
            if crate::gl!((sTradeAnim.r()).isCableTrade) != 0 {
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sGbaAffineMapCable).link().cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6009000);
                    let mut _size: u32 = 0x100;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            } else {
                {
                    let mut _src: crate::global::Loan<'_, u8> =
                        crate::global::Rom::of(&*sGbaAffineMapWireless)
                            .link()
                            .cast();
                    let mut _dest: crate::global::Loan<'_, u8> =
                        crate::global::Link::<u8>::vram(0x6009000);
                    let mut _size: u32 = 0x100;
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            }
        }
        7 => {
            crate::gl!((sTradeAnim.r()).bg2vofs = 0);
            crate::gl!((sTradeAnim.r()).bg2hofs = 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BG2CNT, 20998);
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(&crate::data::graphics::gTradeGba2_Pal).cast()
                },
                16,
                96,
            );
            {
                let mut _src: crate::global::Loan<'_, u8> = {
                    crate::global::Link::<u8>::table(&crate::data::graphics::gTradeGba_Gfx).cast()
                };
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6004000);
                let mut _size: u32 = 0x1420;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x80000800);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    { crate::global::Link::first(&*gTradePlatform_Tilemap).cast() };
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6009000);
                let mut _size: u32 = 0x1000;
                {
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(_src.addr() as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
fn LoadTradeSequenceSpriteSheetsAndPalettes() {
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_LinkMonGlow).link());
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_LinkMonShadow).link());
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_CableEnd).link());
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_GbaScreen).link());
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_LinkMon).link());
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_Gba).link());
}
fn BufferTradeSceneStrings() {
    let mut mpId: u8 = 0;
    let mut name: CArray<u8, 20> = zeroed();
    let mut ingameTrade: &crate::global::Global<InGameTrade> = crate::global::nothing();
    if crate::gl!((sTradeAnim.r()).isLinkTrade) != 0 {
        mpId = GetMultiplayerId();
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&gLinkPlayers[mpId as i32 ^ 1].name[0])),
        );
        GetMonData3(
            {
                let gl_i28 = crate::gl!(gSelectedTradeMonPositions[1]) as i32 % 6;
                crate::gl!(&gEnemyParty[gl_i28])
            },
            MON_DATA_NICKNAME,
            crate::global::Loan::items(&mut name),
        );
        StringCopy_Nickname(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::global::Loan::items(&mut name),
        );
        GetMonData3(
            {
                let gl_i29 = crate::gl!(gSelectedTradeMonPositions[0]);
                crate::gl!(&gPlayerParty[gl_i29])
            },
            MON_DATA_NICKNAME,
            crate::global::Loan::items(&mut name),
        );
        StringCopy_Nickname(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Loan::items(&mut name),
        );
    } else {
        ingameTrade = crate::global::Rom::of(&sIngameTrades[crate::ffi::gSpecialVar_0x8004.get()])
            .link()
            .r();
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&ingameTrade.otName[0])),
        );
        StringCopy_Nickname(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::global::Loan::to(crate::gl!(&ingameTrade.nickname[0])),
        );
        GetMonData3(
            {
                let gl_i30 = crate::ffi::gSpecialVar_0x8005.get();
                crate::gl!(&gPlayerParty[gl_i30])
            },
            MON_DATA_NICKNAME,
            crate::global::Loan::items(&mut name),
        );
        StringCopy_Nickname(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Loan::items(&mut name),
        );
    }
}
fn DoTradeAnim() -> u8 {
    if crate::gl!((sTradeAnim.r()).isCableTrade) != 0 {
        return DoTradeAnim_Cable();
    } else {
        return DoTradeAnim_Wireless();
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DoTradeAnim_Cable() -> u8 {
    let mut evoTarget: u16 = 0;
    match crate::gl!((sTradeAnim.r()).state) {
        STATE_START => {
            crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])].set_invisible(0));
            {
                let gl_i31 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i31].x2 = -180)
            };
            {
                let gl_v = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicCoords,
                ))[crate::gl!((sTradeAnim.r()).monSpecies[0])]
                .y_offset as i16;
                let gl_i32 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i32].y2 = gl_v)
            };
            crate::gl!((sTradeAnim.r()).state += 1);
            crate::gl!((sTradeAnim.r()).cachedMapMusic = GetCurrentMapMusic());
            PlayNewMapMusic(MUS_EVOLUTION);
        }
        STATE_MON_SLIDE_IN => {
            if crate::gl!((sTradeAnim.r()).bg2hofs) > 0 {
                {
                    let gl_i33 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(gSprites[gl_i33].x2 += 3)
                };
                crate::gl!((sTradeAnim.r()).bg2hofs -= 3);
            } else {
                {
                    let gl_i34 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(gSprites[gl_i34].x2 = 0)
                };
                crate::gl!((sTradeAnim.r()).bg2hofs = 0);
                crate::gl!((sTradeAnim.r()).state = STATE_SEND_MSG);
            }
        }
        STATE_SEND_MSG => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_XWillBeSentToY),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
            if crate::gl!((sTradeAnim.r()).monSpecies[0]) != SPECIES_EGG as u16 {
                PlayCry_Normal(crate::gl!((sTradeAnim.r()).monSpecies[0]), 0);
            }
            crate::gl!((sTradeAnim.r()).state = STATE_BYE_BYE);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_BYE_BYE => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 80
            {
                crate::gl!(
                    (sTradeAnim.r()).releasePokeballSpriteId = CreateTradePokeballSprite(
                        crate::gl!((sTradeAnim.r()).monSpriteIds[0]),
                        crate::gl!(
                            gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])]
                                .oam
                                .paletteNum()
                        ) as u8,
                        120,
                        32,
                        2,
                        1,
                        0x14,
                        0xfffff,
                    )
                );
                crate::gl!((sTradeAnim.r()).state += 1);
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_ByeByeVar1),
                );
                DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
            }
        }
        STATE_POKEBALL_DEPART => {
            if ({
                let gl_i35 = crate::gl!((sTradeAnim.r()).releasePokeballSpriteId);
                crate::gl!(gSprites[gl_i35].callback)
            }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                crate::gl!(
                    (sTradeAnim.r()).bouncingPokeballSpriteId = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
                        120,
                        32,
                        0,
                    )
                );
                {
                    let gl_i36 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                    crate::gl!(gSprites[gl_i36].callback = Some(SpriteCB_BouncingPokeballDepart))
                };
                DestroySprite({
                    let gl_i37 = crate::gl!((sTradeAnim.r()).releasePokeballSpriteId);
                    crate::gl!(&gSprites[gl_i37])
                });
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_POKEBALL_DEPART_WAIT => {}
        STATE_FADE_OUT_TO_GBA_SEND => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FADE_OUT_TO_GBA_SEND);
        }
        STATE_WAIT_FADE_OUT_TO_GBA_SEND => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetTradeSequenceBgGpuRegs(4);
                FillWindowPixelBuffer(0, 255);
                CopyWindowToVram(0, COPYWIN_FULL);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_FADE_IN_TO_GBA_SEND => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_IN_TO_GBA_SEND => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state = STATE_GBA_ZOOM_OUT);
            }
        }
        STATE_GBA_ZOOM_OUT => {
            if crate::gl!((sTradeAnim.r()).gbaScale) > 0x100 {
                crate::gl!((sTradeAnim.r()).gbaScale -= 0x34);
            } else {
                SetTradeSequenceBgGpuRegs(1);
                crate::gl!((sTradeAnim.r()).gbaScale = 0x80);
                crate::gl!((sTradeAnim.r()).state += 1);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
            crate::gl!(
                (sTradeAnim.r()).sXY =
                    div_i32(0x8000, crate::gl!((sTradeAnim.r()).gbaScale) as i32) as u16
            );
        }
        STATE_GBA_FLASH_SEND => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 20
            {
                SetTradeBGAffine();
                crate::gl!(
                    (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_GbaScreenFlash_Long),
                        120,
                        80,
                        0,
                    )
                );
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_GBA_STOP_FLASH_SEND => {
            if crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).connectionSpriteId2)].animEnded())
                != 0
            {
                DestroySprite({
                    let gl_i38 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i38])
                });
                SetGpuReg(REG_OFFSET_BLDCNT, 1600);
                SetGpuReg(REG_OFFSET_BLDALPHA, 1036);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_PAN_AWAY_GBA => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs -= 1);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) == 316
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
            if crate::gl!((sTradeAnim.r()).bg1vofs) == 328 {
                crate::gl!(
                    (sTradeAnim.r()).cableEndSpriteId = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_CableEnd),
                        128,
                        65,
                        0,
                    )
                );
            }
        }
        STATE_CREATE_LINK_MON_LEAVING => {
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId1 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonGlow),
                    128,
                    80,
                    3,
                )
            );
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                    128,
                    80,
                    0,
                )
            );
            StartSpriteAnim(
                {
                    let gl_i39 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i39])
                },
                ANIM_LINKMON_SMALL,
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_LINK_MON_TRAVEL_OUT => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs -= 2);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) == 166
            {
                crate::gl!((sTradeAnim.r()).state = STATE_LINK_MON_TRAVEL_OFFSCREEN);
            }
            SetGpuReg(REG_OFFSET_DISPCNT, 4673);
        }
        STATE_LINK_MON_TRAVEL_OFFSCREEN => {
            {
                let gl_i40 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i40].y -= 2)
            };
            {
                let gl_i41 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i41].y -= 2)
            };
            if ({
                let gl_i42 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i42].y)
            }) < -8
            {
                crate::gl!((sTradeAnim.r()).state = STATE_FADE_OUT_TO_CROSSING);
            }
        }
        STATE_FADE_OUT_TO_CROSSING => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FADE_OUT_TO_CROSSING);
        }
        STATE_WAIT_FADE_OUT_TO_CROSSING => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                DestroySprite({
                    let gl_i43 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(&gSprites[gl_i43])
                });
                DestroySprite({
                    let gl_i44 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i44])
                });
                SetTradeSequenceBgGpuRegs(2);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_FADE_IN_TO_CROSSING => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId1 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                    111,
                    170,
                    0,
                )
            );
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                    129,
                    -10,
                    0,
                )
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_IN_TO_CROSSING => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                PlaySE(SE_WARP_OUT);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
            {
                let gl_i45 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i45].y2 -= 3)
            };
            {
                let gl_i46 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i46].y2 += 3)
            };
        }
        STATE_CROSSING_LINK_MONS_ENTER => {
            {
                let gl_i47 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i47].y2 -= 3)
            };
            {
                let gl_i48 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i48].y2 += 3)
            };
            if ({
                let gl_i49 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i49].y2)
            }) <= -90
            {
                {
                    let gl_i50 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i50].data[1] = 1)
                };
                {
                    let gl_i51 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(gSprites[gl_i51].data[1] = 1)
                };
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_CROSSING_BLEND_WHITE_1 => {
            BlendPalettes(0x1, 16, 65535);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_BLEND_WHITE_2 => {
            BlendPalettes(0x1, 0, 65535);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_BLEND_WHITE_3 => {
            BlendPalettes(0x1, 16, 65535);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_CREATE_MON_PICS => {
            if IsMonSpriteNotFlipped(crate::gl!((sTradeAnim.r()).monSpecies[0])) == 0 {
                {
                    let gl_v = sAffineAnims_CrossingMonPics.as_ptr().cast_mut();
                    let gl_i52 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(
                        gSprites[gl_i52].affineAnims = unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            crate::global::Rom::new(gl_v)
                        }
                    )
                };
                crate::gl!(
                    gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])]
                        .oam
                        .set_affineMode(ST_OAM_AFFINE_DOUBLE)
                );
                CalcCenterToCornerVec(
                    {
                        let gl_i53 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                        crate::gl!(&gSprites[gl_i53])
                    },
                    TRADE_PLAYER,
                    ST_OAM_AFFINE_DOUBLE as u8,
                    ST_OAM_AFFINE_DOUBLE as u8,
                );
                StartSpriteAffineAnim(
                    {
                        let gl_i54 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                        crate::gl!(&gSprites[gl_i54])
                    },
                    0,
                );
            } else {
                StartSpriteAffineAnim(
                    {
                        let gl_i55 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                        crate::gl!(&gSprites[gl_i55])
                    },
                    0,
                );
            }
            StartSpriteAffineAnim(
                {
                    let gl_i56 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                    crate::gl!(&gSprites[gl_i56])
                },
                0,
            );
            {
                let gl_i57 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i57].x = 60)
            };
            {
                let gl_i58 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i58].x = 180)
            };
            {
                let gl_i59 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i59].y = 192)
            };
            {
                let gl_i60 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i60].y = -32)
            };
            crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])].set_invisible(0));
            crate::gl!(
                gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[1])].set_invisible(FALSE as u16)
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_MON_PICS_MOVE => {
            {
                let gl_i61 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i61].y2 -= 3)
            };
            {
                let gl_i62 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i62].y2 += 3)
            };
            if ({
                let gl_i63 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i63].y2)
            }) < -160
                && ({
                    let gl_i64 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(gSprites[gl_i64].y2)
                }) >= -163
            {
                PlaySE(SE_WARP_IN);
            }
            if ({
                let gl_i65 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i65].y2)
            }) < -222
            {
                {
                    let gl_i66 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i66].data[1] = 0)
                };
                {
                    let gl_i67 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(gSprites[gl_i67].data[1] = 0)
                };
                crate::gl!((sTradeAnim.r()).state += 1);
                crate::gl!(
                    gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])]
                        .set_invisible(TRUE as u16)
                );
                crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[1])].set_invisible(1));
                BlendPalettes(0x1, 0, 65535);
            }
        }
        STATE_CROSSING_LINK_MONS_EXIT => {
            {
                let gl_i68 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i68].y2 -= 3)
            };
            {
                let gl_i69 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i69].y2 += 3)
            };
            if ({
                let gl_i70 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i70].y2)
            }) <= -222
            {
                BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
                crate::gl!((sTradeAnim.r()).state += 1);
                DestroySprite({
                    let gl_i71 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(&gSprites[gl_i71])
                });
                DestroySprite({
                    let gl_i72 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i72])
                });
            }
        }
        STATE_CREATE_LINK_MON_ARRIVING => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
                SetTradeSequenceBgGpuRegs(1);
                crate::gl!((sTradeAnim.r()).bg1vofs = 166);
                crate::gl!(
                    (sTradeAnim.r()).connectionSpriteId1 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_LinkMonGlow),
                        128,
                        -20,
                        3,
                    )
                );
                crate::gl!(
                    (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                        128,
                        -20,
                        0,
                    )
                );
                StartSpriteAnim(
                    {
                        let gl_i73 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                        crate::gl!(&gSprites[gl_i73])
                    },
                    ANIM_LINKMON_SMALL,
                );
            }
        }
        STATE_FADE_OUT_TO_GBA_RECV => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_OUT_TO_GBA_RECV => {
            SetGpuReg(0x0, 4672);
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_LINK_MON_TRAVEL_IN => {
            {
                let gl_i74 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i74].y2 += 3)
            };
            {
                let gl_i75 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i75].y2 += 3)
            };
            if ({
                let gl_i76 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i76].y2)
            }) as i32
                + ({
                    let gl_i77 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i77].y)
                }) as i32
                == 64
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_PAN_TO_GBA => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs += 2);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) > 316
            {
                crate::gl!((sTradeAnim.r()).bg1vofs = 316);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_DESTROY_LINK_MON => {
            DestroySprite({
                let gl_i78 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(&gSprites[gl_i78])
            });
            DestroySprite({
                let gl_i79 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(&gSprites[gl_i79])
            });
            crate::gl!((sTradeAnim.r()).state += 1);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_LINK_MON_ARRIVED_DELAY => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 10
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_MOVE_GBA_TO_CENTER => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs += 1);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) > 348
            {
                crate::gl!((sTradeAnim.r()).bg1vofs = 348);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
            if crate::gl!((sTradeAnim.r()).bg1vofs) == 328
                && crate::gl!((sTradeAnim.r()).isCableTrade) != 0
            {
                crate::gl!(
                    (sTradeAnim.r()).cableEndSpriteId = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_CableEnd),
                        128,
                        65,
                        0,
                    )
                );
                {
                    let gl_i80 = crate::gl!((sTradeAnim.r()).cableEndSpriteId);
                    crate::gl!(gSprites[gl_i80].callback = Some(SpriteCB_CableEndReceiving))
                };
            }
        }
        STATE_GBA_FLASH_RECV => {
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_GbaScreenFlash_Long),
                    120,
                    80,
                    0,
                )
            );
            crate::gl!((sTradeAnim.r()).state = STATE_GBA_STOP_FLASH_RECV);
        }
        STATE_GBA_STOP_FLASH_RECV => {
            if crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).connectionSpriteId2)].animEnded())
                != 0
            {
                DestroySprite({
                    let gl_i81 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i81])
                });
                SetTradeSequenceBgGpuRegs(6);
                crate::gl!((sTradeAnim.r()).state += 1);
                PlaySE(SE_M_SAND_ATTACK);
            }
        }
        STATE_GBA_ZOOM_IN => {
            if crate::gl!((sTradeAnim.r()).gbaScale) < 0x400 {
                crate::gl!((sTradeAnim.r()).gbaScale += 0x34);
            } else {
                crate::gl!((sTradeAnim.r()).gbaScale = 0x400);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
            crate::gl!(
                (sTradeAnim.r()).sXY =
                    div_i32(0x8000, crate::gl!((sTradeAnim.r()).gbaScale) as i32) as u16
            );
        }
        STATE_FADE_OUT_TO_NEW_MON => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FADE_OUT_TO_NEW_MON);
        }
        STATE_WAIT_FADE_OUT_TO_NEW_MON => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetTradeSequenceBgGpuRegs(5);
                SetTradeSequenceBgGpuRegs(7);
                crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_FADE_IN_TO_NEW_MON => {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_IN_TO_NEW_MON => {
            SetGpuReg(0x0, 5184);
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_POKEBALL_ARRIVE => {
            crate::gl!(
                (sTradeAnim.r()).bouncingPokeballSpriteId = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
                    120,
                    -8,
                    0,
                )
            );
            {
                let gl_i82 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(gSprites[gl_i82].data[3] = 74)
            };
            {
                let gl_i83 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(gSprites[gl_i83].callback = Some(SpriteCB_BouncingPokeballArrive))
            };
            StartSpriteAnim(
                {
                    let gl_i84 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                    crate::gl!(&gSprites[gl_i84])
                },
                1,
            );
            StartSpriteAffineAnim(
                {
                    let gl_i85 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                    crate::gl!(&gSprites[gl_i85])
                },
                2,
            );
            BlendPalettes(
                shl_i32(
                    1,
                    16 + crate::gl!(
                        gSprites[crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId)]
                            .oam
                            .paletteNum()
                    ) as u32,
                ) as u32,
                16,
                65535,
            );
            crate::gl!((sTradeAnim.r()).state += 1);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_FADE_POKEBALL_TO_NORMAL => {
            BeginNormalPaletteFade(
                shl_i32(
                    1,
                    16 + crate::gl!(
                        gSprites[crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId)]
                            .oam
                            .paletteNum()
                    ) as u32,
                ) as u32,
                1,
                16,
                0,
                65535,
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_POKEBALL_ARRIVE_WAIT => {
            if ({
                let gl_i86 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(gSprites[gl_i86].callback)
            }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                HandleLoadSpecialPokePic_2(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::data_tables::gMonFrontPicTable,
                        ))[crate::gl!((sTradeAnim.r()).monSpecies[1])],
                    )
                    .link()
                    .r(),
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[3]),
                    crate::gl!((sTradeAnim.r()).monSpecies[1]) as i32,
                    crate::gl!((sTradeAnim.r()).monPersonalities[1]),
                );
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_SHOW_NEW_MON => {
            {
                let gl_i87 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i87].x = 120)
            };
            {
                let gl_v = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicCoords,
                ))[crate::gl!((sTradeAnim.r()).monSpecies[1])]
                .y_offset as i16
                    + 60;
                let gl_i88 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i88].y = gl_v)
            };
            {
                let gl_i89 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i89].x2 = 0)
            };
            {
                let gl_i90 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i90].y2 = 0)
            };
            StartSpriteAnim(
                {
                    let gl_i91 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                    crate::gl!(&gSprites[gl_i91])
                },
                0,
            );
            CreatePokeballSpriteToReleaseMon(
                crate::gl!((sTradeAnim.r()).monSpriteIds[1]),
                crate::gl!(
                    gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[1])]
                        .oam
                        .paletteNum()
                ) as u8,
                120,
                84,
                2,
                1,
                20,
                0xfffff,
                crate::gl!((sTradeAnim.r()).monSpecies[1]),
            );
            FreeSpriteOamMatrix({
                let gl_i92 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(&gSprites[gl_i92])
            });
            DestroySprite({
                let gl_i93 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(&gSprites[gl_i93])
            });
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_NEW_MON_MSG => {
            SetGpuReg(0x0, 5440);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_XSentOverY),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
            crate::gl!((sTradeAnim.r()).state = STATE_DELAY_FOR_MON_ANIM);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_DELAY_FOR_MON_ANIM => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 60
            {
                crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FOR_MON_CRY);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        STATE_WAIT_FOR_MON_CRY => {
            if IsCryFinished() != 0 {
                crate::gl!((sTradeAnim.r()).state = STATE_TAKE_CARE_OF_MON);
            }
        }
        STATE_TAKE_CARE_OF_MON => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 10
            {
                PlayFanfare(MUS_EVOLVED);
            }
            if crate::gl!((sTradeAnim.r()).timer) == 250 {
                crate::gl!((sTradeAnim.r()).state += 1);
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_TakeGoodCareOfX),
                );
                DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        STATE_AFTER_NEW_MON_DELAY => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 60
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_CHECK_RIBBONS => {
            CheckPartnersMonForRibbons();
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_END_LINK_TRADE => {
            if crate::gl!((sTradeAnim.r()).isLinkTrade) != 0 {
                return TRUE;
            } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_TRY_EVOLUTION => {
            TradeMons(gSpecialVar_0x8005.get() as u8, 0);
            crate::gl!(gCB2_AfterEvolution = Some(CB2_InGameTrade));
            evoTarget = GetEvolutionTargetSpecies(
                {
                    let gl_i94 = crate::gl!(gSelectedTradeMonPositions[0]);
                    crate::gl!(&gPlayerParty[gl_i94])
                },
                EVO_MODE_TRADE,
                ITEM_NONE,
            );
            if evoTarget != SPECIES_NONE {
                TradeEvolutionScene(
                    {
                        let gl_i95 = crate::gl!(gSelectedTradeMonPositions[0]);
                        crate::gl!(&gPlayerParty[gl_i95])
                    },
                    evoTarget,
                    crate::gl!((sTradeAnim.r()).monSpriteIds[1]),
                    crate::gl!(gSelectedTradeMonPositions[0]),
                );
            }
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_FADE_OUT_END => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_OUT_END if crate::gl!(gPaletteFade.active()) == 0 => {
            PlayNewMapMusic(crate::gl!((sTradeAnim.r()).cachedMapMusic));
            if !sTradeAnim.link().is_null() {
                FreeAllWindowBuffers();
                Free(GetBgTilemapBuffer(3).cast());
                Free(GetBgTilemapBuffer(1).cast());
                Free(GetBgTilemapBuffer(0).cast());
                FreeMonSpritesGfx();
                Free(sTradeAnim.link().cast());
                sTradeAnim.clear();
            }
            SetMainCallback2(Some(CB2_ReturnToField));
            BufferInGameTradeMonName();
        }
        _ => {}
    }
    FALSE
}
fn DoTradeAnim_Wireless() -> u8 {
    let mut evoTarget: u16 = 0;
    match crate::gl!((sTradeAnim.r()).state) {
        STATE_START => {
            crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])].set_invisible(0));
            {
                let gl_i96 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i96].x2 = -180)
            };
            {
                let gl_v = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicCoords,
                ))[crate::gl!((sTradeAnim.r()).monSpecies[0])]
                .y_offset as i16;
                let gl_i97 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i97].y2 = gl_v)
            };
            crate::gl!((sTradeAnim.r()).state += 1);
            crate::gl!((sTradeAnim.r()).cachedMapMusic = GetCurrentMapMusic());
            PlayNewMapMusic(MUS_EVOLUTION);
        }
        STATE_MON_SLIDE_IN => {
            if crate::gl!((sTradeAnim.r()).bg2hofs) > 0 {
                {
                    let gl_i98 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(gSprites[gl_i98].x2 += 3)
                };
                crate::gl!((sTradeAnim.r()).bg2hofs -= 3);
            } else {
                {
                    let gl_i99 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(gSprites[gl_i99].x2 = 0)
                };
                crate::gl!((sTradeAnim.r()).bg2hofs = 0);
                crate::gl!((sTradeAnim.r()).state = STATE_SEND_MSG);
            }
        }
        STATE_SEND_MSG => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_XWillBeSentToY),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
            if crate::gl!((sTradeAnim.r()).monSpecies[0]) != SPECIES_EGG as u16 {
                PlayCry_Normal(crate::gl!((sTradeAnim.r()).monSpecies[0]), 0);
            }
            crate::gl!((sTradeAnim.r()).state = STATE_BYE_BYE);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_BYE_BYE => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 80
            {
                crate::gl!(
                    (sTradeAnim.r()).releasePokeballSpriteId = CreateTradePokeballSprite(
                        crate::gl!((sTradeAnim.r()).monSpriteIds[0]),
                        crate::gl!(
                            gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])]
                                .oam
                                .paletteNum()
                        ) as u8,
                        120,
                        32,
                        2,
                        1,
                        0x14,
                        0xfffff,
                    )
                );
                crate::gl!((sTradeAnim.r()).state += 1);
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_ByeByeVar1),
                );
                DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
            }
        }
        STATE_POKEBALL_DEPART => {
            if ({
                let gl_i100 = crate::gl!((sTradeAnim.r()).releasePokeballSpriteId);
                crate::gl!(gSprites[gl_i100].callback)
            }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                crate::gl!(
                    (sTradeAnim.r()).bouncingPokeballSpriteId = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
                        120,
                        32,
                        0,
                    )
                );
                {
                    let gl_i101 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                    crate::gl!(gSprites[gl_i101].callback = Some(SpriteCB_BouncingPokeballDepart))
                };
                DestroySprite({
                    let gl_i102 = crate::gl!((sTradeAnim.r()).releasePokeballSpriteId);
                    crate::gl!(&gSprites[gl_i102])
                });
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_POKEBALL_DEPART_WAIT => {}
        STATE_FADE_OUT_TO_GBA_SEND => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FADE_OUT_TO_GBA_SEND);
        }
        STATE_WAIT_FADE_OUT_TO_GBA_SEND => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetTradeSequenceBgGpuRegs(4);
                FillWindowPixelBuffer(0, 255);
                CopyWindowToVram(0, COPYWIN_FULL);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_FADE_IN_TO_GBA_SEND => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_IN_TO_GBA_SEND => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state = STATE_GBA_ZOOM_OUT);
            }
        }
        STATE_GBA_ZOOM_OUT => {
            if crate::gl!((sTradeAnim.r()).gbaScale) > 0x100 {
                crate::gl!((sTradeAnim.r()).gbaScale -= 0x34);
            } else {
                SetTradeSequenceBgGpuRegs(1);
                crate::gl!((sTradeAnim.r()).gbaScale = 0x80);
                crate::gl!((sTradeAnim.r()).state = STATE_GBA_FLASH_SEND_WIRELESS);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
            crate::gl!(
                (sTradeAnim.r()).sXY =
                    div_i32(0x8000, crate::gl!((sTradeAnim.r()).gbaScale) as i32) as u16
            );
        }
        STATE_GBA_FLASH_SEND_WIRELESS => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 20
            {
                SetTradeSequenceBgGpuRegs(3);
                crate::gl!(
                    (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_GbaScreenFlash_Short),
                        120,
                        80,
                        0,
                    )
                );
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_GBA_STOP_FLASH_SEND_WIRELESS => {
            if crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).connectionSpriteId2)].animEnded())
                != 0
            {
                DestroySprite({
                    let gl_i103 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i103])
                });
                SetGpuReg(REG_OFFSET_BLDCNT, 1106);
                SetGpuReg(REG_OFFSET_BLDALPHA, 1040);
                CreateTask(Some(Task_AnimateWirelessSignal), 5);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_WAIT_WIRELESS_SIGNAL_SEND => {
            if FuncIsActiveTask(Some(Task_AnimateWirelessSignal)) == 0 {
                crate::gl!((sTradeAnim.r()).state = STATE_PAN_AWAY_GBA);
            }
        }
        STATE_PAN_AWAY_GBA => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs -= 1);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) == 316
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_CREATE_LINK_MON_LEAVING => {
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId1 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonGlow),
                    120,
                    80,
                    3,
                )
            );
            {
                let gl_i104 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i104].callback = Some(SpriteCB_LinkMonGlowWireless))
            };
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                    120,
                    80,
                    0,
                )
            );
            StartSpriteAnim(
                {
                    let gl_i105 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i105])
                },
                ANIM_LINKMON_SMALL,
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_LINK_MON_TRAVEL_OUT => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs -= 3);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) == 166
            {
                crate::gl!((sTradeAnim.r()).state = STATE_LINK_MON_TRAVEL_OFFSCREEN);
            }
            SetGpuReg(REG_OFFSET_DISPCNT, 4673);
        }
        STATE_LINK_MON_TRAVEL_OFFSCREEN => {
            {
                let gl_i106 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i106].y -= 2)
            };
            {
                let gl_i107 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i107].y -= 2)
            };
            if ({
                let gl_i108 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i108].y)
            }) < -8
            {
                crate::gl!((sTradeAnim.r()).state = STATE_FADE_OUT_TO_CROSSING);
            }
        }
        STATE_FADE_OUT_TO_CROSSING => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FADE_OUT_TO_CROSSING);
        }
        STATE_WAIT_FADE_OUT_TO_CROSSING => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                DestroySprite({
                    let gl_i109 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(&gSprites[gl_i109])
                });
                DestroySprite({
                    let gl_i110 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i110])
                });
                SetTradeSequenceBgGpuRegs(2);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_FADE_IN_TO_CROSSING => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId1 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                    111,
                    170,
                    0,
                )
            );
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                    129,
                    -10,
                    0,
                )
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_IN_TO_CROSSING => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                PlaySE(SE_WARP_OUT);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
            {
                let gl_i111 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i111].y2 -= 3)
            };
            {
                let gl_i112 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i112].y2 += 3)
            };
        }
        STATE_CROSSING_LINK_MONS_ENTER => {
            {
                let gl_i113 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i113].y2 -= 3)
            };
            {
                let gl_i114 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i114].y2 += 3)
            };
            if ({
                let gl_i115 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i115].y2)
            }) <= -90
            {
                {
                    let gl_i116 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i116].data[1] = 1)
                };
                {
                    let gl_i117 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(gSprites[gl_i117].data[1] = 1)
                };
                crate::gl!((sTradeAnim.r()).state += 1);
                CreateTask(Some(Task_OpenCenterWhiteColumn), 5);
            }
        }
        STATE_CROSSING_BLEND_WHITE_1 => {
            BlendPalettes(0x8, 16, 65535);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_BLEND_WHITE_2 => {
            BlendPalettes(0x8, 16, 65535);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_BLEND_WHITE_3 => {
            BlendPalettes(0x8, 16, 65535);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_CREATE_MON_PICS => {
            if IsMonSpriteNotFlipped(crate::gl!((sTradeAnim.r()).monSpecies[0])) == 0 {
                {
                    let gl_v = sAffineAnims_CrossingMonPics.as_ptr().cast_mut();
                    let gl_i118 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(
                        gSprites[gl_i118].affineAnims = unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            crate::global::Rom::new(gl_v)
                        }
                    )
                };
                crate::gl!(
                    gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])]
                        .oam
                        .set_affineMode(ST_OAM_AFFINE_DOUBLE)
                );
                CalcCenterToCornerVec(
                    {
                        let gl_i119 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                        crate::gl!(&gSprites[gl_i119])
                    },
                    TRADE_PLAYER,
                    ST_OAM_AFFINE_DOUBLE as u8,
                    ST_OAM_AFFINE_DOUBLE as u8,
                );
                StartSpriteAffineAnim(
                    {
                        let gl_i120 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                        crate::gl!(&gSprites[gl_i120])
                    },
                    0,
                );
            } else {
                StartSpriteAffineAnim(
                    {
                        let gl_i121 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                        crate::gl!(&gSprites[gl_i121])
                    },
                    0,
                );
            }
            StartSpriteAffineAnim(
                {
                    let gl_i122 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                    crate::gl!(&gSprites[gl_i122])
                },
                0,
            );
            {
                let gl_i123 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i123].x = 40)
            };
            {
                let gl_i124 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i124].x = 200)
            };
            {
                let gl_i125 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i125].y = 192)
            };
            {
                let gl_i126 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i126].y = -32)
            };
            crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])].set_invisible(0));
            crate::gl!(
                gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[1])].set_invisible(FALSE as u16)
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_CROSSING_MON_PICS_MOVE => {
            {
                let gl_i127 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i127].y2 -= 3)
            };
            {
                let gl_i128 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i128].y2 += 3)
            };
            if ({
                let gl_i129 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i129].y2)
            }) < -160
                && ({
                    let gl_i130 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                    crate::gl!(gSprites[gl_i130].y2)
                }) >= -163
            {
                PlaySE(SE_WARP_IN);
            }
            if ({
                let gl_i131 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
                crate::gl!(gSprites[gl_i131].y2)
            }) < -222
            {
                {
                    let gl_i132 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i132].data[1] = 0)
                };
                {
                    let gl_i133 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(gSprites[gl_i133].data[1] = 0)
                };
                crate::gl!((sTradeAnim.r()).state += 1);
                crate::gl!(
                    gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[0])]
                        .set_invisible(TRUE as u16)
                );
                crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[1])].set_invisible(1));
                CreateTask(Some(Task_CloseCenterWhiteColumn), 5);
            }
        }
        STATE_CROSSING_LINK_MONS_EXIT => {
            {
                let gl_i134 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i134].y2 -= 3)
            };
            {
                let gl_i135 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i135].y2 += 3)
            };
            if ({
                let gl_i136 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i136].y2)
            }) <= -222
            {
                BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
                crate::gl!((sTradeAnim.r()).state += 1);
                DestroySprite({
                    let gl_i137 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(&gSprites[gl_i137])
                });
                DestroySprite({
                    let gl_i138 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i138])
                });
            }
        }
        STATE_CREATE_LINK_MON_ARRIVING => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
                SetTradeSequenceBgGpuRegs(1);
                crate::gl!((sTradeAnim.r()).bg1vofs = 166);
                SetTradeSequenceBgGpuRegs(3);
                crate::gl!((sTradeAnim.r()).bg2vofs = 412);
                crate::gl!(
                    (sTradeAnim.r()).connectionSpriteId1 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_LinkMonGlow),
                        120,
                        -20,
                        3,
                    )
                );
                {
                    let gl_i139 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i139].callback = Some(SpriteCB_LinkMonGlowWireless))
                };
                crate::gl!(
                    (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_LinkMonShadow),
                        120,
                        -20,
                        0,
                    )
                );
                StartSpriteAnim(
                    {
                        let gl_i140 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                        crate::gl!(&gSprites[gl_i140])
                    },
                    ANIM_LINKMON_SMALL,
                );
            }
        }
        STATE_FADE_OUT_TO_GBA_RECV => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_OUT_TO_GBA_RECV => {
            SetGpuReg(0x0, 4672);
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_LINK_MON_TRAVEL_IN => {
            {
                let gl_i141 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i141].y2 += 4)
            };
            {
                let gl_i142 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(gSprites[gl_i142].y2 += 4)
            };
            if ({
                let gl_i143 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(gSprites[gl_i143].y2)
            }) as i32
                + ({
                    let gl_i144 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                    crate::gl!(gSprites[gl_i144].y)
                }) as i32
                == 64
            {
                crate::gl!((sTradeAnim.r()).state = STATE_PAN_TO_GBA_WIRELESS);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        STATE_PAN_TO_GBA_WIRELESS => {
            SetGpuReg(0x0, 5696);
            crate::gl!((sTradeAnim.r()).bg1vofs += 3);
            crate::gl!((sTradeAnim.r()).bg2vofs += 3);
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 10
            {
                let taskId: u8 = CreateTask(Some(Task_AnimateWirelessSignal), 5);
                task_set(taskId, tSignalComingBack, TRUE as i16);
            }
            if crate::gl!((sTradeAnim.r()).bg1vofs) > 316 {
                crate::gl!((sTradeAnim.r()).bg1vofs = 316);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_DESTROY_LINK_MON_WIRELESS => {
            DestroySprite({
                let gl_i145 = crate::gl!((sTradeAnim.r()).connectionSpriteId1);
                crate::gl!(&gSprites[gl_i145])
            });
            DestroySprite({
                let gl_i146 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                crate::gl!(&gSprites[gl_i146])
            });
            crate::gl!((sTradeAnim.r()).state += 1);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_WAIT_WIRELESS_SIGNAL_RECV => {
            if FuncIsActiveTask(Some(Task_AnimateWirelessSignal)) == 0 {
                crate::gl!((sTradeAnim.r()).state = STATE_LINK_MON_ARRIVED_DELAY);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        STATE_LINK_MON_ARRIVED_DELAY => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 10
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_MOVE_GBA_TO_CENTER => {
            if ({
                crate::gl!((sTradeAnim.r()).bg1vofs += 1);
                crate::gl!((sTradeAnim.r()).bg1vofs)
            }) > 348
            {
                crate::gl!((sTradeAnim.r()).bg1vofs = 348);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_GBA_FLASH_RECV => {
            crate::gl!(
                (sTradeAnim.r()).connectionSpriteId2 = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_GbaScreenFlash_Long),
                    120,
                    80,
                    0,
                )
            );
            crate::gl!((sTradeAnim.r()).state = STATE_GBA_STOP_FLASH_RECV);
        }
        STATE_GBA_STOP_FLASH_RECV => {
            if crate::gl!(gSprites[crate::gl!((sTradeAnim.r()).connectionSpriteId2)].animEnded())
                != 0
            {
                DestroySprite({
                    let gl_i147 = crate::gl!((sTradeAnim.r()).connectionSpriteId2);
                    crate::gl!(&gSprites[gl_i147])
                });
                SetTradeSequenceBgGpuRegs(6);
                crate::gl!((sTradeAnim.r()).state += 1);
                PlaySE(SE_M_SAND_ATTACK);
            }
        }
        STATE_GBA_ZOOM_IN => {
            if crate::gl!((sTradeAnim.r()).gbaScale) < 0x400 {
                crate::gl!((sTradeAnim.r()).gbaScale += 0x34);
            } else {
                crate::gl!((sTradeAnim.r()).gbaScale = 0x400);
                crate::gl!((sTradeAnim.r()).state += 1);
            }
            crate::gl!(
                (sTradeAnim.r()).sXY =
                    div_i32(0x8000, crate::gl!((sTradeAnim.r()).gbaScale) as i32) as u16
            );
        }
        STATE_FADE_OUT_TO_NEW_MON => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FADE_OUT_TO_NEW_MON);
        }
        STATE_WAIT_FADE_OUT_TO_NEW_MON => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetTradeSequenceBgGpuRegs(5);
                SetTradeSequenceBgGpuRegs(7);
                crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_FADE_IN_TO_NEW_MON => {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_IN_TO_NEW_MON => {
            SetGpuReg(0x0, 5184);
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_POKEBALL_ARRIVE => {
            crate::gl!(
                (sTradeAnim.r()).bouncingPokeballSpriteId = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
                    120,
                    -8,
                    0,
                )
            );
            {
                let gl_i148 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(gSprites[gl_i148].data[3] = 74)
            };
            {
                let gl_i149 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(gSprites[gl_i149].callback = Some(SpriteCB_BouncingPokeballArrive))
            };
            StartSpriteAnim(
                {
                    let gl_i150 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                    crate::gl!(&gSprites[gl_i150])
                },
                1,
            );
            StartSpriteAffineAnim(
                {
                    let gl_i151 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                    crate::gl!(&gSprites[gl_i151])
                },
                2,
            );
            BlendPalettes(
                shl_i32(
                    1,
                    16 + crate::gl!(
                        gSprites[crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId)]
                            .oam
                            .paletteNum()
                    ) as u32,
                ) as u32,
                16,
                65535,
            );
            crate::gl!((sTradeAnim.r()).state += 1);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_FADE_POKEBALL_TO_NORMAL => {
            BeginNormalPaletteFade(
                shl_i32(
                    1,
                    16 + crate::gl!(
                        gSprites[crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId)]
                            .oam
                            .paletteNum()
                    ) as u32,
                ) as u32,
                1,
                16,
                0,
                65535,
            );
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_POKEBALL_ARRIVE_WAIT => {
            if ({
                let gl_i152 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(gSprites[gl_i152].callback)
            }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                HandleLoadSpecialPokePic_2(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::data_tables::gMonFrontPicTable,
                        ))[crate::gl!((sTradeAnim.r()).monSpecies[1])],
                    )
                    .link()
                    .r(),
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[3]),
                    crate::gl!((sTradeAnim.r()).monSpecies[1]) as i32,
                    crate::gl!((sTradeAnim.r()).monPersonalities[1]),
                );
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_SHOW_NEW_MON => {
            {
                let gl_i153 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i153].x = 120)
            };
            {
                let gl_v = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicCoords,
                ))[crate::gl!((sTradeAnim.r()).monSpecies[1])]
                .y_offset as i16
                    + 60;
                let gl_i154 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i154].y = gl_v)
            };
            {
                let gl_i155 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i155].x2 = 0)
            };
            {
                let gl_i156 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                crate::gl!(gSprites[gl_i156].y2 = 0)
            };
            StartSpriteAnim(
                {
                    let gl_i157 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
                    crate::gl!(&gSprites[gl_i157])
                },
                0,
            );
            CreatePokeballSpriteToReleaseMon(
                crate::gl!((sTradeAnim.r()).monSpriteIds[1]),
                crate::gl!(
                    gSprites[crate::gl!((sTradeAnim.r()).monSpriteIds[1])]
                        .oam
                        .paletteNum()
                ) as u8,
                120,
                84,
                2,
                1,
                20,
                0xfffff,
                crate::gl!((sTradeAnim.r()).monSpecies[1]),
            );
            FreeSpriteOamMatrix({
                let gl_i158 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(&gSprites[gl_i158])
            });
            DestroySprite({
                let gl_i159 = crate::gl!((sTradeAnim.r()).bouncingPokeballSpriteId);
                crate::gl!(&gSprites[gl_i159])
            });
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_NEW_MON_MSG => {
            SetGpuReg(0x0, 5440);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_XSentOverY),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
            crate::gl!((sTradeAnim.r()).state = STATE_DELAY_FOR_MON_ANIM);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        STATE_DELAY_FOR_MON_ANIM => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 60
            {
                crate::gl!((sTradeAnim.r()).state = STATE_WAIT_FOR_MON_CRY);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        STATE_WAIT_FOR_MON_CRY => {
            if IsCryFinished() != 0 {
                crate::gl!((sTradeAnim.r()).state = STATE_TAKE_CARE_OF_MON);
            }
        }
        STATE_TAKE_CARE_OF_MON => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 10
            {
                PlayFanfare(MUS_EVOLVED);
            }
            if crate::gl!((sTradeAnim.r()).timer) == 250 {
                crate::gl!((sTradeAnim.r()).state += 1);
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_TakeGoodCareOfX),
                );
                DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        STATE_AFTER_NEW_MON_DELAY => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 60
            {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_CHECK_RIBBONS => {
            CheckPartnersMonForRibbons();
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_END_LINK_TRADE => {
            if crate::gl!((sTradeAnim.r()).isLinkTrade) != 0 {
                return TRUE;
            } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                crate::gl!((sTradeAnim.r()).state += 1);
            }
        }
        STATE_TRY_EVOLUTION => {
            TradeMons(gSpecialVar_0x8005.get() as u8, 0);
            crate::gl!(gCB2_AfterEvolution = Some(CB2_InGameTrade));
            evoTarget = GetEvolutionTargetSpecies(
                {
                    let gl_i160 = crate::gl!(gSelectedTradeMonPositions[0]);
                    crate::gl!(&gPlayerParty[gl_i160])
                },
                EVO_MODE_TRADE,
                ITEM_NONE,
            );
            if evoTarget != SPECIES_NONE {
                TradeEvolutionScene(
                    {
                        let gl_i161 = crate::gl!(gSelectedTradeMonPositions[0]);
                        crate::gl!(&gPlayerParty[gl_i161])
                    },
                    evoTarget,
                    crate::gl!((sTradeAnim.r()).monSpriteIds[1]),
                    crate::gl!(gSelectedTradeMonPositions[0]),
                );
            }
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_FADE_OUT_END => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sTradeAnim.r()).state += 1);
        }
        STATE_WAIT_FADE_OUT_END if crate::gl!(gPaletteFade.active()) == 0 => {
            PlayNewMapMusic(crate::gl!((sTradeAnim.r()).cachedMapMusic));
            if !sTradeAnim.link().is_null() {
                FreeAllWindowBuffers();
                Free(GetBgTilemapBuffer(3).cast());
                Free(GetBgTilemapBuffer(1).cast());
                Free(GetBgTilemapBuffer(0).cast());
                FreeMonSpritesGfx();
                Free(sTradeAnim.link().cast());
                sTradeAnim.clear();
            }
            SetMainCallback2(Some(CB2_ReturnToField));
            BufferInGameTradeMonName();
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn CB2_TryLinkTradeEvolution() {
    let mut evoTarget: u16 = 0;
    match crate::gl!(gMain.state) {
        0 => {
            crate::gl!(gMain.state = 4);
            gSoftResetDisabled.set(TRUE);
        }
        4 => {
            crate::gl!(gCB2_AfterEvolution = Some(CB2_SaveAndEndTrade));
            evoTarget = GetEvolutionTargetSpecies(
                {
                    let gl_i162 = crate::gl!(gSelectedTradeMonPositions[0]);
                    crate::gl!(&gPlayerParty[gl_i162])
                },
                EVO_MODE_TRADE,
                ITEM_NONE,
            );
            if evoTarget != SPECIES_NONE {
                TradeEvolutionScene(
                    {
                        let gl_i163 = crate::gl!(gSelectedTradeMonPositions[0]);
                        crate::gl!(&gPlayerParty[gl_i163])
                    },
                    evoTarget,
                    crate::gl!((sTradeAnim.r()).monSpriteIds[1]),
                    crate::gl!(gSelectedTradeMonPositions[0]),
                );
            } else if IsWirelessTrade() != 0 {
                SetMainCallback2(Some(CB2_SaveAndEndWirelessTrade));
            } else {
                SetMainCallback2(Some(CB2_SaveAndEndTrade));
            }
            crate::gl!(gSelectedTradeMonPositions[0] = 255);
        }
        _ => {}
    }
    if HasLinkErrorOccurred() == 0 {
        RunTasks();
    }
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn HandleLinkDataReceive() {
    TradeGetMultiplayerId();
    let recvStatus: u8 = GetBlockReceivedStatus();
    if recvStatus as i32 & 1 != 0 {
        if crate::gl!(gBlockRecvBuffer[0][0]) == LINKCMD_CONFIRM_FINISH_TRADE {
            SetMainCallback2(Some(CB2_TryLinkTradeEvolution));
        }
        if crate::gl!(gBlockRecvBuffer[0][0]) == LINKCMD_READY_FINISH_TRADE {
            crate::gl!((sTradeAnim.r()).playerFinishStatus = STATUS_READY);
        }
        ResetBlockReceivedFlag(0);
    }
    if recvStatus as i32 & 2 != 0 {
        if crate::gl!(gBlockRecvBuffer[1][0]) == LINKCMD_READY_FINISH_TRADE {
            crate::gl!((sTradeAnim.r()).partnerFinishStatus = STATUS_READY);
        }
        ResetBlockReceivedFlag(1);
    }
}
pub(crate) fn SpriteCB_BouncingPokeball(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y += crate::gl!(sprite.data[0]) / 10);
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[5]) / 10);
    if crate::gl!(sprite.y) > 0x4c {
        crate::gl!(sprite.y = 0x4c);
        crate::gl!(
            sprite.data[0] = (-(crate::gl!(sprite.data[0]) as i32
                * crate::gl!(sprite.data[2]) as i32)
                / 100) as i16
        );
        crate::gl!(sprite.data[3] += 1);
    }
    if crate::gl!(sprite.x) == 0x78 {
        crate::gl!(sprite.data[1] = 0);
    }
    crate::gl!(sprite.data[0] += crate::gl!(sprite.data[4]));
    if crate::gl!(sprite.data[3]) == 4 {
        crate::gl!(sprite.data[7] = 1);
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub(crate) fn SpriteCB_BouncingPokeballDepart(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 += sTradeBallVerticalVelocityTable[crate::gl!(sprite.data[0])] as i16);
    if crate::gl!(sprite.data[0]) == 22 {
        PlaySE(SE_BALL_BOUNCE_1);
    }
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 44
    {
        PlaySE(SE_M_MEGA_KICK);
        crate::gl!(sprite.callback = Some(SpriteCB_BouncingPokeballDepartEnd));
        crate::gl!(sprite.data[0] = 0);
        BeginNormalPaletteFade(
            shl_i32(1, 16 + crate::gl!(sprite.oam.paletteNum()) as u32) as u32,
            -1,
            0,
            16,
            65535,
        );
    }
}
pub(crate) fn SpriteCB_BouncingPokeballDepartEnd(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 20 {
        StartSpriteAffineAnim(sprite, 1);
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 20
    {
        crate::gl!(sprite.y2 -= sTradeBallVerticalVelocityTable[crate::gl!(sprite.data[0])] as i16);
        if ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) == 23
        {
            DestroySprite(sprite);
            crate::gl!((sTradeAnim.r()).state = STATE_FADE_OUT_TO_GBA_SEND);
        }
    }
}
pub(crate) fn SpriteCB_BouncingPokeballArrive(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        if ({
            crate::gl!(sprite.y += 4);
            crate::gl!(sprite.y)
        }) > crate::gl!(sprite.data[3])
        {
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[0] = 0x16);
            PlaySE(SE_BALL_BOUNCE_1);
        }
    } else {
        if crate::gl!(sprite.data[0]) == 0x42 {
            PlaySE(SE_BALL_BOUNCE_2);
        }
        if crate::gl!(sprite.data[0]) == 0x5c {
            PlaySE(SE_BALL_BOUNCE_3);
        }
        if crate::gl!(sprite.data[0]) == 0x6b {
            PlaySE(SE_BALL_BOUNCE_4);
        }
        crate::gl!(sprite.y2 += sTradeBallVerticalVelocityTable[crate::gl!(sprite.data[0])] as i16);
        if ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) == 0x6c
        {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
#[unsafe(no_mangle)]
pub fn GetInGameTradeSpeciesInfo() -> u16 {
    let inGameTrade: &crate::global::Global<InGameTrade> =
        crate::global::Rom::of(&sIngameTrades[crate::ffi::gSpecialVar_0x8004.get()])
            .link()
            .r();
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[crate::gl!(inGameTrade.requestedSpecies)],
        ),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[crate::gl!(inGameTrade.species)],
        ),
    );
    crate::gl!(inGameTrade.requestedSpecies)
}
fn BufferInGameTradeMonName() {
    let mut nickname: CArray<u8, 32> = zeroed();
    let inGameTrade: &crate::global::Global<InGameTrade> =
        crate::global::Rom::of(&sIngameTrades[crate::ffi::gSpecialVar_0x8004.get()])
            .link()
            .r();
    GetMonData3(
        {
            let gl_i164 = crate::ffi::gSpecialVar_0x8005.get();
            crate::gl!(&gPlayerParty[gl_i164])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut nickname),
    );
    StringCopy_Nickname(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::items(&mut nickname),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[crate::gl!(inGameTrade.species)],
        ),
    );
}
fn CreateInGameTradePokemonInternal(whichPlayerMon: u8, whichInGameTrade: u8) {
    let inGameTrade: &crate::global::Global<InGameTrade> =
        crate::global::Rom::of(&sIngameTrades[whichInGameTrade])
            .link()
            .r();
    let level: u8 = GetMonData2(crate::gl!(&gPlayerParty[whichPlayerMon]), MON_DATA_LEVEL) as u8;
    let mut mail: Mail = zeroed();
    let mut metLocation: u8 = METLOC_IN_GAME_TRADE;
    let pokemon: &crate::global::Global<Pokemon> = crate::gl!(&gEnemyParty[0]);
    CreateMon(
        pokemon,
        crate::gl!(inGameTrade.species),
        level,
        USE_RANDOM_IVS,
        1,
        crate::gl!(inGameTrade.personality),
        1,
        crate::gl!(inGameTrade.otId),
    );
    SetMonData(
        pokemon,
        MON_DATA_HP_IV,
        crate::global::Loan::to(crate::gl!(&inGameTrade.ivs[0])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_ATK_IV,
        crate::global::Loan::to(crate::gl!(&inGameTrade.ivs[1])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_DEF_IV,
        crate::global::Loan::to(crate::gl!(&inGameTrade.ivs[2])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_SPEED_IV,
        crate::global::Loan::to(crate::gl!(&inGameTrade.ivs[3])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_SPATK_IV,
        crate::global::Loan::to(crate::gl!(&inGameTrade.ivs[4])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_SPDEF_IV,
        crate::global::Loan::to(crate::gl!(&inGameTrade.ivs[5])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&inGameTrade.nickname[0])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_OT_NAME,
        crate::global::Loan::to(crate::gl!(&inGameTrade.otName[0])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_OT_GENDER,
        crate::global::Loan::to(crate::gl!(&inGameTrade.otGender)).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_ABILITY_NUM,
        crate::global::Loan::to(crate::gl!(&inGameTrade.abilityNum)).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_BEAUTY,
        crate::global::Loan::to(crate::gl!(&inGameTrade.conditions[1])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_CUTE,
        crate::global::Loan::to(crate::gl!(&inGameTrade.conditions[2])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_COOL,
        crate::global::Loan::to(crate::gl!(&inGameTrade.conditions[0])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_SMART,
        crate::global::Loan::to(crate::gl!(&inGameTrade.conditions[3])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_TOUGH,
        crate::global::Loan::to(crate::gl!(&inGameTrade.conditions[4])).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_SHEEN,
        crate::global::Loan::to(crate::gl!(&inGameTrade.sheen)).cast(),
    );
    SetMonData(
        pokemon,
        MON_DATA_MET_LOCATION,
        crate::global::Loan::of(&mut metLocation).cast(),
    );
    let mut mailNum: u8 = 0;
    if crate::gl!(inGameTrade.heldItem) != ITEM_NONE {
        if ItemIsMail(crate::gl!(inGameTrade.heldItem)) != 0 {
            GetInGameTradeMail(crate::global::lend(&mut mail), inGameTrade);
            crate::gl!(gTradeMail[0] = mail);
            SetMonData(
                pokemon,
                MON_DATA_MAIL,
                crate::global::Loan::of(&mut mailNum).cast(),
            );
            SetMonData(
                pokemon,
                MON_DATA_HELD_ITEM,
                crate::global::Loan::to(crate::gl!(&inGameTrade.heldItem)).cast(),
            );
        } else {
            SetMonData(
                pokemon,
                MON_DATA_HELD_ITEM,
                crate::global::Loan::to(crate::gl!(&inGameTrade.heldItem)).cast(),
            );
        }
    }
    CalculateMonStats(crate::gl!(&gEnemyParty[0]));
}
fn GetInGameTradeMail(
    mail: &crate::global::Global<Mail>,
    trade: &crate::global::Global<InGameTrade>,
) {
    for i in 0..(MAIL_WORDS_COUNT as i32) {
        crate::gl!(mail.words[i] = sIngameTradeMail[crate::gl!(trade.mailNum)][i]);
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&mail.playerName[0])),
        crate::global::Loan::to(crate::gl!(&trade.otName[0])),
    );
    PadNameString(
        crate::global::Loan::to(crate::gl!(&mail.playerName[0])),
        CHAR_SPACE,
    );
    crate::gl!(mail.trainerId[0] = (crate::gl!(trade.otId) >> 24) as u8);
    crate::gl!(mail.trainerId[1] = (crate::gl!(trade.otId) >> 16) as u8);
    crate::gl!(mail.trainerId[2] = (crate::gl!(trade.otId) >> 8) as u8);
    crate::gl!(mail.trainerId[3] = crate::gl!(trade.otId) as u8);
    crate::gl!(mail.species = crate::gl!(trade.species));
    crate::gl!(mail.itemId = crate::gl!(trade.heldItem));
}
#[unsafe(no_mangle)]
pub fn GetTradeSpecies() -> u16 {
    if GetMonData2(
        {
            let gl_i165 = crate::ffi::gSpecialVar_0x8005.get();
            crate::gl!(&gPlayerParty[gl_i165])
        },
        MON_DATA_IS_EGG,
    ) != 0
    {
        return SPECIES_NONE;
    }
    GetMonData2(
        {
            let gl_i166 = crate::ffi::gSpecialVar_0x8005.get();
            crate::gl!(&gPlayerParty[gl_i166])
        },
        MON_DATA_SPECIES,
    ) as u16
}
#[unsafe(no_mangle)]
pub fn CreateInGameTradePokemon() {
    CreateInGameTradePokemonInternal(
        gSpecialVar_0x8005.get() as u8,
        gSpecialVar_0x8004.get() as u8,
    );
}
pub(crate) fn CB2_UpdateLinkTrade() {
    if DoTradeAnim() == TRUE {
        DestroySprite({
            let gl_i167 = crate::gl!((sTradeAnim.r()).monSpriteIds[0]);
            crate::gl!(&gSprites[gl_i167])
        });
        FreeSpriteOamMatrix({
            let gl_i168 = crate::gl!((sTradeAnim.r()).monSpriteIds[1]);
            crate::gl!(&gSprites[gl_i168])
        });
        TradeMons(
            crate::gl!(gSelectedTradeMonPositions[0]),
            (crate::gl!(gSelectedTradeMonPositions[1]) as i32 % 6) as u8,
        );
        if IsWirelessTrade() == 0 {
            crate::gl!((sTradeAnim.r()).linkData[0] = LINKCMD_READY_FINISH_TRADE);
            crate::gl!((sTradeAnim.r()).scheduleLinkTransfer = 1);
        }
        SetMainCallback2(Some(CB2_WaitTradeComplete));
    }
    HandleLinkDataSend();
    HandleLinkDataReceive();
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn CB2_WaitTradeComplete() {
    let mpId: u8 = TradeGetMultiplayerId() as u8;
    if IsWirelessTrade() != 0 {
        SetMainCallback2(Some(CB2_TryLinkTradeEvolution));
    } else {
        HandleLinkDataReceive();
        if mpId == 0
            && crate::gl!((sTradeAnim.r()).playerFinishStatus) == STATUS_READY
            && crate::gl!((sTradeAnim.r()).partnerFinishStatus) == STATUS_READY
        {
            crate::gl!((sTradeAnim.r()).linkData[0] = LINKCMD_CONFIRM_FINISH_TRADE);
            SendBlock(
                BitmaskAllOtherLinkPlayers(),
                crate::global::Loan::to(crate::gl!(&(sTradeAnim.r()).linkData[0])).cast(),
                20,
            );
            crate::gl!((sTradeAnim.r()).playerFinishStatus = STATUS_CANCEL);
            crate::gl!((sTradeAnim.r()).partnerFinishStatus = STATUS_CANCEL);
        }
    }
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn CB2_SaveAndEndTrade() {
    match crate::gl!(gMain.state) {
        0 => {
            crate::gl!(gMain.state += 1);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_CommunicationStandby5),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
        }
        1 => {
            SetTradeLinkStandbyCallback(0);
            crate::gl!(gMain.state = 100);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        100 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 180
            {
                crate::gl!(gMain.state = 101);
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
            if _IsLinkTaskFinished() != 0 {
                crate::gl!(gMain.state = 2);
            }
        }
        101 => {
            if _IsLinkTaskFinished() != 0 {
                crate::gl!(gMain.state = 2);
            }
        }
        2 => {
            crate::gl!(gMain.state = 50);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::label!(gText_SavingDontTurnOffPower).link(),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
        }
        50 => {
            if InUnionRoom() == 0 {
                IncrementGameStat(GAME_STAT_POKEMON_TRADES);
            }
            if gWirelessCommType.get() != 0 {
                MysteryGift_TryIncrementStat(CARD_STAT_NUM_TRADES, {
                    let gl_i169 = GetMultiplayerId() as i32 ^ 1;
                    crate::gl!(gLinkPlayers[gl_i169].trainerId)
                });
            }
            SetContinueGameWarpStatusToDynamicWarp();
            LinkFullSave_Init();
            crate::gl!(gMain.state += 1);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        51 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 5
            {
                crate::gl!(gMain.state += 1);
            }
        }
        52 => {
            if LinkFullSave_WriteSector() != 0 {
                ClearContinueGameWarpStatus2();
                crate::gl!(gMain.state = 4);
            } else {
                crate::gl!((sTradeAnim.r()).timer = 0);
                crate::gl!(gMain.state = 51);
            }
        }
        4 => {
            LinkFullSave_ReplaceLastSector();
            crate::gl!(gMain.state = 40);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        40 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 50
            {
                if GetMultiplayerId() == 0 {
                    crate::gl!((sTradeAnim.r()).timer = (Random() as i32 % 30) as u32);
                } else {
                    crate::gl!((sTradeAnim.r()).timer = 0);
                }
                crate::gl!(gMain.state = 41);
            }
        }
        41 => {
            if crate::gl!((sTradeAnim.r()).timer) == 0 {
                SetTradeLinkStandbyCallback(1);
                crate::gl!(gMain.state = 42);
            } else {
                crate::gl!((sTradeAnim.r()).timer -= 1);
            }
        }
        42 => {
            if _IsLinkTaskFinished() != 0 {
                LinkFullSave_SetLastSectorSignature();
                crate::gl!(gMain.state = 5);
            }
        }
        5 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 60
            {
                crate::gl!(gMain.state += 1);
                SetTradeLinkStandbyCallback(2);
            }
        }
        6 => {
            if _IsLinkTaskFinished() != 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                crate::gl!(gMain.state += 1);
            }
        }
        7 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                FadeOutBGM(3);
                crate::gl!(gMain.state += 1);
            }
        }
        8 => {
            if IsBGMStopped() == TRUE {
                if gWirelessCommType.get() != 0
                    && crate::gl!(gMain.savedCallback) == Some(CB2_StartCreateTradeMenu as fn())
                {
                    SetTradeLinkStandbyCallback(3);
                } else {
                    SetCloseLinkCallback();
                }
                crate::gl!(gMain.state += 1);
            }
        }
        9 => {
            if gWirelessCommType.get() != 0
                && crate::gl!(gMain.savedCallback) == Some(CB2_StartCreateTradeMenu as fn())
            {
                if _IsLinkTaskFinished() != 0 {
                    gSoftResetDisabled.set(FALSE);
                    SetMainCallback2(Some(CB2_FreeTradeAnim));
                }
            } else if gReceivedRemoteLinkPlayers.get() == 0 {
                gSoftResetDisabled.set(FALSE);
                SetMainCallback2(Some(CB2_FreeTradeAnim));
            }
        }
        _ => {}
    }
    if HasLinkErrorOccurred() == 0 {
        RunTasks();
    }
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn CB2_FreeTradeAnim() {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAllWindowBuffers();
        Free(GetBgTilemapBuffer(3).cast());
        Free(GetBgTilemapBuffer(1).cast());
        Free(GetBgTilemapBuffer(0).cast());
        FreeMonSpritesGfx();
        Free(sTradeAnim.link().cast());
        sTradeAnim.clear();
        if gWirelessCommType.get() != 0 {
            DestroyWirelessStatusIndicatorSprite();
        }
        SetMainCallback2(crate::gl!(gMain.savedCallback));
    }
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
#[unsafe(no_mangle)]
pub fn DoInGameTradeScene() {
    LockPlayerFieldControls();
    CreateTask(Some(Task_InGameTrade), 10);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
}
pub(crate) fn Task_InGameTrade(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(Some(CB2_InitInGameTrade));
        crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
        DestroyTask(taskId);
    }
}
fn CheckPartnersMonForRibbons() {
    let mut numRibbons: u8 = 0;
    for i in 0..12u8 {
        numRibbons += GetMonData2(
            {
                let gl_i170 = crate::gl!(gSelectedTradeMonPositions[1]) as i32 % 6;
                crate::gl!(&gEnemyParty[gl_i170])
            },
            MON_DATA_CHAMPION_RIBBON + i as i32,
        ) as u8;
    }
    if numRibbons != 0 {
        FlagSet(FLAG_SYS_RIBBON_GET);
    }
}
pub fn LoadTradeAnimGfx() {
    TradeAnimInit_LoadGfx();
}
pub fn DrawTextOnTradeWindow(windowId: u8, str: crate::global::Link<u8>, speed: u8) {
    FillWindowPixelBuffer(windowId, 255);
    crate::gl!((sTradeAnim.r()).textColors[0] = TEXT_DYNAMIC_COLOR_6);
    crate::gl!((sTradeAnim.r()).textColors[1] = 0x1);
    crate::gl!((sTradeAnim.r()).textColors[2] = TEXT_COLOR_GREEN);
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        0,
        2,
        0,
        0,
        crate::global::Loan::to(crate::gl!(&(sTradeAnim.r()).textColors[0])),
        speed as i8,
        str,
    );
    CopyWindowToVram(windowId, COPYWIN_FULL);
}
pub(crate) fn Task_AnimateWirelessSignal(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let paletteIdx: u16 = sWirelessSignalAnimParams[*data][0] as u16 * 16;
    if *data.at(2) == 0 {
        if paletteIdx == 256 {
            LoadPalette(
                crate::global::Rom::of(&*sWirelessSignalNone_Pal)
                    .link()
                    .cast(),
                48,
                32,
            );
        } else {
            LoadPalette(
                {
                    crate::global::Rom::of(&sWirelessSignalSend_Pal[paletteIdx])
                        .link()
                        .cast()
                },
                48,
                32,
            );
        }
    } else {
        if paletteIdx == 256 {
            LoadPalette(
                crate::global::Rom::of(&*sWirelessSignalNone_Pal)
                    .link()
                    .cast(),
                48,
                32,
            );
        } else {
            LoadPalette(
                {
                    crate::global::Rom::of(&sWirelessSignalRecv_Pal[paletteIdx])
                        .link()
                        .cast()
                },
                48,
                32,
            );
        }
    }
    if sWirelessSignalAnimParams[*data][0] == 0 && *data.at(1) == 0 {
        PlaySE(SE_M_HEAL_BELL);
    }
    if *data.at(1) == sWirelessSignalAnimParams[*data][1] as i16 {
        *data += 1;
        *data.at(1) = 0;
        if sWirelessSignalAnimParams[*data][1] == 0xFF {
            DestroyTask(taskId);
        }
    } else {
        *data.at(1) += 1;
    }
}
pub(crate) fn Task_OpenCenterWhiteColumn(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data == 0 {
        crate::gl!(
            (sTradeAnim.r()).wirelessWinLeft = {
                crate::gl!((sTradeAnim.r()).wirelessWinRight = 120);
                crate::gl!((sTradeAnim.r()).wirelessWinRight)
            }
        );
        crate::gl!((sTradeAnim.r()).wirelessWinTop = 0);
        crate::gl!((sTradeAnim.r()).wirelessWinBottom = DISPLAY_HEIGHT as u8);
        SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
        SetGpuReg(REG_OFFSET_WINOUT, WINOUT_WIN01_OBJ);
        SetGpuReg(REG_OFFSET_WININ, 19);
    }
    SetGpuReg(
        REG_OFFSET_WIN0H,
        crate::gl!((sTradeAnim.r()).wirelessWinRight) as u16
            | (crate::gl!((sTradeAnim.r()).wirelessWinLeft) as u16) << 8,
    );
    SetGpuReg(
        REG_OFFSET_WIN0V,
        crate::gl!((sTradeAnim.r()).wirelessWinBottom) as u16
            | (crate::gl!((sTradeAnim.r()).wirelessWinTop) as u16) << 8,
    );
    *data += 1;
    crate::gl!((sTradeAnim.r()).wirelessWinLeft -= 5);
    crate::gl!((sTradeAnim.r()).wirelessWinRight += 5);
    if crate::gl!((sTradeAnim.r()).wirelessWinLeft) < 80 {
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_CloseCenterWhiteColumn(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data == 0 {
        crate::gl!((sTradeAnim.r()).wirelessWinLeft = 80);
        crate::gl!((sTradeAnim.r()).wirelessWinRight = 160);
        SetGpuReg(REG_OFFSET_WINOUT, WINOUT_WIN01_OBJ);
        SetGpuReg(REG_OFFSET_WININ, 19);
    }
    SetGpuReg(
        REG_OFFSET_WIN0H,
        crate::gl!((sTradeAnim.r()).wirelessWinRight) as u16
            | (crate::gl!((sTradeAnim.r()).wirelessWinLeft) as u16) << 8,
    );
    SetGpuReg(
        REG_OFFSET_WIN0V,
        crate::gl!((sTradeAnim.r()).wirelessWinBottom) as u16
            | (crate::gl!((sTradeAnim.r()).wirelessWinTop) as u16) << 8,
    );
    if crate::gl!((sTradeAnim.r()).wirelessWinLeft) != 120 {
        *data += 1;
        crate::gl!((sTradeAnim.r()).wirelessWinLeft += 5);
        crate::gl!((sTradeAnim.r()).wirelessWinRight -= 5);
        if crate::gl!((sTradeAnim.r()).wirelessWinLeft) > 115 {
            BlendPalettes(0x8, 0, 65535);
        }
    } else {
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
        DestroyTask(taskId);
    }
}
pub(crate) fn CB2_SaveAndEndWirelessTrade() {
    match crate::gl!(gMain.state) {
        0 => {
            crate::gl!(gMain.state = 1);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_CommunicationStandby5),
            );
            DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
        }
        1 => {
            SetTradeLinkStandbyCallback(0);
            crate::gl!(gMain.state = 2);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        2 => {
            if _IsLinkTaskFinished() != 0 {
                crate::gl!(gMain.state = 3);
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::label!(gText_SavingDontTurnOffPower).link(),
                );
                DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 0);
                IncrementGameStat(GAME_STAT_POKEMON_TRADES);
                LinkFullSave_Init();
                crate::gl!((sTradeAnim.r()).timer = 0);
            }
        }
        3 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) == 5
            {
                crate::gl!(gMain.state = 4);
            }
        }
        4 => {
            if LinkFullSave_WriteSector() != 0 {
                crate::gl!(gMain.state = 5);
            } else {
                crate::gl!((sTradeAnim.r()).timer = 0);
                crate::gl!(gMain.state = 3);
            }
        }
        5 => {
            LinkFullSave_ReplaceLastSector();
            crate::gl!(gMain.state = 6);
            crate::gl!((sTradeAnim.r()).timer = 0);
        }
        6 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 10
            {
                if GetMultiplayerId() == 0 {
                    crate::gl!((sTradeAnim.r()).timer = (Random() as i32 % 30) as u32);
                } else {
                    crate::gl!((sTradeAnim.r()).timer = 0);
                }
                crate::gl!(gMain.state = 7);
            }
        }
        7 => {
            if crate::gl!((sTradeAnim.r()).timer) == 0 {
                SetTradeLinkStandbyCallback(1);
                crate::gl!(gMain.state = 8);
            } else {
                crate::gl!((sTradeAnim.r()).timer -= 1);
            }
        }
        8 => {
            if _IsLinkTaskFinished() != 0 {
                LinkFullSave_SetLastSectorSignature();
                crate::gl!(gMain.state = 9);
            }
        }
        9 => {
            if ({
                crate::gl!((sTradeAnim.r()).timer += 1);
                crate::gl!((sTradeAnim.r()).timer)
            }) > 60
            {
                crate::gl!(gMain.state += 1);
                SetTradeLinkStandbyCallback(2);
            }
        }
        10 => {
            if _IsLinkTaskFinished() != 0 {
                FadeOutBGM(3);
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                crate::gl!(gMain.state = 11);
            }
        }
        11 => {
            if crate::gl!(gPaletteFade.active()) == 0 && IsBGMStopped() == TRUE {
                SetTradeLinkStandbyCallback(3);
                crate::gl!(gMain.state = 12);
            }
        }
        12 if _IsLinkTaskFinished() != 0 => {
            gSoftResetDisabled.set(FALSE);
            SetMainCallback2(Some(CB2_FreeTradeAnim));
        }
        _ => {}
    }
    if HasLinkErrorOccurred() == 0 {
        RunTasks();
    }
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
