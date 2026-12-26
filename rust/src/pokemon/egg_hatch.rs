//! Translated from `src/egg_hatch.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_gfx_sfx_util::{AllocateMonSpritesGfx, FreeMonSpritesGfx};
use crate::battle_main::gMonSpritesGfxPtr;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, ResetBgsAndClearDma3BusyFlags, SetBgAttribute,
    ShowBg, UnsetBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::daycare::{GetBoxMonNickname, GetMonNickname2};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005};
use crate::field_screen_effect::FieldCB_ContinueScriptHandleMusic;
use crate::field_weather::{FadeScreen, PlayRainStoppingSoundEffect};
use crate::gpu_regs::SetGpuReg;
use crate::m4a::m4aSoundVSyncOn;
use crate::menu::{
    AddTextPrinterParameterized4, CreateYesNoMenu, DecompressAndLoadBgGfxUsingHeap,
    Menu_ProcessInputNoWrapClearOnChoose, ResetTempTileDataBuffers,
};
use crate::naming_screen::DoNamingScreen;
use crate::overworld::{
    CB2_ReturnToField, CleanupOverworldWindowsAndTilemaps, GetCurrentRegionMapSectionId,
    gFieldCallback,
};
use crate::palette::{
    BeginNormalPaletteFade, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::pokedex::GetSetPokedexFlag;
use crate::pokemon::{
    CalculateMonStats, CalculatePlayerPartyCount, CreateMon, DoMonFrontSpriteAnimation,
    GetMonAbility, GetMonData2, GetMonData3, GetMonGender, GetMonSpritePalStruct, GetSpeciesName,
    MonRestorePP, SetMonData, SetMultiuseSpriteTemplateToPokemon, SpeciesToNationalPokedexNum,
    gEnemyParty, gMultiuseSpriteTemplate, gPlayerParty,
};
use crate::pokemon_storage_system::{CountPartyAliveNonEggMonsExcept, CountStorageNonEggMons};
use crate::random::Random;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::LockPlayerFieldControls;
use crate::sound::{
    GetCurrentMapMusic, IsFanfareTaskInactive, PlayBGM, PlayFanfare, PlaySE, StopMapMusic,
};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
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
use crate::task::{task_get, task_set};
use crate::text::{DeactivateAllTextPrinters, IsTextPrinterActive, RunTextPrinters};
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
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
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
/// `TVShowConvertInternationalString` with this module's view of its types.
#[inline]
fn TVShowConvertInternationalString(
    a0: crate::global::Loan<'_, u8>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) {
    {
        crate::international_string_util::TVShowConvertInternationalString(
            a0 as _,
            a1.rom().cast(),
            a2,
        );
    }
}
// The C's names for task and sprite data slots.
const sTimer: usize = 0;
const tTimer: usize = 0;
const sSinIdx: usize = 1;
const sVelocX: usize = 1;
const sDelayTimer: usize = 2;
const sVelocY: usize = 2;
const sAccelY: usize = 3;
const sDeltaX: usize = 4;
const sDeltaY: usize = 5;
// Data tables (translate with cdata.py): sEggPalette sEggHatchTiles sEggShardTiles sOamData_Egg sSpriteAnim_Egg_Normal sSpriteAnim_Egg_Cracked1 sSpriteAnim_Egg_Cracked2 sSpriteAnim_Egg_Cracked3 sSpriteAnimTable_Egg sEggHatch_Sheet sEggShards_Sheet sEgg_SpritePalette sSpriteTemplate_Egg sOamData_EggShard sSpriteAnim_EggShard0 sSpriteAnim_EggShard1 sSpriteAnim_EggShard2 sSpriteAnim_EggShard3 sSpriteAnimTable_EggShard sSpriteTemplate_EggShard sBgTemplates_EggHatch sWinTemplates_EggHatch sYesNoWinTemplate sEggShardVelocities

/// `struct EggHatchData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct EggHatchData {
    pub eggSpriteId: u8,
    pub monSpriteId: u8,
    pub state: u8,
    pub delayTimer: u8,
    pub eggPartyId: u8,
    pub unused_5: u8,
    pub unused_6: u8,
    pub eggShardVelocityId: u8,
    pub windowId: u8,
    pub unused_9: u8,
    pub unused_A: u8,
    pub species: u16,
    pub textColor: CArray<u8, 3>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for EggHatchData {}

unsafe impl Sync for EggHatchData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<EggHatchData>() == 20);
    assert!(offset_of!(EggHatchData, eggSpriteId) == 0);
    assert!(offset_of!(EggHatchData, monSpriteId) == 1);
    assert!(offset_of!(EggHatchData, state) == 2);
    assert!(offset_of!(EggHatchData, delayTimer) == 3);
    assert!(offset_of!(EggHatchData, eggPartyId) == 4);
    assert!(offset_of!(EggHatchData, unused_5) == 5);
    assert!(offset_of!(EggHatchData, unused_6) == 6);
    assert!(offset_of!(EggHatchData, eggShardVelocityId) == 7);
    assert!(offset_of!(EggHatchData, windowId) == 8);
    assert!(offset_of!(EggHatchData, unused_9) == 9);
    assert!(offset_of!(EggHatchData, unused_A) == 10);
    assert!(offset_of!(EggHatchData, species) == 12);
    assert!(offset_of!(EggHatchData, textColor) == 14);
};

const EGG_ANIM_CRACKED_1: u8 = 1;
const EGG_ANIM_CRACKED_2: u8 = 2;
const EGG_X: i16 = 120;
const EGG_Y: i16 = 75;

static sBgTemplates_EggHatch: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::egg_hatch::sBgTemplates_EggHatch).cast());
static sEggHatch_Sheet: Table<SpriteSheet> =
    Table((&raw const crate::data::egg_hatch::sEggHatch_Sheet).cast());
static sEggShardVelocities: Table<CArray<CArray<i16, 2>, 19>> =
    Table((&raw const crate::data::egg_hatch::sEggShardVelocities).cast());
static sEggShards_Sheet: Table<SpriteSheet> =
    Table((&raw const crate::data::egg_hatch::sEggShards_Sheet).cast());
static sEgg_SpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::egg_hatch::sEgg_SpritePalette).cast());
static sSpriteAnimTable_EggShard: Table<CArray<crate::global::Rom<AnimCmd>, 4>> =
    Table((&raw const crate::data::egg_hatch::sSpriteAnimTable_EggShard).cast());
static sSpriteTemplate_Egg: Table<SpriteTemplate> =
    Table((&raw const crate::data::egg_hatch::sSpriteTemplate_Egg).cast());
static sSpriteTemplate_EggShard: Table<SpriteTemplate> =
    Table((&raw const crate::data::egg_hatch::sSpriteTemplate_EggShard).cast());
static sWinTemplates_EggHatch: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::egg_hatch::sWinTemplates_EggHatch).cast());
static sYesNoWinTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::egg_hatch::sYesNoWinTemplate).cast());

pub(crate) static sEggHatchData: crate::global::Slot<EggHatchData> = crate::global::Slot::new();

/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}

fn CreateHatchedMon(egg: &crate::global::Global<Pokemon>, temp: &crate::global::Global<Pokemon>) {
    let mut moves: CArray<u16, 4> = zeroed();
    let mut ivs: CArray<u32, 6> = zeroed();
    let species: u16 = GetMonData2(egg, MON_DATA_SPECIES) as u16;
    for i in 0..(MAX_MON_MOVES as u8) {
        moves[i] = GetMonData2(egg, MON_DATA_MOVE1 + i as i32) as u16;
    }
    let personality: u32 = GetMonData2(egg, MON_DATA_PERSONALITY);
    for i in 0..(NUM_STATS as u8) {
        ivs[i] = GetMonData2(egg, MON_DATA_HP_IV + i as i32);
    }
    let mut language: u8 = GetMonData2(egg, MON_DATA_LANGUAGE) as u8;
    let mut gameMet: u8 = GetMonData2(egg, MON_DATA_MET_GAME) as u8;
    let mut markings: u8 = GetMonData2(egg, MON_DATA_MARKINGS) as u8;
    let mut pokerus: u32 = GetMonData2(egg, MON_DATA_POKERUS);
    let mut isModernFatefulEncounter: u8 =
        GetMonData2(egg, MON_DATA_MODERN_FATEFUL_ENCOUNTER) as u8;
    CreateMon(
        temp,
        species,
        EGG_HATCH_LEVEL,
        USE_RANDOM_IVS,
        TRUE,
        personality,
        0,
        0,
    );
    let mut i: u8 = 0;
    while i < MAX_MON_MOVES as u8 {
        SetMonData(
            temp,
            MON_DATA_MOVE1 + i as i32,
            crate::global::Loan::items(&mut moves).at(i).cast(),
        );
        i += 1;
    }
    for i in 0..(NUM_STATS as u8) {
        SetMonData(
            temp,
            MON_DATA_HP_IV + i as i32,
            crate::global::Loan::items(&mut ivs).at(i).cast(),
        );
    }
    language = GAME_LANGUAGE;
    SetMonData(
        temp,
        MON_DATA_LANGUAGE,
        crate::global::Loan::of(&mut language).cast(),
    );
    SetMonData(
        temp,
        MON_DATA_MET_GAME,
        crate::global::Loan::of(&mut gameMet).cast(),
    );
    SetMonData(
        temp,
        MON_DATA_MARKINGS,
        crate::global::Loan::of(&mut markings).cast(),
    );
    let mut friendship: u8 = 120;
    SetMonData(
        temp,
        MON_DATA_FRIENDSHIP,
        crate::global::Loan::of(&mut friendship).cast(),
    );
    SetMonData(
        temp,
        MON_DATA_POKERUS,
        crate::global::Loan::of(&mut pokerus).cast(),
    );
    SetMonData(
        temp,
        MON_DATA_MODERN_FATEFUL_ENCOUNTER,
        crate::global::Loan::of(&mut isModernFatefulEncounter).cast(),
    );
    egg.set(temp.get());
}
fn AddHatchedMonToParty(id: u8) {
    let mut isEgg: u8 = 0x46;
    let mut name: CArray<u8, 11> = zeroed();
    let mon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[id]);
    CreateHatchedMon(mon, crate::gl!(&gEnemyParty[0]));
    SetMonData(
        mon,
        MON_DATA_IS_EGG,
        crate::global::Loan::of(&mut isEgg).cast(),
    );
    let mut species: u16 = GetMonData2(mon, MON_DATA_SPECIES) as u16;
    GetSpeciesName(crate::global::Loan::items(&mut name), species);
    SetMonData(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut name).cast(),
    );
    species = SpeciesToNationalPokedexNum(species);
    GetSetPokedexFlag(species, FLAG_SET_SEEN);
    GetSetPokedexFlag(species, FLAG_SET_CAUGHT);
    GetMonNickname2(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    let mut ball: u16 = ITEM_POKE_BALL;
    SetMonData(
        mon,
        MON_DATA_POKEBALL,
        crate::global::Loan::of(&mut ball).cast(),
    );
    let mut metLevel: u16 = 0;
    SetMonData(
        mon,
        MON_DATA_MET_LEVEL,
        crate::global::Loan::of(&mut metLevel).cast(),
    );
    let mut metLocation: u8 = GetCurrentRegionMapSectionId();
    SetMonData(
        mon,
        MON_DATA_MET_LOCATION,
        crate::global::Loan::of(&mut metLocation).cast(),
    );
    MonRestorePP(mon);
    CalculateMonStats(mon);
}
#[unsafe(no_mangle)]
pub fn ScriptHatchMon() {
    AddHatchedMonToParty(gSpecialVar_0x8004.get() as u8);
}
fn _CheckDaycareMonReceivedMail(daycare: crate::global::Ref<DayCare>, daycareId: u8) -> u8 {
    let mut nickname: CArray<u8, 32> = zeroed();
    let daycareMon: &crate::global::Global<DaycareMon> = crate::gl!(&daycare.mons[daycareId]);
    GetBoxMonNickname(crate::gl!(&daycareMon.mon), unsafe {
        /* SAFETY: a local, which `GetBoxMonNickname` doesn't keep. */
        crate::global::Link::new(nickname.as_mut_ptr())
    });
    if crate::gl!(daycareMon.mail.message.itemId) != ITEM_NONE
        && (StringCompareWithoutExtCtrlCodes(
            unsafe {
                /* SAFETY: a local, which `StringCompareWithoutExtCtrlCodes` doesn't keep. */
                crate::global::Link::new(nickname.as_mut_ptr())
            },
            crate::global::Loan::to(crate::gl!(&daycareMon.mail.monName[0])),
        ) != 0
            || StringCompareWithoutExtCtrlCodes(
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
                crate::global::Loan::to(crate::gl!(&daycareMon.mail.otName[0])),
            ) != 0)
    {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            unsafe {
                /* SAFETY: a local, which `StringCopy` doesn't keep. */
                crate::global::Link::new(nickname.as_mut_ptr())
            },
        );
        TVShowConvertInternationalString(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Loan::to(crate::gl!(&daycareMon.mail.otName[0])),
            crate::gl!(daycareMon.mail.gameLanguage()) as i32,
        );
        TVShowConvertInternationalString(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::global::Loan::to(crate::gl!(&daycareMon.mail.monName[0])),
            crate::gl!(daycareMon.mail.monLanguage()) as i32,
        );
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn CheckDaycareMonReceivedMail() -> u8 {
    _CheckDaycareMonReceivedMail(
        crate::gl!(&(crate::save_blocks::save1()).daycare),
        gSpecialVar_0x8004.get() as u8,
    )
}
fn EggHatchCreateMonSprite(
    useAlt: u8,
    state: u8,
    partyId: u8,
    mut speciesLoc: crate::global::Loan<'_, u16>,
) -> u8 {
    let mut position: u8 = 0;
    let mut spriteId: u8 = 0;
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    if useAlt == FALSE {
        mon = crate::gl!(&gPlayerParty[partyId]);
        position = B_POSITION_OPPONENT_LEFT;
    }
    if useAlt == TRUE {
        mon = crate::gl!(&gPlayerParty[partyId]);
        position = B_POSITION_OPPONENT_RIGHT;
    }
    match state {
        0 => {
            let species: u16 = GetMonData2(mon, MON_DATA_SPECIES) as u16;
            let pid: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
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
                        [useAlt as i32 * 2 + B_POSITION_OPPONENT_LEFT as i32]
                ),
                species as i32,
                pid,
            );
            LoadCompressedSpritePalette((GetMonSpritePalStruct(mon)).r());
            *speciesLoc = species;
        }
        1 => {
            SetMultiuseSpriteTemplateToPokemon((*GetMonSpritePalStruct(mon)).tag, position);
            spriteId = CreateSprite(
                crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                EGG_X,
                EGG_Y,
                6,
            );
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
        }
        _ => {}
    }
    spriteId
}
pub(crate) fn VBlankCB_EggHatch() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
#[unsafe(no_mangle)]
pub fn EggHatch() {
    LockPlayerFieldControls();
    CreateTask(Some(Task_EggHatch), 10);
    FadeScreen(FADE_TO_BLACK, 0);
}
pub(crate) fn Task_EggHatch(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_LoadEggHatch));
        crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
        DestroyTask(taskId);
    }
}
pub(crate) fn CB2_LoadEggHatch() {
    match crate::gl!(gMain.state) {
        0 => {
            SetGpuReg(0x0, 0);
            sEggHatchData.alloc(20);
            AllocateMonSpritesGfx();
            crate::gl!((sEggHatchData.r()).eggPartyId = gSpecialVar_0x8004.get() as u8);
            crate::gl!((sEggHatchData.r()).eggShardVelocityId = 0);
            SetVBlankCallback(Some(VBlankCB_EggHatch));
            gSpecialVar_0x8005.set(GetCurrentMapMusic());
            ResetTempTileDataBuffers();
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates_EggHatch), 2);
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgX(0, 0, BG_COORD_SET);
            ChangeBgY(0, 0, BG_COORD_SET);
            SetBgAttribute(1, BG_ATTR_PRIORITY, 2);
            SetBgTilemapBuffer(1, Alloc(0x1000).cast());
            SetBgTilemapBuffer(0, Alloc(0x2000).cast());
            DeactivateAllTextPrinters();
            ResetPaletteFade();
            FreeAllSpritePalettes();
            ResetSpriteData();
            ResetTasks();
            ScanlineEffect_Stop();
            m4aSoundVSyncOn();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            InitWindows(crate::global::Rom::of(&sWinTemplates_EggHatch[0]));
            crate::gl!((sEggHatchData.r()).windowId = 0);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            DecompressAndLoadBgGfxUsingHeap(
                0,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gBattleTextboxTiles)
                        .cast()
                },
                0,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                0,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gBattleTextboxTilemap)
                        .cast()
                },
                0,
                0,
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gBattleTextboxPalette),
                0,
                32,
            );
            crate::gl!(gMain.state += 1);
        }
        3 => {
            LoadSpriteSheet(crate::global::Rom::of(&*sEggHatch_Sheet).link());
            LoadSpriteSheet(crate::global::Rom::of(&*sEggShards_Sheet).link());
            LoadSpritePalette(crate::global::Rom::of(&*sEgg_SpritePalette).link());
            crate::gl!(gMain.state += 1);
        }
        4 => {
            CopyBgTilemapBufferToVram(0);
            AddHatchedMonToParty(crate::gl!((sEggHatchData.r()).eggPartyId));
            crate::gl!(gMain.state += 1);
        }
        5 => {
            EggHatchCreateMonSprite(
                0,
                0,
                crate::gl!((sEggHatchData.r()).eggPartyId),
                crate::global::Loan::to(crate::gl!(&(sEggHatchData.r()).species)),
            );
            crate::gl!(gMain.state += 1);
        }
        6 => {
            crate::gl!(
                (sEggHatchData.r()).monSpriteId = EggHatchCreateMonSprite(
                    FALSE,
                    1,
                    crate::gl!((sEggHatchData.r()).eggPartyId),
                    crate::global::Loan::to(crate::gl!(&(sEggHatchData.r()).species)),
                )
            );
            crate::gl!(gMain.state += 1);
        }
        7 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(&crate::data::graphics::gTradeGba2_Pal).cast()
                },
                16,
                160,
            );
            LoadBgTiles(
                1,
                crate::global::Link::<u8>::table(&crate::data::graphics::gTradeGba_Gfx).cast(),
                0x1420,
                0,
            );
            CopyToBgTilemapBuffer(
                1,
                {
                    crate::global::Link::<u16>::table(&crate::data::trade::gTradePlatform_Tilemap)
                        .cast()
                },
                0x1000,
                0,
            );
            CopyBgTilemapBufferToVram(1);
            crate::gl!(gMain.state += 1);
        }
        8 => {
            SetMainCallback2(Some(CB2_EggHatch));
            crate::gl!((sEggHatchData.r()).state = 0);
        }
        _ => {}
    }
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn EggHatchSetMonNickname() {
    SetMonData(
        {
            let gl_i0 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i0])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])).cast(),
    );
    FreeMonSpritesGfx();
    Free(sEggHatchData.link().cast());
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn Task_EggHatchPlayBGM(taskId: u8) {
    if task_get(taskId, tTimer) == 0 {
        StopMapMusic();
        PlayRainStoppingSoundEffect();
    }
    if task_get(taskId, tTimer) == 1 {
        PlayBGM(MUS_EVOLUTION_INTRO);
    }
    if task_get(taskId, tTimer) > 60 {
        PlayBGM(MUS_EVOLUTION);
        DestroyTask(taskId);
    }
    task_set(taskId, tTimer, task_get(taskId, tTimer) + 1);
}
pub(crate) fn CB2_EggHatch() {
    let mut species: u16 = 0;
    let mut gender: u8 = 0;
    let mut personality: u32 = 0;
    match crate::gl!((sEggHatchData.r()).state) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(
                (sEggHatchData.r()).eggSpriteId = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_Egg),
                    EGG_X,
                    EGG_Y,
                    5,
                )
            );
            ShowBg(0);
            ShowBg(1);
            crate::gl!((sEggHatchData.r()).state += 1);
            CreateTask(Some(Task_EggHatchPlayBGM), 5);
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                FillWindowPixelBuffer(crate::gl!((sEggHatchData.r()).windowId), 0);
                crate::gl!((sEggHatchData.r()).delayTimer = 0);
                crate::gl!((sEggHatchData.r()).state += 1);
            }
        }
        2 => {
            if ({
                crate::gl!((sEggHatchData.r()).delayTimer += 1);
                crate::gl!((sEggHatchData.r()).delayTimer)
            }) > 30
            {
                crate::gl!((sEggHatchData.r()).state += 1);
                {
                    let gl_i1 = crate::gl!((sEggHatchData.r()).eggSpriteId);
                    crate::gl!(gSprites[gl_i1].callback = Some(SpriteCB_Egg_Shake1))
                };
            }
        }
        3 => {
            if ({
                let gl_i2 = crate::gl!((sEggHatchData.r()).eggSpriteId);
                crate::gl!(gSprites[gl_i2].callback)
            }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                species = GetMonData2(
                    {
                        let gl_i3 = crate::gl!((sEggHatchData.r()).eggPartyId);
                        crate::gl!(&gPlayerParty[gl_i3])
                    },
                    MON_DATA_SPECIES,
                ) as u16;
                DoMonFrontSpriteAnimation(
                    {
                        let gl_i4 = crate::gl!((sEggHatchData.r()).monSpriteId);
                        crate::global::Loan::to(crate::gl!(&gSprites[gl_i4]))
                    },
                    species,
                    FALSE,
                    1,
                );
                crate::gl!((sEggHatchData.r()).state += 1);
            }
        }
        4 => {
            if ({
                let gl_i5 = crate::gl!((sEggHatchData.r()).monSpriteId);
                crate::gl!(gSprites[gl_i5].callback)
            }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                crate::gl!((sEggHatchData.r()).state += 1);
            }
        }
        5 => {
            GetMonNickname2(
                {
                    let gl_i6 = crate::gl!((sEggHatchData.r()).eggPartyId);
                    crate::gl!(&gPlayerParty[gl_i6])
                },
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_HatchedFromEgg),
            );
            EggHatchPrintMessage(
                crate::gl!((sEggHatchData.r()).windowId),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                0,
                3,
                TEXT_SKIP_DRAW,
            );
            PlayFanfare(MUS_EVOLVED);
            crate::gl!((sEggHatchData.r()).state += 1);
            PutWindowTilemap(crate::gl!((sEggHatchData.r()).windowId));
            CopyWindowToVram(crate::gl!((sEggHatchData.r()).windowId), COPYWIN_FULL);
        }
        6 => {
            if IsFanfareTaskInactive() != 0 {
                crate::gl!((sEggHatchData.r()).state += 1);
            }
        }
        7 => {
            if IsFanfareTaskInactive() != 0 {
                crate::gl!((sEggHatchData.r()).state += 1);
            }
        }
        8 => {
            GetMonNickname2(
                {
                    let gl_i7 = crate::gl!((sEggHatchData.r()).eggPartyId);
                    crate::gl!(&gPlayerParty[gl_i7])
                },
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_NicknameHatchPrompt),
            );
            EggHatchPrintMessage(
                crate::gl!((sEggHatchData.r()).windowId),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                0,
                2,
                1,
            );
            crate::gl!((sEggHatchData.r()).state += 1);
        }
        9 => {
            if IsTextPrinterActive(crate::gl!((sEggHatchData.r()).windowId)) == 0 {
                LoadUserWindowBorderGfx(crate::gl!((sEggHatchData.r()).windowId), 0x140, 224);
                CreateYesNoMenu(
                    crate::global::Rom::of(&*sYesNoWinTemplate).link().r(),
                    0x140,
                    0xE,
                    0,
                );
                crate::gl!((sEggHatchData.r()).state += 1);
            }
        }
        10 => match Menu_ProcessInputNoWrapClearOnChoose() {
            0 => {
                GetMonNickname2(
                    {
                        let gl_i8 = crate::gl!((sEggHatchData.r()).eggPartyId);
                        crate::gl!(&gPlayerParty[gl_i8])
                    },
                    crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                );
                species = GetMonData2(
                    {
                        let gl_i9 = crate::gl!((sEggHatchData.r()).eggPartyId);
                        crate::gl!(&gPlayerParty[gl_i9])
                    },
                    MON_DATA_SPECIES,
                ) as u16;
                gender = GetMonGender({
                    let gl_i10 = crate::gl!((sEggHatchData.r()).eggPartyId);
                    crate::gl!(&gPlayerParty[gl_i10])
                });
                personality = GetMonData3(
                    {
                        let gl_i11 = crate::gl!((sEggHatchData.r()).eggPartyId);
                        crate::gl!(&gPlayerParty[gl_i11])
                    },
                    MON_DATA_PERSONALITY,
                    crate::global::Link::NULL,
                );
                DoNamingScreen(
                    NAMING_SCREEN_NICKNAME,
                    crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                    species,
                    gender as u16,
                    personality,
                    Some(EggHatchSetMonNickname),
                );
            }
            1 | MENU_B_PRESSED => {
                crate::gl!((sEggHatchData.r()).state += 1);
            }
            _ => {}
        },
        11 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sEggHatchData.r()).state += 1);
        }
        12 if crate::gl!(gPaletteFade.active()) == 0 => {
            FreeMonSpritesGfx();
            RemoveWindow(crate::gl!((sEggHatchData.r()).windowId));
            UnsetBgTilemapBuffer(0);
            UnsetBgTilemapBuffer(1);
            Free(sEggHatchData.link().cast());
            SetMainCallback2(Some(CB2_ReturnToField));
        }
        _ => {}
    }
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn SpriteCB_Egg_Shake1(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) > 20
    {
        crate::gl!(sprite.callback = Some(SpriteCB_Egg_Shake2));
        crate::gl!(sprite.data[sTimer] = 0);
    } else {
        crate::gl!(sprite.data[sSinIdx] = (crate::gl!(sprite.data[sSinIdx]) + 20) & 0xFF);
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[sSinIdx]), 1));
        if crate::gl!(sprite.data[sTimer]) == 15 {
            PlaySE(SE_BALL);
            StartSpriteAnim(sprite, EGG_ANIM_CRACKED_1);
            CreateRandomEggShardSprite();
        }
    }
}
pub(crate) fn SpriteCB_Egg_Shake2(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sDelayTimer] += 1);
        crate::gl!(sprite.data[sDelayTimer])
    }) > 30
    {
        if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) > 20
        {
            crate::gl!(sprite.callback = Some(SpriteCB_Egg_Shake3));
            crate::gl!(sprite.data[sTimer] = 0);
            crate::gl!(sprite.data[sDelayTimer] = 0);
        } else {
            crate::gl!(sprite.data[sSinIdx] = (crate::gl!(sprite.data[sSinIdx]) + 20) & 0xFF);
            crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[sSinIdx]), 2));
            if crate::gl!(sprite.data[sTimer]) == 15 {
                PlaySE(SE_BALL);
                StartSpriteAnim(sprite, EGG_ANIM_CRACKED_2);
            }
        }
    }
}
pub(crate) fn SpriteCB_Egg_Shake3(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sDelayTimer] += 1);
        crate::gl!(sprite.data[sDelayTimer])
    }) > 30
    {
        if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) > 38
        {
            crate::gl!(sprite.callback = Some(SpriteCB_Egg_WaitHatch));
            crate::gl!(sprite.data[sTimer] = 0);
            let species: u16 = GetMonData2(
                {
                    let gl_i12 = crate::gl!((sEggHatchData.r()).eggPartyId);
                    crate::gl!(&gPlayerParty[gl_i12])
                },
                MON_DATA_SPECIES,
            ) as u16;
            {
                let gl_i13 = crate::gl!((sEggHatchData.r()).monSpriteId);
                crate::gl!(gSprites[gl_i13].x2 = 0)
            };
            {
                let gl_i14 = crate::gl!((sEggHatchData.r()).monSpriteId);
                crate::gl!(gSprites[gl_i14].y2 = 0)
            };
        } else {
            crate::gl!(sprite.data[sSinIdx] = (crate::gl!(sprite.data[sSinIdx]) + 20) & 0xFF);
            crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[sSinIdx]), 2));
            if crate::gl!(sprite.data[sTimer]) == 15 {
                PlaySE(SE_BALL);
                StartSpriteAnim(sprite, EGG_ANIM_CRACKED_2);
                CreateRandomEggShardSprite();
                CreateRandomEggShardSprite();
            }
            if crate::gl!(sprite.data[sTimer]) == 30 {
                PlaySE(SE_BALL);
            }
        }
    }
}
pub(crate) fn SpriteCB_Egg_WaitHatch(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) > 50
    {
        crate::gl!(sprite.callback = Some(SpriteCB_Egg_Hatch));
        crate::gl!(sprite.data[sTimer] = 0);
    }
}
pub(crate) fn SpriteCB_Egg_Hatch(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sTimer]) == 0 {
        BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 65535);
    }
    if (crate::gl!(sprite.data[sTimer]) as u32) < 4 {
        for i in 0..4i16 {
            CreateRandomEggShardSprite();
        }
    }
    crate::gl!(sprite.data[sTimer] += 1);
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlaySE(SE_EGG_HATCH);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(SpriteCB_Egg_Reveal));
        crate::gl!(sprite.data[sTimer] = 0);
    }
}
pub(crate) fn SpriteCB_Egg_Reveal(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sTimer]) == 0 {
        crate::gl!(
            gSprites[crate::gl!((sEggHatchData.r()).monSpriteId)].set_invisible(FALSE as u16)
        );
        StartSpriteAffineAnim(
            {
                let gl_i15 = crate::gl!((sEggHatchData.r()).monSpriteId);
                crate::gl!(&gSprites[gl_i15])
            },
            BATTLER_AFFINE_EMERGE,
        );
    }
    if crate::gl!(sprite.data[sTimer]) == 8 {
        BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 65535);
    }
    if crate::gl!(sprite.data[sTimer]) <= 9 {
        {
            let gl_i16 = crate::gl!((sEggHatchData.r()).monSpriteId);
            crate::gl!(gSprites[gl_i16].y -= 1)
        };
    }
    if crate::gl!(sprite.data[sTimer]) > 40 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
    crate::gl!(sprite.data[sTimer] += 1);
}
pub(crate) fn SpriteCB_EggShard(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sDeltaX] += crate::gl!(sprite.data[sVelocX]));
    crate::gl!(sprite.data[sDeltaY] += crate::gl!(sprite.data[sVelocY]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[sDeltaX]) / 256);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[sDeltaY]) / 256);
    crate::gl!(sprite.data[sVelocY] += crate::gl!(sprite.data[sAccelY]));
    if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > crate::gl!(sprite.y) as i32 + 20
        && crate::gl!(sprite.data[sVelocY]) > 0
    {
        DestroySprite(sprite);
    }
}
fn CreateRandomEggShardSprite() {
    let velocityX: i16 = sEggShardVelocities[crate::gl!((sEggHatchData.r()).eggShardVelocityId)][0];
    let velocityY: i16 = sEggShardVelocities[crate::gl!((sEggHatchData.r()).eggShardVelocityId)][1];
    crate::gl!((sEggHatchData.r()).eggShardVelocityId += 1);
    let spriteAnimIndex: u16 = Random() % 4;
    CreateEggShardSprite(
        EGG_X as u8,
        60,
        velocityX,
        velocityY,
        100,
        spriteAnimIndex as u8,
    );
}
fn CreateEggShardSprite(
    x: u8,
    y: u8,
    velocityX: i16,
    velocityY: i16,
    acceleration: i16,
    spriteAnimIndex: u8,
) {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_EggShard),
        x as i16,
        y as i16,
        4,
    );
    {
        let gl_i17 = sVelocX;
        crate::gl!(gSprites[spriteId].data[gl_i17] = velocityX)
    };
    {
        let gl_i18 = sVelocY;
        crate::gl!(gSprites[spriteId].data[gl_i18] = velocityY)
    };
    {
        let gl_i19 = sAccelY;
        crate::gl!(gSprites[spriteId].data[gl_i19] = acceleration)
    };
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), spriteAnimIndex);
}
fn EggHatchPrintMessage(
    windowId: u8,
    string: crate::global::Loan<'_, u8>,
    x: u8,
    y: u8,
    speed: u8,
) {
    FillWindowPixelBuffer(windowId, 255);
    crate::gl!((sEggHatchData.r()).textColor[0] = 0);
    crate::gl!((sEggHatchData.r()).textColor[1] = 5);
    crate::gl!((sEggHatchData.r()).textColor[2] = 6);
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x,
        y,
        0,
        0,
        crate::global::Loan::to(crate::gl!(&(sEggHatchData.r()).textColor[0])),
        speed as i8,
        string,
    );
}
pub fn GetEggCyclesToSubtract() -> u8 {
    let count: u8 = CalculatePlayerPartyCount();
    for i in 0..count {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SANITY_IS_EGG) == 0 {
            let ability: u8 = GetMonAbility(crate::gl!(&gPlayerParty[i]));
            if ability == ABILITY_MAGMA_ARMOR || ability == ABILITY_FLAME_BODY {
                return 2;
            }
        }
    }
    1
}
#[unsafe(no_mangle)]
pub fn CountPartyAliveNonEggMons() -> u16 {
    let mut aliveNonEggMonsCount: u16 = CountStorageNonEggMons() as u16;
    aliveNonEggMonsCount += CountPartyAliveNonEggMonsExcept(PARTY_SIZE as u8) as u16;
    aliveNonEggMonsCount
}
