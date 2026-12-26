//! Translated from `src/menu_helpers.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::bg::{ChangeBgX, ChangeBgY};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::link::{IsLinkRecvQueueAtOverworldMax, gReceivedRemoteLinkPlayers};
use crate::mail_data::ItemIsMail;
use crate::menu::{
    AddTextPrinterParameterized2, CreateYesNoMenu, DrawDialogFrameWithCustomTileAndPalette,
    Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::overworld::{IsOverworldLinkActive, Overworld_IsRecvQueueAtMax};
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::string_util::gStringVar4;
use crate::task::task_set_func;
use crate::text::{IsTextPrinterActive, RunTextPrinters};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::InUnionRoom;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
// Data tables (translate with cdata.py): sOamData_SwapLine sAnim_SwapLine_RightArrow sAnim_SwapLine_Line sAnim_SwapLine_LeftArrow sAnims_SwapLine sSpriteSheet_SwapLine sSpritePalette_SwapLine sSpriteTemplate_SwapLine

static sSpritePalette_SwapLine: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::menu_helpers::sSpritePalette_SwapLine).cast());
static sSpriteSheet_SwapLine: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::menu_helpers::sSpriteSheet_SwapLine).cast());
static sSpriteTemplate_SwapLine: Table<SpriteTemplate> =
    Table((&raw const crate::data::menu_helpers::sSpriteTemplate_SwapLine).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sYesNo: crate::global::Global<YesNoFuncTable> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMessageWindowId: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sMessageNextTask: crate::global::Global<Option<fn(u8)>> =
    crate::global::Global::new(None);

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn ResetVramOamAndBgCntRegs() {
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                0x100c000,
            );
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video(OAM as usize).cast(),
                0x5000100,
            );
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video(PLTT as usize).cast(),
                0x1000200,
            );
        }
    }
}
pub fn ResetAllBgsCoordinates() {
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
}
pub fn SetVBlankHBlankCallbacksToNull() {
    SetVBlankCallback(None);
    SetHBlankCallback(None);
}
pub fn DisplayMessageAndContinueTask(
    taskId: u8,
    windowId: u8,
    tileNum: u16,
    paletteNum: u8,
    fontId: u8,
    textSpeed: u8,
    string: crate::global::Loan<'_, u8>,
    taskFunc: crate::global::Loan<'_, u8>,
) {
    sMessageWindowId.set(windowId);
    DrawDialogFrameWithCustomTileAndPalette(windowId, TRUE, tileNum, paletteNum);
    if string != crate::global::Loan::to(crate::gl!(&gStringVar4[0])) {
        StringExpandPlaceholders(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), string);
    }
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_canABSpeedUpPrint(1);
    AddTextPrinterParameterized2(
        windowId,
        fontId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        textSpeed,
        None,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_WHITE,
        TEXT_COLOR_LIGHT_GRAY,
    );
    crate::gl!(
        sMessageNextTask = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, Option<fn(u8)>>(taskFunc)
        }
    );
    task_set_func(taskId, Some(Task_ContinueTaskAfterMessagePrints));
}
pub fn RunTextPrintersRetIsActive(textPrinterId: u8) -> u16 {
    RunTextPrinters();
    IsTextPrinterActive(textPrinterId)
}
pub(crate) fn Task_ContinueTaskAfterMessagePrints(taskId: u8) {
    if RunTextPrintersRetIsActive(sMessageWindowId.get()) == 0 {
        sMessageNextTask
            .get()
            .unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
pub fn DoYesNoFuncWithChoice(taskId: u8, data: &crate::global::Global<YesNoFuncTable>) {
    crate::gl!(sYesNo = data.get());
    task_set_func(taskId, Some(Task_CallYesOrNoCallback));
}
pub fn CreateYesNoMenuWithCallbacks(
    taskId: u8,
    template: &crate::global::Global<WindowTemplate>,
    unused1: u8,
    unused2: u8,
    unused3: u8,
    tileStart: u16,
    palette: u8,
    yesNo: &crate::global::Global<YesNoFuncTable>,
) {
    CreateYesNoMenu(template, tileStart, palette, 0);
    crate::gl!(sYesNo = yesNo.get());
    task_set_func(taskId, Some(Task_CallYesOrNoCallback));
}
pub(crate) fn Task_CallYesOrNoCallback(taskId: u8) {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            PlaySE(SE_SELECT);
            crate::gl!(sYesNo.yesFunc).unwrap_or_else(|| crate::c::missing())(taskId);
        }
        1 | MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            crate::gl!(sYesNo.noFunc).unwrap_or_else(|| crate::c::missing())(taskId);
        }
        _ => {}
    }
}
pub fn AdjustQuantityAccordingToDPadInput(
    mut quantity: crate::global::Loan<'_, i16>,
    max: u16,
) -> u8 {
    let valBefore: i16 = *quantity;
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_ANY == DPAD_UP {
        *quantity += 1;
        if *quantity as i32 > max as i32 {
            *quantity = 1;
        }
        if *quantity == valBefore {
            return FALSE;
        } else {
            PlaySE(SE_SELECT);
            return TRUE;
        }
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_ANY == DPAD_DOWN {
        *quantity -= 1;
        if *quantity <= 0 {
            *quantity = max as i16;
        }
        if *quantity == valBefore {
            return FALSE;
        } else {
            PlaySE(SE_SELECT);
            return TRUE;
        }
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_ANY == DPAD_RIGHT {
        *quantity += 10;
        if *quantity as i32 > max as i32 {
            *quantity = max as i16;
        }
        if *quantity == valBefore {
            return FALSE;
        } else {
            PlaySE(SE_SELECT);
            return TRUE;
        }
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_ANY == DPAD_LEFT {
        *quantity -= 10;
        if *quantity <= 0 {
            *quantity = 1;
        }
        if *quantity == valBefore {
            return FALSE;
        } else {
            PlaySE(SE_SELECT);
            return TRUE;
        }
    }
    FALSE
}
pub fn GetLRKeysPressed() -> u8 {
    if crate::gl!((crate::save_blocks::save2()).optionsButtonMode) == OPTIONS_BUTTON_MODE_LR {
        if crate::gl!(gMain.newKeys) as i32 & L_BUTTON != 0 {
            return MENU_L_PRESSED;
        }
        if crate::gl!(gMain.newKeys) as i32 & R_BUTTON != 0 {
            return MENU_R_PRESSED;
        }
    }
    0
}
pub fn GetLRKeysPressedAndHeld() -> u8 {
    if crate::gl!((crate::save_blocks::save2()).optionsButtonMode) == OPTIONS_BUTTON_MODE_LR {
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & L_BUTTON != 0 {
            return MENU_L_PRESSED;
        }
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & R_BUTTON != 0 {
            return MENU_R_PRESSED;
        }
    }
    0
}
pub fn IsHoldingItemAllowed(itemId: u16) -> u8 {
    if itemId == ITEM_ENIGMA_BERRY
        && (crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 25
            && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 25
            || InUnionRoom() == TRUE as u32)
    {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn IsWritingMailAllowed(itemId: u16) -> u8 {
    if (IsOverworldLinkActive() == TRUE as u32 || InUnionRoom() == TRUE as u32)
        && ItemIsMail(itemId) == TRUE
    {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn MenuHelpers_IsLinkActive() -> u8 {
    if IsOverworldLinkActive() == 1 || gReceivedRemoteLinkPlayers.get() == 1 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsActiveOverworldLinkBusy() -> u8 {
    if MenuHelpers_IsLinkActive() == 0 {
        return FALSE;
    } else {
        return Overworld_IsRecvQueueAtMax() as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn MenuHelpers_ShouldWaitForLinkRecv() -> u8 {
    if IsActiveOverworldLinkBusy() == TRUE || IsLinkRecvQueueAtOverworldMax() == TRUE as u32 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SetItemListPerPageCount(
    slots: &crate::global::Global<ItemSlot>,
    slotsCount: u8,
    mut pageItems: crate::global::Loan<'_, u8>,
    mut totalItems: crate::global::Loan<'_, u8>,
    maxPerPage: u8,
) {
    let slots_: crate::global::Loan<'_, ItemSlot> = crate::global::Loan::to(slots);
    *totalItems = 0;
    for i in 0..(slotsCount as u16) {
        if (*slots_.at(i)).itemId != ITEM_NONE {
            *totalItems += 1;
        }
    }
    *totalItems += 1;
    if *totalItems > maxPerPage {
        *pageItems = maxPerPage;
    } else {
        *pageItems = *totalItems;
    }
}
pub fn SetCursorWithinListBounds(
    mut scrollOffset: crate::global::Loan<'_, u16>,
    mut cursorPos: crate::global::Loan<'_, u16>,
    maxShownItems: u8,
    totalItems: u8,
) {
    if *scrollOffset != 0 && *scrollOffset as i32 + maxShownItems as i32 > totalItems as i32 {
        *scrollOffset = totalItems as u16 - maxShownItems as u16;
    }
    if *scrollOffset as i32 + *cursorPos as i32 >= totalItems as i32 {
        if totalItems == 0 {
            *cursorPos = 0;
        } else {
            *cursorPos = totalItems as u16 - 1;
        }
    }
}
pub fn SetCursorScrollWithinListBounds(
    mut scrollOffset: crate::global::Loan<'_, u16>,
    mut cursorPos: crate::global::Loan<'_, u16>,
    shownItems: u8,
    totalItems: u8,
    maxShownItems: u8,
) {
    let mut i: u8 = 0;
    if maxShownItems as i32 % 2 != 0 {
        if *cursorPos as i32 >= maxShownItems as i32 / 2 {
            i = 0;
            while (i as i32) < *cursorPos as i32 - maxShownItems as i32 / 2 {
                if *scrollOffset as i32 + shownItems as i32 == totalItems as i32 {
                    break;
                }
                *cursorPos -= 1;
                *scrollOffset += 1;
                i += 1;
            }
        }
    } else {
        if *cursorPos as i32 >= maxShownItems as i32 / 2 + 1 {
            i = 0;
            while i as i32 <= *cursorPos as i32 - maxShownItems as i32 / 2 {
                if *scrollOffset as i32 + shownItems as i32 == totalItems as i32 {
                    break;
                }
                *cursorPos -= 1;
                *scrollOffset += 1;
                i += 1;
            }
        }
    }
}
pub fn LoadListMenuSwapLineGfx() {
    LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_SwapLine).link().r());
    LoadCompressedSpritePalette(crate::global::Rom::of(&*sSpritePalette_SwapLine).link().r());
}
pub fn CreateSwapLineSprites(spriteIds: crate::global::Loan<'_, u8>, count: u8) {
    for i in 0..count {
        *spriteIds.at(i) = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_SwapLine),
            i as i16 * 16,
            0,
            0,
        );
        if i != 0 {
            StartSpriteAnim(
                {
                    let gl_i0 = *spriteIds.at(i);
                    crate::gl!(&gSprites[gl_i0])
                },
                1,
            );
        }
        crate::gl!(gSprites[*spriteIds.at(i)].set_invisible(TRUE as u16));
    }
}
pub fn DestroySwapLineSprites(spriteIds: crate::global::Loan<'_, u8>, count: u8) {
    for i in 0..count {
        if i as i32 == count as i32 - 1 {
            DestroySpriteAndFreeResources({
                let gl_i1 = *spriteIds.at(i);
                crate::gl!(&gSprites[gl_i1])
            });
        } else {
            DestroySprite({
                let gl_i2 = *spriteIds.at(i);
                crate::gl!(&gSprites[gl_i2])
            });
        }
    }
}
pub fn SetSwapLineSpritesInvisibility(
    spriteIds: crate::global::Loan<'_, u8>,
    count: u8,
    invisible: u8,
) {
    for i in 0..count {
        crate::gl!(gSprites[*spriteIds.at(i)].set_invisible(invisible as u16));
    }
}
pub fn UpdateSwapLineSpritesPos(
    spriteIds: crate::global::Loan<'_, u8>,
    mut count: u8,
    x: i16,
    y: u16,
) {
    let hasMargin: u8 = count & SWAP_LINE_HAS_MARGIN;
    count &= 127;
    for i in 0..count {
        if i as i32 == count as i32 - 1 && hasMargin != 0 {
            {
                let gl_i3 = *spriteIds.at(i);
                crate::gl!(gSprites[gl_i3].x2 = x - 8)
            };
        } else {
            {
                let gl_i4 = *spriteIds.at(i);
                crate::gl!(gSprites[gl_i4].x2 = x)
            };
        }
        {
            let gl_i5 = *spriteIds.at(i);
            crate::gl!(gSprites[gl_i5].y = 1 + y as i16)
        };
    }
}
