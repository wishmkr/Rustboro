//! Translated from `src/trainer_card.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback, gGameVersion};
use crate::bg::LoadBgTiles;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, HideBg, IsDma3ManagerBusyWithBgCopy,
    ResetBgsAndClearDma3BusyFlags, ShowBg, WriteSequenceToBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest_util::CountPlayerMuseumPaintings;
use crate::easy_chat::CopyEasyChatWord;
use crate::event_data::{FlagGet, IsNationalPokedexEnabled};
use crate::frontier_pass::CB2_ReshowFrontierPass;
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::international_string_util::{GetStringCenterAlignXOffset, GetStringRightAlignXOffset};
use crate::link::{
    SetCloseLinkCallback, gLinkPlayers, gReceivedRemoteLinkPlayers, gWirelessCommType,
};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::menu::{AddTextPrinterParameterized3, DrawDialogueFrame, LoadMessageBoxAndBorderGfx};
use crate::money::GetMoney;
use crate::overworld::{GetGameStat, Overworld_IsRecvQueueAtMax};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, ResetPaletteFade, TintPalette_CustomTone,
    TintPalette_SepiaTone, TransferPlttBuffer, UpdatePaletteFade,
};
use crate::pokedex::{GetHoennPokedexCount, GetNationalPokedexCount, HasAllHoennMons};
use crate::pokemon::FacilityClassToPicIndex;
use crate::pokemon_icon::{GetMonIconPaletteIndexFromSpecies, GetMonIconTiles};
use crate::scanline_effect::{ScanlineEffect_Clear, ScanlineEffect_Stop};
use crate::sound::{IsSEPlaying, PlaySE};
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::ConvertInternationalString;
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::gTasks;
use crate::task::task_get;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::text::DeactivateAllTextPrinters;
use crate::text::GetStringWidth;
use crate::trainer_pokemon_sprites::CreateTrainerCardTrainerPicSprite;
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::InUnionRoom;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect, FreeAllWindowBuffers,
    PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
// The C's names for task and sprite data slots.
const tFlipState: usize = 0;
const tCardTop: usize = 1;
// Data tables (translate with cdata.py): sTrainerCardStickers_Gfx sUnused_Pal sHoennTrainerCardBronze_Pal sKantoTrainerCardGreen_Pal sHoennTrainerCardCopper_Pal sKantoTrainerCardBronze_Pal sHoennTrainerCardSilver_Pal sKantoTrainerCardSilver_Pal sHoennTrainerCardGold_Pal sKantoTrainerCardGold_Pal sHoennTrainerCardFemaleBg_Pal sKantoTrainerCardFemaleBg_Pal sHoennTrainerCardBadges_Pal sKantoTrainerCardBadges_Pal sTrainerCardStar_Pal sTrainerCardSticker1_Pal sTrainerCardSticker2_Pal sTrainerCardSticker3_Pal sTrainerCardSticker4_Pal sHoennTrainerCardBadges_Gfx sKantoTrainerCardBadges_Gfx sTrainerCardBgTemplates sTrainerCardWindowTemplates sHoennTrainerCardPals sKantoTrainerCardPals sTrainerCardTextColors sTrainerCardStatColors sTimeColonInvisibleTextColors sTrainerPicOffset sTrainerPicFacilityClass sTrainerCardFlipTasks sTimeColonTextColors sText_HofTime sLinkBattleTexts widths.1 xOffsets.2 yOffsets.0 yOffsetsLine1.4 yOffsetsLine2.3

/// `struct TrainerCardData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrainerCardData {
    pub mainState: u8,
    pub printState: u8,
    pub gfxLoadState: u8,
    pub bgPalLoadState: u8,
    pub flipDrawState: u8,
    pub isLink: u8,
    pub timeColonBlinkTimer: u8,
    pub timeColonInvisible: u8,
    pub onBack: u8,
    pub allowDMACopy: u8,
    pub hasPokedex: u8,
    pub hasHofResult: u8,
    pub hasLinkResults: u8,
    pub hasBattleTowerWins: u8,
    pub unused_E: u8,
    pub unused_F: u8,
    pub hasTrades: u8,
    pub badgeCount: CArray<u8, 8>,
    pub easyChatProfile: CArray<CArray<u8, 13>, 4>,
    pub textPlayersCard: CArray<u8, 70>,
    pub textHofTime: CArray<u8, 70>,
    pub textLinkBattleType: CArray<u8, 140>,
    pub textLinkBattleWins: CArray<u8, 70>,
    pub textLinkBattleLosses: CArray<u8, 140>,
    pub textNumTrades: CArray<u8, 140>,
    pub textBerryCrushPts: CArray<u8, 140>,
    pub textUnionRoomStats: CArray<u8, 70>,
    pub textNumLinkPokeblocks: CArray<u8, 70>,
    pub textNumLinkContests: CArray<u8, 70>,
    pub textBattleFacilityStat: CArray<u8, 70>,
    pub monIconPal: CArray<u16, 96>,
    pub flipBlendY: i8,
    pub timeColonNeedDraw: u8,
    pub cardType: u8,
    pub isHoenn: u8,
    pub blendColor: u16,
    pub callback2: Option<fn()>,
    pub trainerCard: TrainerCard,
    pub frontTilemap: CArray<u16, 600>,
    pub backTilemap: CArray<u16, 600>,
    pub bgTilemap: CArray<u16, 600>,
    pub badgeTiles: CArray<u8, 1024>,
    pub stickerTiles: CArray<u8, 512>,
    pub cardTiles: CArray<u8, 8960>,
    pub cardTilemapBuffer: CArray<u16, 4096>,
    pub bgTilemapBuffer: CArray<u16, 4096>,
    pub cardTop: u16,
    pub language: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TrainerCardData {}

unsafe impl Sync for TrainerCardData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<TrainerCardData>() == 31916);
    assert!(offset_of!(TrainerCardData, mainState) == 0);
    assert!(offset_of!(TrainerCardData, printState) == 1);
    assert!(offset_of!(TrainerCardData, gfxLoadState) == 2);
    assert!(offset_of!(TrainerCardData, bgPalLoadState) == 3);
    assert!(offset_of!(TrainerCardData, flipDrawState) == 4);
    assert!(offset_of!(TrainerCardData, isLink) == 5);
    assert!(offset_of!(TrainerCardData, timeColonBlinkTimer) == 6);
    assert!(offset_of!(TrainerCardData, timeColonInvisible) == 7);
    assert!(offset_of!(TrainerCardData, onBack) == 8);
    assert!(offset_of!(TrainerCardData, allowDMACopy) == 9);
    assert!(offset_of!(TrainerCardData, hasPokedex) == 10);
    assert!(offset_of!(TrainerCardData, hasHofResult) == 11);
    assert!(offset_of!(TrainerCardData, hasLinkResults) == 12);
    assert!(offset_of!(TrainerCardData, hasBattleTowerWins) == 13);
    assert!(offset_of!(TrainerCardData, unused_E) == 14);
    assert!(offset_of!(TrainerCardData, unused_F) == 15);
    assert!(offset_of!(TrainerCardData, hasTrades) == 16);
    assert!(offset_of!(TrainerCardData, badgeCount) == 17);
    assert!(offset_of!(TrainerCardData, easyChatProfile) == 25);
    assert!(offset_of!(TrainerCardData, textPlayersCard) == 77);
    assert!(offset_of!(TrainerCardData, textHofTime) == 147);
    assert!(offset_of!(TrainerCardData, textLinkBattleType) == 217);
    assert!(offset_of!(TrainerCardData, textLinkBattleWins) == 357);
    assert!(offset_of!(TrainerCardData, textLinkBattleLosses) == 427);
    assert!(offset_of!(TrainerCardData, textNumTrades) == 567);
    assert!(offset_of!(TrainerCardData, textBerryCrushPts) == 707);
    assert!(offset_of!(TrainerCardData, textUnionRoomStats) == 847);
    assert!(offset_of!(TrainerCardData, textNumLinkPokeblocks) == 917);
    assert!(offset_of!(TrainerCardData, textNumLinkContests) == 987);
    assert!(offset_of!(TrainerCardData, textBattleFacilityStat) == 1057);
    assert!(offset_of!(TrainerCardData, monIconPal) == 1128);
    assert!(offset_of!(TrainerCardData, flipBlendY) == 1320);
    assert!(offset_of!(TrainerCardData, timeColonNeedDraw) == 1321);
    assert!(offset_of!(TrainerCardData, cardType) == 1322);
    assert!(offset_of!(TrainerCardData, isHoenn) == 1323);
    assert!(offset_of!(TrainerCardData, blendColor) == 1324);
    assert!(offset_of!(TrainerCardData, callback2) == 1328);
    assert!(offset_of!(TrainerCardData, trainerCard) == 1332);
    assert!(offset_of!(TrainerCardData, frontTilemap) == 1432);
    assert!(offset_of!(TrainerCardData, backTilemap) == 2632);
    assert!(offset_of!(TrainerCardData, bgTilemap) == 3832);
    assert!(offset_of!(TrainerCardData, badgeTiles) == 5032);
    assert!(offset_of!(TrainerCardData, stickerTiles) == 6056);
    assert!(offset_of!(TrainerCardData, cardTiles) == 6568);
    assert!(offset_of!(TrainerCardData, cardTilemapBuffer) == 15528);
    assert!(offset_of!(TrainerCardData, bgTilemapBuffer) == 23720);
    assert!(offset_of!(TrainerCardData, cardTop) == 31912);
    assert!(offset_of!(TrainerCardData, language) == 31914);
};

const CARD_FLIP_Y: i16 = 77;
const STATE_CLOSE_CARD: u8 = 14;
const STATE_CLOSE_CARD_LINK: u8 = 16;
const STATE_HANDLE_INPUT_BACK: u8 = 11;
const STATE_HANDLE_INPUT_FRONT: u8 = 10;
const STATE_WAIT_FLIP_TO_BACK: u8 = 12;
const STATE_WAIT_FLIP_TO_FRONT: u8 = 13;
const STATE_WAIT_LINK_PARTNER: u8 = 15;
const WIN_CARD_TEXT: u8 = 1;
const WIN_MSG: u8 = 0;
const WIN_TRAINER_PIC: u8 = 2;

static sHoennTrainerCardBadges_Gfx: Table<CArray<u32, 146>> =
    Table((&raw const crate::data::trainer_card::sHoennTrainerCardBadges_Gfx).cast());
static sHoennTrainerCardBadges_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sHoennTrainerCardBadges_Pal).cast());
static sHoennTrainerCardFemaleBg_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sHoennTrainerCardFemaleBg_Pal).cast());
static sHoennTrainerCardPals: Table<CArray<crate::global::Link<u16>, 5>> =
    Table((&raw const crate::data::trainer_card::sHoennTrainerCardPals).cast());
static sKantoTrainerCardBadges_Gfx: Table<CArray<u32, 168>> =
    Table((&raw const crate::data::trainer_card::sKantoTrainerCardBadges_Gfx).cast());
static sKantoTrainerCardBadges_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sKantoTrainerCardBadges_Pal).cast());
static sKantoTrainerCardFemaleBg_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sKantoTrainerCardFemaleBg_Pal).cast());
static sKantoTrainerCardPals: Table<CArray<crate::global::Link<u16>, 5>> =
    Table((&raw const crate::data::trainer_card::sKantoTrainerCardPals).cast());
static sLinkBattleTexts: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::trainer_card::sLinkBattleTexts).cast());
static sText_HofTime: Table<CArray<u8, 9>> =
    Table((&raw const crate::data::trainer_card::sText_HofTime).cast());
static sTimeColonTextColors: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::trainer_card::sTimeColonTextColors).cast());
static sTrainerCardBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardBgTemplates).cast());
static sTrainerCardFlipTasks: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardFlipTasks).cast());
static sTrainerCardStar_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardStar_Pal).cast());
static sTrainerCardStatColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardStatColors).cast());
static sTrainerCardSticker1_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardSticker1_Pal).cast());
static sTrainerCardSticker2_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardSticker2_Pal).cast());
static sTrainerCardSticker3_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardSticker3_Pal).cast());
static sTrainerCardSticker4_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardSticker4_Pal).cast());
static sTrainerCardStickers_Gfx: Table<CArray<u32, 93>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardStickers_Gfx).cast());
static sTrainerCardTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardTextColors).cast());
static sTrainerCardWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::trainer_card::sTrainerCardWindowTemplates).cast());
static sTrainerPicFacilityClass: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::trainer_card::sTrainerPicFacilityClass).cast());
static sTrainerPicOffset: Table<CArray<CArray<CArray<u8, 2>, 2>, 2>> =
    Table((&raw const crate::data::trainer_card::sTrainerPicOffset).cast());
static widths_1: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::trainer_card::widths_1).cast());
static xOffsets_2: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::trainer_card::xOffsets_2).cast());
static yOffsetsLine1_4: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::trainer_card::yOffsetsLine1_4).cast());
static yOffsetsLine2_3: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::trainer_card::yOffsetsLine2_3).cast());
static yOffsets_0: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::trainer_card::yOffsets_0).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gTrainerCards: crate::global::Global<CArray<TrainerCard, 4>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sData: crate::global::Slot<TrainerCardData> = crate::global::Slot::new();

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
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub(crate) fn VblankCb_TrainerCard() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    BlinkTimeColon();
    if crate::gl!((sData.r()).allowDMACopy) != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(
                        crate::gl!(&raw(crate::global::scanline_buffers())[0]) as usize as u32
                    );
                    (dmaRegs.at(1)).write_volatile(crate::gl!(
                        &raw(crate::global::scanline_buffers())[1]
                    ) as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
}
pub(crate) fn HblankCb_TrainerCard() {
    let backup: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
    crate::global::Link::<u16>::io(67109384_).write_volatile(0);
    let bgVOffset: u16 = crate::gl!(
        (crate::global::scanline_buffers())[1]
            [crate::global::Link::<u16>::io(67108870_).read_volatile() as i32 & 0xFF]
    );
    crate::global::Link::<u16>::io(67108882_).write_volatile(bgVOffset);
    crate::global::Link::<u16>::io(67109384_).write_volatile(backup);
}
pub(crate) fn CB2_TrainerCard() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn CloseTrainerCard(taskId: u8) {
    SetMainCallback2(crate::gl!((sData.r()).callback2));
    FreeAllWindowBuffers();
    Free(sData.link().cast());
    sData.clear();
    DestroyTask(taskId);
}
pub(crate) fn Task_TrainerCard(taskId: u8) {
    match crate::gl!((sData.r()).mainState) {
        0 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                FillWindowPixelBuffer(WIN_CARD_TEXT, 0);
                crate::gl!((sData.r()).mainState += 1);
            }
        }
        1 => {
            if PrintAllOnCardFront() != 0 {
                crate::gl!((sData.r()).mainState += 1);
            }
        }
        2 => {
            DrawTrainerCardWindow(WIN_CARD_TEXT);
            crate::gl!((sData.r()).mainState += 1);
        }
        3 => {
            FillWindowPixelBuffer(WIN_TRAINER_PIC, 0);
            CreateTrainerCardTrainerPic();
            DrawTrainerCardWindow(WIN_TRAINER_PIC);
            crate::gl!((sData.r()).mainState += 1);
        }
        4 => {
            DrawCardScreenBackground(crate::global::Loan::to(crate::gl!(
                &(sData.r()).bgTilemap[0]
            )));
            crate::gl!((sData.r()).mainState += 1);
        }
        5 => {
            DrawCardFrontOrBack(crate::global::Loan::to(crate::gl!(
                &(sData.r()).frontTilemap[0]
            )));
            crate::gl!((sData.r()).mainState += 1);
        }
        6 => {
            DrawStarsAndBadgesOnCard();
            crate::gl!((sData.r()).mainState += 1);
        }
        7 => {
            if gWirelessCommType.get() == 1 && gReceivedRemoteLinkPlayers.get() == 1 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(230, 150);
            }
            BlendPalettes(PALETTES_ALL, 16, crate::gl!((sData.r()).blendColor));
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, crate::gl!((sData.r()).blendColor));
            SetVBlankCallback(Some(VblankCb_TrainerCard));
            crate::gl!((sData.r()).mainState += 1);
        }
        8 => {
            if UpdatePaletteFade() == 0 && IsDma3ManagerBusyWithBgCopy() == 0 {
                PlaySE(SE_RG_CARD_OPEN);
                crate::gl!((sData.r()).mainState = STATE_HANDLE_INPUT_FRONT);
            }
        }
        9 => {
            if IsSEPlaying() == 0 {
                crate::gl!((sData.r()).mainState += 1);
            }
        }
        STATE_HANDLE_INPUT_FRONT => {
            if gReceivedRemoteLinkPlayers.get() == 0
                && crate::gl!((sData.r()).timeColonNeedDraw) != 0
            {
                PrintTimeOnCard();
                DrawTrainerCardWindow(WIN_CARD_TEXT);
                crate::gl!((sData.r()).timeColonNeedDraw = FALSE);
            }
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                FlipTrainerCard();
                PlaySE(SE_RG_CARD_FLIP);
                crate::gl!((sData.r()).mainState = STATE_WAIT_FLIP_TO_BACK);
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                if gReceivedRemoteLinkPlayers.get() != 0
                    && crate::gl!((sData.r()).isLink) != 0
                    && InUnionRoom() == TRUE as u32
                {
                    crate::gl!((sData.r()).mainState = STATE_WAIT_LINK_PARTNER);
                } else {
                    BeginNormalPaletteFade(
                        PALETTES_ALL,
                        0,
                        0,
                        16,
                        crate::gl!((sData.r()).blendColor),
                    );
                    crate::gl!((sData.r()).mainState = STATE_CLOSE_CARD);
                }
            }
        }
        STATE_WAIT_FLIP_TO_BACK => {
            if IsCardFlipTaskActive() != 0 && Overworld_IsRecvQueueAtMax() != TRUE as u32 {
                PlaySE(SE_RG_CARD_OPEN);
                crate::gl!((sData.r()).mainState = STATE_HANDLE_INPUT_BACK);
            }
        }
        STATE_HANDLE_INPUT_BACK => {
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                if gReceivedRemoteLinkPlayers.get() != 0
                    && crate::gl!((sData.r()).isLink) != 0
                    && InUnionRoom() == TRUE as u32
                {
                    crate::gl!((sData.r()).mainState = STATE_WAIT_LINK_PARTNER);
                } else if gReceivedRemoteLinkPlayers.get() != 0 {
                    BeginNormalPaletteFade(
                        PALETTES_ALL,
                        0,
                        0,
                        16,
                        crate::gl!((sData.r()).blendColor),
                    );
                    crate::gl!((sData.r()).mainState = STATE_CLOSE_CARD);
                } else {
                    FlipTrainerCard();
                    crate::gl!((sData.r()).mainState = STATE_WAIT_FLIP_TO_FRONT);
                    PlaySE(SE_RG_CARD_FLIP);
                }
            } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                if gReceivedRemoteLinkPlayers.get() != 0
                    && crate::gl!((sData.r()).isLink) != 0
                    && InUnionRoom() == TRUE as u32
                {
                    crate::gl!((sData.r()).mainState = STATE_WAIT_LINK_PARTNER);
                } else {
                    BeginNormalPaletteFade(
                        PALETTES_ALL,
                        0,
                        0,
                        16,
                        crate::gl!((sData.r()).blendColor),
                    );
                    crate::gl!((sData.r()).mainState = STATE_CLOSE_CARD);
                }
            }
        }
        STATE_WAIT_LINK_PARTNER => {
            SetCloseLinkCallback();
            DrawDialogueFrame(WIN_MSG, TRUE);
            AddTextPrinterParameterized(
                WIN_MSG,
                FONT_NORMAL,
                crate::global::Link::table(
                    &crate::data::strings::gText_WaitingTrainerFinishReading,
                ),
                0,
                1,
                255,
                None,
            );
            CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
            crate::gl!((sData.r()).mainState = STATE_CLOSE_CARD_LINK);
        }
        STATE_CLOSE_CARD_LINK => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, crate::gl!((sData.r()).blendColor));
                crate::gl!((sData.r()).mainState = STATE_CLOSE_CARD);
            }
        }
        STATE_CLOSE_CARD => {
            if UpdatePaletteFade() == 0 {
                CloseTrainerCard(taskId);
            }
        }
        STATE_WAIT_FLIP_TO_FRONT
            if IsCardFlipTaskActive() != 0 && Overworld_IsRecvQueueAtMax() != TRUE as u32 =>
        {
            crate::gl!((sData.r()).mainState = STATE_HANDLE_INPUT_FRONT);
            PlaySE(SE_RG_CARD_OPEN);
        }
        _ => {}
    }
}
fn LoadCardGfx() -> u8 {
    match crate::gl!((sData.r()).gfxLoadState) {
        0 => {
            if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                LZ77UnCompWram(
                    crate::global::Link::table(&crate::data::graphics::gHoennTrainerCardBg_Tilemap),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).bgTilemap[0])).cast(),
                );
            } else {
                LZ77UnCompWram(
                    crate::global::Link::table(&crate::data::graphics::gKantoTrainerCardBg_Tilemap),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).bgTilemap[0])).cast(),
                );
            }
        }
        1 => {
            if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                LZ77UnCompWram(
                    crate::global::Link::table(
                        &crate::data::graphics::gHoennTrainerCardBack_Tilemap,
                    ),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).backTilemap[0])).cast(),
                );
            } else {
                LZ77UnCompWram(
                    crate::global::Link::table(
                        &crate::data::graphics::gKantoTrainerCardBack_Tilemap,
                    ),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).backTilemap[0])).cast(),
                );
            }
        }
        2 => {
            if crate::gl!((sData.r()).isLink) == 0 {
                if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                    LZ77UnCompWram(
                        crate::global::Link::table(
                            &crate::data::graphics::gHoennTrainerCardFront_Tilemap,
                        ),
                        crate::global::Loan::to(crate::gl!(&(sData.r()).frontTilemap[0])).cast(),
                    );
                } else {
                    LZ77UnCompWram(
                        crate::global::Link::table(
                            &crate::data::graphics::gKantoTrainerCardFront_Tilemap,
                        ),
                        crate::global::Loan::to(crate::gl!(&(sData.r()).frontTilemap[0])).cast(),
                    );
                }
            } else {
                if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                    LZ77UnCompWram(
                        crate::global::Link::table(
                            &crate::data::graphics::gHoennTrainerCardFrontLink_Tilemap,
                        ),
                        crate::global::Loan::to(crate::gl!(&(sData.r()).frontTilemap[0])).cast(),
                    );
                } else {
                    LZ77UnCompWram(
                        crate::global::Link::table(
                            &crate::data::graphics::gKantoTrainerCardFrontLink_Tilemap,
                        ),
                        crate::global::Loan::to(crate::gl!(&(sData.r()).frontTilemap[0])).cast(),
                    );
                }
            }
        }
        3 => {
            if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                LZ77UnCompWram(
                    crate::global::Link::first(&sHoennTrainerCardBadges_Gfx),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).badgeTiles[0])).cast(),
                );
            } else {
                LZ77UnCompWram(
                    crate::global::Link::first(&sKantoTrainerCardBadges_Gfx),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).badgeTiles[0])).cast(),
                );
            }
        }
        4 => {
            if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                LZ77UnCompWram(
                    crate::global::Link::table(&crate::data::graphics::gHoennTrainerCard_Gfx),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).cardTiles[0])).cast(),
                );
            } else {
                LZ77UnCompWram(
                    crate::global::Link::table(&crate::data::graphics::gKantoTrainerCard_Gfx),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).cardTiles[0])).cast(),
                );
            }
        }
        5 => {
            if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG {
                LZ77UnCompWram(
                    crate::global::Link::first(&sTrainerCardStickers_Gfx),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).stickerTiles[0])).cast(),
                );
            }
        }
        _ => {
            crate::gl!((sData.r()).gfxLoadState = 0);
            return TRUE;
        }
    }
    crate::gl!((sData.r()).gfxLoadState += 1);
    FALSE
}
pub(crate) fn CB2_InitTrainerCard() {
    'l1: {
        let sw1: u8 = crate::gl!(gMain.state);
        let matched = sw1 == 0
            || sw1 == 1
            || sw1 == 2
            || sw1 == 3
            || sw1 == 4
            || sw1 == 5
            || sw1 == 6
            || sw1 == 7
            || sw1 == 8
            || sw1 == 9
            || sw1 == 10;
        let mut fall = false;
        if sw1 == 0 {
            ResetGpuRegs();
            SetUpTrainerCardTask();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 1 {
            {
                {
                    let mut _dest: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::video(
                        (OAM as i32 as usize as *mut c_void) as usize,
                    );
                    let mut _size: u32 = OAM_SIZE;
                    {
                        {
                            let mut tmp: u32 = 0;
                            crate::store!(tmp, 0);
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                                    (dmaRegs.at(2)).write_volatile(0x85000000 | (_size / 4));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                    }
                }
            }
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!((sData.r()).blendColor) == 0 {
                {
                    {
                        let mut _dest: crate::global::Loan<'_, u16> =
                            crate::global::Link::<u16>::video(
                                (PLTT as i32 as usize as *mut c_void) as usize,
                            );
                        let mut _size: u32 = PLTT_SIZE;
                        {
                            {
                                let mut tmp: u16 = 0;
                                crate::store!(tmp, 0);
                                {
                                    {
                                        let dmaRegs: crate::global::Loan<'_, u32> =
                                            crate::global::Link::<u32>::io(67109076_);
                                        dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                        (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                                        (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                        let _ = (dmaRegs.at(2)).read_volatile();
                                    }
                                }
                            }
                        }
                    }
                }
            }
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 3 {
            fall = true;
            ResetSpriteData();
            FreeAllSpritePalettes();
            ResetPaletteFade();
            crate::gl!(gMain.state += 1);
        }
        if fall || sw1 == 4 {
            InitBgsAndWindows();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 5 {
            LoadMonIconGfx();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 6 {
            if LoadCardGfx() == TRUE {
                crate::gl!(gMain.state += 1);
            }
            break 'l1;
        }
        if sw1 == 7 {
            LoadStickerGfx();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 8 {
            InitGpuRegs();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 9 {
            BufferTextsVarsForCardPage2();
            crate::gl!(gMain.state += 1);
            break 'l1;
        }
        if sw1 == 10 {
            if SetCardBgsAndPals() == TRUE {
                crate::gl!(gMain.state += 1);
            }
            break 'l1;
        }
        if !matched {
            SetTrainerCardCb2();
            break 'l1;
        }
    }
}
fn GetCappedGameStat(statId: u8, maxValue: u32) -> u32 {
    let statValue: u32 = GetGameStat(statId);
    if maxValue < statValue {
        maxValue
    } else {
        statValue
    }
}
fn HasAllFrontierSymbols() -> u8 {
    for i in 0..NUM_FRONTIER_FACILITIES {
        if FlagGet(FLAG_SYS_TOWER_SILVER + 2 * i as u16) == 0
            || FlagGet(FLAG_SYS_TOWER_GOLD + 2 * i as u16) == 0
        {
            return FALSE;
        }
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn CountPlayerTrainerStars() -> u32 {
    let mut stars: u8 = 0;
    if GetGameStat(GAME_STAT_ENTERED_HOF) != 0 {
        stars += 1;
    }
    if HasAllHoennMons() != 0 {
        stars += 1;
    }
    if CountPlayerMuseumPaintings() >= CONTEST_CATEGORIES_COUNT as u8 {
        stars += 1;
    }
    if HasAllFrontierSymbols() != 0 {
        stars += 1;
    }
    stars as u32
}
fn GetRubyTrainerStars(trainerCard: &crate::global::Global<TrainerCard>) -> u8 {
    let mut stars: u8 = 0;
    if crate::gl!(trainerCard.hofDebutHours) != 0
        || crate::gl!(trainerCard.hofDebutMinutes) != 0
        || crate::gl!(trainerCard.hofDebutSeconds) != 0
    {
        stars += 1;
    }
    if crate::gl!(trainerCard.caughtAllHoenn) != 0 {
        stars += 1;
    }
    if crate::gl!(trainerCard.battleTowerStraightWins) > 49 {
        stars += 1;
    }
    if crate::gl!(trainerCard.hasAllPaintings) != 0 {
        stars += 1;
    }
    stars
}
fn SetPlayerCardData(trainerCard: &crate::global::Global<TrainerCard>, cardType: u8) {
    crate::gl!(trainerCard.gender = crate::gl!((crate::save_blocks::save2()).playerGender));
    crate::gl!(trainerCard.playTimeHours = crate::gl!((crate::save_blocks::save2()).playTimeHours));
    crate::gl!(
        trainerCard.playTimeMinutes =
            crate::gl!((crate::save_blocks::save2()).playTimeMinutes) as u16
    );
    let mut playTime: u32 = GetGameStat(GAME_STAT_FIRST_HOF_PLAY_TIME);
    if GetGameStat(GAME_STAT_ENTERED_HOF) == 0 {
        playTime = 0;
    }
    crate::gl!(trainerCard.hofDebutHours = (playTime >> 16) as u16);
    crate::gl!(trainerCard.hofDebutMinutes = (playTime >> 8) as u16 & 0xFF);
    crate::gl!(trainerCard.hofDebutSeconds = playTime as u16 & 0xFF);
    if playTime >> 16 > 999 {
        crate::gl!(trainerCard.hofDebutHours = 999);
        crate::gl!(trainerCard.hofDebutMinutes = 59);
        crate::gl!(trainerCard.hofDebutSeconds = 59);
    }
    crate::gl!(trainerCard.hasPokedex = FlagGet(FLAG_SYS_POKEDEX_GET));
    crate::gl!(trainerCard.caughtAllHoenn = HasAllHoennMons() as u8);
    crate::gl!(trainerCard.caughtMonsCount = GetCaughtMonsCount());
    crate::gl!(
        trainerCard.trainerId =
            (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u16) << 8
                | crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u16
    );
    crate::gl!(
        trainerCard.linkBattleWins = GetCappedGameStat(GAME_STAT_LINK_BATTLE_WINS, 9999) as u16
    );
    crate::gl!(
        trainerCard.linkBattleLosses = GetCappedGameStat(GAME_STAT_LINK_BATTLE_LOSSES, 9999) as u16
    );
    crate::gl!(
        trainerCard.pokemonTrades = GetCappedGameStat(GAME_STAT_POKEMON_TRADES, 0xFFFF) as u16
    );
    crate::gl!(
        trainerCard.money = GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        )))
    );
    for i in 0..TRAINER_CARD_PROFILE_LENGTH {
        crate::gl!(
            trainerCard.easyChatProfile[i] =
                crate::gl!((crate::save_blocks::save1()).easyChatProfile[i])
        );
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&trainerCard.playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    'l2: {
        let sw1: u8 = cardType;
        let mut fall = false;
        if sw1 == CARD_TYPE_EMERALD {
            fall = true;
            crate::gl!(trainerCard.battleTowerWins = 0);
            crate::gl!(trainerCard.battleTowerStraightWins = 0);
        }
        if fall || sw1 == CARD_TYPE_FRLG {
            crate::gl!(
                trainerCard.contestsWithFriends =
                    GetCappedGameStat(GAME_STAT_WON_LINK_CONTEST, 999) as u16
            );
            crate::gl!(
                trainerCard.pokeblocksWithFriends =
                    GetCappedGameStat(GAME_STAT_POKEBLOCKS_WITH_FRIENDS, 0xFFFF) as u16
            );
            if CountPlayerMuseumPaintings() >= CONTEST_CATEGORIES_COUNT as u8 {
                crate::gl!(trainerCard.hasAllPaintings = TRUE);
            }
            crate::gl!(trainerCard.stars = GetRubyTrainerStars(trainerCard));
            break 'l2;
        }
        if sw1 == CARD_TYPE_RS {
            crate::gl!(trainerCard.battleTowerWins = 0);
            crate::gl!(trainerCard.battleTowerStraightWins = 0);
            crate::gl!(trainerCard.contestsWithFriends = 0);
            crate::gl!(trainerCard.pokeblocksWithFriends = 0);
            crate::gl!(trainerCard.hasAllPaintings = 0);
            crate::gl!(trainerCard.stars = 0);
            break 'l2;
        }
    }
}
fn TrainerCard_GenerateCardForPlayer(mut trainerCard: crate::global::Loan<'_, TrainerCard>) {
    crate::c::fill(trainerCard.cast::<u8>(), 0, 100);
    (*trainerCard).version = GAME_VERSION;
    SetPlayerCardData(trainerCard.r(), CARD_TYPE_EMERALD);
    (*trainerCard).hasAllFrontierSymbols = HasAllFrontierSymbols() as u16;
    (*trainerCard).frontierBP = crate::gl!((crate::save_blocks::save2()).frontier.cardBattlePoints);
    if (*trainerCard).hasAllFrontierSymbols != 0 {
        (*trainerCard).stars += 1;
    }
    if (*trainerCard).gender == FEMALE {
        (*trainerCard).unionRoomClass = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::pokemon::gUnionRoomFacilityClasses,
        ))[(*trainerCard).trainerId as i32 % 8 + NUM_UNION_ROOM_CLASSES as i32]
            as u8;
    } else {
        (*trainerCard).unionRoomClass = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::pokemon::gUnionRoomFacilityClasses,
        ))[(*trainerCard).trainerId as i32 % 8] as u8;
    }
}
pub fn TrainerCard_GenerateCardForLinkPlayer(
    mut trainerCard: crate::global::Loan<'_, TrainerCard>,
) {
    crate::c::fill(trainerCard.cast::<u8>(), 0, 0x60);
    (*trainerCard).version = GAME_VERSION;
    SetPlayerCardData(trainerCard.r(), CARD_TYPE_EMERALD);
    (*trainerCard).linkHasAllFrontierSymbols = HasAllFrontierSymbols() as u16;
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        *(&raw mut (*trainerCard).linkPoints.frontier as *mut u16) =
            crate::gl!((crate::save_blocks::save2()).frontier.cardBattlePoints)
    };
    if (*trainerCard).linkHasAllFrontierSymbols != 0 {
        (*trainerCard).stars += 1;
    }
    if (*trainerCard).gender == FEMALE {
        (*trainerCard).unionRoomClass = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::pokemon::gUnionRoomFacilityClasses,
        ))[(*trainerCard).trainerId as i32 % 8 + NUM_UNION_ROOM_CLASSES as i32]
            as u8;
    } else {
        (*trainerCard).unionRoomClass = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::pokemon::gUnionRoomFacilityClasses,
        ))[(*trainerCard).trainerId as i32 % 8] as u8;
    }
}
pub fn CopyTrainerCardData(
    mut dst: crate::global::Loan<'_, TrainerCard>,
    mut src: crate::global::Loan<'_, TrainerCard>,
    gameVersion: u8,
) {
    crate::c::fill(dst.cast::<u8>(), 0, 100);
    (*dst).version = gameVersion;
    match VersionToCardType(gameVersion) {
        CARD_TYPE_FRLG => {
            crate::c::copy(dst.cast::<u8>(), src.cast::<u8>(), 0x60);
        }
        CARD_TYPE_RS => {
            crate::c::copy(dst.cast::<u8>(), src.cast::<u8>(), 0x38);
        }
        CARD_TYPE_EMERALD => {
            crate::c::copy(dst.cast::<u8>(), src.cast::<u8>(), 0x60);
            (*dst).linkPoints.frontier = 0;
            (*dst).hasAllFrontierSymbols = (*src).linkHasAllFrontierSymbols;
            (*dst).frontierBP = unsafe {
                /* SAFETY: a pointer the game made itself, as in C. */
                *(&raw mut (*src).linkPoints.frontier as *mut u16)
            };
        }
        _ => {}
    }
}
fn SetDataFromTrainerCard() {
    crate::gl!((sData.r()).hasPokedex = FALSE);
    crate::gl!((sData.r()).hasHofResult = FALSE);
    crate::gl!((sData.r()).hasLinkResults = FALSE);
    crate::gl!((sData.r()).hasBattleTowerWins = FALSE);
    crate::gl!((sData.r()).unused_E = FALSE);
    crate::gl!((sData.r()).unused_F = FALSE);
    crate::gl!((sData.r()).hasTrades = FALSE);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(sData.r()).badgeCount[0])).cast::<u8>(),
        0,
        8,
    );
    if crate::gl!((sData.r()).trainerCard.hasPokedex) != 0 {
        crate::gl!((sData.r()).hasPokedex += 1);
    }
    if crate::gl!((sData.r()).trainerCard.hofDebutHours) != 0
        || crate::gl!((sData.r()).trainerCard.hofDebutMinutes) != 0
        || crate::gl!((sData.r()).trainerCard.hofDebutSeconds) != 0
    {
        crate::gl!((sData.r()).hasHofResult += 1);
    }
    if crate::gl!((sData.r()).trainerCard.linkBattleWins) != 0
        || crate::gl!((sData.r()).trainerCard.linkBattleLosses) != 0
    {
        crate::gl!((sData.r()).hasLinkResults += 1);
    }
    if crate::gl!((sData.r()).trainerCard.pokemonTrades) != 0 {
        crate::gl!((sData.r()).hasTrades += 1);
    }
    if crate::gl!((sData.r()).trainerCard.battleTowerWins) != 0
        || crate::gl!((sData.r()).trainerCard.battleTowerStraightWins) != 0
    {
        crate::gl!((sData.r()).hasBattleTowerWins += 1);
    }
    let mut i: u8 = 0;
    let mut badgeFlag: u32 = FLAG_BADGE01_GET;
    while badgeFlag < 2159 {
        if FlagGet(badgeFlag as u16) != 0 {
            crate::gl!((sData.r()).badgeCount[i] += 1);
        }
        badgeFlag += 1;
        i += 1;
    }
}
fn InitGpuRegs() {
    SetGpuReg(REG_OFFSET_DISPCNT, 12352);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
    SetGpuReg(REG_OFFSET_BLDCNT, 193);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    SetGpuReg(REG_OFFSET_WININ, 63);
    SetGpuReg(REG_OFFSET_WINOUT, 30);
    SetGpuReg(REG_OFFSET_WIN0V, DISPLAY_HEIGHT);
    SetGpuReg(REG_OFFSET_WIN0H, DISPLAY_WIDTH);
    if gReceivedRemoteLinkPlayers.get() != 0 {
        EnableInterrupts(199);
    } else {
        EnableInterrupts(3);
    }
}
fn UpdateCardFlipRegs(cardTop: u16) {
    let mut blendY: i8 = ((cardTop as i32 + 40) / 10) as i8;
    if blendY <= 4 {
        blendY = 0;
    }
    crate::gl!((sData.r()).flipBlendY = blendY);
    SetGpuReg(REG_OFFSET_BLDY, crate::gl!((sData.r()).flipBlendY) as u16);
    SetGpuReg(
        REG_OFFSET_WIN0V,
        (crate::gl!((sData.r()).cardTop) << 8) | (DISPLAY_HEIGHT - crate::gl!((sData.r()).cardTop)),
    );
}
fn ResetGpuRegs() {
    SetVBlankCallback(None);
    SetHBlankCallback(None);
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
}
fn InitBgsAndWindows() {
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sTrainerCardBgTemplates), 4);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    InitWindows(crate::global::Rom::of(&sTrainerCardWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadMessageBoxAndBorderGfx();
}
fn SetTrainerCardCb2() {
    SetMainCallback2(Some(CB2_TrainerCard));
}
fn SetUpTrainerCardTask() {
    ResetTasks();
    ScanlineEffect_Stop();
    CreateTask(Some(Task_TrainerCard), 0);
    InitTrainerCardData();
    SetDataFromTrainerCard();
}
fn PrintAllOnCardFront() -> u8 {
    match crate::gl!((sData.r()).printState) {
        0 => {
            PrintNameOnCardFront();
        }
        1 => {
            PrintIdOnCard();
        }
        2 => {
            PrintMoneyOnCard();
        }
        3 => {
            PrintPokedexOnCard();
        }
        4 => {
            PrintTimeOnCard();
        }
        5 => {
            PrintProfilePhraseOnCard();
        }
        _ => {
            crate::gl!((sData.r()).printState = 0);
            return TRUE;
        }
    }
    crate::gl!((sData.r()).printState += 1);
    FALSE
}
fn PrintAllOnCardBack() -> u8 {
    match crate::gl!((sData.r()).printState) {
        0 => {
            PrintNameOnCardBack();
        }
        1 => {
            PrintHofDebutTimeOnCard();
        }
        2 => {
            PrintLinkBattleResultsOnCard();
        }
        3 => {
            PrintTradesStringOnCard();
        }
        4 => {
            PrintBerryCrushStringOnCard();
            PrintPokeblockStringOnCard();
        }
        5 => {
            PrintUnionStringOnCard();
            PrintContestStringOnCard();
        }
        6 => {
            PrintPokemonIconsOnCard();
            PrintBattleFacilityStringOnCard();
        }
        7 => {
            PrintStickersOnCard();
        }
        _ => {
            crate::gl!((sData.r()).printState = 0);
            return TRUE;
        }
    }
    crate::gl!((sData.r()).printState += 1);
    FALSE
}
fn BufferTextsVarsForCardPage2() {
    BufferNameForCardBack();
    BufferHofDebutTime();
    BufferLinkBattleResults();
    BufferNumTrades();
    BufferBerryCrushPoints();
    BufferUnionRoomStats();
    BufferLinkPokeblocksNum();
    BufferLinkContestNum();
    BufferBattleFacilityStats();
}
fn PrintNameOnCardFront() {
    let mut buffer: CArray<u8, 32> = zeroed();
    let txtPtr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::items(&mut buffer),
        crate::global::Rom::table(&crate::data::strings::gText_TrainerCardName),
    );
    StringCopy(
        txtPtr,
        crate::global::View::of_cell(crate::gl!(&(sData.r()).trainerCard.playerName[0])),
    );
    ConvertInternationalString(txtPtr, crate::gl!((sData.r()).language));
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            20,
            28,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(buffer.as_mut_ptr())
            },
        );
    } else {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            16,
            33,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(buffer.as_mut_ptr())
            },
        );
    }
}
fn PrintIdOnCard() {
    let mut buffer: CArray<u8, 32> = zeroed();
    let mut xPos: i32 = 0;
    let mut top: u32 = 0;
    let txtPtr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::items(&mut buffer),
        crate::global::Rom::table(&crate::data::strings::gText_TrainerCardIDNo),
    );
    ConvertIntToDecimalStringN(
        txtPtr,
        crate::gl!((sData.r()).trainerCard.trainerId) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        5,
    );
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG {
        xPos = GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Loan::items(&mut buffer).rom(),
            80,
        ) + 132;
        top = 9;
    } else {
        xPos = GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Loan::items(&mut buffer).rom(),
            96,
        ) + 120;
        top = 9;
    }
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        xPos as u8,
        top as u8,
        crate::global::Link::first(&sTrainerCardTextColors),
        TEXT_SKIP_DRAW as i8,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.as_mut_ptr())
        },
    );
}
fn PrintMoneyOnCard() {
    let mut xOffset: i32 = 0;
    let mut top: u8 = 0;
    if crate::gl!((sData.r()).isHoenn) == 0 {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            20,
            56,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Link::table(&crate::data::strings::gText_TrainerCardMoney),
        );
    } else {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            16,
            57,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Link::table(&crate::data::strings::gText_TrainerCardMoney),
        );
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((sData.r()).trainerCard.money) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        6,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_PokedollarVar1),
    );
    if crate::gl!((sData.r()).isHoenn) == 0 {
        xOffset = GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
            144,
        );
        top = 56;
    } else {
        xOffset = GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
            128,
        );
        top = 57;
    }
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        xOffset as u8,
        top,
        crate::global::Link::first(&sTrainerCardTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
}
fn GetCaughtMonsCount() -> u16 {
    if IsNationalPokedexEnabled() != 0 {
        return GetNationalPokedexCount(FLAG_GET_CAUGHT);
    } else {
        return GetHoennPokedexCount(FLAG_GET_CAUGHT);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PrintPokedexOnCard() {
    let mut xOffset: i32 = 0;
    let mut top: u8 = 0;
    if FlagGet(FLAG_SYS_POKEDEX_GET) != 0 {
        if crate::gl!((sData.r()).isHoenn) == 0 {
            AddTextPrinterParameterized3(
                WIN_CARD_TEXT,
                FONT_NORMAL,
                20,
                72,
                crate::global::Link::first(&sTrainerCardTextColors),
                TEXT_SKIP_DRAW as i8,
                crate::global::Link::table(&crate::data::strings::gText_TrainerCardPokedex),
            );
        } else {
            AddTextPrinterParameterized3(
                WIN_CARD_TEXT,
                FONT_NORMAL,
                16,
                73,
                crate::global::Link::first(&sTrainerCardTextColors),
                TEXT_SKIP_DRAW as i8,
                crate::global::Link::table(&crate::data::strings::gText_TrainerCardPokedex),
            );
        }
        StringCopy(
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::gl!((sData.r()).trainerCard.caughtMonsCount) as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                3,
            ),
            crate::global::Rom::table(&crate::data::strings::gText_EmptyString6),
        );
        if crate::gl!((sData.r()).isHoenn) == 0 {
            xOffset = GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
                144,
            );
            top = 72;
        } else {
            xOffset = GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
                128,
            );
            top = 73;
        }
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            xOffset as u8,
            top,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
    }
}
fn PrintTimeOnCard() {
    let mut hours: u16 = 0;
    let mut minutes: u16 = 0;
    let mut x: u32 = 0;
    let mut y: u32 = 0;
    if crate::gl!((sData.r()).isHoenn) == 0 {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            20,
            88,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Link::table(&crate::data::strings::gText_TrainerCardTime),
        );
    } else {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            16,
            89,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Link::table(&crate::data::strings::gText_TrainerCardTime),
        );
    }
    if crate::gl!((sData.r()).isLink) != 0 {
        hours = crate::gl!((sData.r()).trainerCard.playTimeHours);
        minutes = crate::gl!((sData.r()).trainerCard.playTimeMinutes);
    } else {
        hours = crate::gl!((crate::save_blocks::save2()).playTimeHours);
        minutes = crate::gl!((crate::save_blocks::save2()).playTimeMinutes) as u16;
    }
    if hours > 999 {
        hours = 999;
    }
    if minutes > 59 {
        minutes = 59;
    }
    let width: i32 = GetStringWidth(
        FONT_NORMAL,
        crate::global::Rom::table(&crate::data::strings::gText_Colon2),
        0,
    );
    if crate::gl!((sData.r()).isHoenn) == 0 {
        x = 144;
        y = 88;
    } else {
        x = 128;
        y = 89;
    }
    let totalWidth: u32 = width as u32 + 30;
    x -= totalWidth;
    FillWindowPixelRect(WIN_CARD_TEXT, 0, x as u16, y as u16, totalWidth as u16, 15);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        hours as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        x as u8,
        y as u8,
        crate::global::Link::first(&sTrainerCardTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    x += 18;
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        x as u8,
        y as u8,
        sTimeColonTextColors[crate::gl!((sData.r()).timeColonInvisible)],
        TEXT_SKIP_DRAW as i8,
        crate::global::Link::table(&crate::data::strings::gText_Colon2),
    );
    x += width as u32;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        minutes as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        x as u8,
        y as u8,
        crate::global::Link::first(&sTrainerCardTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
}
fn PrintProfilePhraseOnCard() {
    if crate::gl!((sData.r()).isLink) != 0 {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            8,
            yOffsetsLine1_4[crate::gl!((sData.r()).isHoenn)],
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&(sData.r()).easyChatProfile[0][0])),
        );
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            GetStringWidth(
                FONT_NORMAL,
                crate::global::View::of_cell(crate::gl!(&(sData.r()).easyChatProfile[0][0])),
                0,
            ) as u8
                + 14,
            yOffsetsLine1_4[crate::gl!((sData.r()).isHoenn)],
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&(sData.r()).easyChatProfile[1][0])),
        );
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            8,
            yOffsetsLine2_3[crate::gl!((sData.r()).isHoenn)],
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&(sData.r()).easyChatProfile[2][0])),
        );
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            GetStringWidth(
                FONT_NORMAL,
                crate::global::View::of_cell(crate::gl!(&(sData.r()).easyChatProfile[2][0])),
                0,
            ) as u8
                + 14,
            yOffsetsLine2_3[crate::gl!((sData.r()).isHoenn)],
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&(sData.r()).easyChatProfile[3][0])),
        );
    }
}
fn BufferNameForCardBack() {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(sData.r()).textPlayersCard[0])),
        crate::global::View::of_cell(crate::gl!(&(sData.r()).trainerCard.playerName[0])),
    );
    ConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&(sData.r()).textPlayersCard[0])),
        crate::gl!((sData.r()).language),
    );
    if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::View::of_cell(crate::gl!(&(sData.r()).textPlayersCard[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textPlayersCard[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Var1sTrainerCard),
        );
    }
}
fn PrintNameOnCardBack() {
    if crate::gl!((sData.r()).isHoenn) == 0 {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            136,
            9,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&(sData.r()).textPlayersCard[0])),
        );
    } else {
        AddTextPrinterParameterized3(
            WIN_CARD_TEXT,
            FONT_NORMAL,
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::View::of_cell(crate::gl!(&(sData.r()).textPlayersCard[0])),
                216,
            ) as u8,
            9,
            crate::global::Link::first(&sTrainerCardTextColors),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&(sData.r()).textPlayersCard[0])),
        );
    }
}
fn BufferHofDebutTime() {
    if crate::gl!((sData.r()).hasHofResult) != 0 {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((sData.r()).trainerCard.hofDebutHours) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            3,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::gl!((sData.r()).trainerCard.hofDebutMinutes) as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            2,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::gl!((sData.r()).trainerCard.hofDebutSeconds) as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            2,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textHofTime[0])),
            crate::global::Rom::first(&sText_HofTime),
        );
    }
}
fn PrintStatOnBackOfCard(
    top: u8,
    statName: crate::global::Link<u8>,
    stat: crate::global::Link<u8>,
    color: crate::global::Link<u8>,
) {
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        xOffsets_2[crate::gl!((sData.r()).isHoenn)],
        top * 16 + 33,
        crate::global::Link::first(&sTrainerCardTextColors),
        TEXT_SKIP_DRAW as i8,
        statName,
    );
    AddTextPrinterParameterized3(
        WIN_CARD_TEXT,
        FONT_NORMAL,
        GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            stat.rom(),
            widths_1[crate::gl!((sData.r()).isHoenn)] as i32,
        ) as u8,
        top * 16 + 33,
        color,
        TEXT_SKIP_DRAW as i8,
        stat,
    );
}
fn PrintHofDebutTimeOnCard() {
    if crate::gl!((sData.r()).hasHofResult) != 0 {
        PrintStatOnBackOfCard(
            0,
            crate::global::Link::table(&crate::data::strings::gText_HallOfFameDebut),
            crate::global::Loan::to(crate::gl!(&(sData.r()).textHofTime[0])),
            crate::global::Link::first(&sTrainerCardStatColors),
        );
    }
}
fn BufferLinkBattleResults() {
    if crate::gl!((sData.r()).hasLinkResults) != 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textLinkBattleType[0])),
            sLinkBattleTexts[crate::gl!((sData.r()).cardType)].rom(),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textLinkBattleWins[0])),
            crate::gl!((sData.r()).trainerCard.linkBattleWins) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            4,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textLinkBattleLosses[0])),
            crate::gl!((sData.r()).trainerCard.linkBattleLosses) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            4,
        );
    }
}
fn PrintLinkBattleResultsOnCard() {
    if crate::gl!((sData.r()).hasLinkResults) != 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::View::of_cell(crate::gl!(&(sData.r()).textLinkBattleWins[0])),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::View::of_cell(crate::gl!(&(sData.r()).textLinkBattleLosses[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_WinsLosses),
        );
        PrintStatOnBackOfCard(
            1,
            crate::global::Loan::to(crate::gl!(&(sData.r()).textLinkBattleType[0])),
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::first(&sTrainerCardTextColors),
        );
    }
}
fn BufferNumTrades() {
    if crate::gl!((sData.r()).hasTrades) != 0 {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textNumTrades[0])),
            crate::gl!((sData.r()).trainerCard.pokemonTrades) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            5,
        );
    }
}
fn PrintTradesStringOnCard() {
    if crate::gl!((sData.r()).hasTrades) != 0 {
        PrintStatOnBackOfCard(
            2,
            crate::global::Link::table(&crate::data::strings::gText_PokemonTrades),
            crate::global::Loan::to(crate::gl!(&(sData.r()).textNumTrades[0])),
            crate::global::Link::first(&sTrainerCardStatColors),
        );
    }
}
fn BufferBerryCrushPoints() {
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.linkPoints.berryCrush) != 0
    {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textBerryCrushPts[0])),
            crate::gl!((sData.r()).trainerCard.linkPoints.berryCrush) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            5,
        );
    }
}
fn PrintBerryCrushStringOnCard() {
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.linkPoints.berryCrush) != 0
    {
        PrintStatOnBackOfCard(
            4,
            crate::global::Link::table(&crate::data::strings::gText_BerryCrush),
            crate::global::Loan::to(crate::gl!(&(sData.r()).textBerryCrushPts[0])),
            crate::global::Link::first(&sTrainerCardStatColors),
        );
    }
}
fn BufferUnionRoomStats() {
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.unionRoomNum) != 0
    {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textUnionRoomStats[0])),
            crate::gl!((sData.r()).trainerCard.unionRoomNum) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            5,
        );
    }
}
fn PrintUnionStringOnCard() {
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.unionRoomNum) != 0
    {
        PrintStatOnBackOfCard(
            3,
            crate::global::Link::table(&crate::data::strings::gText_UnionTradesAndBattles),
            crate::global::Loan::to(crate::gl!(&(sData.r()).textUnionRoomStats[0])),
            crate::global::Link::first(&sTrainerCardStatColors),
        );
    }
}
fn BufferLinkPokeblocksNum() {
    if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.pokeblocksWithFriends) != 0
    {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((sData.r()).trainerCard.pokeblocksWithFriends) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            5,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textNumLinkPokeblocks[0])),
            crate::global::Rom::table(&crate::data::strings::gText_NumPokeblocks),
        );
    }
}
fn PrintPokeblockStringOnCard() {
    if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.pokeblocksWithFriends) != 0
    {
        PrintStatOnBackOfCard(
            3,
            crate::global::Link::table(&crate::data::strings::gText_PokeblocksWithFriends),
            crate::global::Loan::to(crate::gl!(&(sData.r()).textNumLinkPokeblocks[0])),
            crate::global::Link::first(&sTrainerCardStatColors),
        );
    }
}
fn BufferLinkContestNum() {
    if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.contestsWithFriends) != 0
    {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&(sData.r()).textNumLinkContests[0])),
            crate::gl!((sData.r()).trainerCard.contestsWithFriends) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            5,
        );
    }
}
fn PrintContestStringOnCard() {
    if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.contestsWithFriends) != 0
    {
        PrintStatOnBackOfCard(
            4,
            crate::global::Link::table(&crate::data::strings::gText_WonContestsWFriends),
            crate::global::Loan::to(crate::gl!(&(sData.r()).textNumLinkContests[0])),
            crate::global::Link::first(&sTrainerCardStatColors),
        );
    }
}
fn BufferBattleFacilityStats() {
    match crate::gl!((sData.r()).cardType) {
        CARD_TYPE_RS => {
            if crate::gl!((sData.r()).hasBattleTowerWins) != 0 {
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!((sData.r()).trainerCard.battleTowerWins) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    4,
                );
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::gl!((sData.r()).trainerCard.battleTowerStraightWins) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    4,
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&(sData.r()).textBattleFacilityStat[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_WinsStraight),
                );
            }
        }
        CARD_TYPE_EMERALD => {
            if crate::gl!((sData.r()).trainerCard.frontierBP) != 0 {
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!((sData.r()).trainerCard.frontierBP) as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    5,
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&(sData.r()).textBattleFacilityStat[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_NumBP),
                );
            }
        }
        CARD_TYPE_FRLG => {}
        _ => {}
    }
}
fn PrintBattleFacilityStringOnCard() {
    match crate::gl!((sData.r()).cardType) {
        CARD_TYPE_RS => {
            if crate::gl!((sData.r()).hasBattleTowerWins) != 0 {
                PrintStatOnBackOfCard(
                    5,
                    crate::global::Link::table(&crate::data::strings::gText_BattleTower),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).textBattleFacilityStat[0])),
                    crate::global::Link::first(&sTrainerCardTextColors),
                );
            }
        }
        CARD_TYPE_EMERALD => {
            if crate::gl!((sData.r()).trainerCard.frontierBP) != 0 {
                PrintStatOnBackOfCard(
                    5,
                    crate::global::Link::table(&crate::data::strings::gText_BattlePtsWon),
                    crate::global::Loan::to(crate::gl!(&(sData.r()).textBattleFacilityStat[0])),
                    crate::global::Link::first(&sTrainerCardStatColors),
                );
            }
        }
        CARD_TYPE_FRLG => {}
        _ => {}
    }
}
fn PrintPokemonIconsOnCard() {
    let paletteSlots: CArray<u8, 6> = CArray([5, 6, 7, 8, 9, 10]);
    let xOffsets: CArray<u8, 6> = CArray([0, 4, 8, 12, 16, 20]);
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG {
        for i in 0..(PARTY_SIZE as u8) {
            if crate::gl!((sData.r()).trainerCard.monSpecies[i]) != 0 {
                let monSpecies: u8 = GetMonIconPaletteIndexFromSpecies(crate::gl!(
                    (sData.r()).trainerCard.monSpecies[i]
                ));
                WriteSequenceToBgTilemapBuffer(
                    3,
                    16 * i as u16 + 224,
                    xOffsets[i] + 3,
                    15,
                    4,
                    4,
                    paletteSlots[monSpecies],
                    1,
                );
            }
        }
    }
}
fn LoadMonIconGfx() {
    CpuSet(
        {
            crate::global::Link::<CArray<u16, 16>>::table(&crate::data::graphics::gMonIconPalettes)
                .cast()
        },
        crate::global::Loan::to(crate::gl!(&(sData.r()).monIconPal[0])).cast(),
        0x60,
    );
    match crate::gl!((sData.r()).trainerCard.monIconTint) {
        MON_ICON_TINT_NORMAL => {}
        MON_ICON_TINT_BLACK => {
            TintPalette_CustomTone(
                crate::global::Loan::to(crate::gl!(&(sData.r()).monIconPal[0])),
                96,
                0,
                0,
                0,
            );
        }
        MON_ICON_TINT_PINK => {
            TintPalette_CustomTone(
                crate::global::Loan::to(crate::gl!(&(sData.r()).monIconPal[0])),
                96,
                500,
                330,
                310,
            );
        }
        MON_ICON_TINT_SEPIA => {
            TintPalette_SepiaTone(
                crate::global::Loan::to(crate::gl!(&(sData.r()).monIconPal[0])),
                96,
            );
        }
        _ => {}
    }
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&(sData.r()).monIconPal[0])).cast(),
        80,
        192,
    );
    for i in 0..(PARTY_SIZE as u8) {
        if crate::gl!((sData.r()).trainerCard.monSpecies[i]) != 0 {
            LoadBgTiles(
                3,
                (GetMonIconTiles(crate::gl!((sData.r()).trainerCard.monSpecies[i]), 0))
                    .rom()
                    .cast(),
                512,
                16 * i as u16 + 32,
            );
        }
    }
}
fn PrintStickersOnCard() {
    let paletteSlots: CArray<u8, 4> = CArray([11, 12, 13, 14]);
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG
        && crate::gl!((sData.r()).trainerCard.shouldDrawStickers) == TRUE
    {
        for i in 0..TRAINER_CARD_STICKER_TYPES {
            let sticker: u8 = crate::gl!((sData.r()).trainerCard.stickers[i]);
            if crate::gl!((sData.r()).trainerCard.stickers[i]) != 0 {
                WriteSequenceToBgTilemapBuffer(
                    3,
                    i as u16 * 4 + 320,
                    i * 3 + 2,
                    2,
                    2,
                    2,
                    paletteSlots[sticker as i32 - 1],
                    1,
                );
            }
        }
    }
}
fn LoadStickerGfx() {
    LoadPalette(
        crate::global::Rom::of(&*sTrainerCardSticker1_Pal)
            .link()
            .cast(),
        176,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTrainerCardSticker2_Pal)
            .link()
            .cast(),
        192,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTrainerCardSticker3_Pal)
            .link()
            .cast(),
        208,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTrainerCardSticker4_Pal)
            .link()
            .cast(),
        224,
        32,
    );
    LoadBgTiles(
        3,
        crate::global::Loan::to(crate::gl!(&(sData.r()).stickerTiles[0]))
            .rom()
            .cast(),
        1024,
        128,
    );
}
fn DrawTrainerCardWindow(windowId: u8) {
    PutWindowTilemap(windowId);
    CopyWindowToVram(windowId, COPYWIN_FULL);
}
fn SetCardBgsAndPals() -> u8 {
    'l1: {
        let sw1: u8 = crate::gl!((sData.r()).bgPalLoadState);
        let matched = sw1 == 0 || sw1 == 1 || sw1 == 2 || sw1 == 3 || sw1 == 4;
        let mut fall = false;
        if sw1 == 0 {
            LoadBgTiles(
                3,
                crate::global::Loan::to(crate::gl!(&(sData.r()).badgeTiles[0]))
                    .rom()
                    .cast(),
                1024,
                0,
            );
            break 'l1;
        }
        if sw1 == 1 {
            LoadBgTiles(
                0,
                crate::global::Loan::to(crate::gl!(&(sData.r()).cardTiles[0]))
                    .rom()
                    .cast(),
                0x1800,
                0,
            );
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!((sData.r()).cardType) != CARD_TYPE_FRLG {
                LoadPalette(
                    (sHoennTrainerCardPals[crate::gl!((sData.r()).trainerCard.stars)]).cast(),
                    0,
                    96,
                );
                LoadPalette(
                    crate::global::Rom::of(&*sHoennTrainerCardBadges_Pal)
                        .link()
                        .cast(),
                    48,
                    32,
                );
                if crate::gl!((sData.r()).trainerCard.gender) != MALE {
                    LoadPalette(
                        crate::global::Rom::of(&*sHoennTrainerCardFemaleBg_Pal)
                            .link()
                            .cast(),
                        16,
                        32,
                    );
                }
            } else {
                LoadPalette(
                    (sKantoTrainerCardPals[crate::gl!((sData.r()).trainerCard.stars)]).cast(),
                    0,
                    96,
                );
                LoadPalette(
                    crate::global::Rom::of(&*sKantoTrainerCardBadges_Pal)
                        .link()
                        .cast(),
                    48,
                    32,
                );
                if crate::gl!((sData.r()).trainerCard.gender) != MALE {
                    LoadPalette(
                        crate::global::Rom::of(&*sKantoTrainerCardFemaleBg_Pal)
                            .link()
                            .cast(),
                        16,
                        32,
                    );
                }
            }
            LoadPalette(
                crate::global::Rom::of(&*sTrainerCardStar_Pal).link().cast(),
                64,
                32,
            );
            break 'l1;
        }
        if sw1 == 3 {
            SetBgTilemapBuffer(
                0,
                crate::global::Loan::to(crate::gl!(&(sData.r()).cardTilemapBuffer[0])).cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sData.r()).bgTilemapBuffer[0])).cast(),
            );
            break 'l1;
        }
        if sw1 == 4 {
            fall = true;
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, 32, 32);
            FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 32, 32);
        }
        if fall || !matched {
            return 1;
        }
    }
    crate::gl!((sData.r()).bgPalLoadState += 1);
    0
}
fn DrawCardScreenBackground(ptr: crate::global::Loan<'_, u16>) {
    let dst: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sData.r()).bgTilemapBuffer[0]));
    for i in 0..20i16 {
        for j in 0..32i16 {
            if j < 30 {
                *dst.at(32 * i as i32 + j as i32) = *ptr.at(30 * i as i32 + j as i32);
            } else {
                *dst.at(32 * i as i32 + j as i32) = *ptr;
            }
        }
    }
    CopyBgTilemapBufferToVram(2);
}
fn DrawCardFrontOrBack(ptr: crate::global::Loan<'_, u16>) {
    let dst: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sData.r()).cardTilemapBuffer[0]));
    for i in 0..20i16 {
        for j in 0..32i16 {
            if j < 30 {
                *dst.at(32 * i as i32 + j as i32) = *ptr.at(30 * i as i32 + j as i32);
            } else {
                *dst.at(32 * i as i32 + j as i32) = *ptr;
            }
        }
    }
    CopyBgTilemapBufferToVram(0);
}
fn DrawStarsAndBadgesOnCard() {
    let mut i: i16 = 0;
    let mut x: i16 = 0;
    let mut tileNum: u16 = 192;
    let palNum: u8 = 3;
    FillBgTilemapBufferRect(
        3,
        143,
        15,
        yOffsets_0[crate::gl!((sData.r()).isHoenn)],
        crate::gl!((sData.r()).trainerCard.stars),
        1,
        4,
    );
    if crate::gl!((sData.r()).isLink) == 0 {
        x = 4;
        i = 0;
        while i < NUM_BADGES as i16 {
            if crate::gl!((sData.r()).badgeCount[i]) != 0 {
                FillBgTilemapBufferRect(3, tileNum, x as u8, 15, 1, 1, palNum);
                FillBgTilemapBufferRect(3, tileNum + 1, x as u8 + 1, 15, 1, 1, palNum);
                FillBgTilemapBufferRect(3, tileNum + 16, x as u8, 16, 1, 1, palNum);
                FillBgTilemapBufferRect(3, tileNum + 17, x as u8 + 1, 16, 1, 1, palNum);
            }
            i += 1;
            tileNum += 2;
            x += 3;
        }
    }
    CopyBgTilemapBufferToVram(3);
}
fn DrawCardBackStats() {
    if crate::gl!((sData.r()).cardType) == CARD_TYPE_FRLG {
        if crate::gl!((sData.r()).hasTrades) != 0 {
            FillBgTilemapBufferRect(3, 141, 27, 9, 1, 1, 1);
            FillBgTilemapBufferRect(3, 157, 27, 10, 1, 1, 1);
        }
        if crate::gl!((sData.r()).trainerCard.linkPoints.berryCrush) != 0 {
            FillBgTilemapBufferRect(3, 141, 21, 13, 1, 1, 1);
            FillBgTilemapBufferRect(3, 157, 21, 14, 1, 1, 1);
        }
        if crate::gl!((sData.r()).trainerCard.unionRoomNum) != 0 {
            FillBgTilemapBufferRect(3, 141, 27, 11, 1, 1, 1);
            FillBgTilemapBufferRect(3, 157, 27, 12, 1, 1, 1);
        }
    } else {
        if crate::gl!((sData.r()).hasTrades) != 0 {
            FillBgTilemapBufferRect(3, 141, 27, 9, 1, 1, 0);
            FillBgTilemapBufferRect(3, 157, 27, 10, 1, 1, 0);
        }
        if crate::gl!((sData.r()).trainerCard.contestsWithFriends) != 0 {
            FillBgTilemapBufferRect(3, 141, 27, 13, 1, 1, 0);
            FillBgTilemapBufferRect(3, 157, 27, 14, 1, 1, 0);
        }
        if crate::gl!((sData.r()).hasBattleTowerWins) != 0 {
            FillBgTilemapBufferRect(3, 141, 17, 15, 1, 1, 0);
            FillBgTilemapBufferRect(3, 157, 17, 16, 1, 1, 0);
            FillBgTilemapBufferRect(3, 140, 27, 15, 1, 1, 0);
            FillBgTilemapBufferRect(3, 156, 27, 16, 1, 1, 0);
        }
    }
    CopyBgTilemapBufferToVram(3);
}
fn BlinkTimeColon() {
    if ({
        crate::gl!((sData.r()).timeColonBlinkTimer += 1);
        crate::gl!((sData.r()).timeColonBlinkTimer)
    }) > 60
    {
        crate::gl!((sData.r()).timeColonBlinkTimer = 0);
        crate::gl!((sData.r()).timeColonInvisible ^= 1);
        crate::gl!((sData.r()).timeColonNeedDraw = TRUE);
    }
}
pub fn GetTrainerCardStars(cardId: u8) -> u8 {
    let trainerCards: crate::global::Loan<'_, TrainerCard> =
        crate::global::Loan::to(crate::gl!(&gTrainerCards[0]));
    (*trainerCards.at(cardId)).stars
}
fn FlipTrainerCard() {
    let taskId: u8 = CreateTask(Some(Task_DoCardFlipTask), 0);
    Task_DoCardFlipTask(taskId);
    SetHBlankCallback(Some(HblankCb_TrainerCard));
}
fn IsCardFlipTaskActive() -> u8 {
    if FindTaskIdByFunc(Some(Task_DoCardFlipTask)) == TASK_NONE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_DoCardFlipTask(taskId: u8) {
    while sTrainerCardFlipTasks[task_get(taskId, tFlipState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_BeginCardFlip(task: &crate::global::Global<Task>) -> u8 {
    HideBg(1);
    HideBg(3);
    ScanlineEffect_Stop();
    ScanlineEffect_Clear();
    for i in 0..(DISPLAY_HEIGHT as u32) {
        crate::gl!((crate::global::scanline_buffers())[1][i] = 0);
    }
    crate::gl!(task.data[tFlipState] += 1);
    FALSE
}
pub(crate) fn Task_AnimateCardFlipDown(task: &crate::global::Global<Task>) -> u8 {
    let mut cardTop: u32 = 0;
    let mut var: u32 = 0;
    crate::gl!((sData.r()).allowDMACopy = FALSE);
    if crate::gl!(task.data[tCardTop]) >= CARD_FLIP_Y {
        crate::gl!(task.data[tCardTop] = CARD_FLIP_Y);
    } else {
        crate::gl!(task.data[tCardTop] += 7);
    }
    crate::gl!((sData.r()).cardTop = crate::gl!(task.data[tCardTop]) as u16);
    UpdateCardFlipRegs(crate::gl!(task.data[tCardTop]) as u16);
    cardTop = crate::gl!(task.data[tCardTop]) as u32;
    let cardBottom: u32 = DISPLAY_HEIGHT as u32 - cardTop;
    let cardHeight: u32 = cardBottom - cardTop;
    let mut r6: u32 = cardTop.wrapping_neg() << 16;
    let mut r5: u32 = div_u32(0xa00000, cardHeight);
    r5 -= 0x10000;
    let mut var_24: u32 = r6;
    var_24 += r5 * cardHeight;
    let r10: u32 = div_u32(r5, cardHeight);
    r5 *= 2;
    let mut i: i16 = 0;
    while (i as u32) < cardTop {
        crate::gl!((crate::global::scanline_buffers())[0][i] = (i as u16).wrapping_neg());
        i += 1;
    }
    while i < cardBottom as i16 {
        var = r6 >> 16;
        r6 += r5;
        r5 -= r10;
        crate::gl!((crate::global::scanline_buffers())[0][i] = var as u16);
        i += 1;
    }
    var = var_24 >> 16;
    while i < DISPLAY_HEIGHT as i16 {
        crate::gl!((crate::global::scanline_buffers())[0][i] = var as u16);
        i += 1;
    }
    crate::gl!((sData.r()).allowDMACopy = TRUE);
    if crate::gl!(task.data[tCardTop]) >= CARD_FLIP_Y {
        crate::gl!(task.data[tFlipState] += 1);
    }
    FALSE
}
pub(crate) fn Task_DrawFlippedCardSide(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sData.r()).allowDMACopy = FALSE);
    if Overworld_IsRecvQueueAtMax() == TRUE as u32 {
        return FALSE;
    }
    loop {
        match crate::gl!((sData.r()).flipDrawState) {
            0 => {
                FillWindowPixelBuffer(WIN_CARD_TEXT, 0);
                FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 0x20, 0x20);
            }
            1 => {
                if crate::gl!((sData.r()).onBack) == 0 {
                    if PrintAllOnCardBack() == 0 {
                        return FALSE;
                    }
                } else {
                    if PrintAllOnCardFront() == 0 {
                        return FALSE;
                    }
                }
            }
            2 => {
                if crate::gl!((sData.r()).onBack) == 0 {
                    DrawCardFrontOrBack(crate::global::Loan::to(crate::gl!(
                        &(sData.r()).backTilemap[0]
                    )));
                } else {
                    DrawTrainerCardWindow(WIN_CARD_TEXT);
                }
            }
            3 => {
                if crate::gl!((sData.r()).onBack) == 0 {
                    DrawCardBackStats();
                } else {
                    FillWindowPixelBuffer(WIN_TRAINER_PIC, 0);
                }
            }
            4 => {
                if crate::gl!((sData.r()).onBack) != 0 {
                    CreateTrainerCardTrainerPic();
                }
            }
            _ => {
                crate::gl!(task.data[tFlipState] += 1);
                crate::gl!((sData.r()).allowDMACopy = TRUE);
                crate::gl!((sData.r()).flipDrawState = 0);
                return FALSE;
            }
        }
        crate::gl!((sData.r()).flipDrawState += 1);
        if gReceivedRemoteLinkPlayers.get() != 0 {
            break;
        }
    }
    FALSE
}
pub(crate) fn Task_SetCardFlipped(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sData.r()).allowDMACopy = FALSE);
    if crate::gl!((sData.r()).onBack) != 0 {
        DrawTrainerCardWindow(WIN_TRAINER_PIC);
        DrawCardScreenBackground(crate::global::Loan::to(crate::gl!(
            &(sData.r()).bgTilemap[0]
        )));
        DrawCardFrontOrBack(crate::global::Loan::to(crate::gl!(
            &(sData.r()).frontTilemap[0]
        )));
        DrawStarsAndBadgesOnCard();
    }
    DrawTrainerCardWindow(WIN_CARD_TEXT);
    crate::gl!((sData.r()).onBack ^= 1);
    crate::gl!(task.data[tFlipState] += 1);
    crate::gl!((sData.r()).allowDMACopy = TRUE);
    PlaySE(SE_RG_CARD_FLIPPING);
    FALSE
}
pub(crate) fn Task_AnimateCardFlipUp(task: &crate::global::Global<Task>) -> u8 {
    let mut cardTop: u32 = 0;
    let mut var: u32 = 0;
    crate::gl!((sData.r()).allowDMACopy = FALSE);
    if crate::gl!(task.data[tCardTop]) <= 5 {
        crate::gl!(task.data[tCardTop] = 0);
    } else {
        crate::gl!(task.data[tCardTop] -= 5);
    }
    crate::gl!((sData.r()).cardTop = crate::gl!(task.data[tCardTop]) as u16);
    UpdateCardFlipRegs(crate::gl!(task.data[tCardTop]) as u16);
    cardTop = crate::gl!(task.data[tCardTop]) as u32;
    let cardBottom: u32 = DISPLAY_HEIGHT as u32 - cardTop;
    let cardHeight: u32 = cardBottom - cardTop;
    let mut r6: u32 = cardTop.wrapping_neg() << 16;
    let mut r5: u32 = div_u32(0xa00000, cardHeight);
    r5 -= 0x10000;
    let mut var_24: u32 = r6;
    var_24 += r5 * cardHeight;
    let r10: u32 = div_u32(r5, cardHeight);
    r5 /= 2;
    let mut i: i16 = 0;
    while (i as u32) < cardTop {
        crate::gl!((crate::global::scanline_buffers())[0][i] = (i as u16).wrapping_neg());
        i += 1;
    }
    while i < cardBottom as i16 {
        var = r6 >> 16;
        r6 += r5;
        r5 += r10;
        crate::gl!((crate::global::scanline_buffers())[0][i] = var as u16);
        i += 1;
    }
    var = var_24 >> 16;
    while i < DISPLAY_HEIGHT as i16 {
        crate::gl!((crate::global::scanline_buffers())[0][i] = var as u16);
        i += 1;
    }
    crate::gl!((sData.r()).allowDMACopy = TRUE);
    if crate::gl!(task.data[tCardTop]) <= 0 {
        crate::gl!(task.data[tFlipState] += 1);
    }
    FALSE
}
pub(crate) fn Task_EndCardFlip(task: &crate::global::Global<Task>) -> u8 {
    ShowBg(1);
    ShowBg(3);
    SetHBlankCallback(None);
    DestroyTask(FindTaskIdByFunc(Some(Task_DoCardFlipTask)));
    FALSE
}
pub fn ShowPlayerTrainerCard(callback: Option<fn()>) {
    sData.alloc_zeroed(31916);
    crate::gl!((sData.r()).callback2 = callback);
    if callback == Some(CB2_ReshowFrontierPass as fn()) {
        crate::gl!((sData.r()).blendColor = 32767);
    } else {
        crate::gl!((sData.r()).blendColor = 0);
    }
    if InUnionRoom() == TRUE as u32 {
        crate::gl!((sData.r()).isLink = TRUE);
    } else {
        crate::gl!((sData.r()).isLink = FALSE);
    }
    crate::gl!((sData.r()).language = GAME_LANGUAGE);
    TrainerCard_GenerateCardForPlayer(crate::global::Loan::to(crate::gl!(
        &(sData.r()).trainerCard
    )));
    SetMainCallback2(Some(CB2_InitTrainerCard));
}
pub fn ShowTrainerCardInLink(cardId: u8, callback: Option<fn()>) {
    sData.alloc_zeroed(31916);
    crate::gl!((sData.r()).callback2 = callback);
    crate::gl!((sData.r()).isLink = TRUE);
    crate::gl!((sData.r()).trainerCard = crate::gl!(gTrainerCards[cardId]));
    crate::gl!((sData.r()).language = crate::gl!(gLinkPlayers[cardId].language) as u8);
    SetMainCallback2(Some(CB2_InitTrainerCard));
}
fn InitTrainerCardData() {
    crate::gl!((sData.r()).mainState = 0);
    crate::gl!(
        (sData.r()).timeColonBlinkTimer = crate::gl!((crate::save_blocks::save2()).playTimeVBlanks)
    );
    crate::gl!((sData.r()).timeColonInvisible = FALSE);
    crate::gl!((sData.r()).onBack = FALSE);
    crate::gl!((sData.r()).flipBlendY = 0);
    crate::gl!((sData.r()).cardType = GetSetCardType());
    for i in 0..TRAINER_CARD_PROFILE_LENGTH {
        CopyEasyChatWord(
            crate::global::Loan::to(crate::gl!(&(sData.r()).easyChatProfile[i][0])),
            crate::gl!((sData.r()).trainerCard.easyChatProfile[i]),
        );
    }
}
fn GetSetCardType() -> u8 {
    if sData.link().is_null() {
        if gGameVersion == VERSION_FIRE_RED as u8 || gGameVersion == VERSION_LEAF_GREEN as u8 {
            return CARD_TYPE_FRLG;
        } else if gGameVersion == VERSION_EMERALD {
            return CARD_TYPE_EMERALD;
        } else {
            return CARD_TYPE_RS;
        }
    } else {
        if crate::gl!((sData.r()).trainerCard.version) == VERSION_FIRE_RED as u8
            || crate::gl!((sData.r()).trainerCard.version) == VERSION_LEAF_GREEN as u8
        {
            crate::gl!((sData.r()).isHoenn = FALSE);
            return CARD_TYPE_FRLG;
        } else if crate::gl!((sData.r()).trainerCard.version) == VERSION_EMERALD {
            crate::gl!((sData.r()).isHoenn = TRUE);
            return CARD_TYPE_EMERALD;
        } else {
            crate::gl!((sData.r()).isHoenn = TRUE);
            return CARD_TYPE_RS;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn VersionToCardType(version: u8) -> u8 {
    if version == VERSION_FIRE_RED as u8 || version == VERSION_LEAF_GREEN as u8 {
        return CARD_TYPE_FRLG;
    } else if version == VERSION_EMERALD {
        return CARD_TYPE_EMERALD;
    } else {
        return CARD_TYPE_RS;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CreateTrainerCardTrainerPic() {
    if InUnionRoom() == 1 && gReceivedRemoteLinkPlayers.get() == 1 {
        CreateTrainerCardTrainerPicSprite(
            FacilityClassToPicIndex(crate::gl!((sData.r()).trainerCard.unionRoomClass) as u16),
            TRUE,
            sTrainerPicOffset[crate::gl!((sData.r()).isHoenn)]
                [crate::gl!((sData.r()).trainerCard.gender)][0] as u16,
            sTrainerPicOffset[crate::gl!((sData.r()).isHoenn)]
                [crate::gl!((sData.r()).trainerCard.gender)][1] as u16,
            8,
            WIN_TRAINER_PIC,
        );
    } else {
        CreateTrainerCardTrainerPicSprite(
            FacilityClassToPicIndex(
                sTrainerPicFacilityClass[crate::gl!((sData.r()).cardType)]
                    [crate::gl!((sData.r()).trainerCard.gender)] as u16,
            ),
            TRUE,
            sTrainerPicOffset[crate::gl!((sData.r()).isHoenn)]
                [crate::gl!((sData.r()).trainerCard.gender)][0] as u16,
            sTrainerPicOffset[crate::gl!((sData.r()).isHoenn)]
                [crate::gl!((sData.r()).trainerCard.gender)][1] as u16,
            8,
            WIN_TRAINER_PIC,
        );
    }
}
