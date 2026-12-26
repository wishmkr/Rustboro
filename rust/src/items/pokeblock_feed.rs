//! Translated from `src/pokeblock_feed.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_gfx_sfx_util::{AllocateMonSpritesGfx, FreeMonSpritesGfx};
use crate::battle_main::gMonSpritesGfxPtr;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::item_menu::gSpecialVar_ItemId;
use crate::m4a::{gMPlayInfo_BGM, m4aMPlayVolumeControl};
use crate::menu::{
    AddTextPrinterParameterized2, ClearScheduledBgCopiesToVram, DecompressAndCopyTileDataToVram,
    DoScheduledBgTilemapCopiesToVram, DrawStdFrameWithCustomTileAndPalette,
    FreeTempTileDataBuffersIfPossible, GetPlayerTextSpeedDelay, ResetTempTileDataBuffers,
    ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{
    MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv, ResetAllBgsCoordinates,
    ResetVramOamAndBgCntRegs, RunTextPrintersRetIsActive, SetVBlankHBlankCallbacksToNull,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::party_menu::GetMonNickname;
use crate::pokeblock::{
    CreatePokeblockCaseSprite, GetPokeblockData, PokeblockCopyName, PokeblockGetGain,
};
use crate::pokemon::{
    GetMonData2, GetMonSpritePalStructFromOtIdPersonality, GetNature, IsMonSpriteNotFlipped,
    SetMultiuseSpriteTemplateToPokemon, gMultiuseSpriteTemplate, gPlayerParty,
};
use crate::sound::PlayCry_Normal;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeOamMatrix, LoadOam,
    ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::use_pokeblock::{gPokeblockGain, gPokeblockMonId};
use crate::window::InitWindows;
use crate::window::{FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap};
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
// The C's names for task and sprite data slots.
const sSpeed: usize = 0;
const tState: usize = 0;
const sAccel: usize = 1;
const tHorizontalThrow: usize = 1;
const sSpecies: usize = 2;
// Data tables (translate with cdata.py): sNatureToMonPokeblockAnim sMonPokeblockAnims sAffineAnim_Mon_None sAffineAnim_Mon_TurnUp sAffineAnim_Mon_TurnUp_Flipped sAffineAnim_Mon_TurnUpAndDown sAffineAnim_Mon_TurnUpAndDown_Flipped sAffineAnim_Mon_TurnDown sAffineAnim_Mon_TurnDown_Flipped sAffineAnim_Mon_TurnDownSlow sAffineAnim_Mon_TurnDownSlow_Flipped sAffineAnim_Mon_TurnDownSlight sAffineAnim_Mon_TurnDownSlight_Flipped sAffineAnim_Mon_TurnUpHigh sAffineAnim_Mon_TurnUpHigh_Flipped sAffineAnims_Mon sBackgroundTemplates sWindowTemplates sPokeblocksPals sAffineAnim_Still sSpriteAffineAnimTable_MonNoFlip sAffineAnim_PokeblockCase_ThrowFromVertical sAffineAnim_PokeblockCase_ThrowFromHorizontal sAffineAnims_PokeblockCase_Still sAffineAnims_PokeblockCase_ThrowFromVertical sAffineAnims_PokeblockCase_ThrowFromHorizontal sOamData_Pokeblock sAnim_Pokeblock sAnims_Pokeblock sAffineAnim_Pokeblock sAffineAnims_Pokeblock sSpriteSheet_Pokeblock sSpriteTemplate_Pokeblock

/// `struct PokeblockFeed`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeblockFeed {
    pub monSpritePtr: crate::global::Link<Sprite>,
    pub savedMonSprite: Sprite,
    pub tilemapBuffer: CArray<u8, 2048>,
    pub unused1: CArray<u8, 8>,
    pub monAnimX: CArray<i16, 512>,
    pub monAnimY: CArray<i16, 512>,
    pub animRunState: u8,
    pub animId: u8,
    pub unused2: u8,
    pub noMonFlip: u8,
    pub species: u16,
    pub monAnimLength: u16,
    pub timer: u16,
    pub nature: u8,
    pub monSpriteId_: u8,
    pub unused3: u8,
    pub monSpriteId: u8,
    pub pokeblockCaseSpriteId: u8,
    pub pokeblockSpriteId: u8,
    pub animData: CArray<i16, 10>,
    pub monInitX: i16,
    pub monInitY: i16,
    pub maxAnimStageTime: i16,
    pub monX: i16,
    pub monY: i16,
    pub loadGfxState: i16,
    pub unused4: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokeblockFeed {}

unsafe impl Sync for PokeblockFeed {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokeblockFeed>() == 4228);
    assert!(offset_of!(PokeblockFeed, monSpritePtr) == 0);
    assert!(offset_of!(PokeblockFeed, savedMonSprite) == 4);
    assert!(offset_of!(PokeblockFeed, tilemapBuffer) == 72);
    assert!(offset_of!(PokeblockFeed, unused1) == 2120);
    assert!(offset_of!(PokeblockFeed, monAnimX) == 2128);
    assert!(offset_of!(PokeblockFeed, monAnimY) == 3152);
    assert!(offset_of!(PokeblockFeed, animRunState) == 4176);
    assert!(offset_of!(PokeblockFeed, animId) == 4177);
    assert!(offset_of!(PokeblockFeed, unused2) == 4178);
    assert!(offset_of!(PokeblockFeed, noMonFlip) == 4179);
    assert!(offset_of!(PokeblockFeed, species) == 4180);
    assert!(offset_of!(PokeblockFeed, monAnimLength) == 4182);
    assert!(offset_of!(PokeblockFeed, timer) == 4184);
    assert!(offset_of!(PokeblockFeed, nature) == 4186);
    assert!(offset_of!(PokeblockFeed, monSpriteId_) == 4187);
    assert!(offset_of!(PokeblockFeed, unused3) == 4188);
    assert!(offset_of!(PokeblockFeed, monSpriteId) == 4189);
    assert!(offset_of!(PokeblockFeed, pokeblockCaseSpriteId) == 4190);
    assert!(offset_of!(PokeblockFeed, pokeblockSpriteId) == 4191);
    assert!(offset_of!(PokeblockFeed, animData) == 4192);
    assert!(offset_of!(PokeblockFeed, monInitX) == 4212);
    assert!(offset_of!(PokeblockFeed, monInitY) == 4214);
    assert!(offset_of!(PokeblockFeed, maxAnimStageTime) == 4216);
    assert!(offset_of!(PokeblockFeed, monX) == 4218);
    assert!(offset_of!(PokeblockFeed, monY) == 4220);
    assert!(offset_of!(PokeblockFeed, loadGfxState) == 4222);
    assert!(offset_of!(PokeblockFeed, unused4) == 4224);
};

const AFFINE_NONE: u8 = 0;
const ANIMDATA_APPR_TIME: i32 = 8;
const ANIMDATA_COS_AMPLITUDE: i32 = 3;
const ANIMDATA_IS_LAST: i32 = 9;
const ANIMDATA_ROT_ACCEL: i32 = 5;
const ANIMDATA_ROT_IDX: i32 = 0;
const ANIMDATA_ROT_SPEED: i32 = 1;
const ANIMDATA_SIN_AMPLITUDE: i32 = 2;
const ANIMDATA_TARGET_X: i32 = 6;
const ANIMDATA_TARGET_Y: i32 = 7;
const ANIMDATA_TIME: i32 = 4;
const MON_X: i16 = 48;
const MON_Y: i16 = 80;
const NUM_ANIMDATA: u8 = 10;
const NUM_MON_AFFINES: u8 = 10;
const STATE_PRINT_MSG: i16 = 297;
const STATE_SPAWN_PBLOCK: i16 = 269;
const STATE_START_JUMP: i16 = 281;
const STATE_START_THROW: i16 = 255;

static sAffineAnims_Mon: Table<CArray<crate::global::Rom<AffineAnimCmd>, 21>> =
    Table((&raw const crate::data::pokeblock_feed::sAffineAnims_Mon).cast());
static sAffineAnims_PokeblockCase_Still: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::pokeblock_feed::sAffineAnims_PokeblockCase_Still).cast());
static sAffineAnims_PokeblockCase_ThrowFromHorizontal: Table<
    CArray<crate::global::Rom<AffineAnimCmd>, 1>,
> = Table(
    (&raw const crate::data::pokeblock_feed::sAffineAnims_PokeblockCase_ThrowFromHorizontal).cast(),
);
static sAffineAnims_PokeblockCase_ThrowFromVertical: Table<
    CArray<crate::global::Rom<AffineAnimCmd>, 1>,
> = Table(
    (&raw const crate::data::pokeblock_feed::sAffineAnims_PokeblockCase_ThrowFromVertical).cast(),
);
static sBackgroundTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::pokeblock_feed::sBackgroundTemplates).cast());
static sMonPokeblockAnims: Table<CArray<CArray<i16, 10>, 55>> =
    Table((&raw const crate::data::pokeblock_feed::sMonPokeblockAnims).cast());
static sNatureToMonPokeblockAnim: Table<CArray<CArray<u8, 2>, 25>> =
    Table((&raw const crate::data::pokeblock_feed::sNatureToMonPokeblockAnim).cast());
static sPokeblocksPals: Table<CArray<crate::global::Link<u32>, 14>> =
    Table((&raw const crate::data::pokeblock_feed::sPokeblocksPals).cast());
static sSpriteAffineAnimTable_MonNoFlip: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::pokeblock_feed::sSpriteAffineAnimTable_MonNoFlip).cast());
static sSpriteSheet_Pokeblock: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokeblock_feed::sSpriteSheet_Pokeblock).cast());
static sSpriteTemplate_Pokeblock: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokeblock_feed::sSpriteTemplate_Pokeblock).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::pokeblock_feed::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokeblockFeed: crate::global::Slot<PokeblockFeed> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokeblockSpritePal: crate::global::Global<CompressedSpritePalette> =
    crate::global::Global::new(zeroed());

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}

pub(crate) fn CB2_PokeblockFeed() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_PokeblockFeed() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn LoadPokeblockFeedScene() -> u8 {
    match crate::gl!(gMain.state) {
        0 => {
            sPokeblockFeed.alloc_zeroed(4228);
            SetVBlankHBlankCallbacksToNull();
            ClearScheduledBgCopiesToVram();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ResetPaletteFade();
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            crate::gl!(gMain.state += 1);
        }
        2 => {
            ResetSpriteData();
            crate::gl!(gMain.state += 1);
        }
        3 => {
            FreeAllSpritePalettes();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            AllocateMonSpritesGfx();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            HandleInitBackgrounds();
            crate::gl!(gMain.state += 1);
        }
        6 => {
            HandleInitWindows();
            crate::gl!(gMain.state += 1);
        }
        7 => {
            if LoadMonAndSceneGfx({
                let gl_i0 = gPokeblockMonId.get();
                crate::gl!(&gPlayerParty[gl_i0])
            }) != 0
            {
                crate::gl!(gMain.state += 1);
            }
        }
        8 => {
            crate::gl!(
                (sPokeblockFeed.r()).pokeblockCaseSpriteId = CreatePokeblockCaseSpriteForFeeding()
            );
            crate::gl!(gMain.state += 1);
        }
        9 => {
            crate::gl!(
                (sPokeblockFeed.r()).monSpriteId = CreateMonSprite({
                    let gl_i1 = gPokeblockMonId.get();
                    crate::gl!(&gPlayerParty[gl_i1])
                })
            );
            crate::gl!(gMain.state += 1);
        }
        10 => {
            DrawStdFrameWithCustomTileAndPalette(0, 1, 1, 14);
            crate::gl!(gMain.state += 1);
        }
        11 => {
            LaunchPokeblockFeedTask();
            crate::gl!(gMain.state += 1);
        }
        12 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            crate::gl!(gMain.state += 1);
        }
        13 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            crate::gl!(gMain.state += 1);
        }
        _ => {
            SetVBlankCallback(Some(VBlankCB_PokeblockFeed));
            SetMainCallback2(Some(CB2_PokeblockFeed));
            return TRUE;
        }
    }
    FALSE
}
pub fn PreparePokeblockFeedScene() {
    loop {
        if MenuHelpers_ShouldWaitForLinkRecv() == TRUE {
            break;
        }
        if LoadPokeblockFeedScene() == TRUE {
            break;
        }
        if MenuHelpers_IsLinkActive() == TRUE {
            break;
        }
    }
}
pub(crate) fn HandleInitBackgrounds() {
    ResetVramOamAndBgCntRegs();
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBackgroundTemplates), 2);
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sPokeblockFeed.r()).tilemapBuffer[0])).cast(),
    );
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(1);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    ShowBg(0);
    ShowBg(1);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
}
fn LoadMonAndSceneGfx(mon: &crate::global::Global<Pokemon>) -> u8 {
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    let mut trainerId: u32 = 0;
    let mut palette: &crate::global::Global<CompressedSpritePalette> = crate::global::nothing();
    match crate::gl!((sPokeblockFeed.r()).loadGfxState) {
        0 => {
            species = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16;
            personality = GetMonData2(mon, MON_DATA_PERSONALITY);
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
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        1 => {
            species = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16;
            personality = GetMonData2(mon, MON_DATA_PERSONALITY);
            trainerId = GetMonData2(mon, MON_DATA_OT_ID);
            palette =
                (GetMonSpritePalStructFromOtIdPersonality(species, trainerId, personality)).r();
            LoadCompressedSpritePalette(palette);
            SetMultiuseSpriteTemplateToPokemon(crate::gl!(palette.tag), B_POSITION_OPPONENT_LEFT);
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        2 => {
            LoadCompressedSpriteSheet(
                crate::global::Rom::of(
                    &(*crate::c::view::<CompressedSpriteSheet, _>(
                        &crate::data::pokeblock::gPokeblockCase_SpriteSheet,
                    )),
                )
                .link()
                .r(),
            );
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        3 => {
            LoadCompressedSpritePalette(
                crate::global::Rom::of(
                    &(*crate::c::view::<CompressedSpritePalette, _>(
                        &crate::data::pokeblock::gPokeblockCase_SpritePal,
                    )),
                )
                .link()
                .r(),
            );
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        4 => {
            LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Pokeblock).link().r());
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        5 => {
            SetPokeblockSpritePal(gSpecialVar_ItemId.get() as u8);
            LoadCompressedSpritePalette(crate::gl!(&sPokeblockSpritePal));
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        6 => {
            ResetTempTileDataBuffers();
            DecompressAndCopyTileDataToVram(
                1,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gBattleEnvironmentTiles_Building,
                    )
                    .cast()
                },
                0,
                0,
                0,
            );
            crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
        }
        7 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gPokeblockFeedBg_Tilemap),
                    crate::global::Loan::to(crate::gl!(&(sPokeblockFeed.r()).tilemapBuffer[0]))
                        .cast(),
                );
                crate::gl!((sPokeblockFeed.r()).loadGfxState += 1);
            }
        }
        8 => {
            LoadCompressedPalette(
                crate::global::Link::table(
                    &crate::data::graphics::gBattleEnvironmentPalette_Frontier,
                ),
                32,
                96,
            );
            crate::gl!((sPokeblockFeed.r()).loadGfxState = 0);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn HandleInitWindows() {
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 1, 224);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        32,
    );
    FillWindowPixelBuffer(0, 0);
    PutWindowTilemap(0);
    ScheduleBgCopyTilemapToVram(0);
}
fn SetPokeblockSpritePal(pokeblockCaseId: u8) {
    let colorId: u8 = GetPokeblockData(
        crate::gl!(&(crate::save_blocks::save1()).pokeblocks[pokeblockCaseId]),
        PBLOCK_COLOR,
    ) as u8;
    crate::gl!(sPokeblockSpritePal.data = (sPokeblocksPals[colorId as i32 - 1]).cast());
    crate::gl!(sPokeblockSpritePal.tag = TAG_POKEBLOCK);
}
pub(crate) fn Task_HandlePokeblockFeed(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        match task_get(taskId, tState) {
            0 => {
                crate::gl!((sPokeblockFeed.r()).animRunState = 0);
                crate::gl!((sPokeblockFeed.r()).timer = 0);
                CalculateMonAnimLength();
            }
            STATE_START_THROW => {
                DoPokeblockCaseThrowEffect(
                    crate::gl!((sPokeblockFeed.r()).pokeblockCaseSpriteId),
                    task_get(taskId, tHorizontalThrow) as u8,
                );
            }
            STATE_SPAWN_PBLOCK => {
                crate::gl!((sPokeblockFeed.r()).pokeblockSpriteId = CreatePokeblockSprite());
            }
            STATE_START_JUMP => {
                StartMonJumpForPokeblock(crate::gl!((sPokeblockFeed.r()).monSpriteId));
            }
            STATE_PRINT_MSG => {
                task_set_func(taskId, Some(Task_PrintAtePokeblockMessage));
                return;
            }
            _ => {}
        }
        if crate::gl!((sPokeblockFeed.r()).timer) < crate::gl!((sPokeblockFeed.r()).monAnimLength) {
            UpdateMonAnim();
        } else if crate::gl!((sPokeblockFeed.r()).timer)
            == crate::gl!((sPokeblockFeed.r()).monAnimLength)
        {
            task_set(taskId, tState, 254);
        }
        crate::gl!((sPokeblockFeed.r()).timer += 1);
        task_set(taskId, tState, task_get(taskId, tState) + 1);
    }
}
fn LaunchPokeblockFeedTask() {
    let taskId: u8 = CreateTask(Some(Task_HandlePokeblockFeed), 0);
    task_set(taskId, tState, 0);
    task_set(taskId, tHorizontalThrow, TRUE as i16);
}
pub(crate) fn Task_WaitForAtePokeblockMessage(taskId: u8) {
    if RunTextPrintersRetIsActive(0) != TRUE as u16 {
        task_set_func(taskId, Some(Task_FadeOutPokeblockFeed));
    }
}
pub(crate) fn Task_PrintAtePokeblockMessage(taskId: u8) {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i2 = gPokeblockMonId.get();
        crate::gl!(&gPlayerParty[gl_i2])
    };
    let pokeblock: &crate::global::Global<Pokeblock> =
        crate::gl!(&(crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()]);
    gPokeblockGain.set(PokeblockGetGain(GetNature(mon), pokeblock));
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    PokeblockCopyName(
        pokeblock,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    if gPokeblockGain.get() == 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_Var1AteTheVar2),
        );
    } else if gPokeblockGain.get() > 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_Var1HappilyAteVar2),
        );
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_Var1DisdainfullyAteVar2),
        );
    }
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_canABSpeedUpPrint(TRUE);
    AddTextPrinterParameterized2(
        0,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        GetPlayerTextSpeedDelay(),
        None,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_WHITE,
        TEXT_COLOR_LIGHT_GRAY,
    );
    task_set_func(taskId, Some(Task_WaitForAtePokeblockMessage));
}
pub(crate) fn Task_ExitPokeblockFeed(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        ResetSpriteData();
        FreeAllSpritePalettes();
        m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 0x100);
        SetMainCallback2(crate::gl!(gMain.savedCallback));
        DestroyTask(taskId);
        FreeAllWindowBuffers();
        Free(sPokeblockFeed.link().cast());
        FreeMonSpritesGfx();
    }
}
pub(crate) fn Task_FadeOutPokeblockFeed(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ExitPokeblockFeed));
}
pub(crate) fn CreateMonSprite(mon: &crate::global::Global<Pokemon>) -> u8 {
    let species: u16 = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16;
    let spriteId: u8 = CreateSprite(
        crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
        MON_X,
        MON_Y,
        2,
    );
    crate::gl!((sPokeblockFeed.r()).species = species);
    crate::gl!((sPokeblockFeed.r()).monSpriteId_ = spriteId);
    crate::gl!((sPokeblockFeed.r()).nature = GetNature(mon));
    {
        let gl_i3 = sSpecies;
        crate::gl!(gSprites[spriteId].data[gl_i3] = species as i16)
    };
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    crate::gl!((sPokeblockFeed.r()).noMonFlip = TRUE);
    if IsMonSpriteNotFlipped(species) == 0 {
        crate::gl!(
            gSprites[spriteId].affineAnims =
                crate::global::Rom::of(&sSpriteAffineAnimTable_MonNoFlip[0])
        );
        crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
        CalcCenterToCornerVec(
            crate::gl!(&gSprites[spriteId]),
            crate::gl!(gSprites[spriteId].oam.shape()) as u8,
            crate::gl!(gSprites[spriteId].oam.size()) as u8,
            crate::gl!(gSprites[spriteId].oam.affineMode()) as u8,
        );
        crate::gl!((sPokeblockFeed.r()).noMonFlip = FALSE);
    }
    spriteId
}
fn StartMonJumpForPokeblock(spriteId: u8) {
    crate::gl!(gSprites[spriteId].x = MON_X);
    crate::gl!(gSprites[spriteId].y = MON_Y);
    {
        let gl_i4 = sSpeed;
        crate::gl!(gSprites[spriteId].data[gl_i4] = -8)
    };
    {
        let gl_i5 = sAccel;
        crate::gl!(gSprites[spriteId].data[gl_i5] = 1)
    };
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_MonJumpForPokeblock));
}
pub(crate) fn SpriteCB_MonJumpForPokeblock(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += 4);
    crate::gl!(sprite.y += crate::gl!(sprite.data[sSpeed]));
    crate::gl!(sprite.data[sSpeed] += crate::gl!(sprite.data[sAccel]));
    if crate::gl!(sprite.data[sSpeed]) == 0 {
        PlayCry_Normal(crate::gl!(sprite.data[sSpecies]) as u16, 0);
    }
    if crate::gl!(sprite.data[sSpeed]) == 9 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn CreatePokeblockCaseSpriteForFeeding() -> u8 {
    let spriteId: u8 = CreatePokeblockCaseSprite(188, 100, 2);
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(
        gSprites[spriteId].affineAnims =
            crate::global::Rom::of(&sAffineAnims_PokeblockCase_Still[0])
    );
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    InitSpriteAffineAnim(crate::gl!(&gSprites[spriteId]));
    spriteId
}
fn DoPokeblockCaseThrowEffect(spriteId: u8, horizontalThrow: u8) {
    FreeOamMatrix(crate::gl!(gSprites[spriteId].oam.matrixNum()) as u8);
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    if horizontalThrow == 0 {
        crate::gl!(
            gSprites[spriteId].affineAnims =
                crate::global::Rom::of(&sAffineAnims_PokeblockCase_ThrowFromVertical[0])
        );
    } else {
        crate::gl!(
            gSprites[spriteId].affineAnims =
                crate::global::Rom::of(&sAffineAnims_PokeblockCase_ThrowFromHorizontal[0])
        );
    }
    InitSpriteAffineAnim(crate::gl!(&gSprites[spriteId]));
}
fn CreatePokeblockSprite() -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_Pokeblock),
        174,
        84,
        1,
    );
    {
        let gl_i6 = sSpeed;
        crate::gl!(gSprites[spriteId].data[gl_i6] = -12)
    };
    {
        let gl_i7 = sAccel;
        crate::gl!(gSprites[spriteId].data[gl_i7] = 1)
    };
    spriteId
}
pub(crate) fn SpriteCB_ThrownPokeblock(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x -= 4);
    crate::gl!(sprite.y += crate::gl!(sprite.data[sSpeed]));
    crate::gl!(sprite.data[sSpeed] += crate::gl!(sprite.data[sAccel]));
    if crate::gl!(sprite.data[sSpeed]) == 10 {
        DestroySprite(sprite);
    }
}
fn CalculateMonAnimLength() {
    let pokeblockFeed: &crate::global::Global<PokeblockFeed> = sPokeblockFeed.r();
    crate::gl!(pokeblockFeed.monAnimLength = 1);
    let mut animId: u8 = sNatureToMonPokeblockAnim[crate::gl!(pokeblockFeed.nature)][0];
    let mut i: u8 = 0;
    while i < 8 {
        crate::gl!(pokeblockFeed.monAnimLength += sMonPokeblockAnims[animId][4] as u16);
        if sMonPokeblockAnims[animId][9] == TRUE as i16 {
            break;
        }
        i += 1;
        animId += 1;
    }
}
fn UpdateMonAnim() {
    let pokeblockFeed: &crate::global::Global<PokeblockFeed> = sPokeblockFeed.r();
    'l1: {
        let sw1: u8 = crate::gl!(pokeblockFeed.animRunState);
        let mut fall = false;
        if sw1 == 0 {
            crate::gl!(
                pokeblockFeed.animId =
                    sNatureToMonPokeblockAnim[crate::gl!(pokeblockFeed.nature)][0]
            );
            crate::gl!(
                pokeblockFeed.monSpritePtr = {
                    let gl_i8 = crate::gl!(pokeblockFeed.monSpriteId_);
                    crate::global::Loan::to(crate::gl!(&gSprites[gl_i8]))
                }
            );
            crate::gl!(pokeblockFeed.savedMonSprite = *crate::gl!(pokeblockFeed.monSpritePtr));
            crate::gl!(pokeblockFeed.animRunState = 10);
            break 'l1;
        }
        if (1..=9).contains(&sw1) {
            break 'l1;
        }
        if sw1 == 10 {
            fall = true;
            InitMonAnimStage();
            if sNatureToMonPokeblockAnim[crate::gl!(pokeblockFeed.nature)][1] != AFFINE_NONE {
                (*crate::gl!(pokeblockFeed.monSpritePtr))
                    .oam
                    .set_affineMode(ST_OAM_AFFINE_DOUBLE);
                (*crate::gl!(pokeblockFeed.monSpritePtr))
                    .oam
                    .set_matrixNum(0);
                (*crate::gl!(pokeblockFeed.monSpritePtr)).affineAnims =
                    crate::global::Rom::of(&sAffineAnims_Mon[0]);
                InitSpriteAffineAnim(crate::gl!(pokeblockFeed.monSpritePtr).r());
            }
            crate::gl!(pokeblockFeed.animRunState = 50);
        }
        if fall || sw1 == 50 {
            if sNatureToMonPokeblockAnim[crate::gl!(pokeblockFeed.nature)][1] != AFFINE_NONE {
                if crate::gl!(pokeblockFeed.noMonFlip) == 0 {
                    StartSpriteAffineAnim(
                        crate::gl!(pokeblockFeed.monSpritePtr).r(),
                        sNatureToMonPokeblockAnim[crate::gl!(pokeblockFeed.nature)][1]
                            + NUM_MON_AFFINES,
                    );
                } else {
                    StartSpriteAffineAnim(
                        crate::gl!(pokeblockFeed.monSpritePtr).r(),
                        sNatureToMonPokeblockAnim[crate::gl!(pokeblockFeed.nature)][1],
                    );
                }
            }
            crate::gl!(pokeblockFeed.animRunState = 60);
            break 'l1;
        }
        if sw1 == 60 {
            if DoMonAnimStep() == TRUE {
                if crate::gl!(pokeblockFeed.animData[9]) == 0 {
                    crate::gl!(pokeblockFeed.animId += 1);
                    InitMonAnimStage();
                    crate::gl!(pokeblockFeed.animRunState = 60);
                } else {
                    FreeOamMatrix((*crate::gl!(pokeblockFeed.monSpritePtr)).oam.matrixNum() as u8);
                    crate::gl!(pokeblockFeed.animRunState = 70);
                }
            }
            break 'l1;
        }
        if sw1 == 70 {
            FreeMonSpriteOamMatrix();
            crate::gl!(pokeblockFeed.animId = 0);
            crate::gl!(pokeblockFeed.animRunState = 0);
            break 'l1;
        }
        if (71..=90).contains(&sw1) {
            break 'l1;
        }
    }
}
fn InitMonAnimStage() -> u8 {
    let pokeblockFeed: &crate::global::Global<PokeblockFeed> = sPokeblockFeed.r();
    for i in 0..NUM_ANIMDATA {
        crate::gl!(
            pokeblockFeed.animData[i] = sMonPokeblockAnims[crate::gl!(pokeblockFeed.animId)][i]
        );
    }
    if crate::gl!(pokeblockFeed.animData[4]) == 0 {
        return TRUE;
    } else {
        crate::gl!(
            pokeblockFeed.monInitX = Sin(
                crate::gl!(pokeblockFeed.animData[0]),
                crate::gl!(pokeblockFeed.animData[2])
            )
        );
        crate::gl!(
            pokeblockFeed.monInitY = Cos(
                crate::gl!(pokeblockFeed.animData[0]),
                crate::gl!(pokeblockFeed.animData[3])
            )
        );
        crate::gl!(pokeblockFeed.maxAnimStageTime = crate::gl!(pokeblockFeed.animData[4]));
        crate::gl!(pokeblockFeed.monX = (*crate::gl!(pokeblockFeed.monSpritePtr)).x2);
        crate::gl!(pokeblockFeed.monY = (*crate::gl!(pokeblockFeed.monSpritePtr)).y2);
        CalculateMonAnimMovement();
        crate::gl!(pokeblockFeed.animData[4] = crate::gl!(pokeblockFeed.maxAnimStageTime));
        CalculateMonAnimMovementEnd();
        crate::gl!(pokeblockFeed.animData[4] = crate::gl!(pokeblockFeed.maxAnimStageTime));
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DoMonAnimStep() -> u8 {
    let time: u16 = crate::gl!((sPokeblockFeed.r()).maxAnimStageTime) as u16
        - crate::gl!((sPokeblockFeed.r()).animData[4]) as u16;
    (*crate::gl!((sPokeblockFeed.r()).monSpritePtr)).x2 =
        crate::gl!((sPokeblockFeed.r()).monAnimX[time]);
    (*crate::gl!((sPokeblockFeed.r()).monSpritePtr)).y2 =
        crate::gl!((sPokeblockFeed.r()).monAnimY[time]);
    if ({
        crate::gl!((sPokeblockFeed.r()).animData[4] -= 1);
        crate::gl!((sPokeblockFeed.r()).animData[4])
    }) == 0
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
fn FreeMonSpriteOamMatrix() -> u8 {
    FreeSpriteOamMatrix(crate::gl!((sPokeblockFeed.r()).monSpritePtr).r());
    FALSE
}
fn CalculateMonAnimMovementEnd() {
    let pokeblockFeed: &crate::global::Global<PokeblockFeed> = sPokeblockFeed.r();
    let approachTime: u16 = crate::gl!(pokeblockFeed.animData[8]) as u16;
    let time: u16 = crate::gl!(pokeblockFeed.maxAnimStageTime) as u16 - approachTime;
    let x: i16 = crate::gl!(pokeblockFeed.monX) + crate::gl!(pokeblockFeed.animData[6]);
    let y: i16 = crate::gl!(pokeblockFeed.monY) + crate::gl!(pokeblockFeed.animData[7]);
    let mut i: u16 = 0;
    while (i as i32) < time as i32 - 1 {
        let xOffset: i16 = crate::gl!(pokeblockFeed.monAnimX[approachTime as i32 + i as i32]) - x;
        let yOffset: i16 = crate::gl!(pokeblockFeed.monAnimY[approachTime as i32 + i as i32]) - y;
        crate::gl!(
            pokeblockFeed.monAnimX[approachTime as i32 + i as i32] -=
                div_i32(xOffset as i32 * (i as i32 + 1), time as i32) as i16
        );
        crate::gl!(
            pokeblockFeed.monAnimY[approachTime as i32 + i as i32] -=
                div_i32(yOffset as i32 * (i as i32 + 1), time as i32) as i16
        );
        i += 1;
    }
    crate::gl!(pokeblockFeed.monAnimX[approachTime as i32 + time as i32 - 1] = x);
    crate::gl!(pokeblockFeed.monAnimY[approachTime as i32 + time as i32 - 1] = y);
}
fn CalculateMonAnimMovement() {
    let pokeblockFeed: &crate::global::Global<PokeblockFeed> = sPokeblockFeed.r();
    let mut negative: u8 = FALSE;
    let x: i16 = crate::gl!(pokeblockFeed.monX) - crate::gl!(pokeblockFeed.monInitX);
    let y: i16 = crate::gl!(pokeblockFeed.monY) - crate::gl!(pokeblockFeed.monInitY);
    loop {
        let acceleration: u16 = (if crate::gl!(pokeblockFeed.animData[5]) < 0 {
            -(crate::gl!(pokeblockFeed.animData[5]) as i32)
        } else {
            crate::gl!(pokeblockFeed.animData[5]) as i32
        }) as u16;
        let amplitude: u16 = acceleration + crate::gl!(pokeblockFeed.animData[3]) as u16;
        crate::gl!(pokeblockFeed.animData[3] = amplitude as i16);
        if crate::gl!(pokeblockFeed.animData[2]) < 0 {
            negative = TRUE;
        }
        let time: u16 = crate::gl!(pokeblockFeed.maxAnimStageTime) as u16
            - crate::gl!(pokeblockFeed.animData[4]) as u16;
        if crate::gl!(pokeblockFeed.animData[4]) == 0 {
            break;
        }
        if negative == 0 {
            crate::gl!(
                pokeblockFeed.monAnimX[time] = Sin(
                    crate::gl!(pokeblockFeed.animData[0]),
                    crate::gl!(pokeblockFeed.animData[2]) + (amplitude as i32 / 256) as i16,
                ) + x
            );
            crate::gl!(
                pokeblockFeed.monAnimY[time] = Cos(
                    crate::gl!(pokeblockFeed.animData[0]),
                    crate::gl!(pokeblockFeed.animData[3]) + (amplitude as i32 / 256) as i16,
                ) + y
            );
        } else {
            crate::gl!(
                pokeblockFeed.monAnimX[time] = Sin(
                    crate::gl!(pokeblockFeed.animData[0]),
                    crate::gl!(pokeblockFeed.animData[2]) - (amplitude as i32 / 256) as i16,
                ) + x
            );
            crate::gl!(
                pokeblockFeed.monAnimY[time] = Cos(
                    crate::gl!(pokeblockFeed.animData[0]),
                    crate::gl!(pokeblockFeed.animData[3]) - (amplitude as i32 / 256) as i16,
                ) + y
            );
        }
        crate::gl!(pokeblockFeed.animData[0] += crate::gl!(pokeblockFeed.animData[1]));
        crate::gl!(pokeblockFeed.animData[0] &= 0xFF);
        crate::gl!(pokeblockFeed.animData[4] -= 1);
    }
}
