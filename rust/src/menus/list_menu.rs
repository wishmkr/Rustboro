//! Translated from `src/list_menu.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::menu::{AddTextPrinterParameterized4, ClearStdWindowAndFrame};
use crate::palette::LoadPalette;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::text::{GetFontAttribute, GetMenuCursorDimensionByFont};
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    GetWindowAttribute, PutWindowRectTilemapOverridePalette, PutWindowTilemap, RemoveWindow,
    ScrollWindow, SetWindowAttribute,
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
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
    }
}
// The C's names for task and sprite data slots.
const tState: usize = 0;
const tAnimNum: usize = 1;
const tBounceDir: usize = 2;
const tMultiplier: usize = 3;
const tFrequency: usize = 4;
const tSinePos: usize = 5;
// Data tables (translate with cdata.py): sScrollIndicatorTemplates sOamData_ScrollArrowIndicator sSpriteAnim_ScrollArrowIndicator0 sSpriteAnim_ScrollArrowIndicator1 sSpriteAnim_ScrollArrowIndicator2 sSpriteAnim_ScrollArrowIndicator3 sSpriteAnimTable_ScrollArrowIndicator sSpriteTemplate_ScrollArrowIndicator sSubsprite_RedOutline1 sSubsprite_RedOutline2 sSubsprite_RedOutline3 sSubsprite_RedOutline4 sSubsprite_RedOutline5 sSubsprite_RedOutline6 sSubsprite_RedOutline7 sSubsprite_RedOutline8 sOamData_RedArrowCursor sSpriteAnim_RedArrowCursor sSpriteAnimTable_RedArrowCursor sSpriteTemplate_RedArrowCursor sRedInterface_Pal sScrollIndicator_Gfx sOutlineCursor_Gfx sArrowCursor_Gfx

/// `__typeof__(sMysteryGiftLinkMenu)`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sMysteryGiftLinkMenu_t {
    pub currItemId: i32,
    pub state: u8,
    pub windowId: u8,
    pub listTaskId: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sMysteryGiftLinkMenu_t {}

unsafe impl Sync for sMysteryGiftLinkMenu_t {}

/// `__typeof__(gListMenuOverride)`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct gListMenuOverride_t {
    bits_0: u8,
    bits_1: u8,
    bits_2: u8,
    bits_3: u8,
    bits_4: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for gListMenuOverride_t {}

impl gListMenuOverride_t {
    #[inline(always)]
    pub fn cursorPal(&self) -> u8 {
        ((self.bits_0 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_cursorPal(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn fillValue(&self) -> u8 {
        ((self.bits_0 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_fillValue(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
    #[inline(always)]
    pub fn cursorShadowPal(&self) -> u8 {
        ((self.bits_1 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_cursorShadowPal(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn lettersSpacing(&self) -> u8 {
        ((self.bits_2 as u32) & 0x3f) as u8
    }
    #[inline(always)]
    pub fn set_lettersSpacing(&mut self, v: u8) {
        self.bits_2 = (self.bits_2 & !0x3f) | (v & 0x3f);
    }
    #[inline(always)]
    pub fn field_2_2(&self) -> u8 {
        ((self.bits_3 as u32) & 0x3f) as u8
    }
    #[inline(always)]
    pub fn set_field_2_2(&mut self, v: u8) {
        self.bits_3 = (self.bits_3 & !0x3f) | (v & 0x3f);
    }
    #[inline(always)]
    pub fn fontId(&self) -> u8 {
        ((self.bits_4 as u32) & 0x7f) as u8
    }
    #[inline(always)]
    pub fn set_fontId(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !0x7f) | (v & 0x7f);
    }
    #[inline(always)]
    pub fn enabled(&self) -> u8 {
        ((self.bits_4 as u32 >> 7) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_enabled(&mut self, v: u8) {
        self.bits_4 = (self.bits_4 & !(0x1 << 7)) | ((v & 0x1) << 7);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for gListMenuOverride_t {}

unsafe impl Sync for gListMenuOverride_t {}

/// `struct ScrollIndicatorPair`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScrollIndicatorPair {
    pub field_0: u8,
    pub scrollOffset: crate::global::Link<u16>,
    pub fullyUpThreshold: u16,
    pub fullyDownThreshold: u16,
    pub topSpriteId: u8,
    pub bottomSpriteId: u8,
    pub tileTag: u16,
    pub palTag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ScrollIndicatorPair {}

unsafe impl Sync for ScrollIndicatorPair {}

/// `struct RedOutlineCursor`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedOutlineCursor {
    pub subspriteTable: SubspriteTable,
    pub subspritesPtr: crate::global::Link<Subsprite>,
    pub spriteId: u8,
    pub tileTag: u16,
    pub palTag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RedOutlineCursor {}

unsafe impl Sync for RedOutlineCursor {}

/// `struct RedArrowCursor`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RedArrowCursor {
    pub spriteId: u8,
    pub tileTag: u16,
    pub palTag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RedArrowCursor {}

unsafe impl Sync for RedArrowCursor {}

/// `__typeof__(sScrollIndicatorTemplates[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sScrollIndicatorTemplates_0_t {
    bits_0: u8,
    pub multiplier: u8,
    pub frequency: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sScrollIndicatorTemplates_0_t {}

impl sScrollIndicatorTemplates_0_t {
    #[inline(always)]
    pub fn animNum(&self) -> u8 {
        ((self.bits_0 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_animNum(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn bounceDir(&self) -> u8 {
        ((self.bits_0 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_bounceDir(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for sScrollIndicatorTemplates_0_t {}

unsafe impl Sync for sScrollIndicatorTemplates_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sMysteryGiftLinkMenu_t>() == 8);
    assert!(offset_of!(sMysteryGiftLinkMenu_t, currItemId) == 0);
    assert!(offset_of!(sMysteryGiftLinkMenu_t, state) == 4);
    assert!(offset_of!(sMysteryGiftLinkMenu_t, windowId) == 5);
    assert!(offset_of!(sMysteryGiftLinkMenu_t, listTaskId) == 6);
    assert!(size_of::<gListMenuOverride_t>() == 8);
    assert!(offset_of!(gListMenuOverride_t, bits_0) == 0);
    assert!(offset_of!(gListMenuOverride_t, bits_1) == 1);
    assert!(offset_of!(gListMenuOverride_t, bits_2) == 2);
    assert!(offset_of!(gListMenuOverride_t, bits_3) == 3);
    assert!(offset_of!(gListMenuOverride_t, bits_4) == 4);
    assert!(size_of::<ScrollIndicatorPair>() == 20);
    assert!(offset_of!(ScrollIndicatorPair, field_0) == 0);
    assert!(offset_of!(ScrollIndicatorPair, scrollOffset) == 4);
    assert!(offset_of!(ScrollIndicatorPair, fullyUpThreshold) == 8);
    assert!(offset_of!(ScrollIndicatorPair, fullyDownThreshold) == 10);
    assert!(offset_of!(ScrollIndicatorPair, topSpriteId) == 12);
    assert!(offset_of!(ScrollIndicatorPair, bottomSpriteId) == 13);
    assert!(offset_of!(ScrollIndicatorPair, tileTag) == 14);
    assert!(offset_of!(ScrollIndicatorPair, palTag) == 16);
    assert!(size_of::<RedOutlineCursor>() == 20);
    assert!(offset_of!(RedOutlineCursor, subspriteTable) == 0);
    assert!(offset_of!(RedOutlineCursor, subspritesPtr) == 8);
    assert!(offset_of!(RedOutlineCursor, spriteId) == 12);
    assert!(offset_of!(RedOutlineCursor, tileTag) == 14);
    assert!(offset_of!(RedOutlineCursor, palTag) == 16);
    assert!(size_of::<RedArrowCursor>() == 8);
    assert!(offset_of!(RedArrowCursor, spriteId) == 0);
    assert!(offset_of!(RedArrowCursor, tileTag) == 2);
    assert!(offset_of!(RedArrowCursor, palTag) == 4);
    assert!(size_of::<sScrollIndicatorTemplates_0_t>() == 4);
    assert!(offset_of!(sScrollIndicatorTemplates_0_t, bits_0) == 0);
    assert!(offset_of!(sScrollIndicatorTemplates_0_t, multiplier) == 1);
    assert!(offset_of!(sScrollIndicatorTemplates_0_t, frequency) == 2);
};

static sArrowCursor_Gfx: Table<CArray<u32, 17>> =
    Table((&raw const crate::data::list_menu::sArrowCursor_Gfx).cast());
static sOutlineCursor_Gfx: Table<CArray<u32, 16>> =
    Table((&raw const crate::data::list_menu::sOutlineCursor_Gfx).cast());
static sRedInterface_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::list_menu::sRedInterface_Pal).cast());
static sScrollIndicatorTemplates: Table<CArray<sScrollIndicatorTemplates_0_t, 4>> =
    Table((&raw const crate::data::list_menu::sScrollIndicatorTemplates).cast());
static sScrollIndicator_Gfx: Table<CArray<u32, 28>> =
    Table((&raw const crate::data::list_menu::sScrollIndicator_Gfx).cast());
static sSpriteTemplate_RedArrowCursor: Table<SpriteTemplate> =
    Table((&raw const crate::data::list_menu::sSpriteTemplate_RedArrowCursor).cast());
static sSpriteTemplate_ScrollArrowIndicator: Table<SpriteTemplate> =
    Table((&raw const crate::data::list_menu::sSpriteTemplate_ScrollArrowIndicator).cast());
static sSubsprite_RedOutline1: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline1).cast());
static sSubsprite_RedOutline2: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline2).cast());
static sSubsprite_RedOutline3: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline3).cast());
static sSubsprite_RedOutline4: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline4).cast());
static sSubsprite_RedOutline5: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline5).cast());
static sSubsprite_RedOutline6: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline6).cast());
static sSubsprite_RedOutline7: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline7).cast());
static sSubsprite_RedOutline8: Table<Subsprite> =
    Table((&raw const crate::data::list_menu::sSubsprite_RedOutline8).cast());

pub(crate) static sMysteryGiftLinkMenu: crate::global::Global<sMysteryGiftLinkMenu_t> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gTempScrollArrowTemplate: crate::global::Global<ScrollArrowsTemplate> =
    crate::global::Global::new(zeroed());
pub static gListMenuOverride: crate::global::Global<gListMenuOverride_t> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMultiuseListMenuTemplate: crate::global::Global<ListMenuTemplate> =
    crate::global::Global::new(zeroed());

/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}

pub(crate) fn ListMenuDummyTask(taskId: u8) {}
pub fn DoMysteryGiftListMenu(
    windowTemplate: &crate::global::Global<WindowTemplate>,
    listMenuTemplate: &crate::global::Global<ListMenuTemplate>,
    drawMode: u8,
    tileNum: u16,
    palOffset: u16,
) -> i32 {
    match crate::gl!(sMysteryGiftLinkMenu.state) {
        1 => {
            crate::gl!(
                sMysteryGiftLinkMenu.currItemId =
                    ListMenu_ProcessInput(crate::gl!(sMysteryGiftLinkMenu.listTaskId))
            );
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                crate::gl!(sMysteryGiftLinkMenu.state = 2);
            }
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                crate::gl!(sMysteryGiftLinkMenu.currItemId = LIST_CANCEL);
                crate::gl!(sMysteryGiftLinkMenu.state = 2);
            }
            if crate::gl!(sMysteryGiftLinkMenu.state) == 2 {
                if drawMode == 0 {
                    ClearWindowTilemap(crate::gl!(sMysteryGiftLinkMenu.windowId));
                } else {
                    match drawMode {
                        0 => {
                            ClearStdWindowAndFrame(
                                crate::gl!(sMysteryGiftLinkMenu.windowId),
                                FALSE,
                            );
                        }
                        2 | 1 => {
                            ClearStdWindowAndFrame(
                                crate::gl!(sMysteryGiftLinkMenu.windowId),
                                FALSE,
                            );
                        }
                        _ => {}
                    }
                }
                CopyWindowToVram(crate::gl!(sMysteryGiftLinkMenu.windowId), COPYWIN_MAP);
            }
        }
        2 => {
            DestroyListMenuTask(
                crate::gl!(sMysteryGiftLinkMenu.listTaskId),
                crate::global::Link::NULL,
                crate::global::Link::NULL,
            );
            RemoveWindow(crate::gl!(sMysteryGiftLinkMenu.windowId));
            crate::gl!(sMysteryGiftLinkMenu.state = 0);
            return crate::gl!(sMysteryGiftLinkMenu.currItemId);
        }
        _ => {
            crate::gl!(sMysteryGiftLinkMenu.windowId = AddWindow(&windowTemplate.get()) as u8);
            'l2: {
                let sw1: u8 = drawMode;
                let mut fall = false;
                if sw1 == 2 {
                    fall = true;
                    LoadUserWindowBorderGfx(
                        crate::gl!(sMysteryGiftLinkMenu.windowId),
                        tileNum,
                        palOffset as u8,
                    );
                }
                if fall || sw1 == 1 {
                    DrawTextBorderOuter(
                        crate::gl!(sMysteryGiftLinkMenu.windowId),
                        tileNum,
                        (palOffset as i32 / 16) as u8,
                    );
                    break 'l2;
                }
            }
            crate::gl!(gMultiuseListMenuTemplate = listMenuTemplate.get());
            crate::gl!(
                gMultiuseListMenuTemplate.windowId = crate::gl!(sMysteryGiftLinkMenu.windowId)
            );
            crate::gl!(
                sMysteryGiftLinkMenu.listTaskId =
                    ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0)
            );
            CopyWindowToVram(crate::gl!(sMysteryGiftLinkMenu.windowId), COPYWIN_MAP);
            crate::gl!(sMysteryGiftLinkMenu.state = 1);
        }
    }
    LIST_NOTHING_CHOSEN
}
pub fn ListMenuInit(
    listMenuTemplate: &crate::global::Global<ListMenuTemplate>,
    scrollOffset: u16,
    selectedRow: u16,
) -> u8 {
    let taskId: u8 = ListMenuInitInternal(listMenuTemplate, scrollOffset, selectedRow);
    PutWindowTilemap(crate::gl!(listMenuTemplate.windowId));
    CopyWindowToVram(crate::gl!(listMenuTemplate.windowId), COPYWIN_GFX);
    taskId
}
pub fn ListMenuInitInRect(
    listMenuTemplate: &crate::global::Global<ListMenuTemplate>,
    rect: crate::global::Loan<'_, ListMenuWindowRect>,
    scrollOffset: u16,
    selectedRow: u16,
) -> u8 {
    let taskId: u8 = ListMenuInitInternal(listMenuTemplate, scrollOffset, selectedRow);
    let mut i: i32 = 0;
    while (*rect.at(i)).palNum != 0xFF {
        PutWindowRectTilemapOverridePalette(
            crate::gl!(listMenuTemplate.windowId),
            (*rect.at(i)).x,
            (*rect.at(i)).y,
            (*rect.at(i)).width,
            (*rect.at(i)).height,
            (*rect.at(i)).palNum,
        );
        i += 1;
    }
    CopyWindowToVram(crate::gl!(listMenuTemplate.windowId), COPYWIN_GFX);
    taskId
}
pub fn ListMenu_ProcessInput(listTaskId: u8) -> i32 {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        return crate::gl!(
            (crate::gl!(list.template.items)
                .at(crate::gl!(list.scrollOffset) as i32 + crate::gl!(list.selectedRow) as i32)
                .r())
            .id
        );
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        return LIST_CANCEL;
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        ListMenuChangeSelection(list, 1, 1, FALSE);
        return LIST_NOTHING_CHOSEN;
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        ListMenuChangeSelection(list, 1, 1, 1);
        return LIST_NOTHING_CHOSEN;
    } else {
        let mut rightButton: u16 = 0;
        let mut leftButton: u16 = 0;
        match crate::gl!(list.template.scrollMultiple()) {
            LIST_MULTIPLE_SCROLL_DPAD => {
                leftButton = crate::gl!(gMain.newAndRepeatedKeys) & DPAD_LEFT as u16;
                rightButton = crate::gl!(gMain.newAndRepeatedKeys) & DPAD_RIGHT as u16;
            }
            LIST_MULTIPLE_SCROLL_L_R => {
                leftButton = crate::gl!(gMain.newAndRepeatedKeys) & L_BUTTON as u16;
                rightButton = crate::gl!(gMain.newAndRepeatedKeys) & R_BUTTON as u16;
            }
            _ => {
                leftButton = FALSE as u16;
                rightButton = FALSE as u16;
            }
        }
        if leftButton != 0 {
            ListMenuChangeSelection(list, TRUE, crate::gl!(list.template.maxShowed) as u8, FALSE);
            return LIST_NOTHING_CHOSEN;
        } else if rightButton != 0 {
            ListMenuChangeSelection(list, TRUE, crate::gl!(list.template.maxShowed) as u8, TRUE);
            return LIST_NOTHING_CHOSEN;
        } else {
            return LIST_NOTHING_CHOSEN;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn DestroyListMenuTask(
    listTaskId: u8,
    mut scrollOffset: crate::global::Loan<'_, u16>,
    mut selectedRow: crate::global::Loan<'_, u16>,
) {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    if !scrollOffset.is_null() {
        *scrollOffset = crate::gl!(list.scrollOffset);
    }
    if !selectedRow.is_null() {
        *selectedRow = crate::gl!(list.selectedRow);
    }
    if crate::gl!(list.taskId) != TASK_NONE {
        ListMenuRemoveCursorObject(
            crate::gl!(list.taskId),
            crate::gl!(list.template.cursorKind()) as u32 - CURSOR_RED_OUTLINE,
        );
    }
    DestroyTask(listTaskId);
}
pub fn RedrawListMenu(listTaskId: u8) {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    FillWindowPixelBuffer(
        crate::gl!(list.template.windowId),
        crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
    );
    ListMenuPrintEntries(
        list,
        crate::gl!(list.scrollOffset),
        0,
        crate::gl!(list.template.maxShowed),
    );
    ListMenuDrawCursor(list);
    CopyWindowToVram(crate::gl!(list.template.windowId), COPYWIN_GFX);
}
pub fn ChangeListMenuPals(listTaskId: u8, cursorPal: u8, fillValue: u8, cursorShadowPal: u8) {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    crate::gl!(list.template.set_cursorPal(cursorPal));
    crate::gl!(list.template.set_fillValue(fillValue));
    crate::gl!(list.template.set_cursorShadowPal(cursorShadowPal));
}
pub fn ChangeListMenuCoords(listTaskId: u8, x: u8, y: u8) {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    SetWindowAttribute(
        crate::gl!(list.template.windowId),
        WINDOW_TILEMAP_LEFT,
        x as u32,
    );
    SetWindowAttribute(
        crate::gl!(list.template.windowId),
        WINDOW_TILEMAP_TOP,
        y as u32,
    );
}
pub fn ListMenuTestInput(
    template: crate::global::Ref<ListMenuTemplate>,
    scrollOffset: u32,
    selectedRow: u32,
    keys: u16,
    mut newScrollOffset: crate::global::Link<u16>,
    mut newSelectedRow: crate::global::Link<u16>,
) -> i32 {
    let mut list: ListMenu = zeroed();
    list.template = template.get();
    list.scrollOffset = scrollOffset as u16;
    list.selectedRow = selectedRow as u16;
    list.unk_1C = 0;
    list.unk_1D = 0;
    if keys == DPAD_UP as u16 {
        ListMenuChangeSelection(crate::global::cell(&raw mut list), FALSE, 1, FALSE);
    }
    if keys == DPAD_DOWN as u16 {
        ListMenuChangeSelection(crate::global::cell(&raw mut list), FALSE, 1, 1);
    }
    if !newScrollOffset.is_null() {
        *newScrollOffset = list.scrollOffset;
    }
    if !newSelectedRow.is_null() {
        *newSelectedRow = list.selectedRow;
    }
    LIST_NOTHING_CHOSEN
}
pub fn ListMenuGetCurrentItemArrayId(listTaskId: u8, mut arrayId: crate::global::Loan<'_, u16>) {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    if !arrayId.is_null() {
        *arrayId = crate::gl!(list.scrollOffset) + crate::gl!(list.selectedRow);
    }
}
pub fn ListMenuGetScrollAndRow(
    listTaskId: u8,
    mut scrollOffset: crate::global::Loan<'_, u16>,
    mut selectedRow: crate::global::Loan<'_, u16>,
) {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    if !scrollOffset.is_null() {
        *scrollOffset = crate::gl!(list.scrollOffset);
    }
    if !selectedRow.is_null() {
        *selectedRow = crate::gl!(list.selectedRow);
    }
}
pub fn ListMenuGetYCoordForPrintingArrowCursor(listTaskId: u8) -> u16 {
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    let yMultiplier: u8 = GetFontAttribute(
        crate::gl!(list.template.fontId()),
        FONTATTR_MAX_LETTER_HEIGHT,
    ) + crate::gl!(list.template.itemVerticalPadding());
    crate::gl!(list.selectedRow) * yMultiplier as u16 + crate::gl!(list.template.upText_Y()) as u16
}
fn ListMenuInitInternal(
    listMenuTemplate: &crate::global::Global<ListMenuTemplate>,
    scrollOffset: u16,
    selectedRow: u16,
) -> u8 {
    let listTaskId: u8 = CreateTask(Some(ListMenuDummyTask), 0);
    let list: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[listTaskId].data[0])).seen();
    crate::gl!(list.template = listMenuTemplate.get());
    crate::gl!(list.scrollOffset = scrollOffset);
    crate::gl!(list.selectedRow = selectedRow);
    crate::gl!(list.unk_1C = 0);
    crate::gl!(list.unk_1D = 0);
    crate::gl!(list.taskId = TASK_NONE);
    crate::gl!(list.unk_1F = 0);
    crate::gl!(gListMenuOverride.set_cursorPal(crate::gl!(list.template.cursorPal())));
    crate::gl!(gListMenuOverride.set_fillValue(crate::gl!(list.template.fillValue())));
    crate::gl!(gListMenuOverride.set_cursorShadowPal(crate::gl!(list.template.cursorShadowPal())));
    crate::gl!(gListMenuOverride.set_lettersSpacing(crate::gl!(list.template.lettersSpacing())));
    crate::gl!(gListMenuOverride.set_fontId(crate::gl!(list.template.fontId())));
    crate::gl!(gListMenuOverride.set_enabled(FALSE));
    if crate::gl!(list.template.totalItems) < crate::gl!(list.template.maxShowed) {
        crate::gl!(list.template.maxShowed = crate::gl!(list.template.totalItems));
    }
    FillWindowPixelBuffer(
        crate::gl!(list.template.windowId),
        crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
    );
    ListMenuPrintEntries(
        list,
        crate::gl!(list.scrollOffset),
        0,
        crate::gl!(list.template.maxShowed),
    );
    ListMenuDrawCursor(list);
    ListMenuCallSelectionChangedCallback(list, TRUE);
    listTaskId
}
fn ListMenuPrint(list: crate::global::Ref<ListMenu>, str: crate::global::Link<u8>, x: u8, y: u8) {
    let mut colors: CArray<u8, 3> = zeroed();
    if crate::gl!(gListMenuOverride.enabled()) != 0 {
        colors[0] = crate::gl!(gListMenuOverride.fillValue());
        colors[1] = crate::gl!(gListMenuOverride.cursorPal());
        colors[2] = crate::gl!(gListMenuOverride.cursorShadowPal());
        AddTextPrinterParameterized4(
            crate::gl!(list.template.windowId),
            crate::gl!(gListMenuOverride.fontId()),
            x,
            y,
            crate::gl!(gListMenuOverride.lettersSpacing()),
            0,
            crate::global::Loan::items(&mut colors),
            TEXT_SKIP_DRAW as i8,
            str,
        );
        crate::gl!(gListMenuOverride.set_enabled(FALSE));
    } else {
        colors[0] = crate::gl!(list.template.fillValue());
        colors[1] = crate::gl!(list.template.cursorPal());
        colors[2] = crate::gl!(list.template.cursorShadowPal());
        AddTextPrinterParameterized4(
            crate::gl!(list.template.windowId),
            crate::gl!(list.template.fontId()),
            x,
            y,
            crate::gl!(list.template.lettersSpacing()),
            0,
            crate::global::Loan::items(&mut colors),
            TEXT_SKIP_DRAW as i8,
            str,
        );
    }
}
fn ListMenuPrintEntries(
    list: crate::global::Ref<ListMenu>,
    mut startIndex: u16,
    yOffset: u16,
    count: u16,
) {
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    let yMultiplier: u8 = GetFontAttribute(
        crate::gl!(list.template.fontId()),
        FONTATTR_MAX_LETTER_HEIGHT,
    ) + crate::gl!(list.template.itemVerticalPadding());
    for i in 0..(count as i32) {
        if crate::gl!((crate::gl!(list.template.items).at(startIndex).r()).id) != LIST_HEADER {
            x = crate::gl!(list.template.item_X);
        } else {
            x = crate::gl!(list.template.header_X);
        }
        y = (yOffset as u8 + i as u8) * yMultiplier + crate::gl!(list.template.upText_Y());
        if crate::gl!(list.template.itemPrintFunc).is_some() {
            crate::gl!(list.template.itemPrintFunc).unwrap_or_else(|| crate::c::missing())(
                crate::gl!(list.template.windowId),
                crate::gl!((crate::gl!(list.template.items).at(startIndex).r()).id) as u32,
                y,
            );
        }
        ListMenuPrint(
            list,
            crate::gl!((crate::gl!(list.template.items).at(startIndex).r()).name),
            x,
            y,
        );
        startIndex += 1;
    }
}
fn ListMenuDrawCursor(list: crate::global::Ref<ListMenu>) {
    let yMultiplier: u8 = GetFontAttribute(
        crate::gl!(list.template.fontId()),
        FONTATTR_MAX_LETTER_HEIGHT,
    ) + crate::gl!(list.template.itemVerticalPadding());
    let x: u8 = crate::gl!(list.template.cursor_X);
    let y: u8 =
        crate::gl!(list.selectedRow) as u8 * yMultiplier + crate::gl!(list.template.upText_Y());
    match crate::gl!(list.template.cursorKind()) {
        CURSOR_BLACK_ARROW => {
            ListMenuPrint(
                list,
                crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
                x,
                y,
            );
        }
        1 => {}
        2 => {
            if crate::gl!(list.taskId) == TASK_NONE {
                crate::gl!(list.taskId = ListMenuAddCursorObject(list, 0));
            }
            ListMenuUpdateCursorObject(
                crate::gl!(list.taskId),
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_TILEMAP_LEFT) as u16
                    * 8
                    - 1,
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_TILEMAP_TOP) as u16
                    * 8
                    + y as u16
                    - 1,
                0,
            );
        }
        CURSOR_RED_ARROW => {
            if crate::gl!(list.taskId) == TASK_NONE {
                crate::gl!(list.taskId = ListMenuAddCursorObject(list, 1));
            }
            ListMenuUpdateCursorObject(
                crate::gl!(list.taskId),
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_TILEMAP_LEFT) as u16
                    * 8
                    + x as u16,
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_TILEMAP_TOP) as u16
                    * 8
                    + y as u16,
                1,
            );
        }
        _ => {}
    }
}
fn ListMenuAddCursorObject(list: &crate::global::Global<ListMenu>, cursorObjId: u32) -> u8 {
    let mut cursor: CursorStruct = zeroed();
    cursor.left = 0;
    cursor.top = DISPLAY_HEIGHT as u8;
    cursor.rowWidth =
        GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_WIDTH) as u16 * 8 + 2;
    cursor.rowHeight = GetFontAttribute(
        crate::gl!(list.template.fontId()),
        FONTATTR_MAX_LETTER_HEIGHT,
    ) as u16
        + 2;
    cursor.tileTag = 0x4000;
    cursor.palTag = TAG_NONE;
    cursor.palNum = 15;
    ListMenuAddCursorObjectInternal(crate::global::lend(&mut cursor), cursorObjId)
}
fn ListMenuErasePrintedCursor(list: &crate::global::Global<ListMenu>, selectedRow: u16) {
    let cursorKind: u8 = crate::gl!(list.template.cursorKind());
    if cursorKind == CURSOR_BLACK_ARROW {
        let yMultiplier: u8 = GetFontAttribute(
            crate::gl!(list.template.fontId()),
            FONTATTR_MAX_LETTER_HEIGHT,
        ) + crate::gl!(list.template.itemVerticalPadding());
        let width: u8 = GetMenuCursorDimensionByFont(crate::gl!(list.template.fontId()), 0);
        let height: u8 = GetMenuCursorDimensionByFont(crate::gl!(list.template.fontId()), 1);
        FillWindowPixelRect(
            crate::gl!(list.template.windowId),
            crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
            crate::gl!(list.template.cursor_X) as u16,
            selectedRow * yMultiplier as u16 + crate::gl!(list.template.upText_Y()) as u16,
            width as u16,
            height as u16,
        );
    }
}
fn ListMenuUpdateSelectedRowIndexAndScrollOffset(
    list: &crate::global::Global<ListMenu>,
    movingDown: u8,
) -> u8 {
    let mut selectedRow: u16 = crate::gl!(list.selectedRow);
    let scrollOffset: u16 = crate::gl!(list.scrollOffset);
    let mut newRow: u16 = 0;
    let mut newScroll: u32 = 0;
    if movingDown == 0 {
        if crate::gl!(list.template.maxShowed) == 1 {
            newRow = 0;
        } else {
            newRow = crate::gl!(list.template.maxShowed)
                - ((crate::gl!(list.template.maxShowed) as i32 / 2) as u16
                    + (crate::gl!(list.template.maxShowed) as i32 % 2) as u16)
                - 1;
        }
        if scrollOffset == 0 {
            while selectedRow != 0 {
                selectedRow -= 1;
                if crate::gl!(
                    (crate::gl!(list.template.items)
                        .at(scrollOffset as i32 + selectedRow as i32)
                        .r())
                    .id
                ) != LIST_HEADER
                {
                    crate::gl!(list.selectedRow = selectedRow);
                    return 1;
                }
            }
            return 0;
        } else {
            while selectedRow > newRow {
                selectedRow -= 1;
                if crate::gl!(
                    (crate::gl!(list.template.items)
                        .at(scrollOffset as i32 + selectedRow as i32)
                        .r())
                    .id
                ) != LIST_HEADER
                {
                    crate::gl!(list.selectedRow = selectedRow);
                    return 1;
                }
            }
            newScroll = scrollOffset as u32 - 1;
        }
    } else {
        if crate::gl!(list.template.maxShowed) == 1 {
            newRow = 0;
        } else {
            newRow = (crate::gl!(list.template.maxShowed) as i32 / 2) as u16
                + (crate::gl!(list.template.maxShowed) as i32 % 2) as u16;
        }
        if scrollOffset as i32
            == crate::gl!(list.template.totalItems) as i32
                - crate::gl!(list.template.maxShowed) as i32
        {
            while (selectedRow as i32) < crate::gl!(list.template.maxShowed) as i32 - 1 {
                selectedRow += 1;
                if crate::gl!(
                    (crate::gl!(list.template.items)
                        .at(scrollOffset as i32 + selectedRow as i32)
                        .r())
                    .id
                ) != LIST_HEADER
                {
                    crate::gl!(list.selectedRow = selectedRow);
                    return 1;
                }
            }
            return 0;
        } else {
            while selectedRow < newRow {
                selectedRow += 1;
                if crate::gl!(
                    (crate::gl!(list.template.items)
                        .at(scrollOffset as i32 + selectedRow as i32)
                        .r())
                    .id
                ) != LIST_HEADER
                {
                    crate::gl!(list.selectedRow = selectedRow);
                    return 1;
                }
            }
            newScroll = scrollOffset as u32 + 1;
        }
    }
    crate::gl!(list.selectedRow = newRow);
    crate::gl!(list.scrollOffset = newScroll as u16);
    2
}
fn ListMenuScroll(list: crate::global::Ref<ListMenu>, count: u8, movingDown: u8) {
    if count as u16 >= crate::gl!(list.template.maxShowed) {
        FillWindowPixelBuffer(
            crate::gl!(list.template.windowId),
            crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
        );
        ListMenuPrintEntries(
            list,
            crate::gl!(list.scrollOffset),
            0,
            crate::gl!(list.template.maxShowed),
        );
    } else {
        let yMultiplier: u8 = GetFontAttribute(
            crate::gl!(list.template.fontId()),
            FONTATTR_MAX_LETTER_HEIGHT,
        ) + crate::gl!(list.template.itemVerticalPadding());
        if movingDown == 0 {
            ScrollWindow(
                crate::gl!(list.template.windowId),
                1,
                count * yMultiplier,
                crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
            );
            ListMenuPrintEntries(list, crate::gl!(list.scrollOffset), 0, count as u16);
            let y: u16 = crate::gl!(list.template.maxShowed) * yMultiplier as u16
                + crate::gl!(list.template.upText_Y()) as u16;
            let width: u16 =
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_WIDTH) as u16 * 8;
            let height: u16 =
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_HEIGHT) as u16 * 8
                    - y;
            FillWindowPixelRect(
                crate::gl!(list.template.windowId),
                crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
                0,
                y,
                width,
                height,
            );
        } else {
            ScrollWindow(
                crate::gl!(list.template.windowId),
                0,
                count * yMultiplier,
                crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
            );
            ListMenuPrintEntries(
                list,
                crate::gl!(list.scrollOffset)
                    + (crate::gl!(list.template.maxShowed) - count as u16),
                crate::gl!(list.template.maxShowed) - count as u16,
                count as u16,
            );
            let width: u16 =
                GetWindowAttribute(crate::gl!(list.template.windowId), WINDOW_WIDTH) as u16 * 8;
            FillWindowPixelRect(
                crate::gl!(list.template.windowId),
                crate::gl!(list.template.fillValue()) | crate::gl!(list.template.fillValue()) << 4,
                0,
                0,
                width,
                crate::gl!(list.template.upText_Y()) as u16,
            );
        }
    }
}
fn ListMenuChangeSelection(
    list: crate::global::Ref<ListMenu>,
    updateCursorAndCallCallback: u8,
    count: u8,
    movingDown: u8,
) -> u8 {
    let oldSelectedRow: u16 = crate::gl!(list.selectedRow);
    let mut cursorCount: u8 = 0;
    let mut selectionChange: u8 = 0;
    for i in 0..count {
        loop {
            let ret: u8 = ListMenuUpdateSelectedRowIndexAndScrollOffset(list, movingDown);
            selectionChange |= ret;
            if ret != 2 {
                break;
            }
            cursorCount += 1;
            if crate::gl!(
                (crate::gl!(list.template.items)
                    .at(crate::gl!(list.scrollOffset) as i32 + crate::gl!(list.selectedRow) as i32)
                    .r())
                .id
            ) != LIST_HEADER
            {
                break;
            }
        }
    }
    if updateCursorAndCallCallback != 0 {
        match selectionChange {
            1 => {
                ListMenuErasePrintedCursor(list, oldSelectedRow);
                ListMenuDrawCursor(list);
                ListMenuCallSelectionChangedCallback(list, FALSE);
                CopyWindowToVram(crate::gl!(list.template.windowId), COPYWIN_GFX);
            }
            2 | 3 => {
                ListMenuErasePrintedCursor(list, oldSelectedRow);
                ListMenuScroll(list, cursorCount, movingDown);
                ListMenuDrawCursor(list);
                ListMenuCallSelectionChangedCallback(list, FALSE);
                CopyWindowToVram(crate::gl!(list.template.windowId), COPYWIN_GFX);
            }
            _ => {
                return TRUE;
            }
        }
    }
    FALSE
}
fn ListMenuCallSelectionChangedCallback(list: crate::global::Ref<ListMenu>, onInit: u8) {
    if crate::gl!(list.template.moveCursorFunc).is_some() {
        crate::gl!(list.template.moveCursorFunc).unwrap_or_else(|| crate::c::missing())(
            crate::gl!(
                (crate::gl!(list.template.items)
                    .at(crate::gl!(list.scrollOffset) as i32 + crate::gl!(list.selectedRow) as i32)
                    .r())
                .id
            ),
            onInit,
            list,
        );
    }
}
pub fn ListMenuOverrideSetColors(cursorPal: u8, fillValue: u8, cursorShadowPal: u8) {
    crate::gl!(gListMenuOverride.set_cursorPal(cursorPal));
    crate::gl!(gListMenuOverride.set_fillValue(fillValue));
    crate::gl!(gListMenuOverride.set_cursorShadowPal(cursorShadowPal));
    crate::gl!(gListMenuOverride.set_enabled(TRUE));
}
pub fn ListMenuDefaultCursorMoveFunc(
    itemIndex: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    if onInit == 0 {
        PlaySE(SE_SELECT);
    }
}
pub fn ListMenuGetTemplateField(taskId: u8, field: u8) -> i32 {
    let data: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    match field {
        LISTFIELD_MOVECURSORFUNC | LISTFIELD_MOVECURSORFUNC2 => {
            return unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, usize>(crate::gl!(data.template.moveCursorFunc))
            } as i32;
        }
        LISTFIELD_TOTALITEMS => {
            return crate::gl!(data.template.totalItems) as i32;
        }
        LISTFIELD_MAXSHOWED => {
            return crate::gl!(data.template.maxShowed) as i32;
        }
        LISTFIELD_WINDOWID => {
            return crate::gl!(data.template.windowId) as i32;
        }
        LISTFIELD_HEADERX => {
            return crate::gl!(data.template.header_X) as i32;
        }
        LISTFIELD_ITEMX => {
            return crate::gl!(data.template.item_X) as i32;
        }
        LISTFIELD_CURSORX => {
            return crate::gl!(data.template.cursor_X) as i32;
        }
        LISTFIELD_UPTEXTY => {
            return crate::gl!(data.template.upText_Y()) as i32;
        }
        LISTFIELD_CURSORPAL => {
            return crate::gl!(data.template.cursorPal()) as i32;
        }
        LISTFIELD_FILLVALUE => {
            return crate::gl!(data.template.fillValue()) as i32;
        }
        LISTFIELD_CURSORSHADOWPAL => {
            return crate::gl!(data.template.cursorShadowPal()) as i32;
        }
        LISTFIELD_LETTERSPACING => {
            return crate::gl!(data.template.lettersSpacing()) as i32;
        }
        LISTFIELD_ITEMVERTICALPADDING => {
            return crate::gl!(data.template.itemVerticalPadding()) as i32;
        }
        LISTFIELD_SCROLLMULTIPLE => {
            return crate::gl!(data.template.scrollMultiple()) as i32;
        }
        LISTFIELD_FONTID => {
            return crate::gl!(data.template.fontId()) as i32;
        }
        LISTFIELD_CURSORKIND => {
            return crate::gl!(data.template.cursorKind()) as i32;
        }
        _ => {
            return -1;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ListMenuSetTemplateField(taskId: u8, field: u8, value: i32) {
    let data: &crate::global::Global<ListMenu> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data)).seen();
    match field {
        LISTFIELD_MOVECURSORFUNC | LISTFIELD_MOVECURSORFUNC2 => {
            crate::gl!(
                data.template.moveCursorFunc = unsafe {
                    /* SAFETY: a pointer of the same size, stored as a number. */
                    core::mem::transmute::<_, Option<fn(i32, u8, crate::global::Ref<ListMenu>)>>(
                        value as usize as *mut c_void,
                    )
                }
            );
        }
        LISTFIELD_TOTALITEMS => {
            crate::gl!(data.template.totalItems = value as u16);
        }
        LISTFIELD_MAXSHOWED => {
            crate::gl!(data.template.maxShowed = value as u16);
        }
        LISTFIELD_WINDOWID => {
            crate::gl!(data.template.windowId = value as u8);
        }
        LISTFIELD_HEADERX => {
            crate::gl!(data.template.header_X = value as u8);
        }
        LISTFIELD_ITEMX => {
            crate::gl!(data.template.item_X = value as u8);
        }
        LISTFIELD_CURSORX => {
            crate::gl!(data.template.cursor_X = value as u8);
        }
        LISTFIELD_UPTEXTY => {
            crate::gl!(data.template.set_upText_Y(value as u8));
        }
        LISTFIELD_CURSORPAL => {
            crate::gl!(data.template.set_cursorPal(value as u8));
        }
        LISTFIELD_FILLVALUE => {
            crate::gl!(data.template.set_fillValue(value as u8));
        }
        LISTFIELD_CURSORSHADOWPAL => {
            crate::gl!(data.template.set_cursorShadowPal(value as u8));
        }
        LISTFIELD_LETTERSPACING => {
            crate::gl!(data.template.set_lettersSpacing(value as u8));
        }
        LISTFIELD_ITEMVERTICALPADDING => {
            crate::gl!(data.template.set_itemVerticalPadding(value as u8));
        }
        LISTFIELD_SCROLLMULTIPLE => {
            crate::gl!(data.template.set_scrollMultiple(value as u8));
        }
        LISTFIELD_FONTID => {
            crate::gl!(data.template.set_fontId(value as u8));
        }
        LISTFIELD_CURSORKIND => {
            crate::gl!(data.template.set_cursorKind(value as u8));
        }
        _ => {}
    }
}
pub(crate) fn SpriteCallback_ScrollIndicatorArrow(sprite: &crate::global::Global<Sprite>) {
    let mut multiplier: i32 = 0;
    match crate::gl!(sprite.data[tState]) {
        0 => {
            StartSpriteAnim(sprite, crate::gl!(sprite.data[tAnimNum]) as u8);
            crate::gl!(sprite.data[tState] += 1);
        }
        1 => {
            match crate::gl!(sprite.data[tBounceDir]) {
                0 => {
                    multiplier = crate::gl!(sprite.data[tMultiplier]) as i32;
                    crate::gl!(
                        sprite.x2 =
                            ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                                [crate::gl!(sprite.data[tSinePos]) as u8]
                                as i32
                                * multiplier
                                / 256) as i16
                    );
                }
                1 => {
                    multiplier = crate::gl!(sprite.data[tMultiplier]) as i32;
                    crate::gl!(
                        sprite.y2 =
                            ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                                [crate::gl!(sprite.data[tSinePos]) as u8]
                                as i32
                                * multiplier
                                / 256) as i16
                    );
                }
                _ => {}
            }
            crate::gl!(sprite.data[tSinePos] += crate::gl!(sprite.data[tFrequency]));
        }
        _ => {}
    }
}
fn AddScrollIndicatorArrowObject(arrowDir: u8, x: u8, y: u8, tileTag: u16, palTag: u16) -> u8 {
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplate_ScrollArrowIndicator;
    spriteTemplate.tileTag = tileTag;
    spriteTemplate.paletteTag = palTag;
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        x as i16,
        y as i16,
        0,
    );
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    {
        let gl_i0 = tState;
        crate::gl!(gSprites[spriteId].data[gl_i0] = 0)
    };
    {
        let gl_v = sScrollIndicatorTemplates[arrowDir].animNum() as i16;
        let gl_i1 = tAnimNum;
        crate::gl!(gSprites[spriteId].data[gl_i1] = gl_v)
    };
    {
        let gl_v = sScrollIndicatorTemplates[arrowDir].bounceDir() as i16;
        let gl_i2 = tBounceDir;
        crate::gl!(gSprites[spriteId].data[gl_i2] = gl_v)
    };
    {
        let gl_i3 = tMultiplier;
        crate::gl!(
            gSprites[spriteId].data[gl_i3] = sScrollIndicatorTemplates[arrowDir].multiplier as i16
        )
    };
    {
        let gl_i4 = tFrequency;
        crate::gl!(
            gSprites[spriteId].data[gl_i4] = sScrollIndicatorTemplates[arrowDir].frequency as i16
        )
    };
    {
        let gl_i5 = tSinePos;
        crate::gl!(gSprites[spriteId].data[gl_i5] = 0)
    };
    spriteId
}
pub fn AddScrollIndicatorArrowPair(
    arrowInfo: &crate::global::Global<ScrollArrowsTemplate>,
    scrollOffset: crate::global::Link<u16>,
) -> u8 {
    let mut spriteSheet: CompressedSpriteSheet = zeroed();
    let mut spritePal: SpritePalette = zeroed();
    let mut data: &crate::global::Global<ScrollIndicatorPair> = crate::global::nothing();
    spriteSheet.data = crate::global::Rom::of(&*sScrollIndicator_Gfx).link().cast();
    spriteSheet.size = 0x100;
    spriteSheet.tag = crate::gl!(arrowInfo.tileTag);
    LoadCompressedSpriteSheet(crate::global::lend(&mut spriteSheet));
    if crate::gl!(arrowInfo.palTag) == TAG_NONE {
        LoadPalette(
            crate::global::Rom::of(&*sRedInterface_Pal).link().cast(),
            0x100 + crate::gl!(arrowInfo.palNum) as u16 * 16,
            32,
        );
    } else {
        spritePal.data = crate::global::Rom::of(&*sRedInterface_Pal).link().cast();
        spritePal.tag = crate::gl!(arrowInfo.palTag);
        LoadSpritePalette(crate::global::Loan::of(&mut spritePal));
    }
    let taskId: u8 = CreateTask(Some(Task_ScrollIndicatorArrowPair), 0);
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    crate::gl!(data.field_0 = 0);
    crate::gl!(data.scrollOffset = scrollOffset);
    crate::gl!(data.fullyUpThreshold = crate::gl!(arrowInfo.fullyUpThreshold));
    crate::gl!(data.fullyDownThreshold = crate::gl!(arrowInfo.fullyDownThreshold));
    crate::gl!(data.tileTag = crate::gl!(arrowInfo.tileTag));
    crate::gl!(data.palTag = crate::gl!(arrowInfo.palTag));
    crate::gl!(
        data.topSpriteId = AddScrollIndicatorArrowObject(
            crate::gl!(arrowInfo.firstArrowType),
            crate::gl!(arrowInfo.firstX),
            crate::gl!(arrowInfo.firstY),
            crate::gl!(arrowInfo.tileTag),
            crate::gl!(arrowInfo.palTag),
        )
    );
    crate::gl!(
        data.bottomSpriteId = AddScrollIndicatorArrowObject(
            crate::gl!(arrowInfo.secondArrowType),
            crate::gl!(arrowInfo.secondX),
            crate::gl!(arrowInfo.secondY),
            crate::gl!(arrowInfo.tileTag),
            crate::gl!(arrowInfo.palTag),
        )
    );
    if crate::gl!(arrowInfo.palTag) == TAG_NONE {
        crate::gl!(
            gSprites[crate::gl!(data.topSpriteId)]
                .oam
                .set_paletteNum(crate::gl!(arrowInfo.palNum) as u16)
        );
        crate::gl!(
            gSprites[crate::gl!(data.bottomSpriteId)]
                .oam
                .set_paletteNum(crate::gl!(arrowInfo.palNum) as u16)
        );
    }
    taskId
}
pub fn AddScrollIndicatorArrowPairParameterized(
    arrowType: u32,
    commonPos: i32,
    firstPos: i32,
    secondPos: i32,
    fullyDownThreshold: i32,
    tileTag: i32,
    palTag: i32,
    scrollOffset: crate::global::Link<u16>,
) -> u8 {
    if arrowType == SCROLL_ARROW_UP || arrowType == SCROLL_ARROW_DOWN {
        crate::gl!(gTempScrollArrowTemplate.firstArrowType = SCROLL_ARROW_UP as u8);
        crate::gl!(gTempScrollArrowTemplate.firstX = commonPos as u8);
        crate::gl!(gTempScrollArrowTemplate.firstY = firstPos as u8);
        crate::gl!(gTempScrollArrowTemplate.secondArrowType = SCROLL_ARROW_DOWN as u8);
        crate::gl!(gTempScrollArrowTemplate.secondX = commonPos as u8);
        crate::gl!(gTempScrollArrowTemplate.secondY = secondPos as u8);
    } else {
        crate::gl!(gTempScrollArrowTemplate.firstArrowType = SCROLL_ARROW_LEFT);
        crate::gl!(gTempScrollArrowTemplate.firstX = firstPos as u8);
        crate::gl!(gTempScrollArrowTemplate.firstY = commonPos as u8);
        crate::gl!(gTempScrollArrowTemplate.secondArrowType = SCROLL_ARROW_RIGHT);
        crate::gl!(gTempScrollArrowTemplate.secondX = secondPos as u8);
        crate::gl!(gTempScrollArrowTemplate.secondY = commonPos as u8);
    }
    crate::gl!(gTempScrollArrowTemplate.fullyUpThreshold = 0);
    crate::gl!(gTempScrollArrowTemplate.fullyDownThreshold = fullyDownThreshold as u16);
    crate::gl!(gTempScrollArrowTemplate.tileTag = tileTag as u16);
    crate::gl!(gTempScrollArrowTemplate.palTag = palTag as u16);
    crate::gl!(gTempScrollArrowTemplate.palNum = 0);
    AddScrollIndicatorArrowPair(crate::gl!(&gTempScrollArrowTemplate), scrollOffset)
}
pub(crate) fn Task_ScrollIndicatorArrowPair(taskId: u8) {
    let data: &crate::global::Global<ScrollIndicatorPair> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    let currItem: u16 = *crate::gl!(data.scrollOffset);
    if currItem == crate::gl!(data.fullyUpThreshold) && currItem != 0xFFFF {
        crate::gl!(gSprites[crate::gl!(data.topSpriteId)].set_invisible(TRUE as u16));
    } else {
        crate::gl!(gSprites[crate::gl!(data.topSpriteId)].set_invisible(FALSE as u16));
    }
    if currItem == crate::gl!(data.fullyDownThreshold) {
        crate::gl!(gSprites[crate::gl!(data.bottomSpriteId)].set_invisible(TRUE as u16));
    } else {
        crate::gl!(gSprites[crate::gl!(data.bottomSpriteId)].set_invisible(FALSE as u16));
    }
}
pub fn Task_ScrollIndicatorArrowPairOnMainMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollData: &crate::global::Global<ScrollIndicatorPair> = data.seen();
    if *data.at(15) != 0 {
        crate::gl!(gSprites[crate::gl!(scrollData.topSpriteId)].set_invisible(FALSE as u16));
        crate::gl!(gSprites[crate::gl!(scrollData.bottomSpriteId)].set_invisible(TRUE as u16));
    } else {
        crate::gl!(gSprites[crate::gl!(scrollData.topSpriteId)].set_invisible(TRUE as u16));
        crate::gl!(gSprites[crate::gl!(scrollData.bottomSpriteId)].set_invisible(FALSE as u16));
    }
}
pub fn RemoveScrollIndicatorArrowPair(taskId: u8) {
    let data: &crate::global::Global<ScrollIndicatorPair> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    if crate::gl!(data.tileTag) != TAG_NONE {
        FreeSpriteTilesByTag(crate::gl!(data.tileTag));
    }
    if crate::gl!(data.palTag) != TAG_NONE {
        FreeSpritePaletteByTag(crate::gl!(data.palTag));
    }
    DestroySprite({
        let gl_i6 = crate::gl!(data.topSpriteId);
        crate::gl!(&gSprites[gl_i6])
    });
    DestroySprite({
        let gl_i7 = crate::gl!(data.bottomSpriteId);
        crate::gl!(&gSprites[gl_i7])
    });
    DestroyTask(taskId);
}
fn ListMenuAddCursorObjectInternal(
    cursor: &crate::global::Global<CursorStruct>,
    cursorObjId: u32,
) -> u8 {
    match cursorObjId {
        1 => {
            return ListMenuAddRedArrowCursorObject(cursor);
        }
        _ => {
            return ListMenuAddRedOutlineCursorObject(cursor);
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ListMenuUpdateCursorObject(taskId: u8, x: u16, y: u16, cursorObjId: u32) {
    match cursorObjId {
        0 => {
            ListMenuUpdateRedOutlineCursorObject(taskId, x, y);
        }
        1 => {
            ListMenuUpdateRedArrowCursorObject(taskId, x, y);
        }
        _ => {}
    }
}
fn ListMenuRemoveCursorObject(taskId: u8, cursorObjId: u32) {
    match cursorObjId {
        0 => {
            ListMenuRemoveRedOutlineCursorObject(taskId);
        }
        1 => {
            ListMenuRemoveRedArrowCursorObject(taskId);
        }
        _ => {}
    }
}
pub(crate) fn Task_RedOutlineCursor(taskId: u8) {}
pub fn ListMenuGetRedOutlineCursorSpriteCount(rowWidth: u16, rowHeight: u16) -> u8 {
    let mut i: i32 = 0;
    let mut count: i32 = 4;
    if rowWidth > 16 {
        i = 8;
        while i < rowWidth as i32 - 8 {
            count += 2;
            i += 8;
        }
    }
    if rowHeight > 16 {
        i = 8;
        while i < rowHeight as i32 - 8 {
            count += 2;
            i += 8;
        }
    }
    count as u8
}
pub fn ListMenuSetUpRedOutlineCursorSpriteOamTable(
    rowWidth: u16,
    rowHeight: u16,
    subsprites: crate::global::Loan<'_, Subsprite>,
) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut id: i32 = 0;
    *subsprites.at(id) = *sSubsprite_RedOutline1;
    (*subsprites.at(id)).x = -120;
    (*subsprites.at(id)).y = -120;
    id += 1;
    *subsprites.at(id) = *sSubsprite_RedOutline2;
    (*subsprites.at(id)).x = rowWidth as i8 + -128;
    (*subsprites.at(id)).y = -120;
    id += 1;
    *subsprites.at(id) = *sSubsprite_RedOutline7;
    (*subsprites.at(id)).x = -120;
    (*subsprites.at(id)).y = rowHeight as i8 + -128;
    id += 1;
    *subsprites.at(id) = *sSubsprite_RedOutline8;
    (*subsprites.at(id)).x = rowWidth as i8 + -128;
    (*subsprites.at(id)).y = rowHeight as i8 + -128;
    id += 1;
    if rowWidth > 16 {
        i = 8;
        while i < rowWidth as i32 - 8 {
            *subsprites.at(id) = *sSubsprite_RedOutline3;
            (*subsprites.at(id)).x = i as i8 - 120;
            (*subsprites.at(id)).y = -120;
            id += 1;
            *subsprites.at(id) = *sSubsprite_RedOutline6;
            (*subsprites.at(id)).x = i as i8 - 120;
            (*subsprites.at(id)).y = rowHeight as i8 + -128;
            id += 1;
            i += 8;
        }
    }
    if rowHeight > 16 {
        j = 8;
        while j < rowHeight as i32 - 8 {
            *subsprites.at(id) = *sSubsprite_RedOutline4;
            (*subsprites.at(id)).x = -120;
            (*subsprites.at(id)).y = j as i8 - 120;
            id += 1;
            *subsprites.at(id) = *sSubsprite_RedOutline5;
            (*subsprites.at(id)).x = rowWidth as i8 + -128;
            (*subsprites.at(id)).y = j as i8 - 120;
            id += 1;
            j += 8;
        }
    }
}
fn ListMenuAddRedOutlineCursorObject(cursor: &crate::global::Global<CursorStruct>) -> u8 {
    let mut spriteSheet: CompressedSpriteSheet = zeroed();
    let mut spritePal: SpritePalette = zeroed();
    let mut data: &crate::global::Global<RedOutlineCursor> = crate::global::nothing();
    spriteSheet.data = crate::global::Rom::of(&*sOutlineCursor_Gfx).link().cast();
    spriteSheet.size = 0x100;
    spriteSheet.tag = crate::gl!(cursor.tileTag);
    LoadCompressedSpriteSheet(crate::global::lend(&mut spriteSheet));
    if crate::gl!(cursor.palTag) == TAG_NONE {
        LoadPalette(
            crate::global::Rom::of(&*sRedInterface_Pal).link().cast(),
            0x100 + crate::gl!(cursor.palNum) as u16 * 16,
            32,
        );
    } else {
        spritePal.data = crate::global::Rom::of(&*sRedInterface_Pal).link().cast();
        spritePal.tag = crate::gl!(cursor.palTag);
        LoadSpritePalette(crate::global::Loan::of(&mut spritePal));
    }
    let taskId: u8 = CreateTask(Some(Task_RedOutlineCursor), 0);
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    crate::gl!(data.tileTag = crate::gl!(cursor.tileTag));
    crate::gl!(data.palTag = crate::gl!(cursor.palTag));
    crate::gl!(
        data.subspriteTable.subspriteCount = ListMenuGetRedOutlineCursorSpriteCount(
            crate::gl!(cursor.rowWidth),
            crate::gl!(cursor.rowHeight)
        )
    );
    crate::gl!(
        data.subspriteTable.subsprites = {
            crate::gl!(
                data.subspritesPtr =
                    Alloc(crate::gl!(data.subspriteTable.subspriteCount) as u32 * 4).cast()
            );
            crate::gl!(data.subspritesPtr).rom()
        }
    );
    ListMenuSetUpRedOutlineCursorSpriteOamTable(
        crate::gl!(cursor.rowWidth),
        crate::gl!(cursor.rowHeight),
        crate::gl!(data.subspritesPtr),
    );
    let mut spriteTemplate: SpriteTemplate =
        *crate::global::Rom::of(&crate::sprite::gDummySpriteTemplate)
            .link()
            .cast::<SpriteTemplate>();
    spriteTemplate.tileTag = crate::gl!(cursor.tileTag);
    spriteTemplate.paletteTag = crate::gl!(cursor.palTag);
    crate::gl!(
        data.spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const spriteTemplate)
            },
            crate::gl!(cursor.left) as i16 + 120,
            crate::gl!(cursor.top) as i16 + 120,
            0,
        )
    );
    SetSubspriteTables(
        {
            let gl_i8 = crate::gl!(data.spriteId);
            crate::gl!(&gSprites[gl_i8])
        },
        crate::global::Loan::to(crate::gl!(&data.subspriteTable)),
    );
    crate::gl!(gSprites[crate::gl!(data.spriteId)].oam.set_priority(0));
    {
        let gl_i9 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i9].subpriority = 0)
    };
    crate::gl!(gSprites[crate::gl!(data.spriteId)].set_subspriteTableNum(0));
    if crate::gl!(cursor.palTag) == TAG_NONE {
        crate::gl!(
            gSprites[crate::gl!(data.spriteId)]
                .oam
                .set_paletteNum(crate::gl!(cursor.palNum) as u16)
        );
    }
    taskId
}
fn ListMenuUpdateRedOutlineCursorObject(taskId: u8, x: u16, y: u16) {
    let data: &crate::global::Global<RedOutlineCursor> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    {
        let gl_i10 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i10].x = x as i16 + 120)
    };
    {
        let gl_i11 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i11].y = y as i16 + 120)
    };
}
fn ListMenuRemoveRedOutlineCursorObject(taskId: u8) {
    let data: &crate::global::Global<RedOutlineCursor> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    Free(crate::gl!(data.subspritesPtr).cast());
    if crate::gl!(data.tileTag) != TAG_NONE {
        FreeSpriteTilesByTag(crate::gl!(data.tileTag));
    }
    if crate::gl!(data.palTag) != TAG_NONE {
        FreeSpritePaletteByTag(crate::gl!(data.palTag));
    }
    DestroySprite({
        let gl_i12 = crate::gl!(data.spriteId);
        crate::gl!(&gSprites[gl_i12])
    });
    DestroyTask(taskId);
}
pub(crate) fn SpriteCallback_RedArrowCursor(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[0]) as u8]
            / 64
    );
    crate::gl!(sprite.data[0] += 8);
}
pub(crate) fn Task_RedArrowCursor(taskId: u8) {}
fn ListMenuAddRedArrowCursorObject(cursor: &crate::global::Global<CursorStruct>) -> u8 {
    let mut spriteSheet: CompressedSpriteSheet = zeroed();
    let mut spritePal: SpritePalette = zeroed();
    let mut data: &crate::global::Global<RedArrowCursor> = crate::global::nothing();
    spriteSheet.data = crate::global::Rom::of(&*sArrowCursor_Gfx).link().cast();
    spriteSheet.size = 0x80;
    spriteSheet.tag = crate::gl!(cursor.tileTag);
    LoadCompressedSpriteSheet(crate::global::lend(&mut spriteSheet));
    if crate::gl!(cursor.palTag) == TAG_NONE {
        LoadPalette(
            crate::global::Rom::of(&*sRedInterface_Pal).link().cast(),
            0x100 + crate::gl!(cursor.palNum) as u16 * 16,
            32,
        );
    } else {
        spritePal.data = crate::global::Rom::of(&*sRedInterface_Pal).link().cast();
        spritePal.tag = crate::gl!(cursor.palTag);
        LoadSpritePalette(crate::global::Loan::of(&mut spritePal));
    }
    let taskId: u8 = CreateTask(Some(Task_RedArrowCursor), 0);
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    crate::gl!(data.tileTag = crate::gl!(cursor.tileTag));
    crate::gl!(data.palTag = crate::gl!(cursor.palTag));
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplate_RedArrowCursor;
    spriteTemplate.tileTag = crate::gl!(cursor.tileTag);
    spriteTemplate.paletteTag = crate::gl!(cursor.palTag);
    crate::gl!(
        data.spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const spriteTemplate)
            },
            crate::gl!(cursor.left) as i16,
            crate::gl!(cursor.top) as i16,
            0,
        )
    );
    {
        let gl_i13 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i13].x2 = 8)
    };
    {
        let gl_i14 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i14].y2 = 8)
    };
    if crate::gl!(cursor.palTag) == TAG_NONE {
        crate::gl!(
            gSprites[crate::gl!(data.spriteId)]
                .oam
                .set_paletteNum(crate::gl!(cursor.palNum) as u16)
        );
    }
    taskId
}
fn ListMenuUpdateRedArrowCursorObject(taskId: u8, x: u16, y: u16) {
    let data: &crate::global::Global<RedArrowCursor> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    {
        let gl_i15 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i15].x = x as i16)
    };
    {
        let gl_i16 = crate::gl!(data.spriteId);
        crate::gl!(gSprites[gl_i16].y = y as i16)
    };
}
fn ListMenuRemoveRedArrowCursorObject(taskId: u8) {
    let data: &crate::global::Global<RedArrowCursor> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    if crate::gl!(data.tileTag) != TAG_NONE {
        FreeSpriteTilesByTag(crate::gl!(data.tileTag));
    }
    if crate::gl!(data.palTag) != TAG_NONE {
        FreeSpritePaletteByTag(crate::gl!(data.palTag));
    }
    DestroySprite({
        let gl_i17 = crate::gl!(data.spriteId);
        crate::gl!(&gSprites[gl_i17])
    });
    DestroyTask(taskId);
}
