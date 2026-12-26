//! Translated from `src/starter_choose.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::{ChangeBgX, ChangeBgY, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ffi::gSpecialVar_Result;
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::international_string_util::{CopyMonCategoryText, GetStringCenterAlignXOffset};
use crate::menu::{
    AddTextPrinterParameterized3, ClearScheduledBgCopiesToVram, CreateYesNoMenu,
    DoScheduledBgTilemapCopiesToVram, DrawStdFrameWithCustomTileAndPalette,
    Menu_ProcessInputNoWrapClearOnChoose, ScheduleBgCopyTilemapToVram,
};
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
};
use crate::pokemon::SpeciesToNationalPokedexNum;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::{PlayCry_Normal, PlaySE};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnimIfDifferent;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeOamMatrix, LoadOam,
    ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::task::{ResetTasks, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trainer_pokemon_sprites::{
    CreateMonPicSprite_Affine, FreeAndDestroyMonPicSprite, ResetAllPicSprites,
};
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{ClearWindowTilemap, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
// The C's names for task and sprite data slots.
const tStarterSelection: usize = 0;
const sBallId: usize = 1;
const tPkmnSpriteId: usize = 1;
const tCircleSpriteId: usize = 2;
// Data tables (translate with cdata.py): gBirchBagGrass_Pal sPokeballSelection_Pal sStarterCircle_Pal gBirchBagTilemap gBirchGrassTilemap gBirchBagGrass_Gfx gPokeballSelection_Gfx sStarterCircle_Gfx sWindowTemplates sWindowTemplate_ConfirmStarter sWindowTemplate_StarterLabel sPokeballCoords sStarterLabelCoords sStarterMon sBgTemplates sTextColors sOam_Hand sOam_Pokeball sOam_StarterCircle sCursorCoords sAnim_Hand sAnim_Pokeball_Still sAnim_Pokeball_Moving sAnim_StarterCircle sAnims_Hand sAnims_Pokeball sAnims_StarterCircle sAffineAnim_StarterPokemon sAffineAnim_StarterCircle sAffineAnims_StarterPokemon sAffineAnims_StarterCircle sSpriteSheet_PokeballSelect sSpriteSheet_StarterCircle sSpritePalettes_StarterChoose sSpriteTemplate_Hand sSpriteTemplate_Pokeball sSpriteTemplate_StarterCircle

const STARTER_MON_COUNT: u16 = 3;
const STARTER_PKMN_POS_X: i16 = 120;
const STARTER_PKMN_POS_Y: i16 = 64;

static gBirchBagGrass_Gfx: Table<CArray<u32, 682>> =
    Table((&raw const crate::data::starter_choose::gBirchBagGrass_Gfx).cast());
static gBirchBagGrass_Pal: Table<CArray<u16, 32>> =
    Table((&raw const crate::data::starter_choose::gBirchBagGrass_Pal).cast());
static gBirchBagTilemap: Table<CArray<u32, 99>> =
    Table((&raw const crate::data::starter_choose::gBirchBagTilemap).cast());
static gBirchGrassTilemap: Table<CArray<u32, 126>> =
    Table((&raw const crate::data::starter_choose::gBirchGrassTilemap).cast());
static sAffineAnims_StarterPokemon: Table<*mut AffineAnimCmd> =
    Table((&raw const crate::data::starter_choose::sAffineAnims_StarterPokemon).cast());
static sBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::starter_choose::sBgTemplates).cast());
static sCursorCoords: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::starter_choose::sCursorCoords).cast());
static sPokeballCoords: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::starter_choose::sPokeballCoords).cast());
static sSpritePalettes_StarterChoose: Table<CArray<SpritePalette, 3>> =
    Table((&raw const crate::data::starter_choose::sSpritePalettes_StarterChoose).cast());
static sSpriteSheet_PokeballSelect: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::starter_choose::sSpriteSheet_PokeballSelect).cast());
static sSpriteSheet_StarterCircle: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::starter_choose::sSpriteSheet_StarterCircle).cast());
static sSpriteTemplate_Hand: Table<SpriteTemplate> =
    Table((&raw const crate::data::starter_choose::sSpriteTemplate_Hand).cast());
static sSpriteTemplate_Pokeball: Table<SpriteTemplate> =
    Table((&raw const crate::data::starter_choose::sSpriteTemplate_Pokeball).cast());
static sSpriteTemplate_StarterCircle: Table<SpriteTemplate> =
    Table((&raw const crate::data::starter_choose::sSpriteTemplate_StarterCircle).cast());
static sStarterLabelCoords: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::starter_choose::sStarterLabelCoords).cast());
static sStarterMon: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::starter_choose::sStarterMon).cast());
static sTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::starter_choose::sTextColors).cast());
static sWindowTemplate_ConfirmStarter: Table<WindowTemplate> =
    Table((&raw const crate::data::starter_choose::sWindowTemplate_ConfirmStarter).cast());
static sWindowTemplate_StarterLabel: Table<WindowTemplate> =
    Table((&raw const crate::data::starter_choose::sWindowTemplate_StarterLabel).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::starter_choose::sWindowTemplates).cast());

pub(crate) static sStarterLabelWindowId: crate::global::Global<u16> = crate::global::Global::new(0);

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
/// `GetOverworldTextboxPalettePtr` with this module's view of its types.
#[inline]
fn GetOverworldTextboxPalettePtr() -> crate::global::Link<u16> {
    // SAFETY: a table in ROM.
    crate::text_window::GetOverworldTextboxPalettePtr()
        .link()
        .cast()
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub fn GetStarterPokemon(mut chosenStarterId: u16) -> u16 {
    if chosenStarterId > STARTER_MON_COUNT {
        chosenStarterId = 0;
    }
    sStarterMon[chosenStarterId]
}
pub(crate) fn VblankCB_StarterChoose() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub fn CB2_ChooseStarter() {
    SetVBlankCallback(None);
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(VRAM as u32);
                    dmaRegs.at(2).write_volatile(0x8100c000);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(OAM);
                    dmaRegs.at(2).write_volatile(0x85000100);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(PLTT);
                    dmaRegs.at(2).write_volatile(0x81000200);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    LZ77UnCompVram(crate::global::Link::first(&gBirchBagGrass_Gfx), {
        crate::global::Link::<u8>::vram(VRAM as usize).cast()
    });
    LZ77UnCompVram(
        crate::global::Link::first(&gBirchBagTilemap),
        crate::global::Link::<u8>::vram(0x6003000),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&gBirchGrassTilemap),
        crate::global::Link::<u8>::vram(0x6003800),
    );
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 3);
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 0x2A8, 208);
    ClearScheduledBgCopiesToVram();
    ScanlineEffect_Stop();
    ResetTasks();
    ResetSpriteData();
    ResetPaletteFade();
    FreeAllSpritePalettes();
    ResetAllPicSprites();
    LoadPalette(GetOverworldTextboxPalettePtr().cast(), 224, 32);
    LoadPalette(
        crate::global::Link::first(&*gBirchBagGrass_Pal).cast(),
        0,
        64,
    );
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&sSpriteSheet_PokeballSelect[0])
            .link()
            .r(),
    );
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&sSpriteSheet_StarterCircle[0])
            .link()
            .r(),
    );
    LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes_StarterChoose));
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
    EnableInterrupts(DISPSTAT_VBLANK);
    SetVBlankCallback(Some(VblankCB_StarterChoose));
    SetMainCallback2(Some(CB2_StarterChoose));
    SetGpuReg(REG_OFFSET_WININ, 63);
    SetGpuReg(REG_OFFSET_WINOUT, 31);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 254);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 7);
    SetGpuReg(REG_OFFSET_DISPCNT, 12352);
    ShowBg(0);
    ShowBg(2);
    ShowBg(3);
    let taskId: u8 = CreateTask(Some(Task_StarterChoose), 0);
    task_set(taskId, 0, 1);
    let mut spriteId: u8 = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Hand), 120, 56, 2);
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
        sPokeballCoords[0][0] as i16,
        sPokeballCoords[0][1] as i16,
        2,
    );
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    {
        let gl_i0 = sBallId;
        crate::gl!(gSprites[spriteId].data[gl_i0] = 0)
    };
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
        sPokeballCoords[1][0] as i16,
        sPokeballCoords[1][1] as i16,
        2,
    );
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    {
        let gl_i1 = sBallId;
        crate::gl!(gSprites[spriteId].data[gl_i1] = 1)
    };
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
        sPokeballCoords[2][0] as i16,
        sPokeballCoords[2][1] as i16,
        2,
    );
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    {
        let gl_i2 = sBallId;
        crate::gl!(gSprites[spriteId].data[gl_i2] = 2)
    };
    sStarterLabelWindowId.set(WINDOW_NONE as u16);
}
pub(crate) fn CB2_StarterChoose() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn Task_StarterChoose(taskId: u8) {
    CreateStarterPokemonLabel(task_get(taskId, tStarterSelection) as u8);
    DrawStdFrameWithCustomTileAndPalette(0, 0, 0x2A8, 0xD);
    AddTextPrinterParameterized(
        0,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_BirchInTrouble),
        0,
        1,
        0,
        None,
    );
    PutWindowTilemap(0);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(Task_HandleStarterChooseInput));
}
pub(crate) fn Task_HandleStarterChooseInput(taskId: u8) {
    let selection: u8 = task_get(taskId, tStarterSelection) as u8;
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        ClearStarterLabel();
        let mut spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_StarterCircle),
            sPokeballCoords[selection][0] as i16,
            sPokeballCoords[selection][1] as i16,
            1,
        );
        task_set(taskId, tCircleSpriteId, spriteId as i16);
        spriteId = CreatePokemonFrontSprite(
            GetStarterPokemon(task_get(taskId, tStarterSelection) as u16),
            sPokeballCoords[selection][0],
            sPokeballCoords[selection][1],
        );
        crate::gl!(
            gSprites[spriteId].affineAnims = unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((&raw const *sAffineAnims_StarterPokemon).cast())
            }
        );
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_StarterPokemon));
        task_set(taskId, tPkmnSpriteId, spriteId as i16);
        task_set_func(taskId, Some(Task_WaitForStarterSprite));
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 && selection > 0 {
        task_set(
            taskId,
            tStarterSelection,
            task_get(taskId, tStarterSelection) - 1,
        );
        task_set_func(taskId, Some(Task_MoveStarterChooseCursor));
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 && selection < 2 {
        task_set(
            taskId,
            tStarterSelection,
            task_get(taskId, tStarterSelection) + 1,
        );
        task_set_func(taskId, Some(Task_MoveStarterChooseCursor));
    }
}
pub(crate) fn Task_WaitForStarterSprite(taskId: u8) {
    if crate::gl!(gSprites[task_get(taskId, tCircleSpriteId)].affineAnimEnded()) != 0
        && ({
            let gl_i3 = task_get(taskId, tCircleSpriteId);
            crate::gl!(gSprites[gl_i3].x)
        }) == STARTER_PKMN_POS_X
        && ({
            let gl_i4 = task_get(taskId, tCircleSpriteId);
            crate::gl!(gSprites[gl_i4].y)
        }) == STARTER_PKMN_POS_Y
    {
        task_set_func(taskId, Some(Task_AskConfirmStarter));
    }
}
pub(crate) fn Task_AskConfirmStarter(taskId: u8) {
    PlayCry_Normal(
        GetStarterPokemon(task_get(taskId, tStarterSelection) as u16),
        0,
    );
    FillWindowPixelBuffer(0, 17);
    AddTextPrinterParameterized(
        0,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_ConfirmStarterChoice),
        0,
        1,
        0,
        None,
    );
    ScheduleBgCopyTilemapToVram(0);
    CreateYesNoMenu(
        crate::global::Rom::of(&*sWindowTemplate_ConfirmStarter)
            .link()
            .r(),
        0x2A8,
        0xD,
        0,
    );
    task_set_func(taskId, Some(Task_HandleConfirmStarterInput));
}
pub(crate) fn Task_HandleConfirmStarterInput(taskId: u8) {
    let mut spriteId: u8 = 0;
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            gSpecialVar_Result.set(task_get(taskId, tStarterSelection) as u16);
            ResetAllPicSprites();
            SetMainCallback2(crate::gl!(gMain.savedCallback));
        }
        1 | MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            spriteId = task_get(taskId, tPkmnSpriteId) as u8;
            FreeOamMatrix(crate::gl!(gSprites[spriteId].oam.matrixNum()) as u8);
            FreeAndDestroyMonPicSprite(spriteId as u16);
            spriteId = task_get(taskId, tCircleSpriteId) as u8;
            FreeOamMatrix(crate::gl!(gSprites[spriteId].oam.matrixNum()) as u8);
            DestroySprite(crate::gl!(&gSprites[spriteId]));
            task_set_func(taskId, Some(Task_DeclineStarter));
        }
        _ => {}
    }
}
pub(crate) fn Task_DeclineStarter(taskId: u8) {
    task_set_func(taskId, Some(Task_StarterChoose));
}
fn CreateStarterPokemonLabel(selection: u8) {
    let mut categoryText: CArray<u8, 32> = zeroed();
    let species: u16 = GetStarterPokemon(selection as u16);
    CopyMonCategoryText(
        SpeciesToNationalPokedexNum(species) as i32,
        crate::global::Loan::items(&mut categoryText),
    );
    let speciesName: crate::global::Loan<'_, u8> = {
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species],
        )
    };
    let mut winTemplate: WindowTemplate = *sWindowTemplate_StarterLabel;
    winTemplate.tilemapLeft = sStarterLabelCoords[selection][0];
    winTemplate.tilemapTop = sStarterLabelCoords[selection][1];
    sStarterLabelWindowId.set(AddWindow(&winTemplate));
    FillWindowPixelBuffer(sStarterLabelWindowId.get() as u8, 0);
    let mut width: i32 = GetStringCenterAlignXOffset(
        FONT_NARROW as i32,
        crate::global::Loan::items(&mut categoryText).rom(),
        0x68,
    );
    AddTextPrinterParameterized3(
        sStarterLabelWindowId.get() as u8,
        FONT_NARROW,
        width as u8,
        1,
        crate::global::Link::first(&sTextColors),
        0,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(categoryText.as_mut_ptr())
        },
    );
    width = GetStringCenterAlignXOffset(FONT_NORMAL as i32, speciesName.rom(), 0x68);
    AddTextPrinterParameterized3(
        sStarterLabelWindowId.get() as u8,
        FONT_NORMAL,
        width as u8,
        17,
        crate::global::Link::first(&sTextColors),
        0,
        speciesName,
    );
    PutWindowTilemap(sStarterLabelWindowId.get() as u8);
    ScheduleBgCopyTilemapToVram(0);
    let labelLeft: u8 = sStarterLabelCoords[selection][0] * 8 - 4;
    let labelRight: u8 = (sStarterLabelCoords[selection][0] + 13) * 8 + 4;
    let labelTop: u8 = sStarterLabelCoords[selection][1] * 8;
    let labelBottom: u8 = (sStarterLabelCoords[selection][1] + 4) * 8;
    SetGpuReg(
        REG_OFFSET_WIN0H,
        (labelLeft as u16) << 8 | labelRight as u16,
    );
    SetGpuReg(
        REG_OFFSET_WIN0V,
        (labelTop as u16) << 8 | labelBottom as u16,
    );
}
fn ClearStarterLabel() {
    FillWindowPixelBuffer(sStarterLabelWindowId.get() as u8, 0);
    ClearWindowTilemap(sStarterLabelWindowId.get() as u8);
    RemoveWindow(sStarterLabelWindowId.get() as u8);
    sStarterLabelWindowId.set(WINDOW_NONE as u16);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    ScheduleBgCopyTilemapToVram(0);
}
pub(crate) fn Task_MoveStarterChooseCursor(taskId: u8) {
    ClearStarterLabel();
    task_set_func(taskId, Some(Task_CreateStarterLabel));
}
pub(crate) fn Task_CreateStarterLabel(taskId: u8) {
    CreateStarterPokemonLabel(task_get(taskId, tStarterSelection) as u8);
    task_set_func(taskId, Some(Task_HandleStarterChooseInput));
}
fn CreatePokemonFrontSprite(species: u16, x: u8, y: u8) -> u8 {
    let spriteId: u8 = CreateMonPicSprite_Affine(
        species,
        SHINY_ODDS,
        0,
        MON_PIC_AFFINE_FRONT,
        x as i16,
        y as i16,
        14,
        TAG_NONE,
    ) as u8;
    crate::gl!(gSprites[spriteId].oam.set_priority(0));
    spriteId
}
pub(crate) fn SpriteCB_SelectionHand(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = sCursorCoords[task_get(crate::gl!(sprite.data[0]), 0)][0] as i16);
    crate::gl!(sprite.y = sCursorCoords[task_get(crate::gl!(sprite.data[0]), 0)][1] as i16);
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), 8));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.data[1]) as u8 as i16 + 4);
}
pub(crate) fn SpriteCB_Pokeball(sprite: &crate::global::Global<Sprite>) {
    if task_get(crate::gl!(sprite.data[0]), 0) == crate::gl!(sprite.data[sBallId]) {
        StartSpriteAnimIfDifferent(sprite, 1);
    } else {
        StartSpriteAnimIfDifferent(sprite, 0);
    }
}
pub(crate) fn SpriteCB_StarterPokemon(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x) > STARTER_PKMN_POS_X {
        crate::gl!(sprite.x -= 4);
    }
    if crate::gl!(sprite.x) < STARTER_PKMN_POS_X {
        crate::gl!(sprite.x += 4);
    }
    if crate::gl!(sprite.y) > STARTER_PKMN_POS_Y {
        crate::gl!(sprite.y -= 2);
    }
    if crate::gl!(sprite.y) < STARTER_PKMN_POS_Y {
        crate::gl!(sprite.y += 2);
    }
}
