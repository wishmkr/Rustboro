//! Translated from `src/pokenav_conditions_gfx.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_labels
)]

use crate::bg::CopyToBgTilemapBufferRect;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, HideBg, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::menu::{BgDmaFill, DecompressAndCopyTileDataToVram, FreeTempTileDataBuffersIfPossible};
use crate::menu_specialized::{
    ConditionGraph_Draw, ConditionGraph_InitResetScanline, ConditionGraph_InitWindow,
    ConditionGraph_ResetScanline, ConditionGraph_SetNewPositions, ConditionGraph_TryUpdate,
    ConditionMenu_UpdateMonEnter, ConditionMenu_UpdateMonExit, CreateConditionSparkleSprites,
    DestroyConditionSparkleSprites, FreeConditionSparkles, LoadConditionMonPicTemplate,
    LoadConditionSelectionIcons, LoadConditionSparkle, MoveConditionMonOffscreen,
    ResetConditionSparkleSprites,
};
use crate::mon_markings::{
    BufferMonMarkingsMenuTiles, CreateMonMarkingAllCombosSprite, FreeMonMarkingsMenu,
    InitMonMarkingsMenu, OpenMonMarkingsMenu,
};
use crate::palette::{LoadPalette, TransferPlttBuffer};
use crate::pokenav::CreateLoopedTask;
use crate::pokenav::{
    AllocSubstruct, FreePokenavSubstruct, IsLoopedTaskActive, SetPokenavVBlankCallback,
    SetVBlankCallback_,
};
use crate::pokenav_conditions::{
    GetConditionGraphCurrentListIndex, GetConditionGraphPtr, GetConditionMonDataBuffer,
    GetConditionMonLocationText, GetConditionMonNameText, GetConditionMonPal,
    GetConditionMonPicGfx, GetMonListCount, GetNumConditionMonSparkles, IsConditionMenuSearchMode,
    LoadConditionGraphMenuGfx, LoadNextConditionMenuMonData, TryGetMonMarkId,
};
use crate::pokenav_main_menu::{
    AreLeftHeaderSpritesMoving, CopyPaletteIntoBufferUnfaded, InitBgTemplates, IsPaletteFadeActive,
    LoadLeftHeaderGfxForIndex, MainMenuLoopedTaskIsBusy, Pokenav_AllocAndLoadPalettes,
    PokenavFadeScreen, PokenavFillPalette, PrintHelpBarText, SetLeftHeaderSpritesInvisibility,
    ShowLeftHeaderGfx, SlideMenuHeaderDown, WaitForHelpBar,
};
use crate::scanline_effect::ScanlineEffect_InitHBlankDmaTransfer;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    FreeSpritePaletteByTag, FreeSpriteTilesByTag, IndexOfSpritePaletteTag, LoadOam,
    ProcessSpriteCopyRequests,
};
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy};
use crate::text::DeactivateAllTextPrinters;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
// Data tables (translate with cdata.py): gConditionGraphData_Pal gConditionText_Pal sConditionGraphData_Gfx sConditionGraphData_Tilemap sMonMarkings_Pal sMenuBgTemplates sMonNameGenderWindowTemplate sListIndexWindowTemplate sUnusedWindowTemplate1 sUnusedWindowTemplate2 sLoopedTaskFuncs

/// `struct Pokenav_ConditionMenuGfx`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_ConditionMenuGfx {
    pub loopedTaskId: u32,
    pub tilemapBuffers: CArray<CArray<u8, 2048>, 3>,
    pub filler: CArray<u8, 2>,
    pub partyPokeballSpriteIds: CArray<u8, 7>,
    pub callback: Option<fn() -> u32>,
    pub monTransitionX: i16,
    pub monPicSpriteId: u8,
    pub monPalIndex: u16,
    pub monGfxTileStart: u16,
    pub monGfxPtr: crate::global::Link<u8>,
    pub nameGenderWindowId: u8,
    pub listIndexWindowId: u8,
    pub unusedWindowId1: u8,
    pub unusedWindowId2: u8,
    pub marksMenu: MonMarkingsMenu,
    pub monMarksSprite: crate::global::Link<Sprite>,
    pub conditionSparkleSprites: CArray<crate::global::Link<Sprite>, 10>,
    pub windowModeState: u8,
    pub filler2: CArray<u8, 4003>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_ConditionMenuGfx {}

unsafe impl Sync for Pokenav_ConditionMenuGfx {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Pokenav_ConditionMenuGfx>() == 14508);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, loopedTaskId) == 0);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, tilemapBuffers) == 4);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, filler) == 6148);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, partyPokeballSpriteIds) == 6150);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, callback) == 6160);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, monTransitionX) == 6164);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, monPicSpriteId) == 6166);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, monPalIndex) == 6168);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, monGfxTileStart) == 6170);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, monGfxPtr) == 6172);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, nameGenderWindowId) == 6176);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, listIndexWindowId) == 6177);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, unusedWindowId1) == 6178);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, unusedWindowId2) == 6179);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, marksMenu) == 6180);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, monMarksSprite) == 10460);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, conditionSparkleSprites) == 10464);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, windowModeState) == 10504);
    assert!(offset_of!(Pokenav_ConditionMenuGfx, filler2) == 10505);
};

static gConditionGraphData_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::gConditionGraphData_Pal).cast());
static gConditionText_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::gConditionText_Pal).cast());
static sConditionGraphData_Gfx: Table<CArray<u32, 5>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sConditionGraphData_Gfx).cast());
static sConditionGraphData_Tilemap: Table<CArray<u32, 63>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sConditionGraphData_Tilemap).cast());
static sListIndexWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sListIndexWindowTemplate).cast());
static sLoopedTaskFuncs: Table<CArray<Option<fn(i32) -> u32>, 7>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sLoopedTaskFuncs).cast());
static sMenuBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sMenuBgTemplates).cast());
static sMonMarkings_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sMonMarkings_Pal).cast());
static sMonNameGenderWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sMonNameGenderWindowTemplate).cast());
static sUnusedWindowTemplate1: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sUnusedWindowTemplate1).cast());
static sUnusedWindowTemplate2: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_conditions_gfx::sUnusedWindowTemplate2).cast());

pub(crate) static sInitialLoadId: crate::global::Global<u8> = crate::global::Global::new(0);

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
/// `GetConditionGraphMenuCurrentLoadIndex` with this module's view of its types.
#[inline]
fn GetConditionGraphMenuCurrentLoadIndex() -> i8 {
    crate::pokenav_conditions::GetConditionGraphMenuCurrentLoadIndex() as i8
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub fn OpenConditionGraphMenu() -> u32 {
    let mut menu: crate::global::Loan<'_, Pokenav_ConditionMenuGfx> =
        AllocSubstruct(POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX, 14508).cast();
    if menu.is_null() {
        return FALSE as u32;
    }
    (*menu).monPicSpriteId = SPRITE_NONE;
    (*menu).loopedTaskId = CreateLoopedTask(Some(LoopedTask_OpenConditionGraphMenu), 1);
    (*menu).callback = Some(GetConditionGraphMenuLoopedTaskActive);
    (*menu).windowModeState = 0;
    TRUE as u32
}
pub fn CreateConditionGraphMenuLoopedTask(id: i32) {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    crate::gl!(menu.loopedTaskId = CreateLoopedTask(sLoopedTaskFuncs[id], 1));
    crate::gl!(menu.callback = Some(GetConditionGraphMenuLoopedTaskActive));
}
pub fn IsConditionGraphMenuLoopedTaskActive() -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    crate::gl!(menu.callback).unwrap_or_else(|| crate::c::missing())()
}
pub(crate) fn GetConditionGraphMenuLoopedTaskActive() -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    IsLoopedTaskActive(crate::gl!(menu.loopedTaskId))
}
pub(crate) fn LoopedTask_OpenConditionGraphMenu(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    match state {
        0 => {
            if LoadConditionGraphMenuGfx() != TRUE as u32 {
                return LT_PAUSE;
            }
            return LT_INC_AND_PAUSE;
        }
        1 => {
            InitBgTemplates(crate::global::Link::first(&sMenuBgTemplates), 3);
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            SetGpuReg(REG_OFFSET_DISPCNT, 31040);
            SetGpuReg(REG_OFFSET_BLDCNT, 2116);
            SetGpuReg(REG_OFFSET_BLDALPHA, 1035);
            DecompressAndCopyTileDataToVram(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokenavCondition_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            return LT_INC_AND_PAUSE;
        }
        2 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            DecompressAndCopyTileDataToVram(
                2,
                crate::global::Rom::of(&*sConditionGraphData_Gfx)
                    .link()
                    .cast(),
                0,
                0,
                0,
            );
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            LZ77UnCompVram(
                crate::global::Link::table(&crate::data::graphics::gPokenavCondition_Tilemap),
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[0][0])).cast(),
            );
            SetBgTilemapBuffer(
                3,
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[0][0])).cast(),
            );
            if IsConditionMenuSearchMode() == TRUE as u32 {
                CopyToBgTilemapBufferRect(
                    3,
                    {
                        crate::global::Rom::<u16>::table(
                            &crate::data::graphics::gPokenavOptions_Tilemap,
                        )
                        .cast()
                    },
                    0,
                    5,
                    9,
                    4,
                );
            }
            CopyBgTilemapBufferToVram(3);
            CopyPaletteIntoBufferUnfaded(
                crate::global::Link::table(&crate::data::graphics::gPokenavCondition_Pal),
                16,
                32,
            );
            CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&gConditionText_Pal), 240, 32);
            crate::gl!(menu.monTransitionX = -80);
            return LT_INC_AND_PAUSE;
        }
        4 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            LZ77UnCompVram(
                crate::global::Link::first(&sConditionGraphData_Tilemap),
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[2][0])).cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[2][0])).cast(),
            );
            CopyBgTilemapBufferToVram(2);
            CopyPaletteIntoBufferUnfaded(
                crate::global::Link::first(&gConditionGraphData_Pal),
                48,
                32,
            );
            ConditionGraph_InitWindow(2);
            return LT_INC_AND_PAUSE;
        }
        5 => {
            BgDmaFill(1, 0, 0, 1);
            BgDmaFill(1, 17, 1, 1);
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[1][0])).cast(),
                        0x5000200,
                    );
                }
            }
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[1][0])).cast(),
            );
            return LT_INC_AND_PAUSE;
        }
        6 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return LT_PAUSE;
            }
            crate::gl!(menu.nameGenderWindowId = AddWindow(&*sMonNameGenderWindowTemplate) as u8);
            if IsConditionMenuSearchMode() == TRUE as u32 {
                crate::gl!(menu.listIndexWindowId = AddWindow(&*sListIndexWindowTemplate) as u8);
                crate::gl!(menu.unusedWindowId1 = AddWindow(&*sUnusedWindowTemplate1) as u8);
                crate::gl!(menu.unusedWindowId2 = AddWindow(&*sUnusedWindowTemplate2) as u8);
            }
            DeactivateAllTextPrinters();
            return LT_INC_AND_PAUSE;
        }
        7 => {
            CreateConditionMonPic(0);
            return LT_INC_AND_PAUSE;
        }
        8 => {
            CreateMonMarkingsOrPokeballIndicators();
            return LT_INC_AND_PAUSE;
        }
        9 => {
            if IsConditionMenuSearchMode() == TRUE as u32 {
                CopyUnusedConditionWindowsToVram();
            }
            return LT_INC_AND_PAUSE;
        }
        10 => {
            UpdateConditionGraphMenuWindows(
                0,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                TRUE,
            );
            return LT_INC_AND_PAUSE;
        }
        11 => {
            UpdateConditionGraphMenuWindows(1, GetConditionGraphMenuCurrentLoadIndex() as u16, 1);
            return LT_INC_AND_PAUSE;
        }
        12 => {
            UpdateConditionGraphMenuWindows(
                2,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                TRUE,
            );
            return LT_INC_AND_PAUSE;
        }
        13 => {
            if UpdateConditionGraphMenuWindows(
                3,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                TRUE,
            ) != TRUE as u32
            {
                return LT_PAUSE;
            }
            PutWindowTilemap(crate::gl!(menu.nameGenderWindowId));
            if IsConditionMenuSearchMode() == TRUE as u32 {
                PutWindowTilemap(crate::gl!(menu.listIndexWindowId));
                PutWindowTilemap(crate::gl!(menu.unusedWindowId1));
                PutWindowTilemap(crate::gl!(menu.unusedWindowId2));
            }
            return LT_INC_AND_PAUSE;
        }
        14 => {
            ShowBg(1);
            HideBg(2);
            ShowBg(3);
            if IsConditionMenuSearchMode() == TRUE as u32 {
                PrintHelpBarText(HELPBAR_CONDITION_MON_STATUS);
            }
            return LT_INC_AND_PAUSE;
        }
        15 => {
            PokenavFadeScreen(POKENAV_FADE_FROM_BLACK);
            if IsConditionMenuSearchMode() == 0 {
                LoadLeftHeaderGfxForIndex(POKENAV_GFX_PARTY_MENU);
                ShowLeftHeaderGfx(POKENAV_GFX_CONDITION_MENU, TRUE as u32, FALSE as u32);
                ShowLeftHeaderGfx(POKENAV_GFX_PARTY_MENU, TRUE as u32, FALSE as u32);
            }
            return LT_INC_AND_PAUSE;
        }
        16 => {
            if IsPaletteFadeActive() != 0 {
                return LT_PAUSE;
            }
            if IsConditionMenuSearchMode() == 0 && AreLeftHeaderSpritesMoving() != 0 {
                return LT_PAUSE;
            }
            SetVBlankCallback_(Some(VBlankCB_PokenavConditionGraph));
            return LT_INC_AND_PAUSE;
        }
        17 => {
            DoConditionGraphEnterTransition();
            ConditionGraph_InitResetScanline(GetConditionGraphPtr().r());
            return LT_INC_AND_PAUSE;
        }
        18 => {
            if ConditionGraph_ResetScanline(GetConditionGraphPtr().r()) != 0 {
                return LT_PAUSE;
            }
            return LT_INC_AND_PAUSE;
        }
        19 => {
            ToggleGraphData(TRUE);
            return LT_INC_AND_PAUSE;
        }
        20 => {
            if ConditionMenu_UpdateMonEnter(
                GetConditionGraphPtr().r(),
                crate::global::Loan::to(crate::gl!(&menu.monTransitionX)),
            ) == 0
            {
                ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                    &menu.conditionSparkleSprites[0]
                )));
                if IsConditionMenuSearchMode() == TRUE as u32
                    || GetConditionGraphCurrentListIndex() != GetMonListCount()
                {
                    CreateConditionSparkleSprites(
                        crate::global::Loan::to(crate::gl!(&menu.conditionSparkleSprites[0])),
                        crate::gl!(menu.monPicSpriteId),
                        GetNumConditionMonSparkles(),
                    );
                }
                return LT_FINISH;
            }
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ExitConditionGraphMenu(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    match state {
        0 => {
            DoConditionGraphExitTransition();
            DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &menu.conditionSparkleSprites[0]
            )));
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            if ConditionMenu_UpdateMonExit(
                GetConditionGraphPtr().r(),
                crate::global::Loan::to(crate::gl!(&menu.monTransitionX)),
            ) != 0
            {
                return 2;
            }
            ToggleGraphData(FALSE);
            return LT_INC_AND_CONTINUE;
        }
        2 => {
            PokenavFadeScreen(POKENAV_FADE_TO_BLACK);
            if IsConditionMenuSearchMode() == 0 {
                SlideMenuHeaderDown();
            }
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if IsPaletteFadeActive() != 0 || MainMenuLoopedTaskIsBusy() != 0 {
                return LT_PAUSE;
            }
            FreeConditionSparkles(crate::global::Loan::to(crate::gl!(
                &menu.conditionSparkleSprites[0]
            )));
            HideBg(1);
            HideBg(2);
            HideBg(3);
            return LT_INC_AND_CONTINUE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_TransitionMons(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    let mut graph: &crate::global::Global<ConditionGraph> = GetConditionGraphPtr().r();
    match state {
        0 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_MON_INFO);
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_GRAPH);
            return LT_INC_AND_CONTINUE;
        }
        2 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_MON_PIC);
            DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &menu.conditionSparkleSprites[0]
            )));
            return LT_INC_AND_CONTINUE;
        }
        3 => {
            ConditionGraph_TryUpdate(graph);
            return LT_INC_AND_CONTINUE;
        }
        4 => {
            if MoveConditionMonOffscreen(crate::global::Loan::to(crate::gl!(&menu.monTransitionX)))
                == 0
            {
                CreateConditionMonPic(GetConditionGraphMenuCurrentLoadIndex() as u8);
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        5 => {
            UpdateConditionGraphMenuWindows(0, GetConditionGraphMenuCurrentLoadIndex() as u16, 0);
            return LT_INC_AND_CONTINUE;
        }
        6 => {
            UpdateConditionGraphMenuWindows(
                1,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            );
            return LT_INC_AND_CONTINUE;
        }
        7 => {
            UpdateConditionGraphMenuWindows(
                2,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            );
            return LT_INC_AND_CONTINUE;
        }
        8 => {
            if UpdateConditionGraphMenuWindows(
                3,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            ) == TRUE as u32
            {
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        9 => {
            graph = GetConditionGraphPtr().r();
            if ConditionMenu_UpdateMonEnter(
                graph,
                crate::global::Loan::to(crate::gl!(&menu.monTransitionX)),
            ) == 0
            {
                ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                    &menu.conditionSparkleSprites[0]
                )));
                if IsConditionMenuSearchMode() != TRUE as u32
                    && GetConditionGraphCurrentListIndex() == GetMonListCount()
                {
                    return LT_INC_AND_CONTINUE;
                }
                CreateConditionSparkleSprites(
                    crate::global::Loan::to(crate::gl!(&menu.conditionSparkleSprites[0])),
                    crate::gl!(menu.monPicSpriteId),
                    GetNumConditionMonSparkles(),
                );
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_MoveCursorNoTransition(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    match state {
        0 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_MON_INFO);
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_GRAPH);
            return LT_INC_AND_CONTINUE;
        }
        2 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_MON_PIC);
            return LT_INC_AND_CONTINUE;
        }
        3 => {
            CreateConditionMonPic(GetConditionGraphMenuCurrentLoadIndex() as u8);
            return LT_INC_AND_CONTINUE;
        }
        4 => {
            UpdateConditionGraphMenuWindows(0, GetConditionGraphMenuCurrentLoadIndex() as u16, 0);
            return LT_INC_AND_CONTINUE;
        }
        5 => {
            UpdateConditionGraphMenuWindows(
                1,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            );
            return LT_INC_AND_CONTINUE;
        }
        6 => {
            UpdateConditionGraphMenuWindows(
                2,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            );
            return LT_INC_AND_CONTINUE;
        }
        7 => {
            if UpdateConditionGraphMenuWindows(
                3,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            ) == TRUE as u32
            {
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        8 => {
            if ConditionMenu_UpdateMonEnter(
                GetConditionGraphPtr().r(),
                crate::global::Loan::to(crate::gl!(&menu.monTransitionX)),
            ) == 0
            {
                ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                    &menu.conditionSparkleSprites[0]
                )));
                CreateConditionSparkleSprites(
                    crate::global::Loan::to(crate::gl!(&menu.conditionSparkleSprites[0])),
                    crate::gl!(menu.monPicSpriteId),
                    GetNumConditionMonSparkles(),
                );
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_SlideMonOut(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    match state {
        0 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_MON_INFO);
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_GRAPH);
            return LT_INC_AND_CONTINUE;
        }
        2 => {
            LoadNextConditionMenuMonData(CONDITION_LOAD_MON_PIC);
            DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &menu.conditionSparkleSprites[0]
            )));
            return LT_INC_AND_CONTINUE;
        }
        3 => {
            if ConditionMenu_UpdateMonExit(
                GetConditionGraphPtr().r(),
                crate::global::Loan::to(crate::gl!(&menu.monTransitionX)),
            ) == 0
            {
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        4 => {
            UpdateConditionGraphMenuWindows(0, GetConditionGraphMenuCurrentLoadIndex() as u16, 0);
            return LT_INC_AND_CONTINUE;
        }
        5 => {
            UpdateConditionGraphMenuWindows(
                1,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            );
            return LT_INC_AND_CONTINUE;
        }
        6 => {
            UpdateConditionGraphMenuWindows(
                2,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            );
            return LT_INC_AND_CONTINUE;
        }
        7 => {
            if UpdateConditionGraphMenuWindows(
                3,
                GetConditionGraphMenuCurrentLoadIndex() as u16,
                FALSE,
            ) == TRUE as u32
            {
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_OpenMonMarkingsWindow(state: i32) -> u32 {
    match state {
        0 => {
            OpenMonMarkingsMenu(TryGetMonMarkId(), 176, 32);
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            PrintHelpBarText(HELPBAR_CONDITION_MARKINGS);
            return LT_INC_AND_CONTINUE;
        }
        2 => {
            if WaitForHelpBar() == TRUE as u32 {
                return LT_PAUSE;
            }
            return LT_INC_AND_CONTINUE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_CloseMonMarkingsWindow(state: i32) -> u32 {
    match state {
        0 => {
            FreeMonMarkingsMenu();
            return LT_INC_AND_CONTINUE;
        }
        1 => {
            PrintHelpBarText(HELPBAR_CONDITION_MON_STATUS);
            return LT_INC_AND_CONTINUE;
        }
        2 => {
            if WaitForHelpBar() == TRUE as u32 {
                return LT_PAUSE;
            }
            return LT_INC_AND_CONTINUE;
        }
        _ => {}
    }
    LT_FINISH
}
fn UnusedPrintNumberString<'a>(
    dst: crate::global::Loan<'a, u8>,
    num: u16,
) -> crate::global::Loan<'a, u8> {
    let mut txtPtr: crate::global::Loan<'_, u8> =
        ConvertIntToDecimalStringN(dst, num as i32, STR_CONV_MODE_RIGHT_ALIGN, 4);
    txtPtr = StringCopy(
        txtPtr,
        crate::global::Rom::table(&crate::data::strings::gText_Number2),
    );
    txtPtr
}
fn UpdateConditionGraphMenuWindows(mode: u8, bufferIndex: u16, winMode: u8) -> u32 {
    let mut text: CArray<u8, 32> = zeroed();
    let mut str: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    match mode {
        0 => {
            FillWindowPixelBuffer(crate::gl!(menu.nameGenderWindowId), 0);
            if IsConditionMenuSearchMode() == TRUE as u32 {
                FillWindowPixelBuffer(crate::gl!(menu.listIndexWindowId), 0);
            }
        }
        1 => {
            if GetConditionGraphCurrentListIndex() as i32 != GetMonListCount() as i32 - 1
                || IsConditionMenuSearchMode() == 1
            {
                str = GetConditionMonNameText(bufferIndex as u8);
                AddTextPrinterParameterized(
                    crate::gl!(menu.nameGenderWindowId),
                    FONT_NORMAL,
                    str,
                    0,
                    1,
                    0,
                    None,
                );
            }
        }
        2 => {
            if IsConditionMenuSearchMode() == TRUE as u32 {
                str = GetConditionMonLocationText(bufferIndex as u8);
                AddTextPrinterParameterized(
                    crate::gl!(menu.nameGenderWindowId),
                    FONT_NORMAL,
                    str,
                    0,
                    17,
                    0,
                    None,
                );
                text[0] = EXT_CTRL_CODE_BEGIN;
                text[1] = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
                text[2] = TEXT_COLOR_BLUE;
                text[3] = TEXT_COLOR_TRANSPARENT;
                text[4] = TEXT_COLOR_LIGHT_BLUE;
                StringCopy(
                    crate::global::Loan::items(&mut text).at(5),
                    crate::global::Rom::table(&crate::data::strings::gText_Number2),
                );
                AddTextPrinterParameterized(
                    crate::gl!(menu.listIndexWindowId),
                    FONT_NORMAL,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(text.as_mut_ptr())
                    },
                    4,
                    1,
                    0,
                    None,
                );
                ConvertIntToDecimalStringN(
                    unsafe {
                        /* SAFETY: a local, which `ConvertIntToDecimalStringN` doesn't keep. */
                        crate::global::Link::new(&raw mut text[5])
                    },
                    GetConditionMonDataBuffer() as i32,
                    STR_CONV_MODE_RIGHT_ALIGN,
                    4,
                );
                AddTextPrinterParameterized(
                    crate::gl!(menu.listIndexWindowId),
                    FONT_NORMAL,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(text.as_mut_ptr())
                    },
                    28,
                    1,
                    0,
                    None,
                );
            }
        }
        3 => 'l2: {
            let sw1: u8 = crate::gl!(menu.windowModeState);
            let fall = false;
            if sw1 == 0 {
                if winMode != 0 {
                    CopyWindowToVram(crate::gl!(menu.nameGenderWindowId), COPYWIN_FULL);
                } else {
                    CopyWindowToVram(crate::gl!(menu.nameGenderWindowId), COPYWIN_GFX);
                }
                if IsConditionMenuSearchMode() == TRUE as u32 {
                    crate::gl!(menu.windowModeState += 1);
                    return FALSE as u32;
                } else {
                    crate::gl!(menu.windowModeState = 0);
                    return TRUE as u32;
                }
            }
            if fall || sw1 == 1 {
                if winMode != 0 {
                    CopyWindowToVram(crate::gl!(menu.listIndexWindowId), COPYWIN_FULL);
                } else {
                    CopyWindowToVram(crate::gl!(menu.listIndexWindowId), COPYWIN_GFX);
                }
                crate::gl!(menu.windowModeState = 0);
                return TRUE as u32;
            }
        }
        _ => {}
    }
    FALSE as u32
}
fn CopyUnusedConditionWindowsToVram() {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    CopyWindowToVram(crate::gl!(menu.unusedWindowId1), COPYWIN_FULL);
    CopyWindowToVram(crate::gl!(menu.unusedWindowId2), COPYWIN_FULL);
}
pub(crate) fn SpriteCB_PartyPokeball(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) as i32 == GetConditionGraphCurrentListIndex() as i32 {
        StartSpriteAnim(sprite, CONDITION_ICON_SELECTED);
    } else {
        StartSpriteAnim(sprite, CONDITION_ICON_UNSELECTED);
    }
}
pub fn HighlightCurrentPartyIndexPokeball(sprite: &crate::global::Global<Sprite>) {
    if GetConditionGraphCurrentListIndex() as i32 == GetMonListCount() as i32 - 1 {
        crate::gl!(
            sprite
                .oam
                .set_paletteNum(IndexOfSpritePaletteTag(TAG_CONDITION_BALL) as u16)
        );
    } else {
        crate::gl!(
            sprite
                .oam
                .set_paletteNum(IndexOfSpritePaletteTag(TAG_CONDITION_CANCEL) as u16)
        );
    }
}
pub fn MonMarkingsCallback(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, TryGetMonMarkId());
}
fn CreateMonMarkingsOrPokeballIndicators() {
    let mut sprSheets: CArray<SpriteSheet, 4> = zeroed();
    let mut sprTemplate: SpriteTemplate = zeroed();
    let mut sprPals: CArray<SpritePalette, 3> = zeroed();
    let mut sprSheet: SpriteSheet = zeroed();
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    let mut i: u16 = 0;
    let mut spriteId: u16 = 0;
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    LoadConditionSelectionIcons(
        crate::global::Loan::items(&mut sprSheets),
        crate::global::lend(&mut sprTemplate),
        crate::global::Loan::items(&mut sprPals),
    );
    if IsConditionMenuSearchMode() == TRUE as u32 {
        crate::gl!(menu.marksMenu.baseTileTag = TAG_CONDITION_MARKINGS_MENU);
        crate::gl!(menu.marksMenu.basePaletteTag = TAG_CONDITION_MARKINGS_MENU);
        InitMonMarkingsMenu(crate::gl!(&menu.marksMenu));
        BufferMonMarkingsMenuTiles();
        sprite = (CreateMonMarkingAllCombosSprite(
            TAG_CONDITION_MON_MARKINGS,
            TAG_CONDITION_MON_MARKINGS,
            crate::global::Link::first(&sMonMarkings_Pal),
        ))
        .r();
        crate::gl!(sprite.oam.set_priority(3));
        crate::gl!(sprite.x = 192);
        crate::gl!(sprite.y = 32);
        crate::gl!(sprite.callback = Some(MonMarkingsCallback));
        crate::gl!(menu.monMarksSprite = crate::global::Loan::to(sprite));
        PokenavFillPalette(
            IndexOfSpritePaletteTag(TAG_CONDITION_MON_MARKINGS) as u32,
            0,
        );
    } else {
        LoadSpriteSheets(crate::global::Loan::items(&mut sprSheets));
        Pokenav_AllocAndLoadPalettes({
            /* SAFETY: a local, which `Pokenav_AllocAndLoadPalettes` doesn't keep. */
            crate::global::cell(sprPals.as_mut_ptr())
        });
        i = 0;
        while (i as i32) < GetMonListCount() as i32 - 1 {
            spriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const sprTemplate)
                },
                226,
                i as i16 * 20 + 8,
                0,
            ) as u16;
            if spriteId != MAX_SPRITES as u16 {
                crate::gl!(menu.partyPokeballSpriteIds[i] = spriteId as u8);
                crate::gl!(gSprites[spriteId].data[0] = i as i16);
                crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PartyPokeball));
            } else {
                crate::gl!(menu.partyPokeballSpriteIds[i] = SPRITE_NONE);
            }
            i += 1;
        }
        sprTemplate.tileTag = TAG_CONDITION_BALL_PLACEHOLDER;
        sprTemplate.callback = Some(SpriteCallbackDummy);
        while i < PARTY_SIZE as u16 {
            spriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const sprTemplate)
                },
                230,
                i as i16 * 20 + 8,
                0,
            ) as u16;
            if spriteId != MAX_SPRITES as u16 {
                crate::gl!(menu.partyPokeballSpriteIds[i] = spriteId as u8);
                crate::gl!(gSprites[spriteId].oam.set_size(0));
            } else {
                crate::gl!(menu.partyPokeballSpriteIds[i] = SPRITE_NONE);
            }
            i += 1;
        }
        sprTemplate.tileTag = TAG_CONDITION_CANCEL;
        sprTemplate.callback = Some(HighlightCurrentPartyIndexPokeball);
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const sprTemplate)
            },
            222,
            i as i16 * 20 + 8,
            0,
        ) as u16;
        if spriteId != MAX_SPRITES as u16 {
            crate::gl!(menu.partyPokeballSpriteIds[i] = spriteId as u8);
            crate::gl!(gSprites[spriteId].oam.set_shape(1));
            crate::gl!(gSprites[spriteId].oam.set_size(2));
        } else {
            crate::gl!(menu.partyPokeballSpriteIds[i] = SPRITE_NONE);
        }
    }
    LoadConditionSparkle(crate::global::lend(&mut sprSheet), {
        /* SAFETY: a local, which `LoadConditionSparkle` doesn't keep. */
        crate::global::cell(&raw mut sprPals[0])
    });
    LoadSpriteSheet(crate::global::Loan::of(&mut sprSheet));
    sprPals[1].data = crate::global::Link::NULL;
    Pokenav_AllocAndLoadPalettes({
        /* SAFETY: a local, which `Pokenav_AllocAndLoadPalettes` doesn't keep. */
        crate::global::cell(sprPals.as_mut_ptr())
    });
}
fn FreeConditionMenuGfx(menu: &crate::global::Global<Pokenav_ConditionMenuGfx>) {
    if IsConditionMenuSearchMode() == TRUE as u32 {
        DestroySprite(crate::gl!(menu.monMarksSprite).r());
        FreeSpriteTilesByTag(TAG_CONDITION_MARKINGS_MENU);
        FreeSpriteTilesByTag(TAG_CONDITION_MON_MARKINGS);
        FreeSpritePaletteByTag(TAG_CONDITION_MARKINGS_MENU);
        FreeSpritePaletteByTag(TAG_CONDITION_MON_MARKINGS);
    } else {
        for i in 0..7u8 {
            DestroySprite({
                let gl_i0 = crate::gl!(menu.partyPokeballSpriteIds[i]);
                crate::gl!(&gSprites[gl_i0])
            });
        }
        FreeSpriteTilesByTag(TAG_CONDITION_BALL);
        FreeSpriteTilesByTag(TAG_CONDITION_CANCEL);
        FreeSpriteTilesByTag(TAG_CONDITION_BALL_PLACEHOLDER);
        FreeSpritePaletteByTag(TAG_CONDITION_BALL);
        FreeSpritePaletteByTag(TAG_CONDITION_CANCEL);
    }
    if crate::gl!(menu.monPicSpriteId) != SPRITE_NONE {
        DestroySprite({
            let gl_i1 = crate::gl!(menu.monPicSpriteId);
            crate::gl!(&gSprites[gl_i1])
        });
        FreeSpriteTilesByTag(TAG_CONDITION_MON);
        FreeSpritePaletteByTag(TAG_CONDITION_MON);
    }
}
pub fn FreeConditionGraphMenuSubstruct2() {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    RemoveWindow(crate::gl!(menu.nameGenderWindowId));
    if IsConditionMenuSearchMode() == TRUE as u32 {
        RemoveWindow(crate::gl!(menu.listIndexWindowId));
        RemoveWindow(crate::gl!(menu.unusedWindowId1));
        RemoveWindow(crate::gl!(menu.unusedWindowId2));
    } else {
        SetLeftHeaderSpritesInvisibility();
    }
    SetGpuReg(REG_OFFSET_DISPCNT, 4416);
    FreeConditionMenuGfx(menu);
    SetExitVBlank();
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX);
}
pub fn MonPicGfxSpriteCallback(sprite: &crate::global::Global<Sprite>) {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    crate::gl!(sprite.x = crate::gl!(menu.monTransitionX) + 38);
}
fn CreateConditionMonPic(id: u8) {
    let mut sprTemplate: SpriteTemplate = zeroed();
    let mut sprSheet: SpriteSheet = zeroed();
    let mut sprPal: SpritePalette = zeroed();
    let mut spriteId: u8 = 0;
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    if crate::gl!(menu.monPicSpriteId) == SPRITE_NONE {
        LoadConditionMonPicTemplate(
            crate::global::lend(&mut sprSheet),
            crate::global::lend(&mut sprTemplate),
            crate::global::lend(&mut sprPal),
        );
        sprSheet.data = GetConditionMonPicGfx(id).cast();
        sprPal.data = GetConditionMonPal(id).cast();
        crate::gl!(
            menu.monPalIndex = LoadSpritePalette(crate::global::Loan::of(&mut sprPal)) as u16
        );
        crate::gl!(menu.monGfxTileStart = LoadSpriteSheet(crate::global::Loan::of(&mut sprSheet)));
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const sprTemplate)
            },
            38,
            104,
            0,
        );
        crate::gl!(menu.monPicSpriteId = spriteId);
        if spriteId == MAX_SPRITES {
            FreeSpriteTilesByTag(TAG_CONDITION_MON);
            FreeSpritePaletteByTag(TAG_CONDITION_MON);
            crate::gl!(menu.monPicSpriteId = SPRITE_NONE);
        } else {
            crate::gl!(menu.monPicSpriteId = spriteId);
            {
                let gl_i2 = crate::gl!(menu.monPicSpriteId);
                crate::gl!(gSprites[gl_i2].callback = Some(MonPicGfxSpriteCallback))
            };
            crate::gl!(
                menu.monGfxPtr = {
                    crate::global::Link::<u8>::video(
                        (((VRAM as usize as *mut c_void as *mut u8).at(0x10000) as *mut c_void
                            as *mut u8)
                            .at(crate::gl!(menu.monGfxTileStart) as i32 * 32))
                            as usize,
                    )
                    .cast()
                }
            );
            crate::gl!(menu.monPalIndex = 0x100 + crate::gl!(menu.monPalIndex) * 16);
        }
    } else {
        {
            let mut _src: crate::global::Loan<'_, u8> = GetConditionMonPicGfx(id);
            let mut _dest: crate::global::Loan<'_, u8> = crate::gl!(menu.monGfxPtr);
            let mut _size: u32 = MON_PIC_SIZE as u32;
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
        LoadPalette(GetConditionMonPal(id), crate::gl!(menu.monPalIndex), 32);
    }
}
pub(crate) fn VBlankCB_PokenavConditionGraph() {
    let graph: &crate::global::Global<ConditionGraph> = GetConditionGraphPtr().r();
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    ConditionGraph_Draw(graph);
    ScanlineEffect_InitHBlankDmaTransfer();
}
fn SetExitVBlank() {
    SetPokenavVBlankCallback();
}
fn ToggleGraphData(showBg: u8) {
    if showBg != 0 {
        ShowBg(2);
    } else {
        HideBg(2);
    }
}
fn DoConditionGraphEnterTransition() {
    let graph: &crate::global::Global<ConditionGraph> = GetConditionGraphPtr().r();
    let id: u8 = GetConditionGraphMenuCurrentLoadIndex() as u8;
    sInitialLoadId.set(id);
    ConditionGraph_SetNewPositions(
        graph,
        crate::global::Loan::to(crate::gl!(&graph.savedPositions[3][0])),
        crate::global::Loan::to(crate::gl!(&graph.savedPositions[id][0])),
    );
    ConditionGraph_TryUpdate(graph);
}
fn DoConditionGraphExitTransition() {
    let graph: &crate::global::Global<ConditionGraph> = GetConditionGraphPtr().r();
    if IsConditionMenuSearchMode() != 0
        || GetConditionGraphCurrentListIndex() as i32 != GetMonListCount() as i32 - 1
    {
        ConditionGraph_SetNewPositions(
            graph,
            crate::global::Loan::to(crate::gl!(
                &graph.savedPositions[GetConditionGraphMenuCurrentLoadIndex()][0]
            )),
            crate::global::Loan::to(crate::gl!(&graph.savedPositions[3][0])),
        );
    }
}
pub fn GetMonMarkingsData() -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenuGfx> =
        crate::global::Link::<Pokenav_ConditionMenuGfx>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU_GFX,
        )
        .r();
    if IsConditionMenuSearchMode() == 1 {
        return crate::gl!(menu.marksMenu.markings);
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
