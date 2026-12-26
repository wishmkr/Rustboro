//! Translated from `src/menu_specialized.c` by tools/rustport/c2rs.py.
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
    clippy::int_plus_one,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::unnecessary_cast,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::international_string_util::ConvertInternationalPlayerName;
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, ListMenuInit, gMultiuseListMenuTemplate,
};
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized3, AddTextPrinterParameterized4,
    ClearStdWindowAndFrameToTransparent, CreateYesNoMenu, DrawStdFrameWithCustomTileAndPalette,
    GetPlayerTextSpeedDelay, ScheduleBgCopyTilemapToVram, SetStandardWindowBorderStyle,
};
use crate::move_relearner::MoveRelearnerShowHideHearts;
use crate::palette::LoadPalette;
use crate::pokemon::{
    GetBoxMonGender, GetLevelFromBoxMonExp, GetMonData2, GetMonData3, GetMonGender,
    GetMonSpritePalFromSpeciesAndPersonality, gPlayerParty,
};
use crate::pokemon_storage_system::{
    GetAndCopyBoxMonDataAt, GetBoxMonDataAt, GetBoxNamePtr, GetBoxedMonPtr,
};
use crate::scanline_effect::ScanlineEffect_Clear;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SeekSpriteAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::string_util::{ConvertInternationalString, StringGet_Nickname};
use crate::text::{DeactivateAllTextPrinters, IsTextPrinterActive, RunTextPrinters};
use crate::text_window::LoadUserWindowBorderGfx;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

/// `gContestMoveTypeTextPointers`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gContestMoveTypeTextPointers: crate::c::Table<
    crate::c::CArray<crate::global::Link<u8>, 5>,
> = crate::c::Table((&raw const crate::data::contest::gContestMoveTypeTextPointers).cast());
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
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `GetMaxWidthInMenuTable` with this module's view of its types.
#[inline]
fn GetMaxWidthInMenuTable(a0: crate::global::Loan<'_, MenuAction>, a1: i32) -> i32 {
    crate::international_string_util::GetMaxWidthInMenuTable(a0.rom().cast(), a1)
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
}
/// `LoadSpecialPokePic` with this module's view of its types.
#[inline]
fn LoadSpecialPokePic(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
    a4: u8,
) {
    crate::decompress::LoadSpecialPokePic(crate::global::View::of_cell(a0).cast(), a1, a2, a3, a4);
}
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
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
/// `StringCopyPadded` with this module's view of its types.
#[inline]
fn StringCopyPadded<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
    a2: u8,
    a3: u16,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopyPadded(a0 as _, a1.rom().cast(), a2, a3).cast()
}
/// `StringLength` with this module's view of its types.
#[inline]
fn StringLength(a0: crate::global::Loan<'_, u8>) -> u16 {
    crate::string_util::StringLength(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sSparkleId: usize = 0;
const sDelayTimer: usize = 1;
const sNumExtraSparkles: usize = 2;
const sCurSparkleId: usize = 3;
const sMonSpriteId: usize = 4;
const sNextSparkleSpriteId: usize = 5;
// Data tables (translate with cdata.py): sWindowTemplates_MailboxMenu sPlayerNameTextColors sEmptyItemName sConditionGraphScanline sConditionToLineLength sMoveRelearnerWindowTemplates sMoveRelearnerYesNoMenuTemplate sMoveRelearnerMovesListTemplate sConditionPokeball_Gfx sConditionPokeballPlaceholder_Gfx sConditionSparkle_Gfx sConditionSparkle_Pal sOam_ConditionMonPic sOam_ConditionSelectionIcon sAnim_ConditionSelectionIcon_Selected sAnim_ConditionSelectionIcon_Unselected sAnims_ConditionSelectionIcon sOam_ConditionSparkle sAnim_ConditionSparkle sAnims_ConditionSparkle sSpriteTemplate_ConditionSparkle sConditionSparkleCoords sLvlUpStatStrings

static sAnims_ConditionSelectionIcon: Table<CArray<crate::global::Rom<AnimCmd>, 2>> =
    Table((&raw const crate::data::menu_specialized::sAnims_ConditionSelectionIcon).cast());
static sConditionGraphScanline: Table<ScanlineEffectParams> =
    Table((&raw const crate::data::menu_specialized::sConditionGraphScanline).cast());
static sConditionPokeballPlaceholder_Gfx: Table<CArray<u32, 8>> =
    Table((&raw const crate::data::menu_specialized::sConditionPokeballPlaceholder_Gfx).cast());
static sConditionPokeball_Gfx: Table<CArray<u32, 64>> =
    Table((&raw const crate::data::menu_specialized::sConditionPokeball_Gfx).cast());
static sConditionSparkleCoords: Table<CArray<CArray<i16, 2>, 10>> =
    Table((&raw const crate::data::menu_specialized::sConditionSparkleCoords).cast());
static sConditionSparkle_Gfx: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::menu_specialized::sConditionSparkle_Gfx).cast());
static sConditionSparkle_Pal: Table<CArray<u32, 224>> =
    Table((&raw const crate::data::menu_specialized::sConditionSparkle_Pal).cast());
static sConditionToLineLength: Table<CArray<u8, 256>> =
    Table((&raw const crate::data::menu_specialized::sConditionToLineLength).cast());
static sEmptyItemName: Table<CArray<u8, 1>> =
    Table((&raw const crate::data::menu_specialized::sEmptyItemName).cast());
static sLvlUpStatStrings: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::menu_specialized::sLvlUpStatStrings).cast());
static sMoveRelearnerMovesListTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::menu_specialized::sMoveRelearnerMovesListTemplate).cast());
static sMoveRelearnerWindowTemplates: Table<CArray<WindowTemplate, 6>> =
    Table((&raw const crate::data::menu_specialized::sMoveRelearnerWindowTemplates).cast());
static sMoveRelearnerYesNoMenuTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::menu_specialized::sMoveRelearnerYesNoMenuTemplate).cast());
static sOam_ConditionMonPic: Table<OamData> =
    Table((&raw const crate::data::menu_specialized::sOam_ConditionMonPic).cast());
static sOam_ConditionSelectionIcon: Table<OamData> =
    Table((&raw const crate::data::menu_specialized::sOam_ConditionSelectionIcon).cast());
static sPlayerNameTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::menu_specialized::sPlayerNameTextColors).cast());
static sSpriteTemplate_ConditionSparkle: Table<SpriteTemplate> =
    Table((&raw const crate::data::menu_specialized::sSpriteTemplate_ConditionSparkle).cast());
static sWindowTemplates_MailboxMenu: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::menu_specialized::sWindowTemplates_MailboxMenu).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMailboxWindowIds: crate::global::Global<Aligned<CArray<u8, 3>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMailboxList: crate::global::Slot<ListMenuItem> = crate::global::Slot::new();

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
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub fn MailboxMenu_Alloc(count: u8) -> u8 {
    sMailboxList.alloc((count as u32 + 1) * 8);
    if sMailboxList.link().is_null() {
        return FALSE;
    }
    for i in 0..3u8 {
        crate::gl!(sMailboxWindowIds[i] = WINDOW_NONE);
    }
    TRUE
}
pub fn MailboxMenu_AddWindow(windowIdx: u8) -> u8 {
    if crate::gl!(sMailboxWindowIds[windowIdx]) == WINDOW_NONE {
        if windowIdx == MAILBOXWIN_OPTIONS {
            let mut template: WindowTemplate = sWindowTemplates_MailboxMenu[windowIdx];
            template.width = GetMaxWidthInMenuTable(
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (&raw const (*crate::global::Rom::of(
                            &crate::data::player_pc::gMailboxMailOptions,
                        )
                        .cast::<CArray<MenuAction, 0>>())[0])
                            .cast_mut(),
                    )
                },
                4,
            ) as u8;
            crate::gl!(sMailboxWindowIds[windowIdx] = AddWindow(&template) as u8);
        } else {
            crate::gl!(
                sMailboxWindowIds[windowIdx] =
                    AddWindow(&sWindowTemplates_MailboxMenu[windowIdx]) as u8
            );
        }
        SetStandardWindowBorderStyle(crate::gl!(sMailboxWindowIds[windowIdx]), FALSE);
    }
    crate::gl!(sMailboxWindowIds[windowIdx])
}
pub fn MailboxMenu_RemoveWindow(windowIdx: u8) {
    ClearStdWindowAndFrameToTransparent(crate::gl!(sMailboxWindowIds[windowIdx]), FALSE);
    ClearWindowTilemap(crate::gl!(sMailboxWindowIds[windowIdx]));
    RemoveWindow(crate::gl!(sMailboxWindowIds[windowIdx]));
    crate::gl!(sMailboxWindowIds[windowIdx] = WINDOW_NONE);
}
fn MailboxMenu_GetWindowId(windowIdx: u8) -> u8 {
    crate::gl!(sMailboxWindowIds[windowIdx])
}
pub(crate) fn MailboxMenu_ItemPrintFunc(windowId: u8, itemId: u32, y: u8) {
    let mut buffer: CArray<u8, 30> = zeroed();
    if itemId == LIST_CANCEL as u32 {
        return;
    }
    StringCopy(
        crate::global::Loan::items(&mut buffer),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).mail[PARTY_SIZE as u32 + itemId].playerName[0]
        )),
    );
    ConvertInternationalPlayerName(crate::global::Loan::items(&mut buffer));
    let length: u16 = StringLength(crate::global::Loan::items(&mut buffer));
    if length < 6 {
        ConvertInternationalString(crate::global::Loan::items(&mut buffer), LANGUAGE_JAPANESE);
    }
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        8,
        y,
        0,
        0,
        crate::global::Link::first(&sPlayerNameTextColors),
        TEXT_SKIP_DRAW as i8,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.as_mut_ptr())
        },
    );
}
pub fn MailboxMenu_CreateList(page: &crate::global::Global<PlayerPCItemPageStruct>) -> u8 {
    let mut i: u16 = 0;
    while i < crate::gl!(page.count) as u16 {
        (*sMailboxList.link().at(i)).name = crate::global::Link::first(&sEmptyItemName);
        (*sMailboxList.link().at(i)).id = i as i32;
        i += 1;
    }
    (*sMailboxList.link().at(i)).name =
        crate::global::Link::table(&crate::data::strings::gText_Cancel2);
    (*sMailboxList.link().at(i)).id = LIST_CANCEL;
    crate::gl!(gMultiuseListMenuTemplate.items = sMailboxList.link());
    crate::gl!(gMultiuseListMenuTemplate.totalItems = crate::gl!(page.count) as u16 + 1);
    crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(sMailboxWindowIds[1]));
    crate::gl!(gMultiuseListMenuTemplate.header_X = 0);
    crate::gl!(gMultiuseListMenuTemplate.item_X = 8);
    crate::gl!(gMultiuseListMenuTemplate.cursor_X = 0);
    crate::gl!(gMultiuseListMenuTemplate.maxShowed = 8);
    crate::gl!(gMultiuseListMenuTemplate.set_upText_Y(9));
    crate::gl!(gMultiuseListMenuTemplate.set_cursorPal(2));
    crate::gl!(gMultiuseListMenuTemplate.set_fillValue(1));
    crate::gl!(gMultiuseListMenuTemplate.set_cursorShadowPal(3));
    crate::gl!(gMultiuseListMenuTemplate.moveCursorFunc = Some(MailboxMenu_MoveCursorFunc));
    crate::gl!(gMultiuseListMenuTemplate.itemPrintFunc = Some(MailboxMenu_ItemPrintFunc));
    crate::gl!(gMultiuseListMenuTemplate.set_fontId(FONT_NORMAL));
    crate::gl!(gMultiuseListMenuTemplate.set_cursorKind(CURSOR_BLACK_ARROW));
    crate::gl!(gMultiuseListMenuTemplate.set_lettersSpacing(0));
    crate::gl!(gMultiuseListMenuTemplate.set_itemVerticalPadding(0));
    crate::gl!(gMultiuseListMenuTemplate.set_scrollMultiple(LIST_NO_MULTIPLE_SCROLL));
    ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        crate::gl!(page.itemsAbove),
        crate::gl!(page.cursorPos),
    )
}
pub(crate) fn MailboxMenu_MoveCursorFunc(
    itemIndex: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    if onInit != TRUE {
        PlaySE(SE_SELECT);
    }
}
pub fn MailboxMenu_AddScrollArrows(page: crate::global::Ref<PlayerPCItemPageStruct>) {
    crate::gl!(
        page.scrollIndicatorTaskId = AddScrollIndicatorArrowPairParameterized(
            2,
            0xC8,
            12,
            0x94,
            crate::gl!(page.count) as i32 - crate::gl!(page.pageItems) as i32 + 1,
            0x6E,
            0x6E,
            crate::global::Loan::to(crate::gl!(&page.itemsAbove)),
        )
    );
}
pub fn MailboxMenu_Free() {
    Free(sMailboxList.link().cast());
}
pub fn ConditionGraph_Init(graph: &crate::global::Global<ConditionGraph>) {
    let mut i: u8 = 0;
    for j in 0..(CONDITION_COUNT as u8) {
        i = 0;
        while i < CONDITION_GRAPH_UPDATE_STEPS as u8 {
            crate::gl!(graph.newPositions[i][j].x = 0);
            crate::gl!(graph.newPositions[i][j].y = 0);
            i += 1;
        }
        for i in 0..CONDITION_GRAPH_LOAD_MAX {
            crate::gl!(graph.conditions[i][j] = 0);
            crate::gl!(graph.savedPositions[i][j].x = CONDITION_GRAPH_CENTER_X);
            crate::gl!(graph.savedPositions[i][j].y = CONDITION_GRAPH_CENTER_Y);
        }
        crate::gl!(graph.curPositions[j].x = 0);
        crate::gl!(graph.curPositions[j].y = 0);
    }
    crate::gl!(graph.needsDraw = FALSE);
    crate::gl!(graph.updateCounter = 0);
}
pub fn ConditionGraph_SetNewPositions(
    graph: &crate::global::Global<ConditionGraph>,
    old: crate::global::Loan<'_, UCoords16>,
    new: crate::global::Loan<'_, UCoords16>,
) {
    let mut j: u16 = 0;
    let mut coord: i32 = 0;
    let mut increment: i32 = 0;
    for i in 0..CONDITION_COUNT {
        coord = ((*old.at(i)).x as i32) << 8;
        increment = (((*new.at(i)).x as i32 - (*old.at(i)).x as i32) << 8) / 10;
        j = 0;
        while j < 9 {
            crate::gl!(
                graph.newPositions[j][i].x = (coord >> 8) as u16 + ((coord >> 7) as u16 & 1)
            );
            coord += increment;
            j += 1;
        }
        crate::gl!(graph.newPositions[j][i].x = (*new.at(i)).x);
        coord = ((*old.at(i)).y as i32) << 8;
        increment = (((*new.at(i)).y as i32 - (*old.at(i)).y as i32) << 8) / 10;
        j = 0;
        while j < 9 {
            crate::gl!(
                graph.newPositions[j][i].y = (coord >> 8) as u16 + ((coord >> 7) as u16 & 1)
            );
            coord += increment;
            j += 1;
        }
        crate::gl!(graph.newPositions[j][i].y = (*new.at(i)).y);
    }
    crate::gl!(graph.updateCounter = 0);
}
pub fn ConditionGraph_TryUpdate(graph: &crate::global::Global<ConditionGraph>) -> u8 {
    if crate::gl!(graph.updateCounter) < CONDITION_GRAPH_UPDATE_STEPS {
        ConditionGraph_Update(graph);
        return (({
            crate::gl!(graph.updateCounter += 1);
            crate::gl!(graph.updateCounter)
        }) != CONDITION_GRAPH_UPDATE_STEPS) as u8;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ConditionGraph_InitResetScanline(graph: &crate::global::Global<ConditionGraph>) {
    crate::gl!(graph.scanlineResetState = 0);
}
pub fn ConditionGraph_ResetScanline(graph: &crate::global::Global<ConditionGraph>) -> u8 {
    let mut params: ScanlineEffectParams = zeroed();
    match crate::gl!(graph.scanlineResetState) {
        0 => {
            ScanlineEffect_Clear();
            crate::gl!(graph.scanlineResetState += 1);
            return TRUE;
        }
        1 => {
            params = *sConditionGraphScanline;
            ScanlineEffect_SetParams(params);
            crate::gl!(graph.scanlineResetState += 1);
            return FALSE;
        }
        _ => {
            return FALSE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ConditionGraph_Draw(graph: &crate::global::Global<ConditionGraph>) {
    if crate::gl!(graph.needsDraw) == 0 {
        return;
    }
    ConditionGraph_CalcRightHalf(graph);
    ConditionGraph_CalcLeftHalf(graph);
    for i in 0..CONDITION_GRAPH_HEIGHT {
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[1][(i as i32 + CONDITION_GRAPH_TOP_Y - 1) * 2] = {
            (*crate::global::Loan::to(
                crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
            )
            .cast::<CArray<CArray<u16, 960>, 2>>())[0]
                [(i as i32 + CONDITION_GRAPH_TOP_Y - 1) * 2] =
                crate::gl!(graph.scanlineRight[i][0]) << 8 | crate::gl!(graph.scanlineRight[i][1]);
            crate::gl!(
                (crate::global::scanline_buffers())[0][(i as i32 + CONDITION_GRAPH_TOP_Y - 1) * 2]
            )
        };
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[1]
            [(i as i32 + CONDITION_GRAPH_TOP_Y - 1) * 2 + 1] = {
            (*crate::global::Loan::to(
                crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
            )
            .cast::<CArray<CArray<u16, 960>, 2>>())[0]
                [(i as i32 + CONDITION_GRAPH_TOP_Y - 1) * 2 + 1] =
                crate::gl!(graph.scanlineLeft[i][0]) << 8 | crate::gl!(graph.scanlineLeft[i][1]);
            crate::gl!(
                (crate::global::scanline_buffers())[0]
                    [(i as i32 + CONDITION_GRAPH_TOP_Y - 1) * 2 + 1]
            )
        };
    }
    crate::gl!(graph.needsDraw = FALSE);
}
pub fn ConditionGraph_InitWindow(mut bg: u8) {
    if bg >= NUM_BACKGROUNDS {
        bg = 0;
    }
    let flags: u32 = 31 & !(shl_i32(1, bg as u32) as u32);
    SetGpuReg(REG_OFFSET_WIN0H, DISPLAY_WIDTH);
    SetGpuReg(REG_OFFSET_WIN1H, CONDITION_GRAPH_CENTER_X);
    SetGpuReg(REG_OFFSET_WIN0V, 14457);
    SetGpuReg(REG_OFFSET_WIN1V, 14457);
    SetGpuReg(REG_OFFSET_WININ, 16191);
    SetGpuReg(REG_OFFSET_WINOUT, flags as u16);
}
pub fn ConditionGraph_Update(graph: &crate::global::Global<ConditionGraph>) {
    for i in 0..CONDITION_COUNT {
        crate::gl!(
            graph.curPositions[i] =
                crate::gl!(graph.newPositions[crate::gl!(graph.updateCounter)][i])
        );
    }
    crate::gl!(graph.needsDraw = TRUE);
}
fn ConditionGraph_CalcLine(
    graph: &crate::global::Global<ConditionGraph>,
    mut scanline: crate::global::Loan<'_, u16>,
    pos1: &crate::global::Global<UCoords16>,
    pos2: &crate::global::Global<UCoords16>,
    dir: u8,
    mut overflowScanline: crate::global::Loan<'_, u16>,
) {
    let mut i: u16 = 0;
    let mut height: u16 = 0;
    let mut top: u16 = 0;
    let mut bottom: u16 = 0;
    let mut x2: u16 = 0;
    let mut ptr: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut x: i32 = 0;
    let mut xIncrement: i32 = 0;
    if crate::gl!(pos1.y) < crate::gl!(pos2.y) {
        top = crate::gl!(pos1.y);
        bottom = crate::gl!(pos2.y);
        x = (crate::gl!(pos1.x) as i32) << 10;
        x2 = crate::gl!(pos2.x);
        height = bottom - top;
        if height != 0 {
            xIncrement = div_i32((x2 as i32 - crate::gl!(pos1.x) as i32) << 10, height as i32);
        }
    } else {
        bottom = crate::gl!(pos1.y);
        top = crate::gl!(pos2.y);
        x = (crate::gl!(pos2.x) as i32) << 10;
        x2 = crate::gl!(pos1.x);
        height = bottom - top;
        if height != 0 {
            xIncrement = div_i32((x2 as i32 - crate::gl!(pos2.x) as i32) << 10, height as i32);
        }
    }
    height += 1;
    if overflowScanline.is_null() {
        scanline = scanline.at((top as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        for i in 0..height {
            *scanline.at(dir) = (x >> 10) as u16 + ((x >> 9) as u16 & 1) + dir as u16;
            x += xIncrement;
            scanline = scanline.at(2);
        }
        ptr = scanline.at(-2);
    } else if xIncrement > 0 {
        overflowScanline = overflowScanline.at((top as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        i = 0;
        while i < height {
            if x >= 0x26c00 {
                break;
            }
            *overflowScanline.at(dir) = (x >> 10) as u16 + ((x >> 9) as u16 & 1) + dir as u16;
            x += xIncrement;
            overflowScanline = overflowScanline.at(2);
            i += 1;
        }
        crate::gl!(graph.bottom = top + i);
        scanline = scanline.at((crate::gl!(graph.bottom) as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        while i < height {
            *scanline.at(dir) = (x >> 10) as u16 + ((x >> 9) as u16 & 1) + dir as u16;
            x += xIncrement;
            scanline = scanline.at(2);
            i += 1;
        }
        ptr = scanline.at(-2);
    } else if xIncrement < 0 {
        scanline = scanline.at((top as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        i = 0;
        while i < height {
            *scanline.at(dir) = (x >> 10) as u16 + ((x >> 9) as u16 & 1) + dir as u16;
            if x < 0x26c00 {
                *scanline.at(dir) = CONDITION_GRAPH_CENTER_X;
                break;
            }
            x += xIncrement;
            scanline = scanline.at(2);
            i += 1;
        }
        crate::gl!(graph.bottom = top + i);
        overflowScanline =
            overflowScanline.at((crate::gl!(graph.bottom) as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        while i < height {
            *overflowScanline.at(dir) = (x >> 10) as u16 + ((x >> 9) as u16 & 1) + dir as u16;
            x += xIncrement;
            overflowScanline = overflowScanline.at(2);
            i += 1;
        }
        ptr = overflowScanline.at(-2);
    } else {
        crate::gl!(graph.bottom = top);
        scanline = scanline.at((top as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        overflowScanline = overflowScanline.at((top as i32 - CONDITION_GRAPH_TOP_Y) * 2);
        *scanline.at(1) = crate::gl!(pos1.x) + 1;
        *overflowScanline = crate::gl!(pos2.x);
        *overflowScanline.at(1) = CONDITION_GRAPH_CENTER_X;
        return;
    }
    *ptr.at(dir) = dir as u16 + x2;
}
fn ConditionGraph_CalcRightHalf(graph: &crate::global::Global<ConditionGraph>) {
    let mut y: u16 = 0;
    let mut bottom: u16 = 0;
    if crate::gl!(graph.curPositions[0].y) < crate::gl!(graph.curPositions[1].y) {
        y = crate::gl!(graph.curPositions[0].y);
        ConditionGraph_CalcLine(
            graph,
            crate::global::Loan::to(crate::gl!(&graph.scanlineRight[0][0])),
            crate::gl!(&graph.curPositions[0]),
            crate::gl!(&graph.curPositions[1]),
            TRUE,
            crate::global::Link::NULL,
        );
    } else {
        y = crate::gl!(graph.curPositions[1].y);
        ConditionGraph_CalcLine(
            graph,
            crate::global::Loan::to(crate::gl!(&graph.scanlineRight[0][0])),
            crate::gl!(&graph.curPositions[1]),
            crate::gl!(&graph.curPositions[0]),
            0,
            crate::global::Link::NULL,
        );
    }
    ConditionGraph_CalcLine(
        graph,
        crate::global::Loan::to(crate::gl!(&graph.scanlineRight[0][0])),
        crate::gl!(&graph.curPositions[1]),
        crate::gl!(&graph.curPositions[2]),
        TRUE,
        crate::global::Link::NULL,
    );
    let mut i: u16 =
        (crate::gl!(graph.curPositions[2].y) <= crate::gl!(graph.curPositions[3].y)) as u16;
    ConditionGraph_CalcLine(
        graph,
        crate::global::Loan::to(crate::gl!(&graph.scanlineRight[0][0])),
        crate::gl!(&graph.curPositions[2]),
        crate::gl!(&graph.curPositions[3]),
        i as u8,
        crate::global::Loan::to(crate::gl!(&graph.scanlineLeft[0][0])),
    );
    for i in (CONDITION_GRAPH_TOP_Y as u16)..y {
        crate::gl!(graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][0] = 0);
        crate::gl!(graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][1] = 0);
    }
    i = crate::gl!(graph.curPositions[0].y);
    while i <= crate::gl!(graph.bottom) {
        crate::gl!(
            graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][0] = CONDITION_GRAPH_CENTER_X
        );
        i += 1;
    }
    bottom = if crate::gl!(graph.bottom) >= crate::gl!(graph.curPositions[2].y) {
        crate::gl!(graph.bottom)
    } else {
        crate::gl!(graph.curPositions[2].y)
    };
    i = bottom + 1;
    while i <= CONDITION_GRAPH_BOTTOM_Y {
        crate::gl!(graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][0] = 0);
        crate::gl!(graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][1] = 0);
        i += 1;
    }
    i = CONDITION_GRAPH_TOP_Y as u16;
    while i <= CONDITION_GRAPH_BOTTOM_Y {
        if crate::gl!(graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][0]) == 0
            && crate::gl!(graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][1]) != 0
        {
            crate::gl!(
                graph.scanlineRight[i as i32 - CONDITION_GRAPH_TOP_Y][0] = CONDITION_GRAPH_CENTER_X
            );
        }
        i += 1;
    }
}
fn ConditionGraph_CalcLeftHalf(graph: &crate::global::Global<ConditionGraph>) {
    let mut y: i32 = 0;
    let mut bottom: i32 = 0;
    if crate::gl!(graph.curPositions[0].y) < crate::gl!(graph.curPositions[4].y) {
        y = crate::gl!(graph.curPositions[0].y) as i32;
        ConditionGraph_CalcLine(
            graph,
            crate::global::Loan::to(crate::gl!(&graph.scanlineLeft[0][0])),
            crate::gl!(&graph.curPositions[0]),
            crate::gl!(&graph.curPositions[4]),
            0,
            crate::global::Link::NULL,
        );
    } else {
        y = crate::gl!(graph.curPositions[4].y) as i32;
        ConditionGraph_CalcLine(
            graph,
            crate::global::Loan::to(crate::gl!(&graph.scanlineLeft[0][0])),
            crate::gl!(&graph.curPositions[4]),
            crate::gl!(&graph.curPositions[0]),
            TRUE,
            crate::global::Link::NULL,
        );
    }
    ConditionGraph_CalcLine(
        graph,
        crate::global::Loan::to(crate::gl!(&graph.scanlineLeft[0][0])),
        crate::gl!(&graph.curPositions[4]),
        crate::gl!(&graph.curPositions[3]),
        0,
        crate::global::Link::NULL,
    );
    for i in CONDITION_GRAPH_TOP_Y..y {
        crate::gl!(graph.scanlineLeft[i - CONDITION_GRAPH_TOP_Y][0] = 0);
        crate::gl!(graph.scanlineLeft[i - CONDITION_GRAPH_TOP_Y][1] = 0);
    }
    let mut i: i32 = crate::gl!(graph.curPositions[0].y) as i32;
    while i <= crate::gl!(graph.bottom) as i32 {
        crate::gl!(graph.scanlineLeft[i - CONDITION_GRAPH_TOP_Y][1] = CONDITION_GRAPH_CENTER_X);
        i += 1;
    }
    bottom = if crate::gl!(graph.bottom) as i32 >= crate::gl!(graph.curPositions[3].y) as i32 + 1 {
        crate::gl!(graph.bottom) as i32
    } else {
        crate::gl!(graph.curPositions[3].y) as i32 + 1
    };
    i = bottom;
    while i <= CONDITION_GRAPH_BOTTOM_Y as i32 {
        crate::gl!(graph.scanlineLeft[i - CONDITION_GRAPH_TOP_Y][0] = 0);
        crate::gl!(graph.scanlineLeft[i - CONDITION_GRAPH_TOP_Y][1] = 0);
        i += 1;
    }
    for i in 0..(CONDITION_GRAPH_HEIGHT as i32) {
        if crate::gl!(graph.scanlineLeft[i][0]) >= crate::gl!(graph.scanlineLeft[i][1]) {
            crate::gl!(graph.scanlineLeft[i][1] = 0);
            crate::gl!(graph.scanlineLeft[i][0] = 0);
        }
    }
}
pub fn ConditionGraph_CalcPositions(
    mut conditions: crate::global::Loan<'_, u8>,
    mut positions: crate::global::Loan<'_, UCoords16>,
) {
    let mut lineLength: u8 = sConditionToLineLength[*({
        let t2 = conditions;
        conditions = conditions.at(1);
        t2
    })];
    (*positions).x = CONDITION_GRAPH_CENTER_X;
    (*positions).y = CONDITION_GRAPH_CENTER_Y - lineLength as u16;
    let mut sinIdx: u8 = 64;
    let mut posIdx: i8 = GRAPH_COOL;
    for i in 1..CONDITION_COUNT {
        sinIdx += 51;
        if ({
            posIdx -= 1;
            posIdx
        }) < 0
        {
            posIdx = 4;
        }
        if posIdx == GRAPH_CUTE {
            sinIdx += 1;
        }
        lineLength = sConditionToLineLength[*({
            let t5 = conditions;
            conditions = conditions.at(1);
            t5
        })];
        (*positions.at(posIdx)).x = CONDITION_GRAPH_CENTER_X
            + ((lineLength as i32
                * (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [64 + sinIdx as i32] as i32)
                >> 8) as u16;
        (*positions.at(posIdx)).y = CONDITION_GRAPH_CENTER_Y
            - ((lineLength as i32
                * (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[sinIdx] as i32)
                >> 8) as u16;
        if posIdx <= GRAPH_CUTE && (lineLength != 32 || posIdx != GRAPH_CUTE) {
            (*positions.at(posIdx)).x += 1;
        }
    }
}
pub fn InitMoveRelearnerWindows(useContestWindow: u8) {
    InitWindows(crate::global::Rom::of(&sMoveRelearnerWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 1, 224);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        32,
    );
    for i in 0..5u8 {
        FillWindowPixelBuffer(i, 17);
    }
    if useContestWindow == 0 {
        PutWindowTilemap(RELEARNERWIN_DESC_BATTLE);
        DrawStdFrameWithCustomTileAndPalette(RELEARNERWIN_DESC_BATTLE, FALSE, 0x1, 0xE);
    } else {
        PutWindowTilemap(RELEARNERWIN_DESC_CONTEST);
        DrawStdFrameWithCustomTileAndPalette(RELEARNERWIN_DESC_CONTEST, FALSE, 1, 0xE);
    }
    PutWindowTilemap(RELEARNERWIN_MOVE_LIST);
    PutWindowTilemap(RELEARNERWIN_MSG);
    DrawStdFrameWithCustomTileAndPalette(RELEARNERWIN_MOVE_LIST, FALSE, 1, 0xE);
    DrawStdFrameWithCustomTileAndPalette(RELEARNERWIN_MSG, FALSE, 1, 0xE);
    MoveRelearnerDummy();
    ScheduleBgCopyTilemapToVram(1);
}
fn MoveRelearnerDummy() {}
pub fn LoadMoveRelearnerMovesList(items: crate::global::Ref<ListMenuItem>, numChoices: u16) -> u8 {
    crate::gl!(gMultiuseListMenuTemplate = *sMoveRelearnerMovesListTemplate);
    crate::gl!(gMultiuseListMenuTemplate.totalItems = numChoices);
    crate::gl!(gMultiuseListMenuTemplate.items = crate::global::Loan::to(items));
    if numChoices < 6 {
        crate::gl!(gMultiuseListMenuTemplate.maxShowed = numChoices);
    } else {
        crate::gl!(gMultiuseListMenuTemplate.maxShowed = 6);
    }
    crate::gl!(gMultiuseListMenuTemplate.maxShowed) as u8
}
fn MoveRelearnerLoadBattleMoveDescription(chosenMove: u32) {
    let mut buffer: CArray<u8, 32> = zeroed();
    FillWindowPixelBuffer(RELEARNERWIN_DESC_BATTLE, 17);
    let mut str: crate::global::Loan<'_, u8> =
        { crate::global::Link::<u8>::table(&crate::data::strings::gText_MoveRelearnerBattleMoves) };
    let mut x: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, str, 128);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        x as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::<u8>::table(&crate::data::strings::gText_MoveRelearnerPP);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        4,
        41,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::<u8>::table(&crate::data::strings::gText_MoveRelearnerPower);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str, 106);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        x as u8,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::<u8>::table(&crate::data::strings::gText_MoveRelearnerAccuracy);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str, 106);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        x as u8,
        41,
        TEXT_SKIP_DRAW,
        None,
    );
    if chosenMove == LIST_CANCEL as u32 {
        CopyWindowToVram(RELEARNERWIN_DESC_BATTLE, COPYWIN_GFX);
        return;
    }
    let r#move: crate::global::Link<BattleMove> = {
        crate::global::Link::<BattleMove>::table(&crate::data::pokemon::gBattleMoves).at(chosenMove)
    };
    str = {
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 7>, 18>, _>(
                &crate::data::battle_main::gTypeNames,
            ))[(*r#move).r#type],
        )
    };
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        4,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    x = 4 + GetStringWidth(
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_MoveRelearnerPP),
        0,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut buffer),
        (*r#move).pp as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        2,
    );
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.as_mut_ptr())
        },
        x as u8,
        41,
        TEXT_SKIP_DRAW,
        None,
    );
    if (*r#move).power < 2 {
        str = crate::global::Link::<u8>::table(&crate::data::strings::gText_ThreeDashes);
    } else {
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                crate::global::Link::new(buffer.as_mut_ptr())
            },
            (*r#move).power as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        str = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(buffer.as_mut_ptr())
            }
        };
    }
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        106,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    if (*r#move).accuracy == 0 {
        str = crate::global::Link::<u8>::table(&crate::data::strings::gText_ThreeDashes);
    } else {
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                crate::global::Link::new(buffer.as_mut_ptr())
            },
            (*r#move).accuracy as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        str = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(buffer.as_mut_ptr())
            }
        };
    }
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_BATTLE,
        FONT_NORMAL,
        str,
        106,
        41,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::pokemon_summary_screen::gMoveDescriptionPointers[chosenMove - 1];
    AddTextPrinterParameterized(RELEARNERWIN_DESC_BATTLE, FONT_NARROW, str, 0, 65, 0, None);
}
fn MoveRelearnerMenuLoadContestMoveDescription(chosenMove: u32) {
    MoveRelearnerShowHideHearts(chosenMove as i32);
    FillWindowPixelBuffer(RELEARNERWIN_DESC_CONTEST, 17);
    let mut str: crate::global::Loan<'_, u8> =
        crate::global::Link::table(&crate::data::strings::gText_MoveRelearnerContestMovesTitle);
    let mut x: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, str, 128);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_CONTEST,
        FONT_NORMAL,
        str,
        x as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::table(&crate::data::strings::gText_MoveRelearnerAppeal);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str, 92);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_CONTEST,
        FONT_NORMAL,
        str,
        x as u8,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::global::Link::table(&crate::data::strings::gText_MoveRelearnerJam);
    x = GetStringRightAlignXOffset(FONT_NORMAL as i32, str, 92);
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_CONTEST,
        FONT_NORMAL,
        str,
        x as u8,
        41,
        TEXT_SKIP_DRAW,
        None,
    );
    if chosenMove == MENU_NOTHING_CHOSEN as u32 {
        CopyWindowToVram(RELEARNERWIN_DESC_CONTEST, COPYWIN_GFX);
        return;
    }
    let r#move: crate::global::Link<ContestMove> = crate::global::Rom::of(
        &(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[chosenMove],
    )
    .link();
    str = crate::menu_specialized::gContestMoveTypeTextPointers[(*r#move).contestCategory()];
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_CONTEST,
        FONT_NORMAL,
        str,
        4,
        25,
        TEXT_SKIP_DRAW,
        None,
    );
    str = crate::contest::gContestEffectDescriptionPointers[(*r#move).effect];
    AddTextPrinterParameterized(
        RELEARNERWIN_DESC_CONTEST,
        FONT_NARROW,
        str,
        0,
        65,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(RELEARNERWIN_DESC_CONTEST, COPYWIN_GFX);
}
pub(crate) fn MoveRelearnerCursorCallback(
    itemIndex: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    if onInit != TRUE {
        PlaySE(SE_SELECT);
    }
    MoveRelearnerLoadBattleMoveDescription(itemIndex as u32);
    MoveRelearnerMenuLoadContestMoveDescription(itemIndex as u32);
}
pub fn MoveRelearnerPrintMessage(str: crate::global::Link<u8>) {
    FillWindowPixelBuffer(RELEARNERWIN_MSG, 17);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_canABSpeedUpPrint(TRUE);
    let speed: u8 = GetPlayerTextSpeedDelay();
    AddTextPrinterParameterized2(
        RELEARNERWIN_MSG,
        FONT_NORMAL,
        str,
        speed,
        None,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_WHITE,
        3,
    );
}
pub fn MoveRelearnerRunTextPrinters() -> u16 {
    RunTextPrinters();
    IsTextPrinterActive(RELEARNERWIN_MSG)
}
pub fn MoveRelearnerCreateYesNoMenu() {
    CreateYesNoMenu(
        crate::global::Rom::of(&*sMoveRelearnerYesNoMenuTemplate)
            .link()
            .r(),
        1,
        0xE,
        0,
    );
}
pub fn GetBoxOrPartyMonData(
    boxId: u16,
    monId: u16,
    request: i32,
    dst: crate::global::Loan<'_, u8>,
) -> i32 {
    let mut ret: i32 = 0;
    if boxId == TOTAL_BOXES_COUNT as u16 {
        if request == MON_DATA_NICKNAME || request == MON_DATA_OT_NAME {
            ret = GetMonData3(crate::gl!(&gPlayerParty[monId]), request, dst) as i32;
        } else {
            ret = GetMonData2(crate::gl!(&gPlayerParty[monId]), request) as i32;
        }
    } else {
        if request == MON_DATA_NICKNAME || request == MON_DATA_OT_NAME {
            ret = GetAndCopyBoxMonDataAt(boxId as u8, monId as u8, request, dst.cast()) as i32;
        } else {
            ret = GetBoxMonDataAt(boxId as u8, monId as u8, request) as i32;
        }
    }
    ret
}
fn GetConditionMenuMonString<'a>(
    mut dst: crate::global::Loan<'a, u8>,
    boxId: u16,
    monId: u16,
) -> crate::global::Loan<'a, u8> {
    let mut level: u16 = 0;
    let mut gender: u16 = 0;
    let mut boxMon: &crate::global::Global<BoxPokemon> = crate::global::nothing();
    let r#box: u16 = boxId;
    let mon: u16 = monId;
    *({
        let t1 = dst;
        dst = dst.at(1);
        t1
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t2 = dst;
        dst = dst.at(1);
        t2
    }) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
    *({
        let t3 = dst;
        dst = dst.at(1);
        t3
    }) = TEXT_COLOR_BLUE;
    *({
        let t4 = dst;
        dst = dst.at(1);
        t4
    }) = TEXT_COLOR_TRANSPARENT;
    *({
        let t5 = dst;
        dst = dst.at(1);
        t5
    }) = TEXT_COLOR_LIGHT_BLUE;
    if GetBoxOrPartyMonData(r#box, mon, MON_DATA_IS_EGG, crate::global::Link::NULL) != 0 {
        return StringCopyPadded(
            dst,
            crate::global::Link::table(&crate::data::strings::gText_EggNickname),
            0,
            12,
        );
    }
    GetBoxOrPartyMonData(r#box, mon, MON_DATA_NICKNAME, dst);
    StringGet_Nickname(dst);
    let species: u16 =
        GetBoxOrPartyMonData(r#box, mon, MON_DATA_SPECIES, crate::global::Link::NULL) as u16;
    if r#box == TOTAL_BOXES_COUNT as u16 {
        level = GetMonData2(crate::gl!(&gPlayerParty[mon]), MON_DATA_LEVEL) as u16;
        gender = GetMonGender(crate::gl!(&gPlayerParty[mon])) as u16;
    } else {
        boxMon = (GetBoxedMonPtr(r#box as u8, mon as u8)).r();
        gender = GetBoxMonGender(boxMon) as u16;
        level = GetLevelFromBoxMonExp(boxMon) as u16;
    }
    if (species == SPECIES_NIDORAN_F || species == SPECIES_NIDORAN_M)
        && StringCompare(
            dst,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[species],
            ),
        ) == 0
    {
        gender = MON_GENDERLESS as u16;
    }
    let mut str: crate::global::Loan<'_, u8> = dst;
    while *str != EOS {
        str = str.at(1);
    }
    *({
        let t6 = str;
        str = str.at(1);
        t6
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t7 = str;
        str = str.at(1);
        t7
    }) = EXT_CTRL_CODE_SKIP_TO;
    *({
        let t8 = str;
        str = str.at(1);
        t8
    }) = 60;
    match gender {
        0 => {
            *({
                let t10 = str;
                str = str.at(1);
                t10
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t11 = str;
                str = str.at(1);
                t11
            }) = EXT_CTRL_CODE_COLOR;
            *({
                let t12 = str;
                str = str.at(1);
                t12
            }) = TEXT_COLOR_RED;
            *({
                let t13 = str;
                str = str.at(1);
                t13
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t14 = str;
                str = str.at(1);
                t14
            }) = EXT_CTRL_CODE_SHADOW;
            *({
                let t15 = str;
                str = str.at(1);
                t15
            }) = TEXT_COLOR_LIGHT_RED;
            *({
                let t16 = str;
                str = str.at(1);
                t16
            }) = CHAR_MALE;
        }
        254 => {
            *({
                let t17 = str;
                str = str.at(1);
                t17
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t18 = str;
                str = str.at(1);
                t18
            }) = EXT_CTRL_CODE_COLOR;
            *({
                let t19 = str;
                str = str.at(1);
                t19
            }) = TEXT_COLOR_GREEN;
            *({
                let t20 = str;
                str = str.at(1);
                t20
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t21 = str;
                str = str.at(1);
                t21
            }) = EXT_CTRL_CODE_SHADOW;
            *({
                let t22 = str;
                str = str.at(1);
                t22
            }) = TEXT_COLOR_LIGHT_GREEN;
            *({
                let t23 = str;
                str = str.at(1);
                t23
            }) = CHAR_FEMALE;
        }
        _ => {
            *({
                let t9 = str;
                str = str.at(1);
                t9
            }) = CHAR_SPACE;
        }
    }
    *({
        let t24 = str;
        str = str.at(1);
        t24
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t25 = str;
        str = str.at(1);
        t25
    }) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
    *({
        let t26 = str;
        str = str.at(1);
        t26
    }) = TEXT_COLOR_BLUE;
    *({
        let t27 = str;
        str = str.at(1);
        t27
    }) = TEXT_COLOR_TRANSPARENT;
    *({
        let t28 = str;
        str = str.at(1);
        t28
    }) = TEXT_COLOR_LIGHT_BLUE;
    *({
        let t29 = str;
        str = str.at(1);
        t29
    }) = CHAR_SLASH;
    *({
        let t30 = str;
        str = str.at(1);
        t30
    }) = CHAR_EXTRA_SYMBOL;
    *({
        let t31 = str;
        str = str.at(1);
        t31
    }) = CHAR_LV_2;
    str = ConvertIntToDecimalStringN(str, level as i32, STR_CONV_MODE_LEFT_ALIGN, 3);
    *({
        let t32 = str;
        str = str.at(1);
        t32
    }) = CHAR_SPACE;
    *str = EOS;
    str
}
fn BufferConditionMenuSpacedStringN<'a>(
    mut dst: crate::global::Link<u8>,
    mut src: crate::global::Loan<'a, u8>,
    mut n: i16,
) -> crate::global::Loan<'a, u8> {
    while *src != EOS {
        *({
            let t1 = dst;
            dst = dst.at(1);
            t1
        }) = *({
            let t3 = src;
            src = src.at(1);
            t3
        });
        n -= 1;
    }
    while ({
        let t4 = n;
        n -= 1;
        t4
    }) > 0
    {
        *({
            let t5 = dst;
            dst = dst.at(1);
            t5
        }) = CHAR_SPACE;
    }
    *dst = EOS;
    dst
}
pub fn GetConditionMenuMonNameAndLocString(
    mut locationDst: crate::global::Link<u8>,
    nameDst: crate::global::Loan<'_, u8>,
    boxId: u16,
    monId: u16,
    partyId: u16,
    mut numMons: u16,
    excludesCancel: u8,
) {
    let mut i: u16 = 0;
    let r#box: u16 = boxId;
    let mon: u16 = monId;
    if excludesCancel == 0 {
        numMons -= 1;
    }
    if partyId != numMons {
        GetConditionMenuMonString(nameDst, r#box, mon);
        *locationDst = EXT_CTRL_CODE_BEGIN;
        *locationDst.at(1) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
        *locationDst.at(2) = TEXT_COLOR_BLUE;
        *locationDst.at(3) = TEXT_COLOR_TRANSPARENT;
        *locationDst.at(4) = TEXT_COLOR_LIGHT_BLUE;
        if r#box == TOTAL_BOXES_COUNT as u16 {
            BufferConditionMenuSpacedStringN(
                locationDst.at(5),
                crate::global::Link::table(&crate::data::strings::gText_InParty),
                BOX_NAME_LENGTH,
            );
        } else {
            BufferConditionMenuSpacedStringN(
                locationDst.at(5),
                GetBoxNamePtr(r#box as u8),
                BOX_NAME_LENGTH,
            );
        }
    } else {
        i = 0;
        while i < 12 {
            *nameDst.at(i) = CHAR_SPACE;
            i += 1;
        }
        *nameDst.at(i) = EOS;
        i = 0;
        while i < BOX_NAME_LENGTH as u16 {
            *locationDst.at(i) = CHAR_SPACE;
            i += 1;
        }
        *locationDst.at(i) = EOS;
    }
}
pub fn GetConditionMenuMonConditions(
    graph: &crate::global::Global<ConditionGraph>,
    numSparkles: crate::global::Loan<'_, u8>,
    boxId: u16,
    monId: u16,
    partyId: u16,
    id: u16,
    mut numMons: u16,
    excludesCancel: u8,
) {
    if excludesCancel == 0 {
        numMons -= 1;
    }
    if partyId != numMons {
        crate::gl!(
            graph.conditions[id][0] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_COOL, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            graph.conditions[id][1] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_TOUGH, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            graph.conditions[id][2] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_SMART, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            graph.conditions[id][3] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_CUTE, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            graph.conditions[id][4] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_BEAUTY, crate::global::Link::NULL)
                    as u8
        );
        *numSparkles.at(id) = (if GetBoxOrPartyMonData(
            boxId,
            monId,
            MON_DATA_SHEEN,
            crate::global::Link::NULL,
        ) != 255
        {
            GetBoxOrPartyMonData(boxId, monId, MON_DATA_SHEEN, crate::global::Link::NULL) / 29
        } else {
            9
        }) as u8;
        ConditionGraph_CalcPositions(
            crate::global::Loan::to(crate::gl!(&graph.conditions[id][0])),
            crate::global::Loan::to(crate::gl!(&graph.savedPositions[id][0])),
        );
    } else {
        for i in 0..CONDITION_COUNT {
            crate::gl!(graph.conditions[id][i] = 0);
            crate::gl!(graph.savedPositions[id][i].x = CONDITION_GRAPH_CENTER_X);
            crate::gl!(graph.savedPositions[id][i].y = CONDITION_GRAPH_CENTER_Y);
        }
    }
}
pub fn GetConditionMenuMonGfx(
    tilesDst: crate::global::Loan<'_, u8>,
    palDst: crate::global::Loan<'_, u8>,
    boxId: u16,
    monId: u16,
    partyId: u16,
    mut numMons: u16,
    excludesCancel: u8,
) {
    if excludesCancel == 0 {
        numMons -= 1;
    }
    if partyId != numMons {
        let species: u16 = GetBoxOrPartyMonData(
            boxId,
            monId,
            MON_DATA_SPECIES_OR_EGG,
            crate::global::Link::NULL,
        ) as u16;
        let trainerId: u32 =
            GetBoxOrPartyMonData(boxId, monId, MON_DATA_OT_ID, crate::global::Link::NULL) as u32;
        let personality: u32 = GetBoxOrPartyMonData(
            boxId,
            monId,
            MON_DATA_PERSONALITY,
            crate::global::Link::NULL,
        ) as u32;
        LoadSpecialPokePic(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicTable,
                ))[species],
            )
            .link()
            .r(),
            tilesDst.cast(),
            species as i32,
            personality,
            TRUE,
        );
        LZ77UnCompWram(
            GetMonSpritePalFromSpeciesAndPersonality(species, trainerId, personality),
            palDst.cast(),
        );
    }
}
pub fn MoveConditionMonOnscreen(mut x: crate::global::Loan<'_, i16>) -> u8 {
    *x += 24;
    if *x > 0 {
        *x = 0;
    }
    (*x != 0) as u8
}
pub fn MoveConditionMonOffscreen(mut x: crate::global::Loan<'_, i16>) -> u8 {
    *x -= 24;
    if *x < -80 {
        *x = -80;
    }
    (*x != -80) as u8
}
pub fn ConditionMenu_UpdateMonEnter(
    graph: &crate::global::Global<ConditionGraph>,
    x: crate::global::Loan<'_, i16>,
) -> u8 {
    let graphUpdating: u8 = ConditionGraph_TryUpdate(graph);
    let monUpdating: u8 = MoveConditionMonOnscreen(x);
    (graphUpdating != 0 || monUpdating != 0) as u8
}
pub fn ConditionMenu_UpdateMonExit(
    graph: &crate::global::Global<ConditionGraph>,
    x: crate::global::Loan<'_, i16>,
) -> u8 {
    let graphUpdating: u8 = ConditionGraph_TryUpdate(graph);
    let monUpdating: u8 = MoveConditionMonOffscreen(x);
    (graphUpdating != 0 || monUpdating != 0) as u8
}
pub fn LoadConditionMonPicTemplate(
    sheet: &crate::global::Global<SpriteSheet>,
    template: &crate::global::Global<SpriteTemplate>,
    pal: &crate::global::Global<SpritePalette>,
) {
    let mut dataSheet: SpriteSheet = zeroed();
    dataSheet.data = crate::global::Link::NULL;
    dataSheet.size = MON_PIC_SIZE;
    dataSheet.tag = TAG_CONDITION_MON;
    let mut dataTemplate: SpriteTemplate = zeroed();
    dataTemplate.tileTag = TAG_CONDITION_MON;
    dataTemplate.paletteTag = TAG_CONDITION_MON;
    dataTemplate.oam = crate::global::Rom::of(&*sOam_ConditionMonPic);
    dataTemplate.anims = crate::global::Rom::of(&crate::sprite::no_anims()[0]);
    dataTemplate.images = crate::global::Rom::NULL;
    dataTemplate.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    dataTemplate.callback = Some(SpriteCallbackDummy);
    let mut dataPal: SpritePalette = zeroed();
    dataPal.data = crate::global::Link::NULL;
    dataPal.tag = TAG_CONDITION_MON;
    sheet.set(dataSheet);
    template.set(dataTemplate);
    pal.set(dataPal);
}
pub fn LoadConditionSelectionIcons(
    mut sheets: crate::global::Loan<'_, SpriteSheet>,
    template: &crate::global::Global<SpriteTemplate>,
    mut pals: crate::global::Loan<'_, SpritePalette>,
) {
    let mut dataSheets: CArray<SpriteSheet, 4> = zeroed();
    dataSheets[0].data = crate::global::Rom::of(&*sConditionPokeball_Gfx)
        .link()
        .cast();
    dataSheets[0].size = 0x100;
    dataSheets[0].tag = TAG_CONDITION_BALL;
    dataSheets[1].data = crate::global::Rom::of(&*sConditionPokeballPlaceholder_Gfx)
        .link()
        .cast();
    dataSheets[1].size = 0x20;
    dataSheets[1].tag = TAG_CONDITION_BALL_PLACEHOLDER;
    dataSheets[2].data = {
        crate::global::Link::<u8>::table(&crate::data::graphics::gPokenavConditionCancel_Gfx).cast()
    };
    dataSheets[2].size = 0x100;
    dataSheets[2].tag = TAG_CONDITION_CANCEL;
    let mut dataPals: CArray<SpritePalette, 3> = zeroed();
    dataPals[0].data =
        crate::global::Link::<u16>::table(&crate::data::graphics::gPokenavConditionCancel_Pal);
    dataPals[0].tag = TAG_CONDITION_BALL;
    dataPals[1].data = {
        crate::global::Link::<u16>::table(&crate::data::graphics::gPokenavConditionCancel_Pal)
            .at(16)
    };
    dataPals[1].tag = TAG_CONDITION_CANCEL;
    let mut dataTemplate: SpriteTemplate = zeroed();
    dataTemplate.tileTag = TAG_CONDITION_BALL;
    dataTemplate.paletteTag = TAG_CONDITION_BALL;
    dataTemplate.oam = crate::global::Rom::of(&*sOam_ConditionSelectionIcon);
    dataTemplate.anims = crate::global::Rom::of(&sAnims_ConditionSelectionIcon[0]);
    dataTemplate.images = crate::global::Rom::NULL;
    dataTemplate.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    dataTemplate.callback = Some(SpriteCallbackDummy);
    for i in 0..4u8 {
        *({
            let t1 = sheets;
            sheets = sheets.at(1);
            t1
        }) = dataSheets[i];
    }
    template.set(dataTemplate);
    for i in 0..3u8 {
        *({
            let t2 = pals;
            pals = pals.at(1);
            t2
        }) = dataPals[i];
    }
}
pub fn LoadConditionSparkle(
    sheet: &crate::global::Global<SpriteSheet>,
    pal: &crate::global::Global<SpritePalette>,
) {
    let mut dataSheet: SpriteSheet = zeroed();
    dataSheet.data = crate::global::Rom::of(&*sConditionSparkle_Pal)
        .link()
        .cast();
    dataSheet.size = 0x380;
    dataSheet.tag = TAG_CONDITION_SPARKLE;
    let mut dataPal: SpritePalette = zeroed();
    dataPal.data = crate::global::Rom::of(&*sConditionSparkle_Gfx)
        .link()
        .cast();
    dataPal.tag = TAG_CONDITION_SPARKLE;
    sheet.set(dataSheet);
    pal.set(dataPal);
}
pub(crate) fn SpriteCB_ConditionSparkle_DoNextAfterDelay(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sDelayTimer] += 1);
        crate::gl!(sprite.data[sDelayTimer])
    }) > 60
    {
        crate::gl!(sprite.data[sDelayTimer] = 0);
        SetNextConditionSparkle(sprite);
    }
}
pub(crate) fn SpriteCB_ConditionSparkle_WaitForAllAnim(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.data[sDelayTimer] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_ConditionSparkle_DoNextAfterDelay));
    }
}
fn SetConditionSparklePosition(sprite: &crate::global::Global<Sprite>) {
    let mon: crate::global::Loan<'_, Sprite> = {
        let gl_i0 = crate::gl!(sprite.data[sMonSpriteId]);
        crate::global::Loan::to(crate::gl!(&gSprites[gl_i0]))
    };
    if !mon.is_null() {
        crate::gl!(
            sprite.x = (*mon).x
                + (*mon).x2
                + sConditionSparkleCoords[crate::gl!(sprite.data[sSparkleId])][0]
        );
        crate::gl!(
            sprite.y = (*mon).y
                + (*mon).y2
                + sConditionSparkleCoords[crate::gl!(sprite.data[sSparkleId])][1]
        );
    } else {
        crate::gl!(sprite.x = sConditionSparkleCoords[crate::gl!(sprite.data[sSparkleId])][0] + 40);
        crate::gl!(
            sprite.y = sConditionSparkleCoords[crate::gl!(sprite.data[sSparkleId])][1] + 104
        );
    }
}
fn InitConditionSparkles(
    count: u8,
    allowFirstShowAll: u8,
    sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>,
) {
    for i in 0..MAX_CONDITION_SPARKLES {
        if !(*sprites.at(i)).is_null() {
            (*(*sprites.at(i))).data[sSparkleId] = i as i16;
            (*(*sprites.at(i))).data[sDelayTimer] = i as i16 * 16 + 1;
            (*(*sprites.at(i))).data[sNumExtraSparkles] = count as i16;
            (*(*sprites.at(i))).data[sCurSparkleId] = i as i16;
            if allowFirstShowAll == 0 || count != 9 {
                (*(*sprites.at(i))).callback = Some(SpriteCB_ConditionSparkle);
            } else {
                SetConditionSparklePosition((*sprites.at(i)).r());
                ShowAllConditionSparkles((*sprites.at(i)).r());
                (*(*sprites.at(i))).callback = Some(SpriteCB_ConditionSparkle_WaitForAllAnim);
                (*(*sprites.at(i))).set_invisible(FALSE as u16);
            }
        }
    }
}
fn SetNextConditionSparkle(sprite: &crate::global::Global<Sprite>) {
    let mut id: u8 = crate::gl!(sprite.data[sNextSparkleSpriteId]) as u8;
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!(sprite.data[sNumExtraSparkles]) as i32 + 1 {
        {
            let gl_i1 = sDelayTimer;
            crate::gl!(
                gSprites[id].data[gl_i1] = ({
                    let gl_i2 = sSparkleId;
                    crate::gl!(gSprites[id].data[gl_i2])
                }) * 16
                    + 1
            )
        };
        crate::gl!(gSprites[id].callback = Some(SpriteCB_ConditionSparkle));
        id = ({
            let gl_i3 = sNextSparkleSpriteId;
            crate::gl!(gSprites[id].data[gl_i3])
        }) as u8;
        i += 1;
    }
}
pub fn ResetConditionSparkleSprites(sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>) {
    for i in 0..(MAX_CONDITION_SPARKLES as u8) {
        *sprites.at(i) = crate::global::Link::NULL;
    }
}
pub fn CreateConditionSparkleSprites(
    sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>,
    monSpriteId: u8,
    _count: u8,
) {
    let mut spriteId: u16 = 0;
    let mut firstSpriteId: u16 = 0;
    let count: u8 = _count;
    let mut i: u16 = 0;
    while (i as i32) < count as i32 + 1 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_ConditionSparkle),
            0,
            0,
            0,
        ) as u16;
        if spriteId != MAX_SPRITES as u16 {
            *sprites.at(i) = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]));
            (*(*sprites.at(i))).set_invisible(TRUE as u16);
            (*(*sprites.at(i))).data[sMonSpriteId] = monSpriteId as i16;
            if i != 0 {
                (*(*sprites.at(i as i32 - 1))).data[sNextSparkleSpriteId] = spriteId as i16;
            } else {
                firstSpriteId = spriteId;
            }
        } else {
            break;
        }
        i += 1;
    }
    (*(*sprites.at(count))).data[sNextSparkleSpriteId] = firstSpriteId as i16;
    InitConditionSparkles(count, TRUE, sprites);
}
pub fn DestroyConditionSparkleSprites(
    sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>,
) {
    for i in 0..MAX_CONDITION_SPARKLES {
        if !(*sprites.at(i)).is_null() {
            DestroySprite((*sprites.at(i)).r());
            *sprites.at(i) = crate::global::Link::NULL;
        } else {
            break;
        }
    }
}
pub fn FreeConditionSparkles(sprites: crate::global::Loan<'_, crate::global::Link<Sprite>>) {
    DestroyConditionSparkleSprites(sprites);
    FreeSpriteTilesByTag(TAG_CONDITION_SPARKLE);
    FreeSpritePaletteByTag(TAG_CONDITION_SPARKLE);
}
pub(crate) fn SpriteCB_ConditionSparkle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDelayTimer]) != 0 {
        if ({
            crate::gl!(sprite.data[sDelayTimer] -= 1);
            crate::gl!(sprite.data[sDelayTimer])
        }) != 0
        {
            return;
        }
        SeekSpriteAnim(sprite, 0);
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
    SetConditionSparklePosition(sprite);
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        if crate::gl!(sprite.data[sCurSparkleId]) == crate::gl!(sprite.data[sNumExtraSparkles]) {
            if crate::gl!(sprite.data[sCurSparkleId]) == 9 {
                ShowAllConditionSparkles(sprite);
                crate::gl!(sprite.callback = Some(SpriteCB_ConditionSparkle_WaitForAllAnim));
            } else {
                crate::gl!(sprite.callback = Some(SpriteCB_ConditionSparkle_DoNextAfterDelay));
            }
        } else {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
fn ShowAllConditionSparkles(sprite: &crate::global::Global<Sprite>) {
    let mut id: u8 = crate::gl!(sprite.data[sNextSparkleSpriteId]) as u8;
    let mut i: u8 = 0;
    while (i as i32) < crate::gl!(sprite.data[sNumExtraSparkles]) as i32 + 1 {
        SeekSpriteAnim(crate::gl!(&gSprites[id]), 0);
        crate::gl!(gSprites[id].set_invisible(FALSE as u16));
        id = ({
            let gl_i4 = sNextSparkleSpriteId;
            crate::gl!(gSprites[id].data[gl_i4])
        }) as u8;
        i += 1;
    }
}
pub fn DrawLevelUpWindowPg1(
    windowId: u16,
    statsBefore: crate::global::Loan<'_, u16>,
    statsAfter: crate::global::Loan<'_, u16>,
    bgClr: u8,
    fgClr: u8,
    shadowClr: u8,
) {
    let mut x: u16 = 0;
    let mut statsDiff: CArray<i16, 6> = zeroed();
    let mut text: CArray<u8, 12> = zeroed();
    let mut color: CArray<u8, 3> = zeroed();
    FillWindowPixelBuffer(windowId as u8, bgClr | bgClr << 4);
    statsDiff[0] = *statsAfter as i16 - *statsBefore as i16;
    statsDiff[1] = *statsAfter.at(1) as i16 - *statsBefore.at(1) as i16;
    statsDiff[2] = *statsAfter.at(2) as i16 - *statsBefore.at(2) as i16;
    statsDiff[3] = *statsAfter.at(4) as i16 - *statsBefore.at(4) as i16;
    statsDiff[4] = *statsAfter.at(5) as i16 - *statsBefore.at(5) as i16;
    statsDiff[5] = *statsAfter.at(3) as i16 - *statsBefore.at(3) as i16;
    color[0] = bgClr;
    color[1] = fgClr;
    color[2] = shadowClr;
    for i in 0..(NUM_STATS as u16) {
        AddTextPrinterParameterized3(
            windowId as u8,
            FONT_NORMAL,
            0,
            15 * i as u8,
            crate::global::Loan::items(&mut color),
            TEXT_SKIP_DRAW as i8,
            sLvlUpStatStrings[i],
        );
        StringCopy(
            unsafe {
                /* SAFETY: a local, which `StringCopy` doesn't keep. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            if statsDiff[i] >= 0 {
                crate::global::Link::table(&crate::data::strings::gText_Plus)
            } else {
                crate::global::Link::table(&crate::data::strings::gText_Dash)
            },
        );
        AddTextPrinterParameterized3(
            windowId as u8,
            FONT_NORMAL,
            56,
            15 * i as u8,
            unsafe {
                /* SAFETY: a local, which `AddTextPrinterParameterized3` doesn't keep. */
                crate::global::Link::new(color.as_mut_ptr())
            },
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
        );
        if (if statsDiff[i] < 0 {
            -(statsDiff[i] as i32)
        } else {
            statsDiff[i] as i32
        }) <= 9
        {
            x = 18;
        } else {
            x = 12;
        }
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            if statsDiff[i] < 0 {
                -(statsDiff[i] as i32)
            } else {
                statsDiff[i] as i32
            },
            STR_CONV_MODE_LEFT_ALIGN,
            2,
        );
        AddTextPrinterParameterized3(
            windowId as u8,
            FONT_NORMAL,
            56 + x as u8,
            15 * i as u8,
            crate::global::Loan::items(&mut color),
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
        );
    }
}
pub fn DrawLevelUpWindowPg2(
    windowId: u16,
    currStats: crate::global::Loan<'_, u16>,
    bgClr: u8,
    fgClr: u8,
    shadowClr: u8,
) {
    let mut numDigits: u16 = 0;
    let mut x: u16 = 0;
    let mut stats: CArray<i16, 6> = zeroed();
    let mut text: CArray<u8, 12> = zeroed();
    let mut color: CArray<u8, 3> = zeroed();
    FillWindowPixelBuffer(windowId as u8, bgClr | bgClr << 4);
    stats[0] = *currStats as i16;
    stats[1] = *currStats.at(1) as i16;
    stats[2] = *currStats.at(2) as i16;
    stats[3] = *currStats.at(4) as i16;
    stats[4] = *currStats.at(5) as i16;
    stats[5] = *currStats.at(3) as i16;
    color[0] = bgClr;
    color[1] = fgClr;
    color[2] = shadowClr;
    for i in 0..(NUM_STATS as u16) {
        if stats[i] > 99 {
            numDigits = 3;
        } else if stats[i] > 9 {
            numDigits = 2;
        } else {
            numDigits = 1;
        }
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                crate::global::Link::new(text.as_mut_ptr())
            },
            stats[i] as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            numDigits as u8,
        );
        x = 6 * (4 - numDigits);
        AddTextPrinterParameterized3(
            windowId as u8,
            FONT_NORMAL,
            0,
            15 * i as u8,
            crate::global::Loan::items(&mut color),
            TEXT_SKIP_DRAW as i8,
            sLvlUpStatStrings[i],
        );
        AddTextPrinterParameterized3(
            windowId as u8,
            FONT_NORMAL,
            56 + x as u8,
            15 * i as u8,
            crate::global::Loan::items(&mut color),
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
        );
    }
}
pub fn GetMonLevelUpWindowStats(
    mon: &crate::global::Global<Pokemon>,
    mut currStats: crate::global::Loan<'_, u16>,
) {
    *currStats = GetMonData2(mon, MON_DATA_MAX_HP) as u16;
    *currStats.at(1) = GetMonData2(mon, MON_DATA_ATK) as u16;
    *currStats.at(2) = GetMonData2(mon, MON_DATA_DEF) as u16;
    *currStats.at(3) = GetMonData2(mon, MON_DATA_SPEED) as u16;
    *currStats.at(4) = GetMonData2(mon, MON_DATA_SPATK) as u16;
    *currStats.at(5) = GetMonData2(mon, MON_DATA_SPDEF) as u16;
}
