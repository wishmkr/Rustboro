//! Translated from `src/pokedex.c` by tools/rustport/c2rs.py.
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
    unused_labels,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{CopyBgTilemapBufferToVram, HideBg, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{DisableNationalPokedex, IsNationalPokedexEnabled};
use crate::gpu_regs::{ClearGpuRegBits, EnableInterrupts, SetGpuReg};
use crate::m4a::{gMPlayInfo_BGM, m4aMPlayContinue, m4aMPlayStop, m4aMPlayVolumeControl};
use crate::menu::{AddTextPrinterParameterized4, DecompressAndLoadBgGfxUsingHeap};
use crate::overworld::CB2_ReturnToFieldWithOpenMenu;
use crate::palette::{
    BeginNormalPaletteFade, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::pokedex_area_screen::ShowPokedexAreaScreen;
use crate::pokedex_cry_screen::{
    CryScreenPlayButton, FreeCryScreen, LoadCryMeter, LoadCryWaveformWindow,
    UpdateCryWaveformWindow, gDexCryScreenState,
};
use crate::pokemon::{
    GetMonSpritePalFromSpeciesAndPersonality, HoennToNationalOrder, NationalPokedexNumToSpecies,
    NationalToHoennOrder, PlayerGenderToFrontTrainerPicId,
};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::{
    IsCryPlaying, IsCryPlayingOrClearCrySongs, IsSEPlaying, PlayCry_Normal,
    PlayCry_NormalNoDucking, PlaySE, StopCryAndClearCrySongs,
};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData, SetOamMatrix, gReservedSpritePaletteCount,
};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_data_ptr, task_func, task_get, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::trainer_pokemon_sprites::{
    CreateMonPicSprite_HandleDeoxys, CreateTrainerPicSprite, FreeAndDestroyMonPicSprite,
    FreeAndDestroyTrainerPicSprite, ResetAllPicSprites,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect, FreeAllWindowBuffers,
    PutWindowTilemap,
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
/// `CopyMonCategoryText` with this module's view of its types.
#[inline]
fn CopyMonCategoryText(a0: i32, a1: crate::global::Loan<'_, u8>) {
    {
        crate::international_string_util::CopyMonCategoryText(a0, a1 as _);
    }
}
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
}
/// `CopyToWindowPixelBuffer` with this module's view of its types.
#[inline]
fn CopyToWindowPixelBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    crate::window::CopyToWindowPixelBuffer(a0, a1.rom().cast(), a2, a3);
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
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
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
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringLength` with this module's view of its types.
#[inline]
fn StringLength(a0: crate::global::Loan<'_, u8>) -> u16 {
    crate::string_util::StringLength(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sTaskId: usize = 0;
const tLoadScreenTaskId: usize = 0;
const tScrolling: usize = 0;
const tState: usize = 0;
const tTopBarItem: usize = 0;
const sIsDownArrow: usize = 1;
const tDexNum: usize = 1;
const tMenuItem: usize = 1;
const tMonSpriteDone: usize = 1;
const tBgLoaded: usize = 2;
const tCursorPos_Mode: usize = 2;
const tPalTimer: usize = 2;
const tScrollOffset_Mode: usize = 3;
const tSkipCry: usize = 3;
const tCursorPos_Order: usize = 4;
const tScrollOffset_Order: usize = 5;
const tTrainerSpriteId: usize = 5;
const tCursorPos_Name: usize = 6;
const tScrollOffset_Name: usize = 7;
const tCursorPos_Color: usize = 8;
const tScrollOffset_Color: usize = 9;
const tCursorPos_TypeLeft: usize = 10;
const tScrollOffset_TypeLeft: usize = 11;
const tCursorPos_TypeRight: usize = 12;
const tOtIdLo: usize = 12;
const tOtIdHi: usize = 13;
const tScrollOffset_TypeRight: usize = 13;
const tCursorPos: usize = 14;
const tPersonalityLo: usize = 14;
const tPersonalityHi: usize = 15;
const tScrollOffset: usize = 15;
// Data tables (translate with cdata.py): gPokedexOrder_Alphabetical gPokedexOrder_Weight gPokedexOrder_Height sOamData_ScrollBar sOamData_ScrollArrow sOamData_InterfaceText sOamData_RotatingPokeBall sOamData_SeenOwnText sOamData_Dex8x16 sSpriteAnim_ScrollBar sSpriteAnim_ScrollArrow sSpriteAnim_RotatingPokeBall sSpriteAnim_StartButton sSpriteAnim_SearchText sSpriteAnim_SelectButton sSpriteAnim_MenuText sSpriteAnim_SeenText sSpriteAnim_OwnText sSpriteAnim_HoennText sSpriteAnim_NationalText sSpriteAnim_HoennSeenOwnDigit0 sSpriteAnim_HoennSeenOwnDigit1 sSpriteAnim_HoennSeenOwnDigit2 sSpriteAnim_HoennSeenOwnDigit3 sSpriteAnim_HoennSeenOwnDigit4 sSpriteAnim_HoennSeenOwnDigit5 sSpriteAnim_HoennSeenOwnDigit6 sSpriteAnim_HoennSeenOwnDigit7 sSpriteAnim_HoennSeenOwnDigit8 sSpriteAnim_HoennSeenOwnDigit9 sSpriteAnim_NationalSeenOwnDigit0 sSpriteAnim_NationalSeenOwnDigit1 sSpriteAnim_NationalSeenOwnDigit2 sSpriteAnim_NationalSeenOwnDigit3 sSpriteAnim_NationalSeenOwnDigit4 sSpriteAnim_NationalSeenOwnDigit5 sSpriteAnim_NationalSeenOwnDigit6 sSpriteAnim_NationalSeenOwnDigit7 sSpriteAnim_NationalSeenOwnDigit8 sSpriteAnim_NationalSeenOwnDigit9 sSpriteAnim_DexListStartMenuCursor sSpriteAnimTable_ScrollBar sSpriteAnimTable_ScrollArrow sSpriteAnimTable_RotatingPokeBall sSpriteAnimTable_InterfaceText sSpriteAnimTable_SeenOwnText sSpriteAnimTable_HoennNationalText sSpriteAnimTable_HoennSeenOwnNumber sSpriteAnimTable_NationalSeenOwnNumber sSpriteAnimTable_DexListStartMenuCursor sScrollBarSpriteTemplate sScrollArrowSpriteTemplate sInterfaceTextSpriteTemplate sRotatingPokeBallSpriteTemplate sSeenOwnTextSpriteTemplate sHoennNationalTextSpriteTemplate sHoennDexSeenOwnNumberSpriteTemplate sNationalDexSeenOwnNumberSpriteTemplate sDexListStartMenuCursorSpriteTemplate sInterfaceSpriteSheet sInterfaceSpritePalette sScrollMonIncrements sScrollTimers sPokedex_BgTemplate sPokemonList_WindowTemplate sText_No000 sCaughtBall_Gfx sText_TenDashes sExpandedPlaceholder_PokedexDescription gDummyPokedexText gBulbasaurPokedexText gIvysaurPokedexText gVenusaurPokedexText gCharmanderPokedexText gCharmeleonPokedexText gCharizardPokedexText gSquirtlePokedexText gWartortlePokedexText gBlastoisePokedexText gCaterpiePokedexText gMetapodPokedexText gButterfreePokedexText gWeedlePokedexText gKakunaPokedexText gBeedrillPokedexText gPidgeyPokedexText gPidgeottoPokedexText gPidgeotPokedexText gRattataPokedexText gRaticatePokedexText gSpearowPokedexText gFearowPokedexText gEkansPokedexText gArbokPokedexText gPikachuPokedexText gRaichuPokedexText gSandshrewPokedexText gSandslashPokedexText gNidoranFPokedexText gNidorinaPokedexText gNidoqueenPokedexText gNidoranMPokedexText gNidorinoPokedexText gNidokingPokedexText gClefairyPokedexText gClefablePokedexText gVulpixPokedexText gNinetalesPokedexText gJigglypuffPokedexText gWigglytuffPokedexText gZubatPokedexText gGolbatPokedexText gOddishPokedexText gGloomPokedexText gVileplumePokedexText gParasPokedexText gParasectPokedexText gVenonatPokedexText gVenomothPokedexText gDiglettPokedexText gDugtrioPokedexText gMeowthPokedexText gPersianPokedexText gPsyduckPokedexText gGolduckPokedexText gMankeyPokedexText gPrimeapePokedexText gGrowlithePokedexText gArcaninePokedexText gPoliwagPokedexText gPoliwhirlPokedexText gPoliwrathPokedexText gAbraPokedexText gKadabraPokedexText gAlakazamPokedexText gMachopPokedexText gMachokePokedexText gMachampPokedexText gBellsproutPokedexText gWeepinbellPokedexText gVictreebelPokedexText gTentacoolPokedexText gTentacruelPokedexText gGeodudePokedexText gGravelerPokedexText gGolemPokedexText gPonytaPokedexText gRapidashPokedexText gSlowpokePokedexText gSlowbroPokedexText gMagnemitePokedexText gMagnetonPokedexText gFarfetchdPokedexText gDoduoPokedexText gDodrioPokedexText gSeelPokedexText gDewgongPokedexText gGrimerPokedexText gMukPokedexText gShellderPokedexText gCloysterPokedexText gGastlyPokedexText gHaunterPokedexText gGengarPokedexText gOnixPokedexText gDrowzeePokedexText gHypnoPokedexText gKrabbyPokedexText gKinglerPokedexText gVoltorbPokedexText gElectrodePokedexText gExeggcutePokedexText gExeggutorPokedexText gCubonePokedexText gMarowakPokedexText gHitmonleePokedexText gHitmonchanPokedexText gLickitungPokedexText gKoffingPokedexText gWeezingPokedexText gRhyhornPokedexText gRhydonPokedexText gChanseyPokedexText gTangelaPokedexText gKangaskhanPokedexText gHorseaPokedexText gSeadraPokedexText gGoldeenPokedexText gSeakingPokedexText gStaryuPokedexText gStarmiePokedexText gMrMimePokedexText gScytherPokedexText gJynxPokedexText gElectabuzzPokedexText gMagmarPokedexText gPinsirPokedexText gTaurosPokedexText gMagikarpPokedexText gGyaradosPokedexText gLaprasPokedexText gDittoPokedexText gEeveePokedexText gVaporeonPokedexText gJolteonPokedexText gFlareonPokedexText gPorygonPokedexText gOmanytePokedexText gOmastarPokedexText gKabutoPokedexText gKabutopsPokedexText gAerodactylPokedexText gSnorlaxPokedexText gArticunoPokedexText gZapdosPokedexText gMoltresPokedexText gDratiniPokedexText gDragonairPokedexText gDragonitePokedexText gMewtwoPokedexText gMewPokedexText gChikoritaPokedexText gBayleefPokedexText gMeganiumPokedexText gCyndaquilPokedexText gQuilavaPokedexText gTyphlosionPokedexText gTotodilePokedexText gCroconawPokedexText gFeraligatrPokedexText gSentretPokedexText gFurretPokedexText gHoothootPokedexText gNoctowlPokedexText gLedybaPokedexText gLedianPokedexText gSpinarakPokedexText gAriadosPokedexText gCrobatPokedexText gChinchouPokedexText gLanturnPokedexText gPichuPokedexText gCleffaPokedexText gIgglybuffPokedexText gTogepiPokedexText gTogeticPokedexText gNatuPokedexText gXatuPokedexText gMareepPokedexText gFlaaffyPokedexText gAmpharosPokedexText gBellossomPokedexText gMarillPokedexText gAzumarillPokedexText gSudowoodoPokedexText gPolitoedPokedexText gHoppipPokedexText gSkiploomPokedexText gJumpluffPokedexText gAipomPokedexText gSunkernPokedexText gSunfloraPokedexText gYanmaPokedexText gWooperPokedexText gQuagsirePokedexText gEspeonPokedexText gUmbreonPokedexText gMurkrowPokedexText gSlowkingPokedexText gMisdreavusPokedexText gUnownPokedexText gWobbuffetPokedexText gGirafarigPokedexText gPinecoPokedexText gForretressPokedexText gDunsparcePokedexText gGligarPokedexText gSteelixPokedexText gSnubbullPokedexText gGranbullPokedexText gQwilfishPokedexText gScizorPokedexText gShucklePokedexText gHeracrossPokedexText gSneaselPokedexText gTeddiursaPokedexText gUrsaringPokedexText gSlugmaPokedexText gMagcargoPokedexText gSwinubPokedexText gPiloswinePokedexText gCorsolaPokedexText gRemoraidPokedexText gOctilleryPokedexText gDelibirdPokedexText gMantinePokedexText gSkarmoryPokedexText gHoundourPokedexText gHoundoomPokedexText gKingdraPokedexText gPhanpyPokedexText gDonphanPokedexText gPorygon2PokedexText gStantlerPokedexText gSmearglePokedexText gTyroguePokedexText gHitmontopPokedexText gSmoochumPokedexText gElekidPokedexText gMagbyPokedexText gMiltankPokedexText gBlisseyPokedexText gRaikouPokedexText gEnteiPokedexText gSuicunePokedexText gLarvitarPokedexText gPupitarPokedexText gTyranitarPokedexText gLugiaPokedexText gHoOhPokedexText gCelebiPokedexText gTreeckoPokedexText gGrovylePokedexText gSceptilePokedexText gTorchicPokedexText gCombuskenPokedexText gBlazikenPokedexText gMudkipPokedexText gMarshtompPokedexText gSwampertPokedexText gPoochyenaPokedexText gMightyenaPokedexText gZigzagoonPokedexText gLinoonePokedexText gWurmplePokedexText gSilcoonPokedexText gBeautiflyPokedexText gCascoonPokedexText gDustoxPokedexText gLotadPokedexText gLombrePokedexText gLudicoloPokedexText gSeedotPokedexText gNuzleafPokedexText gShiftryPokedexText gTaillowPokedexText gSwellowPokedexText gWingullPokedexText gPelipperPokedexText gRaltsPokedexText gKirliaPokedexText gGardevoirPokedexText gSurskitPokedexText gMasquerainPokedexText gShroomishPokedexText gBreloomPokedexText gSlakothPokedexText gVigorothPokedexText gSlakingPokedexText gNincadaPokedexText gNinjaskPokedexText gShedinjaPokedexText gWhismurPokedexText gLoudredPokedexText gExploudPokedexText gMakuhitaPokedexText gHariyamaPokedexText gAzurillPokedexText gNosepassPokedexText gSkittyPokedexText gDelcattyPokedexText gSableyePokedexText gMawilePokedexText gAronPokedexText gLaironPokedexText gAggronPokedexText gMedititePokedexText gMedichamPokedexText gElectrikePokedexText gManectricPokedexText gPluslePokedexText gMinunPokedexText gVolbeatPokedexText gIllumisePokedexText gRoseliaPokedexText gGulpinPokedexText gSwalotPokedexText gCarvanhaPokedexText gSharpedoPokedexText gWailmerPokedexText gWailordPokedexText gNumelPokedexText gCameruptPokedexText gTorkoalPokedexText gSpoinkPokedexText gGrumpigPokedexText gSpindaPokedexText gTrapinchPokedexText gVibravaPokedexText gFlygonPokedexText gCacneaPokedexText gCacturnePokedexText gSwabluPokedexText gAltariaPokedexText gZangoosePokedexText gSeviperPokedexText gLunatonePokedexText gSolrockPokedexText gBarboachPokedexText gWhiscashPokedexText gCorphishPokedexText gCrawdauntPokedexText gBaltoyPokedexText gClaydolPokedexText gLileepPokedexText gCradilyPokedexText gAnorithPokedexText gArmaldoPokedexText gFeebasPokedexText gMiloticPokedexText gCastformPokedexText gKecleonPokedexText gShuppetPokedexText gBanettePokedexText gDuskullPokedexText gDusclopsPokedexText gTropiusPokedexText gChimechoPokedexText gAbsolPokedexText gWynautPokedexText gSnoruntPokedexText gGlaliePokedexText gSphealPokedexText gSealeoPokedexText gWalreinPokedexText gClamperlPokedexText gHuntailPokedexText gGorebyssPokedexText gRelicanthPokedexText gLuvdiscPokedexText gBagonPokedexText gShelgonPokedexText gSalamencePokedexText gBeldumPokedexText gMetangPokedexText gMetagrossPokedexText gRegirockPokedexText gRegicePokedexText gRegisteelPokedexText gLatiasPokedexText gLatiosPokedexText gKyogrePokedexText gGroudonPokedexText gRayquazaPokedexText gJirachiPokedexText gDeoxysPokedexText gPokedexEntries sSizeScreenSilhouette_Pal sInfoScreen_BgTemplate sInfoScreen_WindowTemplates sNewEntryInfoScreen_BgTemplate sNewEntryInfoScreen_WindowTemplates sText_TenDashes2 gMonFootprintTable sLetterSearchRanges sSearchMenuTopBarItems sSearchMenuItems sSearchMovementMap_SearchNatDex sSearchMovementMap_ShiftNatDex sSearchMovementMap_SearchHoennDex sSearchMovementMap_ShiftHoennDex sDexModeOptions sDexOrderOptions sDexSearchNameOptions sDexSearchColorOptions sDexSearchTypeOptions sPokedexModes sOrderOptions sDexSearchTypeIds sSearchOptions sSearchMenu_BgTemplate sSearchMenu_WindowTemplate

/// `struct PokedexView`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokedexView {
    pub pokedexList: CArray<PokedexListItem, 387>,
    pub pokemonListCount: u16,
    pub selectedPokemon: u16,
    pub selectedPokemonBackup: u16,
    pub dexMode: u16,
    pub dexModeBackup: u16,
    pub dexOrder: u16,
    pub dexOrderBackup: u16,
    pub seenCount: u16,
    pub ownCount: u16,
    pub monSpriteIds: CArray<u16, 4>,
    pub selectedMonSpriteId: u16,
    pub pokeBallRotationStep: u16,
    pub pokeBallRotationBackup: u16,
    pub pokeBallRotation: u8,
    pub initialVOffset: u8,
    pub scrollTimer: u8,
    pub scrollDirection: u8,
    pub listVOffset: i16,
    pub listMovingVOffset: i16,
    pub scrollMonIncrement: u16,
    pub maxScrollTimer: u16,
    pub scrollSpeed: u16,
    pub unkArr1: CArray<u16, 4>,
    pub filler: CArray<u8, 8>,
    pub currentPage: u8,
    pub currentPageBackup: u8,
    bits_1612: u8,
    pub selectedScreen: u8,
    pub screenSwitchState: u8,
    pub menuIsOpen: u8,
    pub menuCursorPos: u16,
    pub menuY: i16,
    pub unkArr2: CArray<u8, 8>,
    pub unkArr3: CArray<u8, 8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokedexView {}

impl PokedexView {
    #[inline(always)]
    pub fn isSearchResults(&self) -> u8 {
        ((self.bits_1612 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_isSearchResults(&mut self, v: u8) {
        self.bits_1612 = (self.bits_1612 & !(0x1 << 0)) | (v & 0x1);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for PokedexView {}

unsafe impl Sync for PokedexView {}

/// `struct PokedexListItem`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PokedexListItem {
    pub dexNum: u16,
    bits_2: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokedexListItem {}

impl PokedexListItem {
    #[inline(always)]
    pub fn seen(&self) -> u16 {
        ((self.bits_2 as u32) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_seen(&mut self, v: u16) {
        self.bits_2 = (self.bits_2 & !(0x1 << 0)) | (v as u8 & 0x1);
    }
    #[inline(always)]
    pub fn owned(&self) -> u16 {
        ((self.bits_2 as u32 >> 1) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_owned(&mut self, v: u16) {
        self.bits_2 = (self.bits_2 & !(0x1 << 1)) | ((v as u8 & 0x1) << 1);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for PokedexListItem {}

unsafe impl Sync for PokedexListItem {}

/// `struct SearchOptionText`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchOptionText {
    pub description: crate::global::Link<u8>,
    pub title: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SearchOptionText {}

unsafe impl Sync for SearchOptionText {}

/// `struct SearchMenuItem`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMenuItem {
    pub description: crate::global::Link<u8>,
    pub titleBgX: u8,
    pub titleBgY: u8,
    pub titleBgWidth: u8,
    pub selectionBgX: u8,
    pub selectionBgY: u8,
    pub selectionBgWidth: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SearchMenuItem {}

unsafe impl Sync for SearchMenuItem {}

/// `struct SearchMenuTopBarItem`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMenuTopBarItem {
    pub description: crate::global::Link<u8>,
    pub highlightX: u8,
    pub highlightY: u8,
    pub highlightWidth: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SearchMenuTopBarItem {}

unsafe impl Sync for SearchMenuTopBarItem {}

/// `struct SearchOption`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchOption {
    pub texts: crate::global::Link<SearchOptionText>,
    pub taskDataCursorPos: u8,
    pub taskDataScrollOffset: u8,
    pub numOptions: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SearchOption {}

unsafe impl Sync for SearchOption {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokedexView>() == 1636);
    assert!(offset_of!(PokedexView, pokedexList) == 0);
    assert!(offset_of!(PokedexView, pokemonListCount) == 1548);
    assert!(offset_of!(PokedexView, selectedPokemon) == 1550);
    assert!(offset_of!(PokedexView, selectedPokemonBackup) == 1552);
    assert!(offset_of!(PokedexView, dexMode) == 1554);
    assert!(offset_of!(PokedexView, dexModeBackup) == 1556);
    assert!(offset_of!(PokedexView, dexOrder) == 1558);
    assert!(offset_of!(PokedexView, dexOrderBackup) == 1560);
    assert!(offset_of!(PokedexView, seenCount) == 1562);
    assert!(offset_of!(PokedexView, ownCount) == 1564);
    assert!(offset_of!(PokedexView, monSpriteIds) == 1566);
    assert!(offset_of!(PokedexView, selectedMonSpriteId) == 1574);
    assert!(offset_of!(PokedexView, pokeBallRotationStep) == 1576);
    assert!(offset_of!(PokedexView, pokeBallRotationBackup) == 1578);
    assert!(offset_of!(PokedexView, pokeBallRotation) == 1580);
    assert!(offset_of!(PokedexView, initialVOffset) == 1581);
    assert!(offset_of!(PokedexView, scrollTimer) == 1582);
    assert!(offset_of!(PokedexView, scrollDirection) == 1583);
    assert!(offset_of!(PokedexView, listVOffset) == 1584);
    assert!(offset_of!(PokedexView, listMovingVOffset) == 1586);
    assert!(offset_of!(PokedexView, scrollMonIncrement) == 1588);
    assert!(offset_of!(PokedexView, maxScrollTimer) == 1590);
    assert!(offset_of!(PokedexView, scrollSpeed) == 1592);
    assert!(offset_of!(PokedexView, unkArr1) == 1594);
    assert!(offset_of!(PokedexView, filler) == 1602);
    assert!(offset_of!(PokedexView, currentPage) == 1610);
    assert!(offset_of!(PokedexView, currentPageBackup) == 1611);
    assert!(offset_of!(PokedexView, bits_1612) == 1612);
    assert!(offset_of!(PokedexView, selectedScreen) == 1613);
    assert!(offset_of!(PokedexView, screenSwitchState) == 1614);
    assert!(offset_of!(PokedexView, menuIsOpen) == 1615);
    assert!(offset_of!(PokedexView, menuCursorPos) == 1616);
    assert!(offset_of!(PokedexView, menuY) == 1618);
    assert!(offset_of!(PokedexView, unkArr2) == 1620);
    assert!(offset_of!(PokedexView, unkArr3) == 1628);
    assert!(size_of::<PokedexListItem>() == 4);
    assert!(offset_of!(PokedexListItem, dexNum) == 0);
    assert!(offset_of!(PokedexListItem, bits_2) == 2);
    assert!(size_of::<SearchOptionText>() == 8);
    assert!(offset_of!(SearchOptionText, description) == 0);
    assert!(offset_of!(SearchOptionText, title) == 4);
    assert!(size_of::<SearchMenuItem>() == 12);
    assert!(offset_of!(SearchMenuItem, description) == 0);
    assert!(offset_of!(SearchMenuItem, titleBgX) == 4);
    assert!(offset_of!(SearchMenuItem, titleBgY) == 5);
    assert!(offset_of!(SearchMenuItem, titleBgWidth) == 6);
    assert!(offset_of!(SearchMenuItem, selectionBgX) == 7);
    assert!(offset_of!(SearchMenuItem, selectionBgY) == 8);
    assert!(offset_of!(SearchMenuItem, selectionBgWidth) == 9);
    assert!(size_of::<SearchMenuTopBarItem>() == 8);
    assert!(offset_of!(SearchMenuTopBarItem, description) == 0);
    assert!(offset_of!(SearchMenuTopBarItem, highlightX) == 4);
    assert!(offset_of!(SearchMenuTopBarItem, highlightY) == 5);
    assert!(offset_of!(SearchMenuTopBarItem, highlightWidth) == 6);
    assert!(size_of::<SearchOption>() == 8);
    assert!(offset_of!(SearchOption, texts) == 0);
    assert!(offset_of!(SearchOption, taskDataCursorPos) == 4);
    assert!(offset_of!(SearchOption, taskDataScrollOffset) == 5);
    assert!(offset_of!(SearchOption, numOptions) == 6);
};

const AREA_SCREEN: u8 = 0;
const CANCEL_SCREEN: u8 = 3;
const CRY_SCREEN: u8 = 1;
const FOOTPRINT_COLOR_IDX: u8 = 2;
const LIST_SCROLL_STEP: u16 = 16;
const MAX_MONS_ON_SCREEN: u16 = 4;
const MAX_SEARCH_PARAM_CURSOR_POS: u16 = 5;
const MAX_SEARCH_PARAM_ON_SCREEN: u16 = 6;
const MON_PAGE_X: i16 = 48;
const MON_PAGE_Y: i16 = 56;
const NUM_FOOTPRINT_TILES: i32 = 4;
const ORDER_ALPHABETICAL: u16 = 1;
const ORDER_HEAVIEST: u16 = 2;
const ORDER_LIGHTEST: u16 = 3;
const ORDER_NUMERICAL: u16 = 0;
const ORDER_SMALLEST: u16 = 5;
const ORDER_TALLEST: u16 = 4;
const PAGE_AREA: u8 = 5;
const PAGE_CRY: u8 = 6;
const PAGE_INFO: u8 = 1;
const PAGE_MAIN: u8 = 0;
const PAGE_SEARCH: u8 = 2;
const PAGE_SEARCH_RESULTS: u8 = 3;
const PAGE_SIZE: u8 = 7;
const POKEBALL_ROTATION_BOTTOM: u8 = 48;
const POKEBALL_ROTATION_TOP: u8 = 64;
const SCREEN_COUNT: u8 = 4;
const SEARCH_COLOR: u8 = 1;
const SEARCH_COUNT: i32 = 7;
const SEARCH_MODE: u8 = 5;
const SEARCH_NAME: u8 = 0;
const SEARCH_OK: i16 = 6;
const SEARCH_ORDER: u8 = 4;
const SEARCH_TOPBAR_CANCEL: u8 = 2;
const SEARCH_TOPBAR_COUNT: i32 = 3;
const SEARCH_TOPBAR_SEARCH: u8 = 0;
const SEARCH_TOPBAR_SHIFT: u8 = 1;
const SEARCH_TYPE_LEFT: u8 = 2;
const SEARCH_TYPE_RIGHT: u8 = 3;
const SIZE_SCREEN: u8 = 2;
const WIN_CRY_WAVE: u8 = 2;
const WIN_FOOTPRINT: u8 = 1;
const WIN_INFO: u8 = 0;
const WIN_VU_METER: u8 = 3;

pub(crate) static gMonFootprintTable: Table<CArray<crate::global::Link<u8>, 413>> =
    Table((&raw const crate::data::pokedex::gMonFootprintTable).cast());
static gPokedexEntries: Table<CArray<PokedexEntry, 387>> =
    Table((&raw const crate::data::pokedex::gPokedexEntries).cast());
static gPokedexOrder_Alphabetical: Table<CArray<u16, 411>> =
    Table((&raw const crate::data::pokedex::gPokedexOrder_Alphabetical).cast());
static gPokedexOrder_Height: Table<CArray<u16, 386>> =
    Table((&raw const crate::data::pokedex::gPokedexOrder_Height).cast());
static gPokedexOrder_Weight: Table<CArray<u16, 386>> =
    Table((&raw const crate::data::pokedex::gPokedexOrder_Weight).cast());
static sCaughtBall_Gfx: Table<CArray<u8, 64>> =
    Table((&raw const crate::data::pokedex::sCaughtBall_Gfx).cast());
static sDexListStartMenuCursorSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sDexListStartMenuCursorSpriteTemplate).cast());
static sDexModeOptions: Table<CArray<SearchOptionText, 3>> =
    Table((&raw const crate::data::pokedex::sDexModeOptions).cast());
static sDexOrderOptions: Table<CArray<SearchOptionText, 7>> =
    Table((&raw const crate::data::pokedex::sDexOrderOptions).cast());
static sDexSearchColorOptions: Table<CArray<SearchOptionText, 12>> =
    Table((&raw const crate::data::pokedex::sDexSearchColorOptions).cast());
static sDexSearchNameOptions: Table<CArray<SearchOptionText, 11>> =
    Table((&raw const crate::data::pokedex::sDexSearchNameOptions).cast());
static sDexSearchTypeIds: Table<CArray<u8, 18>> =
    Table((&raw const crate::data::pokedex::sDexSearchTypeIds).cast());
static sDexSearchTypeOptions: Table<CArray<SearchOptionText, 19>> =
    Table((&raw const crate::data::pokedex::sDexSearchTypeOptions).cast());
static sExpandedPlaceholder_PokedexDescription: Table<CArray<u8, 1>> =
    Table((&raw const crate::data::pokedex::sExpandedPlaceholder_PokedexDescription).cast());
static sHoennDexSeenOwnNumberSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sHoennDexSeenOwnNumberSpriteTemplate).cast());
static sHoennNationalTextSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sHoennNationalTextSpriteTemplate).cast());
static sInfoScreen_BgTemplate: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::pokedex::sInfoScreen_BgTemplate).cast());
static sInfoScreen_WindowTemplates: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::pokedex::sInfoScreen_WindowTemplates).cast());
static sInterfaceSpritePalette: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::pokedex::sInterfaceSpritePalette).cast());
static sInterfaceSpriteSheet: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::pokedex::sInterfaceSpriteSheet).cast());
static sInterfaceTextSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sInterfaceTextSpriteTemplate).cast());
static sLetterSearchRanges: Table<CArray<CArray<u8, 4>, 10>> =
    Table((&raw const crate::data::pokedex::sLetterSearchRanges).cast());
static sNationalDexSeenOwnNumberSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sNationalDexSeenOwnNumberSpriteTemplate).cast());
static sNewEntryInfoScreen_BgTemplate: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::pokedex::sNewEntryInfoScreen_BgTemplate).cast());
static sNewEntryInfoScreen_WindowTemplates: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::pokedex::sNewEntryInfoScreen_WindowTemplates).cast());
static sOrderOptions: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::pokedex::sOrderOptions).cast());
static sPokedexModes: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::pokedex::sPokedexModes).cast());
static sPokedex_BgTemplate: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::pokedex::sPokedex_BgTemplate).cast());
static sPokemonList_WindowTemplate: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::pokedex::sPokemonList_WindowTemplate).cast());
static sRotatingPokeBallSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sRotatingPokeBallSpriteTemplate).cast());
static sScrollArrowSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sScrollArrowSpriteTemplate).cast());
static sScrollBarSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sScrollBarSpriteTemplate).cast());
static sScrollMonIncrements: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::pokedex::sScrollMonIncrements).cast());
static sScrollTimers: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::pokedex::sScrollTimers).cast());
static sSearchMenuItems: Table<CArray<SearchMenuItem, 7>> =
    Table((&raw const crate::data::pokedex::sSearchMenuItems).cast());
static sSearchMenuTopBarItems: Table<CArray<SearchMenuTopBarItem, 3>> =
    Table((&raw const crate::data::pokedex::sSearchMenuTopBarItems).cast());
static sSearchMenu_BgTemplate: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::pokedex::sSearchMenu_BgTemplate).cast());
static sSearchMenu_WindowTemplate: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::pokedex::sSearchMenu_WindowTemplate).cast());
static sSearchMovementMap_SearchHoennDex: Table<CArray<CArray<u8, 4>, 7>> =
    Table((&raw const crate::data::pokedex::sSearchMovementMap_SearchHoennDex).cast());
static sSearchMovementMap_SearchNatDex: Table<CArray<CArray<u8, 4>, 7>> =
    Table((&raw const crate::data::pokedex::sSearchMovementMap_SearchNatDex).cast());
static sSearchMovementMap_ShiftHoennDex: Table<CArray<CArray<u8, 4>, 7>> =
    Table((&raw const crate::data::pokedex::sSearchMovementMap_ShiftHoennDex).cast());
static sSearchMovementMap_ShiftNatDex: Table<CArray<CArray<u8, 4>, 7>> =
    Table((&raw const crate::data::pokedex::sSearchMovementMap_ShiftNatDex).cast());
static sSearchOptions: Table<CArray<SearchOption, 6>> =
    Table((&raw const crate::data::pokedex::sSearchOptions).cast());
static sSeenOwnTextSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex::sSeenOwnTextSpriteTemplate).cast());
static sSizeScreenSilhouette_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokedex::sSizeScreenSilhouette_Pal).cast());
static sText_No000: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::pokedex::sText_No000).cast());
static sText_TenDashes: Table<CArray<u8, 11>> =
    Table((&raw const crate::data::pokedex::sText_TenDashes).cast());
static sText_TenDashes2: Table<CArray<u8, 11>> =
    Table((&raw const crate::data::pokedex::sText_TenDashes2).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokedexView: crate::global::Slot<PokedexView> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sLastSelectedPokemon: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokeBallRotation: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokedexListItem: crate::global::Slot<PokedexListItem> =
    crate::global::Slot::new();
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gUnusedPokedexU8: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPokedexVBlankCB: crate::global::Global<Option<fn()>> = crate::global::Global::new(None);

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
/// `GetOverworldTextboxPalettePtr` with this module's view of its types.
#[inline]
fn GetOverworldTextboxPalettePtr() -> crate::global::Link<u16> {
    // SAFETY: a table in ROM.
    crate::text_window::GetOverworldTextboxPalettePtr()
        .link()
        .cast()
}

#[unsafe(no_mangle)]
pub fn ResetPokedex() {
    sLastSelectedPokemon.set(0);
    sPokeBallRotation.set(POKEBALL_ROTATION_TOP);
    gUnusedPokedexU8.set(0);
    crate::gl!((crate::save_blocks::save2()).pokedex.mode = DEX_MODE_HOENN as u8);
    crate::gl!((crate::save_blocks::save2()).pokedex.order = 0);
    crate::gl!((crate::save_blocks::save2()).pokedex.nationalMagic = 0);
    crate::gl!((crate::save_blocks::save2()).pokedex.unknown2 = 0);
    crate::gl!((crate::save_blocks::save2()).pokedex.unownPersonality = 0);
    crate::gl!((crate::save_blocks::save2()).pokedex.spindaPersonality = 0);
    crate::gl!((crate::save_blocks::save2()).pokedex.unknown3 = 0);
    DisableNationalPokedex();
    let mut i: u16 = 0;
    while (i as i32) < 51 + (if 4 != 0 { 1 } else { 0 }) {
        crate::gl!((crate::save_blocks::save2()).pokedex.owned[i] = 0);
        crate::gl!((crate::save_blocks::save2()).pokedex.seen[i] = 0);
        crate::gl!((crate::save_blocks::save1()).seen1[i] = 0);
        crate::gl!((crate::save_blocks::save1()).seen2[i] = 0);
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn ResetPokedexScrollPositions() {
    sLastSelectedPokemon.set(0);
    sPokeBallRotation.set(POKEBALL_ROTATION_TOP);
}
pub(crate) fn VBlankCB_Pokedex() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn ResetPokedexView(pokedexView: &crate::global::Global<PokedexView>) {
    for i in 0..NATIONAL_DEX_DEOXYS {
        crate::gl!(pokedexView.pokedexList[i].dexNum = 0xFFFF);
        crate::gl!(pokedexView.pokedexList[i].set_seen(FALSE as u16));
        crate::gl!(pokedexView.pokedexList[i].set_owned(FALSE as u16));
    }
    crate::gl!(pokedexView.pokedexList[386].dexNum = 0);
    crate::gl!(pokedexView.pokedexList[386].set_seen(FALSE as u16));
    crate::gl!(pokedexView.pokedexList[386].set_owned(FALSE as u16));
    crate::gl!(pokedexView.pokemonListCount = 0);
    crate::gl!(pokedexView.selectedPokemon = 0);
    crate::gl!(pokedexView.selectedPokemonBackup = 0);
    crate::gl!(pokedexView.dexMode = DEX_MODE_HOENN);
    crate::gl!(pokedexView.dexModeBackup = DEX_MODE_HOENN);
    crate::gl!(pokedexView.dexOrder = ORDER_NUMERICAL);
    crate::gl!(pokedexView.dexOrderBackup = ORDER_NUMERICAL);
    crate::gl!(pokedexView.seenCount = 0);
    crate::gl!(pokedexView.ownCount = 0);
    let mut i: u16 = 0;
    while i < MAX_MONS_ON_SCREEN {
        crate::gl!(pokedexView.monSpriteIds[i] = 0xFFFF);
        i += 1;
    }
    crate::gl!(pokedexView.pokeBallRotationStep = 0);
    crate::gl!(pokedexView.pokeBallRotationBackup = 0);
    crate::gl!(pokedexView.pokeBallRotation = 0);
    crate::gl!(pokedexView.initialVOffset = 0);
    crate::gl!(pokedexView.scrollTimer = 0);
    crate::gl!(pokedexView.scrollDirection = 0);
    crate::gl!(pokedexView.listVOffset = 0);
    crate::gl!(pokedexView.listMovingVOffset = 0);
    crate::gl!(pokedexView.scrollMonIncrement = 0);
    crate::gl!(pokedexView.maxScrollTimer = 0);
    crate::gl!(pokedexView.scrollSpeed = 0);
    for i in 0..4u16 {
        crate::gl!(pokedexView.unkArr1[i] = 0);
    }
    crate::gl!(pokedexView.currentPage = PAGE_MAIN);
    crate::gl!(pokedexView.currentPageBackup = PAGE_MAIN);
    crate::gl!(pokedexView.set_isSearchResults(FALSE));
    crate::gl!(pokedexView.selectedScreen = AREA_SCREEN);
    crate::gl!(pokedexView.screenSwitchState = 0);
    crate::gl!(pokedexView.menuIsOpen = 0);
    crate::gl!(pokedexView.menuCursorPos = 0);
    crate::gl!(pokedexView.menuY = 0);
    for i in 0..8u16 {
        crate::gl!(pokedexView.unkArr2[i] = 0);
    }
    for i in 0..8u16 {
        crate::gl!(pokedexView.unkArr3[i] = 0);
    }
}
pub fn CB2_OpenPokedex() {
    match crate::gl!(gMain.state) {
        1 => {
            ScanlineEffect_Stop();
            ResetTasks();
            ResetSpriteData();
            ResetPaletteFade();
            FreeAllSpritePalettes();
            gReservedSpritePaletteCount.set(8);
            ResetAllPicSprites();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            sPokedexView.alloc_zeroed(1636);
            ResetPokedexView(sPokedexView.r());
            CreateTask(Some(Task_OpenPokedexMainPage), 0);
            crate::gl!(
                (sPokedexView.r()).dexMode =
                    crate::gl!((crate::save_blocks::save2()).pokedex.mode) as u16
            );
            if IsNationalPokedexEnabled() == 0 {
                crate::gl!((sPokedexView.r()).dexMode = DEX_MODE_HOENN);
            }
            crate::gl!(
                (sPokedexView.r()).dexOrder =
                    crate::gl!((crate::save_blocks::save2()).pokedex.order) as u16
            );
            crate::gl!((sPokedexView.r()).selectedPokemon = sLastSelectedPokemon.get());
            crate::gl!((sPokedexView.r()).pokeBallRotation = sPokeBallRotation.get());
            crate::gl!((sPokedexView.r()).selectedScreen = AREA_SCREEN);
            if IsNationalPokedexEnabled() == 0 {
                crate::gl!((sPokedexView.r()).seenCount = GetHoennPokedexCount(FLAG_GET_SEEN));
                crate::gl!((sPokedexView.r()).ownCount = GetHoennPokedexCount(FLAG_GET_CAUGHT));
            } else {
                crate::gl!((sPokedexView.r()).seenCount = GetNationalPokedexCount(FLAG_GET_SEEN));
                crate::gl!((sPokedexView.r()).ownCount = GetNationalPokedexCount(FLAG_GET_CAUGHT));
            }
            crate::gl!((sPokedexView.r()).initialVOffset = 8);
            crate::gl!(gMain.state += 1);
        }
        3 => {
            EnableInterrupts(1);
            SetVBlankCallback(Some(VBlankCB_Pokedex));
            SetMainCallback2(Some(CB2_Pokedex));
            CreatePokedexList(
                crate::gl!((sPokedexView.r()).dexMode) as u8,
                crate::gl!((sPokedexView.r()).dexOrder) as u8,
            );
            m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 0x80);
        }
        _ => {
            SetVBlankCallback(None);
            ResetOtherVideoRegisters(0);
            {
                let mut _dest: crate::global::Loan<'_, u8> =
                    { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
                let mut _size: u32 = VRAM_SIZE;
                loop {
                    {
                        {
                            let mut tmp: u16 = 0;
                            crate::store!(tmp, 0);
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    dmaRegs.at(2).write_volatile(0x81000800);
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                    }
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                    if _size <= 0x1000 {
                        {
                            {
                                let mut tmp: u16 = 0;
                                crate::store!(tmp, 0);
                                {
                                    {
                                        let dmaRegs: crate::global::Loan<'_, u32> =
                                            crate::global::Link::<u32>::io(67109076_);
                                        dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                        (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                        let _ = (dmaRegs.at(2)).read_volatile();
                                    }
                                }
                            }
                        }
                        break;
                    }
                }
            }
            {
                {
                    let mut _dest: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::video(OAM as usize);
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
            {
                {
                    let mut _dest: crate::global::Loan<'_, u16> =
                        crate::global::Link::<u16>::video(PLTT as usize);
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
            crate::gl!(gMain.state = 1);
        }
    }
}
pub(crate) fn CB2_Pokedex() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub fn Task_OpenPokedexMainPage(taskId: u8) {
    crate::gl!((sPokedexView.r()).set_isSearchResults(FALSE));
    if LoadPokedexListPage(PAGE_MAIN) != 0 {
        task_set_func(taskId, Some(Task_HandlePokedexInput));
    }
}
pub(crate) fn Task_HandlePokedexInput(taskId: u8) {
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        crate::gl!((sPokedexView.r()).menuY) as u16,
    );
    if crate::gl!((sPokedexView.r()).menuY) != 0 {
        crate::gl!((sPokedexView.r()).menuY -= 8);
    } else {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            && crate::gl!(
                (sPokedexView.r()).pokedexList[crate::gl!((sPokedexView.r()).selectedPokemon)]
                    .seen()
            ) != 0
        {
            UpdateSelectedMonSpriteId();
            BeginNormalPaletteFade(
                !(shl_i32(
                    1,
                    crate::gl!(
                        gSprites[crate::gl!((sPokedexView.r()).selectedMonSpriteId)]
                            .oam
                            .paletteNum()
                    ) as u32
                        + 16,
                ) as u32),
                0,
                0,
                0x10,
                0,
            );
            {
                let gl_i0 = crate::gl!((sPokedexView.r()).selectedMonSpriteId);
                crate::gl!(gSprites[gl_i0].callback = Some(SpriteCB_MoveMonForInfoScreen))
            };
            task_set_func(taskId, Some(Task_OpenInfoScreenAfterMonMovement));
            PlaySE(SE_PIN);
            FreeWindowAndBgBuffers();
        } else if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
            crate::gl!((sPokedexView.r()).menuY = 0);
            crate::gl!((sPokedexView.r()).menuIsOpen = TRUE);
            crate::gl!((sPokedexView.r()).menuCursorPos = 0);
            task_set_func(taskId, Some(Task_HandlePokedexStartMenuInput));
            PlaySE(SE_SELECT);
        } else if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            PlaySE(SE_SELECT);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            task_set(taskId, tLoadScreenTaskId, LoadSearchMenu() as i16);
            crate::gl!((sPokedexView.r()).screenSwitchState = 0);
            crate::gl!(
                (sPokedexView.r()).pokeBallRotationBackup =
                    crate::gl!((sPokedexView.r()).pokeBallRotation) as u16
            );
            crate::gl!(
                (sPokedexView.r()).selectedPokemonBackup =
                    crate::gl!((sPokedexView.r()).selectedPokemon)
            );
            crate::gl!((sPokedexView.r()).dexModeBackup = crate::gl!((sPokedexView.r()).dexMode));
            crate::gl!((sPokedexView.r()).dexOrderBackup = crate::gl!((sPokedexView.r()).dexOrder));
            task_set_func(taskId, Some(Task_WaitForExitSearch));
            PlaySE(SE_PC_LOGIN);
            FreeWindowAndBgBuffers();
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            task_set_func(taskId, Some(Task_ClosePokedex));
            PlaySE(SE_PC_OFF);
        } else {
            crate::gl!(
                (sPokedexView.r()).selectedPokemon =
                    TryDoPokedexScroll(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE)
            );
            if crate::gl!((sPokedexView.r()).scrollTimer) != 0 {
                task_set_func(taskId, Some(Task_WaitForScroll));
            }
        }
    }
}
pub(crate) fn Task_WaitForScroll(taskId: u8) {
    if UpdateDexListScroll(
        crate::gl!((sPokedexView.r()).scrollDirection),
        crate::gl!((sPokedexView.r()).scrollMonIncrement) as u8,
        crate::gl!((sPokedexView.r()).maxScrollTimer) as u8,
    ) != 0
    {
        task_set_func(taskId, Some(Task_HandlePokedexInput));
    }
}
pub(crate) fn Task_HandlePokedexStartMenuInput(taskId: u8) {
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        crate::gl!((sPokedexView.r()).menuY) as u16,
    );
    if crate::gl!((sPokedexView.r()).menuY) != 80 {
        crate::gl!((sPokedexView.r()).menuY += 8);
    } else {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            match crate::gl!((sPokedexView.r()).menuCursorPos) {
                1 => {
                    crate::gl!((sPokedexView.r()).selectedPokemon = 0);
                    crate::gl!((sPokedexView.r()).pokeBallRotation = POKEBALL_ROTATION_TOP);
                    ClearMonSprites();
                    CreateMonSpritesAtPos(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE);
                    crate::gl!(gMain.newKeys |= START_BUTTON as u16);
                }
                2 => {
                    crate::gl!(
                        (sPokedexView.r()).selectedPokemon =
                            crate::gl!((sPokedexView.r()).pokemonListCount) - 1
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokeBallRotation =
                            crate::gl!((sPokedexView.r()).pokemonListCount) as u8 * 16
                                + POKEBALL_ROTATION_BOTTOM
                    );
                    ClearMonSprites();
                    CreateMonSpritesAtPos(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE);
                    crate::gl!(gMain.newKeys |= START_BUTTON as u16);
                }
                3 => {
                    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                    task_set_func(taskId, Some(Task_ClosePokedex));
                    PlaySE(SE_PC_OFF);
                }
                _ => {
                    crate::gl!(gMain.newKeys |= START_BUTTON as u16);
                }
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & 10 != 0 {
            crate::gl!((sPokedexView.r()).menuIsOpen = FALSE);
            task_set_func(taskId, Some(Task_HandlePokedexInput));
            PlaySE(SE_SELECT);
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0
            && crate::gl!((sPokedexView.r()).menuCursorPos) != 0
        {
            crate::gl!((sPokedexView.r()).menuCursorPos -= 1);
            PlaySE(SE_SELECT);
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0
            && crate::gl!((sPokedexView.r()).menuCursorPos) < 3
        {
            crate::gl!((sPokedexView.r()).menuCursorPos += 1);
            PlaySE(SE_SELECT);
        }
    }
}
pub(crate) fn Task_OpenInfoScreenAfterMonMovement(taskId: u8) {
    if ({
        let gl_i1 = crate::gl!((sPokedexView.r()).selectedMonSpriteId);
        crate::gl!(gSprites[gl_i1].x)
    }) == MON_PAGE_X
        && ({
            let gl_i2 = crate::gl!((sPokedexView.r()).selectedMonSpriteId);
            crate::gl!(gSprites[gl_i2].y)
        }) == MON_PAGE_Y
    {
        crate::gl!(
            (sPokedexView.r()).currentPageBackup = crate::gl!((sPokedexView.r()).currentPage)
        );
        task_set(
            taskId,
            tLoadScreenTaskId,
            LoadInfoScreen(
                crate::gl!(
                    &(sPokedexView.r()).pokedexList[crate::gl!((sPokedexView.r()).selectedPokemon)]
                ),
                crate::gl!((sPokedexView.r()).selectedMonSpriteId) as u8,
            ) as i16,
        );
        task_set_func(taskId, Some(Task_WaitForExitInfoScreen));
    }
}
pub(crate) fn Task_WaitForExitInfoScreen(taskId: u8) {
    if crate::gl!(gTasks[task_get(taskId, tLoadScreenTaskId)].isActive) != 0 {
        if crate::gl!((sPokedexView.r()).currentPage) == PAGE_INFO
            && IsInfoScreenScrolling(task_get(taskId, tLoadScreenTaskId) as u8) == 0
            && TryDoInfoScreenScroll() != 0
        {
            StartInfoScreenScroll(
                crate::gl!(
                    &(sPokedexView.r()).pokedexList[crate::gl!((sPokedexView.r()).selectedPokemon)]
                ),
                task_get(taskId, tLoadScreenTaskId) as u8,
            );
        }
    } else {
        sLastSelectedPokemon.set(crate::gl!((sPokedexView.r()).selectedPokemon));
        sPokeBallRotation.set(crate::gl!((sPokedexView.r()).pokeBallRotation));
        task_set_func(taskId, Some(Task_OpenPokedexMainPage));
    }
}
pub(crate) fn Task_WaitForExitSearch(taskId: u8) {
    if crate::gl!(gTasks[task_get(taskId, tLoadScreenTaskId)].isActive) == 0 {
        ClearMonSprites();
        if crate::gl!((sPokedexView.r()).screenSwitchState) != 0 {
            crate::gl!((sPokedexView.r()).selectedPokemon = 0);
            crate::gl!((sPokedexView.r()).pokeBallRotation = POKEBALL_ROTATION_TOP);
            task_set_func(taskId, Some(Task_OpenSearchResults));
        } else {
            crate::gl!(
                (sPokedexView.r()).pokeBallRotation =
                    crate::gl!((sPokedexView.r()).pokeBallRotationBackup) as u8
            );
            crate::gl!(
                (sPokedexView.r()).selectedPokemon =
                    crate::gl!((sPokedexView.r()).selectedPokemonBackup)
            );
            crate::gl!((sPokedexView.r()).dexMode = crate::gl!((sPokedexView.r()).dexModeBackup));
            if IsNationalPokedexEnabled() == 0 {
                crate::gl!((sPokedexView.r()).dexMode = DEX_MODE_HOENN);
            }
            crate::gl!((sPokedexView.r()).dexOrder = crate::gl!((sPokedexView.r()).dexOrderBackup));
            task_set_func(taskId, Some(Task_OpenPokedexMainPage));
        }
    }
}
pub(crate) fn Task_ClosePokedex(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(
            (crate::save_blocks::save2()).pokedex.mode =
                crate::gl!((sPokedexView.r()).dexMode) as u8
        );
        if IsNationalPokedexEnabled() == 0 {
            crate::gl!((crate::save_blocks::save2()).pokedex.mode = DEX_MODE_HOENN as u8);
        }
        crate::gl!(
            (crate::save_blocks::save2()).pokedex.order =
                crate::gl!((sPokedexView.r()).dexOrder) as u8
        );
        ClearMonSprites();
        FreeWindowAndBgBuffers();
        DestroyTask(taskId);
        SetMainCallback2(Some(CB2_ReturnToFieldWithOpenMenu));
        m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 0x100);
        Free(sPokedexView.link().cast());
    }
}
pub(crate) fn Task_OpenSearchResults(taskId: u8) {
    crate::gl!((sPokedexView.r()).set_isSearchResults(TRUE));
    if LoadPokedexListPage(PAGE_SEARCH_RESULTS) != 0 {
        task_set_func(taskId, Some(Task_HandleSearchResultsInput));
    }
}
pub(crate) fn Task_HandleSearchResultsInput(taskId: u8) {
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        crate::gl!((sPokedexView.r()).menuY) as u16,
    );
    if crate::gl!((sPokedexView.r()).menuY) != 0 {
        crate::gl!((sPokedexView.r()).menuY -= 8);
    } else {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            && crate::gl!(
                (sPokedexView.r()).pokedexList[crate::gl!((sPokedexView.r()).selectedPokemon)]
                    .seen()
            ) != 0
        {
            UpdateSelectedMonSpriteId();
            let a: u32 = shl_i32(
                1,
                crate::gl!(
                    gSprites[crate::gl!((sPokedexView.r()).selectedMonSpriteId)]
                        .oam
                        .paletteNum()
                ) as u32
                    + 16,
            ) as u32;
            {
                let gl_i3 = crate::gl!((sPokedexView.r()).selectedMonSpriteId);
                crate::gl!(gSprites[gl_i3].callback = Some(SpriteCB_MoveMonForInfoScreen))
            };
            BeginNormalPaletteFade(!a, 0, 0, 0x10, 0);
            task_set_func(
                taskId,
                Some(Task_OpenSearchResultsInfoScreenAfterMonMovement),
            );
            PlaySE(SE_PIN);
            FreeWindowAndBgBuffers();
        } else if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
            crate::gl!((sPokedexView.r()).menuY = 0);
            crate::gl!((sPokedexView.r()).menuIsOpen = TRUE);
            crate::gl!((sPokedexView.r()).menuCursorPos = 0);
            task_set_func(taskId, Some(Task_HandleSearchResultsStartMenuInput));
            PlaySE(SE_SELECT);
        } else if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            task_set(taskId, tLoadScreenTaskId, LoadSearchMenu() as i16);
            crate::gl!((sPokedexView.r()).screenSwitchState = 0);
            task_set_func(taskId, Some(Task_WaitForExitSearch));
            PlaySE(SE_PC_LOGIN);
            FreeWindowAndBgBuffers();
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            task_set_func(taskId, Some(Task_ReturnToPokedexFromSearchResults));
            PlaySE(SE_PC_OFF);
        } else {
            crate::gl!(
                (sPokedexView.r()).selectedPokemon =
                    TryDoPokedexScroll(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE)
            );
            if crate::gl!((sPokedexView.r()).scrollTimer) != 0 {
                task_set_func(taskId, Some(Task_WaitForSearchResultsScroll));
            }
        }
    }
}
pub(crate) fn Task_WaitForSearchResultsScroll(taskId: u8) {
    if UpdateDexListScroll(
        crate::gl!((sPokedexView.r()).scrollDirection),
        crate::gl!((sPokedexView.r()).scrollMonIncrement) as u8,
        crate::gl!((sPokedexView.r()).maxScrollTimer) as u8,
    ) != 0
    {
        task_set_func(taskId, Some(Task_HandleSearchResultsInput));
    }
}
pub(crate) fn Task_HandleSearchResultsStartMenuInput(taskId: u8) {
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        crate::gl!((sPokedexView.r()).menuY) as u16,
    );
    if crate::gl!((sPokedexView.r()).menuY) != 96 {
        crate::gl!((sPokedexView.r()).menuY += 8);
    } else {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            match crate::gl!((sPokedexView.r()).menuCursorPos) {
                1 => {
                    crate::gl!((sPokedexView.r()).selectedPokemon = 0);
                    crate::gl!((sPokedexView.r()).pokeBallRotation = POKEBALL_ROTATION_TOP);
                    ClearMonSprites();
                    CreateMonSpritesAtPos(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE);
                    crate::gl!(gMain.newKeys |= START_BUTTON as u16);
                }
                2 => {
                    crate::gl!(
                        (sPokedexView.r()).selectedPokemon =
                            crate::gl!((sPokedexView.r()).pokemonListCount) - 1
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokeBallRotation =
                            crate::gl!((sPokedexView.r()).pokemonListCount) as u8 * 16
                                + POKEBALL_ROTATION_BOTTOM
                    );
                    ClearMonSprites();
                    CreateMonSpritesAtPos(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE);
                    crate::gl!(gMain.newKeys |= START_BUTTON as u16);
                }
                3 => {
                    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                    task_set_func(taskId, Some(Task_ReturnToPokedexFromSearchResults));
                    PlaySE(SE_TRUCK_DOOR);
                }
                4 => {
                    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                    task_set_func(taskId, Some(Task_ClosePokedexFromSearchResultsStartMenu));
                    PlaySE(SE_PC_OFF);
                }
                _ => {
                    crate::gl!(gMain.newKeys |= START_BUTTON as u16);
                }
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & 10 != 0 {
            crate::gl!((sPokedexView.r()).menuIsOpen = FALSE);
            task_set_func(taskId, Some(Task_HandleSearchResultsInput));
            PlaySE(SE_SELECT);
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0
            && crate::gl!((sPokedexView.r()).menuCursorPos) != 0
        {
            crate::gl!((sPokedexView.r()).menuCursorPos -= 1);
            PlaySE(SE_SELECT);
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0
            && crate::gl!((sPokedexView.r()).menuCursorPos) < 4
        {
            crate::gl!((sPokedexView.r()).menuCursorPos += 1);
            PlaySE(SE_SELECT);
        }
    }
}
pub(crate) fn Task_OpenSearchResultsInfoScreenAfterMonMovement(taskId: u8) {
    if ({
        let gl_i4 = crate::gl!((sPokedexView.r()).selectedMonSpriteId);
        crate::gl!(gSprites[gl_i4].x)
    }) == MON_PAGE_X
        && ({
            let gl_i5 = crate::gl!((sPokedexView.r()).selectedMonSpriteId);
            crate::gl!(gSprites[gl_i5].y)
        }) == MON_PAGE_Y
    {
        crate::gl!(
            (sPokedexView.r()).currentPageBackup = crate::gl!((sPokedexView.r()).currentPage)
        );
        task_set(
            taskId,
            tLoadScreenTaskId,
            LoadInfoScreen(
                crate::gl!(
                    &(sPokedexView.r()).pokedexList[crate::gl!((sPokedexView.r()).selectedPokemon)]
                ),
                crate::gl!((sPokedexView.r()).selectedMonSpriteId) as u8,
            ) as i16,
        );
        crate::gl!((sPokedexView.r()).selectedMonSpriteId = 65535);
        task_set_func(taskId, Some(Task_WaitForExitSearchResultsInfoScreen));
    }
}
pub(crate) fn Task_WaitForExitSearchResultsInfoScreen(taskId: u8) {
    if crate::gl!(gTasks[task_get(taskId, tLoadScreenTaskId)].isActive) != 0 {
        if crate::gl!((sPokedexView.r()).currentPage) == PAGE_INFO
            && IsInfoScreenScrolling(task_get(taskId, tLoadScreenTaskId) as u8) == 0
            && TryDoInfoScreenScroll() != 0
        {
            StartInfoScreenScroll(
                crate::gl!(
                    &(sPokedexView.r()).pokedexList[crate::gl!((sPokedexView.r()).selectedPokemon)]
                ),
                task_get(taskId, tLoadScreenTaskId) as u8,
            );
        }
    } else {
        task_set_func(taskId, Some(Task_OpenSearchResults));
    }
}
pub(crate) fn Task_ReturnToPokedexFromSearchResults(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(
            (sPokedexView.r()).pokeBallRotation =
                crate::gl!((sPokedexView.r()).pokeBallRotationBackup) as u8
        );
        crate::gl!(
            (sPokedexView.r()).selectedPokemon =
                crate::gl!((sPokedexView.r()).selectedPokemonBackup)
        );
        crate::gl!((sPokedexView.r()).dexMode = crate::gl!((sPokedexView.r()).dexModeBackup));
        if IsNationalPokedexEnabled() == 0 {
            crate::gl!((sPokedexView.r()).dexMode = DEX_MODE_HOENN);
        }
        crate::gl!((sPokedexView.r()).dexOrder = crate::gl!((sPokedexView.r()).dexOrderBackup));
        task_set_func(taskId, Some(Task_OpenPokedexMainPage));
        ClearMonSprites();
        FreeWindowAndBgBuffers();
    }
}
pub(crate) fn Task_ClosePokedexFromSearchResultsStartMenu(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(
            (sPokedexView.r()).pokeBallRotation =
                crate::gl!((sPokedexView.r()).pokeBallRotationBackup) as u8
        );
        crate::gl!(
            (sPokedexView.r()).selectedPokemon =
                crate::gl!((sPokedexView.r()).selectedPokemonBackup)
        );
        crate::gl!((sPokedexView.r()).dexMode = crate::gl!((sPokedexView.r()).dexModeBackup));
        if IsNationalPokedexEnabled() == 0 {
            crate::gl!((sPokedexView.r()).dexMode = DEX_MODE_HOENN);
        }
        crate::gl!((sPokedexView.r()).dexOrder = crate::gl!((sPokedexView.r()).dexOrderBackup));
        task_set_func(taskId, Some(Task_ClosePokedex));
    }
}
fn LoadPokedexListPage(page: u8) -> u8 {
    match crate::gl!(gMain.state) {
        1 => {
            ResetSpriteData();
            FreeAllSpritePalettes();
            gReservedSpritePaletteCount.set(8);
            LoadCompressedSpriteSheet(crate::global::Rom::of(&sInterfaceSpriteSheet[0]).link().r());
            LoadSpritePalettes(crate::global::Link::first(&sInterfaceSpritePalette));
            CreateInterfaceSprites(page);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            crate::gl!(gMain.state += 1);
        }
        3 => {
            if page == PAGE_MAIN {
                CreatePokedexList(
                    crate::gl!((sPokedexView.r()).dexMode) as u8,
                    crate::gl!((sPokedexView.r()).dexOrder) as u8,
                );
            }
            CreateMonSpritesAtPos(crate::gl!((sPokedexView.r()).selectedPokemon), 0xE);
            crate::gl!((sPokedexView.r()).menuIsOpen = FALSE);
            crate::gl!((sPokedexView.r()).menuY = 0);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            crate::gl!(gMain.state += 1);
        }
        4 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            SetVBlankCallback(Some(VBlankCB_Pokedex));
            crate::gl!(gMain.state += 1);
        }
        5 => {
            SetGpuReg(REG_OFFSET_WININ, 16191);
            SetGpuReg(REG_OFFSET_WINOUT, 7487);
            SetGpuReg(REG_OFFSET_WIN0H, 0);
            SetGpuReg(REG_OFFSET_WIN0V, 0);
            SetGpuReg(REG_OFFSET_WIN1H, 0);
            SetGpuReg(REG_OFFSET_WIN1V, 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(0x0, 36928);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gMain.state += 1);
        }
        6 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!(gMain.state = 0);
                return TRUE;
            }
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) != 0 {
                return 0;
            }
            SetVBlankCallback(None);
            crate::gl!((sPokedexView.r()).currentPage = page);
            ResetOtherVideoRegisters(0);
            SetGpuReg(
                REG_OFFSET_BG2VOFS,
                crate::gl!((sPokedexView.r()).initialVOffset) as u16,
            );
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sPokedex_BgTemplate), 4);
            SetBgTilemapBuffer(3, AllocZeroed(BG_SCREEN_SIZE).cast());
            SetBgTilemapBuffer(2, AllocZeroed(BG_SCREEN_SIZE).cast());
            SetBgTilemapBuffer(1, AllocZeroed(BG_SCREEN_SIZE).cast());
            SetBgTilemapBuffer(0, AllocZeroed(BG_SCREEN_SIZE).cast());
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokedexMenu_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                1,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokedexList_Tilemap)
                        .cast()
                },
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokedexListUnderlay_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            if page == PAGE_MAIN {
                CopyToBgTilemapBuffer(
                    0,
                    {
                        crate::global::Link::<u32>::table(
                            &crate::data::graphics::gPokedexStartMenuMain_Tilemap,
                        )
                        .cast()
                    },
                    0,
                    0x280,
                );
            } else {
                CopyToBgTilemapBuffer(
                    0,
                    {
                        crate::global::Link::<u32>::table(
                            &crate::data::graphics::gPokedexStartMenuSearchResults_Tilemap,
                        )
                        .cast()
                    },
                    0,
                    0x280,
                );
            }
            ResetPaletteFade();
            if page == PAGE_MAIN {
                crate::gl!((sPokedexView.r()).set_isSearchResults(FALSE));
            } else {
                crate::gl!((sPokedexView.r()).set_isSearchResults(TRUE));
            }
            LoadPokedexBgPalette(crate::gl!((sPokedexView.r()).isSearchResults()));
            InitWindows(crate::global::Rom::of(&sPokemonList_WindowTemplate[0]));
            DeactivateAllTextPrinters();
            PutWindowTilemap(0);
            CopyWindowToVram(0, COPYWIN_FULL);
            crate::gl!(gMain.state = 1);
        }
    }
    FALSE
}
fn LoadPokedexBgPalette(isSearchResults: u8) {
    if isSearchResults == TRUE {
        LoadPalette(
            crate::global::Link::<u16>::table(&crate::data::graphics::gPokedexSearchResults_Pal)
                .at(1)
                .cast(),
            1,
            190,
        );
    } else if IsNationalPokedexEnabled() == 0 {
        LoadPalette(
            crate::global::Link::<u16>::table(&crate::data::graphics::gPokedexBgHoenn_Pal)
                .at(1)
                .cast(),
            1,
            190,
        );
    } else {
        LoadPalette(
            crate::global::Link::<u16>::table(&crate::data::graphics::gPokedexBgNational_Pal)
                .at(1)
                .cast(),
            1,
            190,
        );
    }
    LoadPalette(GetOverworldTextboxPalettePtr().cast(), 240, 32);
}
fn FreeWindowAndBgBuffers() {
    FreeAllWindowBuffers();
    let mut tilemapBuffer: crate::global::Loan<'_, u8> = GetBgTilemapBuffer(0);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(1);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(2);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(3);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
}
fn CreatePokedexList(dexMode: u8, order: u8) {
    let mut vars: CArray<u16, 3> = zeroed();
    let mut i: i16 = 0;
    crate::gl!((sPokedexView.r()).pokemonListCount = 0);
    match dexMode {
        1 if IsNationalPokedexEnabled() != 0 => {
            vars[0] = NATIONAL_DEX_DEOXYS;
            vars[1] = FALSE as u16;
        }
        _ => {
            vars[0] = HOENN_DEX_DEOXYS;
            vars[1] = TRUE as u16;
        }
    }
    match order {
        0 => {
            if vars[1] != 0 {
                i = 0;
                while (i as i32) < vars[0] as i32 {
                    vars[2] = HoennToNationalOrder(i as u16 + 1);
                    crate::gl!((sPokedexView.r()).pokedexList[i].dexNum = vars[2]);
                    crate::gl!(
                        (sPokedexView.r()).pokedexList[i].set_seen(GetSetPokedexFlag(
                            vars[2],
                            FLAG_GET_SEEN,
                        )
                            as u16)
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList[i].set_owned(GetSetPokedexFlag(
                            vars[2],
                            FLAG_GET_CAUGHT,
                        )
                            as u16)
                    );
                    if crate::gl!((sPokedexView.r()).pokedexList[i].seen()) != 0 {
                        crate::gl!((sPokedexView.r()).pokemonListCount = i as u16 + 1);
                    }
                    i += 1;
                }
            } else {
                i = 0;
                let mut r5: i16 = 0;
                let mut r10: i16 = 0;
                while (i as i32) < vars[0] as i32 {
                    vars[2] = i as u16 + 1;
                    if GetSetPokedexFlag(vars[2], FLAG_GET_SEEN) != 0 {
                        r10 = 1;
                    }
                    if r10 != 0 {
                        crate::gl!((sPokedexView.r()).pokedexList[r5].dexNum = vars[2]);
                        crate::gl!(
                            (sPokedexView.r()).pokedexList[r5].set_seen(GetSetPokedexFlag(
                                vars[2],
                                FLAG_GET_SEEN,
                            )
                                as u16)
                        );
                        crate::gl!(
                            (sPokedexView.r()).pokedexList[r5].set_owned(GetSetPokedexFlag(
                                vars[2],
                                FLAG_GET_CAUGHT,
                            )
                                as u16)
                        );
                        if crate::gl!((sPokedexView.r()).pokedexList[r5].seen()) != 0 {
                            crate::gl!((sPokedexView.r()).pokemonListCount = r5 as u16 + 1);
                        }
                        r5 += 1;
                    }
                    i += 1;
                }
            }
        }
        1 => {
            for i in 0..411i16 {
                vars[2] = gPokedexOrder_Alphabetical[i];
                if NationalToHoennOrder(vars[2]) <= vars[0]
                    && GetSetPokedexFlag(vars[2], FLAG_GET_SEEN) != 0
                {
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .dexNum = vars[2]
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_seen(TRUE as u16)
                    );
                    unsafe {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        (*sPokedexView.r().as_ptr()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_owned(GetSetPokedexFlag(vars[2], FLAG_GET_CAUGHT) as u16)
                    };
                    crate::gl!((sPokedexView.r()).pokemonListCount += 1);
                }
            }
        }
        2 => {
            i = 385;
            while i >= 0 {
                vars[2] = gPokedexOrder_Weight[i];
                if NationalToHoennOrder(vars[2]) <= vars[0]
                    && GetSetPokedexFlag(vars[2], FLAG_GET_CAUGHT) != 0
                {
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .dexNum = vars[2]
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_seen(TRUE as u16)
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_owned(TRUE as u16)
                    );
                    crate::gl!((sPokedexView.r()).pokemonListCount += 1);
                }
                i -= 1;
            }
        }
        3 => {
            for i in 0..(NATIONAL_DEX_DEOXYS as i16) {
                vars[2] = gPokedexOrder_Weight[i];
                if NationalToHoennOrder(vars[2]) <= vars[0]
                    && GetSetPokedexFlag(vars[2], FLAG_GET_CAUGHT) != 0
                {
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .dexNum = vars[2]
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_seen(TRUE as u16)
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_owned(TRUE as u16)
                    );
                    crate::gl!((sPokedexView.r()).pokemonListCount += 1);
                }
            }
        }
        4 => {
            i = 385;
            while i >= 0 {
                vars[2] = gPokedexOrder_Height[i];
                if NationalToHoennOrder(vars[2]) <= vars[0]
                    && GetSetPokedexFlag(vars[2], FLAG_GET_CAUGHT) != 0
                {
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .dexNum = vars[2]
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_seen(TRUE as u16)
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_owned(TRUE as u16)
                    );
                    crate::gl!((sPokedexView.r()).pokemonListCount += 1);
                }
                i -= 1;
            }
        }
        5 => {
            for i in 0..(NATIONAL_DEX_DEOXYS as i16) {
                vars[2] = gPokedexOrder_Height[i];
                if NationalToHoennOrder(vars[2]) <= vars[0]
                    && GetSetPokedexFlag(vars[2], FLAG_GET_CAUGHT) != 0
                {
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .dexNum = vars[2]
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_seen(TRUE as u16)
                    );
                    crate::gl!(
                        (sPokedexView.r()).pokedexList
                            [crate::gl!((sPokedexView.r()).pokemonListCount)]
                        .set_owned(TRUE as u16)
                    );
                    crate::gl!((sPokedexView.r()).pokemonListCount += 1);
                }
            }
        }
        _ => {}
    }
    for i in (crate::gl!((sPokedexView.r()).pokemonListCount) as i16)..(NATIONAL_DEX_DEOXYS as i16)
    {
        crate::gl!((sPokedexView.r()).pokedexList[i].dexNum = 0xFFFF);
        crate::gl!((sPokedexView.r()).pokedexList[i].set_seen(FALSE as u16));
        crate::gl!((sPokedexView.r()).pokedexList[i].set_owned(FALSE as u16));
    }
}
fn PrintMonDexNumAndName(
    windowId: u8,
    fontId: u8,
    str: crate::global::Link<u8>,
    left: u8,
    top: u8,
) {
    let mut color: CArray<u8, 3> = zeroed();
    color[0] = 0x0;
    color[1] = TEXT_DYNAMIC_COLOR_6;
    color[2] = TEXT_COLOR_LIGHT_GRAY;
    AddTextPrinterParameterized4(
        windowId,
        fontId,
        left * 8,
        top * 8 + 1,
        0,
        0,
        crate::global::Loan::items(&mut color),
        TEXT_SKIP_DRAW as i8,
        str,
    );
}
fn CreateMonListEntry(position: u8, b: u16, ignored: u16) {
    let mut entryNum: i16 = 0;
    let mut vOffset: u16 = 0;
    match position {
        1 => {
            entryNum = b as i16 - 5;
            if entryNum < 0
                || entryNum >= NATIONAL_DEX_DEOXYS as i16
                || crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum) == 0xFFFF
            {
                ClearMonListEntry(
                    17,
                    crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                    ignored,
                );
            } else {
                ClearMonListEntry(
                    17,
                    crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                    ignored,
                );
                if crate::gl!((sPokedexView.r()).pokedexList[entryNum].seen()) != 0 {
                    CreateMonDexNum(
                        entryNum as u16,
                        18,
                        crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                        ignored,
                    );
                    CreateCaughtBall(
                        crate::gl!((sPokedexView.r()).pokedexList[entryNum].owned()),
                        0x11,
                        crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                        ignored,
                    );
                    CreateMonName(
                        crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum),
                        0x16,
                        crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                    );
                } else {
                    CreateMonDexNum(
                        entryNum as u16,
                        18,
                        crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                        ignored,
                    );
                    CreateCaughtBall(
                        FALSE as u16,
                        17,
                        crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                        ignored,
                    );
                    CreateMonName(
                        0,
                        0x16,
                        crate::gl!((sPokedexView.r()).listVOffset) as u8 * 2,
                    );
                }
            }
        }
        2 => {
            entryNum = b as i16 + 5;
            vOffset = crate::gl!((sPokedexView.r()).listVOffset) as u16 + 10;
            if vOffset >= LIST_SCROLL_STEP {
                vOffset -= LIST_SCROLL_STEP;
            }
            if entryNum < 0
                || entryNum >= NATIONAL_DEX_DEOXYS as i16
                || crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum) == 0xFFFF
            {
                ClearMonListEntry(17, vOffset as u8 * 2, ignored);
            } else {
                ClearMonListEntry(17, vOffset as u8 * 2, ignored);
                if crate::gl!((sPokedexView.r()).pokedexList[entryNum].seen()) != 0 {
                    CreateMonDexNum(entryNum as u16, 18, vOffset as u8 * 2, ignored);
                    CreateCaughtBall(
                        crate::gl!((sPokedexView.r()).pokedexList[entryNum].owned()),
                        0x11,
                        vOffset as u8 * 2,
                        ignored,
                    );
                    CreateMonName(
                        crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum),
                        0x16,
                        vOffset as u8 * 2,
                    );
                } else {
                    CreateMonDexNum(entryNum as u16, 18, vOffset as u8 * 2, ignored);
                    CreateCaughtBall(FALSE as u16, 0x11, vOffset as u8 * 2, ignored);
                    CreateMonName(0, 0x16, vOffset as u8 * 2);
                }
            }
        }
        _ => {
            entryNum = b as i16 - 5;
            for i in 0..=10u16 {
                if entryNum < 0
                    || entryNum >= NATIONAL_DEX_DEOXYS as i16
                    || crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum) == 0xFFFF
                {
                    ClearMonListEntry(17, i as u8 * 2, ignored);
                } else {
                    ClearMonListEntry(17, i as u8 * 2, ignored);
                    if crate::gl!((sPokedexView.r()).pokedexList[entryNum].seen()) != 0 {
                        CreateMonDexNum(entryNum as u16, 0x12, i as u8 * 2, ignored);
                        CreateCaughtBall(
                            crate::gl!((sPokedexView.r()).pokedexList[entryNum].owned()),
                            0x11,
                            i as u8 * 2,
                            ignored,
                        );
                        CreateMonName(
                            crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum),
                            0x16,
                            i as u8 * 2,
                        );
                    } else {
                        CreateMonDexNum(entryNum as u16, 0x12, i as u8 * 2, ignored);
                        CreateCaughtBall(FALSE as u16, 0x11, i as u8 * 2, ignored);
                        CreateMonName(0, 0x16, i as u8 * 2);
                    }
                }
                entryNum += 1;
            }
        }
    }
    CopyWindowToVram(0, COPYWIN_GFX);
}
fn CreateMonDexNum(entryNum: u16, left: u8, top: u8, unused: u16) {
    let mut text: CArray<u8, 6> = zeroed();
    let mut dexNum: u16 = 0;
    crate::c::copy(&mut text, &sText_No000, 6);
    dexNum = crate::gl!((sPokedexView.r()).pokedexList[entryNum].dexNum);
    if crate::gl!((sPokedexView.r()).dexMode) == DEX_MODE_HOENN {
        dexNum = NationalToHoennOrder(dexNum);
    }
    text[2] = CHAR_0 + (dexNum as i32 / 100) as u8;
    text[3] = CHAR_0 + (dexNum as i32 % 100 / 10) as u8;
    text[4] = CHAR_0 + (dexNum as i32 % 100 % 10) as u8;
    PrintMonDexNumAndName(
        0,
        FONT_NARROW,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(text.as_mut_ptr())
        },
        left,
        top,
    );
}
fn CreateCaughtBall(owned: u16, x: u8, y: u8, unused: u16) {
    if owned != 0 {
        BlitBitmapToWindow(
            0,
            crate::global::Link::first(&sCaughtBall_Gfx),
            x as u16 * 8,
            y as u16 * 8,
            8,
            16,
        );
    } else {
        FillWindowPixelRect(0, 0, x as u16 * 8, y as u16 * 8, 8, 16);
    }
}
fn CreateMonName(mut num: u16, left: u8, top: u8) -> u8 {
    let mut str: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    num = NationalPokedexNumToSpecies(num);
    if num != 0 {
        str = crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[num],
        );
    } else {
        str = crate::global::Link::first(&sText_TenDashes);
    }
    PrintMonDexNumAndName(0, FONT_NARROW, str, left, top);
    StringLength(str) as u8
}
fn ClearMonListEntry(x: u8, y: u8, unused: u16) {
    FillWindowPixelRect(0, 0, x as u16 * 8, y as u16 * 8, 0x60, 16);
}
fn CreateMonSpritesAtPos(selectedMon: u16, ignored: u16) {
    let mut spriteId: u8 = 0;
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
    for i in 0..(MAX_MONS_ON_SCREEN as u8) {
        crate::gl!((sPokedexView.r()).monSpriteIds[i] = 0xFFFF);
    }
    crate::gl!((sPokedexView.r()).selectedMonSpriteId = 0xFFFF);
    let mut dexNum: u16 = GetPokemonSpriteToDisplay(selectedMon - 1);
    if dexNum != 0xFFFF {
        spriteId = CreatePokedexMonSprite(dexNum, 0x60, 0x50) as u8;
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokedexListMonSprite));
        crate::gl!(gSprites[spriteId].data[5] = -32);
    }
    dexNum = GetPokemonSpriteToDisplay(selectedMon);
    if dexNum != 0xFFFF {
        spriteId = CreatePokedexMonSprite(dexNum, 0x60, 0x50) as u8;
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokedexListMonSprite));
        crate::gl!(gSprites[spriteId].data[5] = 0);
    }
    dexNum = GetPokemonSpriteToDisplay(selectedMon + 1);
    if dexNum != 0xFFFF {
        spriteId = CreatePokedexMonSprite(dexNum, 0x60, 0x50) as u8;
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokedexListMonSprite));
        crate::gl!(gSprites[spriteId].data[5] = 32);
    }
    CreateMonListEntry(0, selectedMon, ignored);
    SetGpuReg(
        REG_OFFSET_BG2VOFS,
        crate::gl!((sPokedexView.r()).initialVOffset) as u16,
    );
    crate::gl!((sPokedexView.r()).listVOffset = 0);
    crate::gl!((sPokedexView.r()).listMovingVOffset = 0);
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
}
fn UpdateDexListScroll(direction: u8, monMoveIncrement: u8, scrollTimerMax: u8) -> u8 {
    let mut step: u8 = 0;
    if crate::gl!((sPokedexView.r()).scrollTimer) != 0 {
        crate::gl!((sPokedexView.r()).scrollTimer -= 1);
        match direction {
            1 => {
                for i in 0..MAX_MONS_ON_SCREEN {
                    if crate::gl!((sPokedexView.r()).monSpriteIds[i]) != 0xFFFF {
                        {
                            let gl_i6 = crate::gl!((sPokedexView.r()).monSpriteIds[i]);
                            crate::gl!(gSprites[gl_i6].data[5] += monMoveIncrement as i16)
                        };
                    }
                }
                step = div_i32(
                    LIST_SCROLL_STEP as i32
                        * (scrollTimerMax as i32
                            - crate::gl!((sPokedexView.r()).scrollTimer) as i32),
                    scrollTimerMax as i32,
                ) as u8;
                SetGpuReg(
                    REG_OFFSET_BG2VOFS,
                    crate::gl!((sPokedexView.r()).initialVOffset) as u16
                        + crate::gl!((sPokedexView.r()).listMovingVOffset) as u16
                            * LIST_SCROLL_STEP
                        - step as u16,
                );
                crate::gl!(
                    (sPokedexView.r()).pokeBallRotation -=
                        crate::gl!((sPokedexView.r()).pokeBallRotationStep) as u8
                );
            }
            2 => {
                for i in 0..MAX_MONS_ON_SCREEN {
                    if crate::gl!((sPokedexView.r()).monSpriteIds[i]) != 0xFFFF {
                        {
                            let gl_i7 = crate::gl!((sPokedexView.r()).monSpriteIds[i]);
                            crate::gl!(gSprites[gl_i7].data[5] -= monMoveIncrement as i16)
                        };
                    }
                }
                step = div_i32(
                    LIST_SCROLL_STEP as i32
                        * (scrollTimerMax as i32
                            - crate::gl!((sPokedexView.r()).scrollTimer) as i32),
                    scrollTimerMax as i32,
                ) as u8;
                SetGpuReg(
                    REG_OFFSET_BG2VOFS,
                    crate::gl!((sPokedexView.r()).initialVOffset) as u16
                        + crate::gl!((sPokedexView.r()).listMovingVOffset) as u16
                            * LIST_SCROLL_STEP
                        + step as u16,
                );
                crate::gl!(
                    (sPokedexView.r()).pokeBallRotation +=
                        crate::gl!((sPokedexView.r()).pokeBallRotationStep) as u8
                );
            }
            _ => {}
        }
        return FALSE;
    } else {
        SetGpuReg(
            REG_OFFSET_BG2VOFS,
            crate::gl!((sPokedexView.r()).initialVOffset) as u16
                + crate::gl!((sPokedexView.r()).listVOffset) as u16 * LIST_SCROLL_STEP,
        );
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CreateScrollingPokemonSprite(direction: u8, selectedMon: u16) {
    let mut dexNum: u16 = 0;
    let mut spriteId: u8 = 0;
    crate::gl!((sPokedexView.r()).listMovingVOffset = crate::gl!((sPokedexView.r()).listVOffset));
    match direction {
        1 => {
            dexNum = GetPokemonSpriteToDisplay(selectedMon - 1);
            if dexNum != 0xFFFF {
                spriteId = CreatePokedexMonSprite(dexNum, 0x60, 0x50) as u8;
                crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokedexListMonSprite));
                crate::gl!(gSprites[spriteId].data[5] = -64);
            }
            if crate::gl!((sPokedexView.r()).listVOffset) > 0 {
                crate::gl!((sPokedexView.r()).listVOffset -= 1);
            } else {
                crate::gl!((sPokedexView.r()).listVOffset = 15);
            }
        }
        2 => {
            dexNum = GetPokemonSpriteToDisplay(selectedMon + 1);
            if dexNum != 0xFFFF {
                spriteId = CreatePokedexMonSprite(dexNum, 0x60, 0x50) as u8;
                crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokedexListMonSprite));
                crate::gl!(gSprites[spriteId].data[5] = 64);
            }
            if crate::gl!((sPokedexView.r()).listVOffset) < 15 {
                crate::gl!((sPokedexView.r()).listVOffset += 1);
            } else {
                crate::gl!((sPokedexView.r()).listVOffset = 0);
            }
        }
        _ => {}
    }
}
fn TryDoPokedexScroll(mut selectedMon: u16, ignored: u16) -> u16 {
    let mut startingPos: u16 = 0;
    let mut scrollDir: u8 = 0;
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_UP != 0 && selectedMon > 0 {
        scrollDir = 1;
        selectedMon = GetNextPosition(
            1,
            selectedMon,
            0,
            crate::gl!((sPokedexView.r()).pokemonListCount) - 1,
        );
        CreateScrollingPokemonSprite(1, selectedMon);
        CreateMonListEntry(1, selectedMon, ignored);
        PlaySE(SE_DEX_SCROLL);
    } else if crate::gl!(gMain.heldKeys) as i32 & DPAD_DOWN != 0
        && (selectedMon as i32) < crate::gl!((sPokedexView.r()).pokemonListCount) as i32 - 1
    {
        scrollDir = 2;
        selectedMon = GetNextPosition(
            0,
            selectedMon,
            0,
            crate::gl!((sPokedexView.r()).pokemonListCount) - 1,
        );
        CreateScrollingPokemonSprite(2, selectedMon);
        CreateMonListEntry(2, selectedMon, ignored);
        PlaySE(SE_DEX_SCROLL);
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 && selectedMon > 0 {
        startingPos = selectedMon;
        for i in 0..7u8 {
            selectedMon = GetNextPosition(
                1,
                selectedMon,
                0,
                crate::gl!((sPokedexView.r()).pokemonListCount) - 1,
            );
        }
        crate::gl!(
            (sPokedexView.r()).pokeBallRotation += 16 * (selectedMon as u8 - startingPos as u8)
        );
        ClearMonSprites();
        CreateMonSpritesAtPos(selectedMon, 0xE);
        PlaySE(SE_DEX_PAGE);
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
        && (selectedMon as i32) < crate::gl!((sPokedexView.r()).pokemonListCount) as i32 - 1
    {
        startingPos = selectedMon;
        for i in 0..7u8 {
            selectedMon = GetNextPosition(
                0,
                selectedMon,
                0,
                crate::gl!((sPokedexView.r()).pokemonListCount) - 1,
            );
        }
        crate::gl!(
            (sPokedexView.r()).pokeBallRotation += 16 * (selectedMon as u8 - startingPos as u8)
        );
        ClearMonSprites();
        CreateMonSpritesAtPos(selectedMon, 0xE);
        PlaySE(SE_DEX_PAGE);
    }
    if scrollDir == 0 {
        crate::gl!((sPokedexView.r()).scrollSpeed = 0);
        return selectedMon;
    }
    let scrollMonIncrement: u8 =
        sScrollMonIncrements[crate::gl!((sPokedexView.r()).scrollSpeed) as i32 / 4];
    let scrollTimer: u8 = sScrollTimers[crate::gl!((sPokedexView.r()).scrollSpeed) as i32 / 4];
    crate::gl!((sPokedexView.r()).scrollTimer = scrollTimer);
    crate::gl!((sPokedexView.r()).maxScrollTimer = scrollTimer as u16);
    crate::gl!((sPokedexView.r()).scrollMonIncrement = scrollMonIncrement as u16);
    crate::gl!((sPokedexView.r()).scrollDirection = scrollDir);
    crate::gl!((sPokedexView.r()).pokeBallRotationStep = (scrollMonIncrement as i32 / 2) as u16);
    UpdateDexListScroll(
        crate::gl!((sPokedexView.r()).scrollDirection),
        crate::gl!((sPokedexView.r()).scrollMonIncrement) as u8,
        crate::gl!((sPokedexView.r()).maxScrollTimer) as u8,
    );
    if crate::gl!((sPokedexView.r()).scrollSpeed) < 12 {
        crate::gl!((sPokedexView.r()).scrollSpeed += 1);
    }
    selectedMon
}
fn UpdateSelectedMonSpriteId() {
    for i in 0..MAX_MONS_ON_SCREEN {
        let spriteId: u16 = crate::gl!((sPokedexView.r()).monSpriteIds[i]);
        if crate::gl!(gSprites[spriteId].x2) == 0
            && crate::gl!(gSprites[spriteId].y2) == 0
            && spriteId != 0xFFFF
        {
            crate::gl!((sPokedexView.r()).selectedMonSpriteId = spriteId);
        }
    }
}
fn TryDoInfoScreenScroll() -> u8 {
    let mut nextPokemon: u16 = 0;
    let mut selectedPokemon: u16 = crate::gl!((sPokedexView.r()).selectedPokemon);
    if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 && selectedPokemon != 0 {
        nextPokemon = selectedPokemon;
        while nextPokemon != 0 {
            nextPokemon = GetNextPosition(
                1,
                nextPokemon,
                0,
                crate::gl!((sPokedexView.r()).pokemonListCount) - 1,
            );
            if crate::gl!((sPokedexView.r()).pokedexList[nextPokemon].seen()) != 0 {
                selectedPokemon = nextPokemon;
                break;
            }
        }
        if crate::gl!((sPokedexView.r()).selectedPokemon) == selectedPokemon {
            return FALSE;
        } else {
            crate::gl!((sPokedexView.r()).selectedPokemon = selectedPokemon);
            crate::gl!((sPokedexView.r()).pokeBallRotation -= 16);
            return TRUE;
        }
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
        && (selectedPokemon as i32) < crate::gl!((sPokedexView.r()).pokemonListCount) as i32 - 1
    {
        nextPokemon = selectedPokemon;
        while (nextPokemon as i32) < crate::gl!((sPokedexView.r()).pokemonListCount) as i32 - 1 {
            nextPokemon = GetNextPosition(
                0,
                nextPokemon,
                0,
                crate::gl!((sPokedexView.r()).pokemonListCount) - 1,
            );
            if crate::gl!((sPokedexView.r()).pokedexList[nextPokemon].seen()) != 0 {
                selectedPokemon = nextPokemon;
                break;
            }
        }
        if crate::gl!((sPokedexView.r()).selectedPokemon) == selectedPokemon {
            return FALSE;
        } else {
            crate::gl!((sPokedexView.r()).selectedPokemon = selectedPokemon);
            crate::gl!((sPokedexView.r()).pokeBallRotation += 16);
            return TRUE;
        }
    }
    FALSE
}
fn ClearMonSprites() -> u8 {
    for i in 0..MAX_MONS_ON_SCREEN {
        if crate::gl!((sPokedexView.r()).monSpriteIds[i]) != 0xFFFF {
            FreeAndDestroyMonPicSprite(crate::gl!((sPokedexView.r()).monSpriteIds[i]));
            crate::gl!((sPokedexView.r()).monSpriteIds[i] = 0xFFFF);
        }
    }
    FALSE
}
fn GetPokemonSpriteToDisplay(species: u16) -> u16 {
    if species >= NATIONAL_DEX_DEOXYS
        || crate::gl!((sPokedexView.r()).pokedexList[species].dexNum) == 0xFFFF
    {
        return 0xFFFF;
    } else if crate::gl!((sPokedexView.r()).pokedexList[species].seen()) != 0 {
        return crate::gl!((sPokedexView.r()).pokedexList[species].dexNum);
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CreatePokedexMonSprite(num: u16, x: i16, y: i16) -> u32 {
    for i in 0..(MAX_MONS_ON_SCREEN as u8) {
        if crate::gl!((sPokedexView.r()).monSpriteIds[i]) == 0xFFFF {
            let spriteId: u8 = CreateMonSpriteFromNationalDexNumber(num, x, y, i as u16) as u8;
            crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
            crate::gl!(gSprites[spriteId].oam.set_priority(3));
            crate::gl!(gSprites[spriteId].data[0] = 0);
            crate::gl!(gSprites[spriteId].data[1] = i as i16);
            crate::gl!(gSprites[spriteId].data[2] = NationalPokedexNumToSpecies(num) as i16);
            crate::gl!((sPokedexView.r()).monSpriteIds[i] = spriteId as u16);
            return spriteId as u32;
        }
    }
    0xFFFF
}
pub(crate) fn CreateInterfaceSprites(page: u8) {
    let mut digitNum: u16 = 0;
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sScrollArrowSpriteTemplate),
        184,
        4,
        0,
    );
    crate::gl!(gSprites[spriteId].data[1] = FALSE as i16);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sScrollArrowSpriteTemplate),
        184,
        156,
        0,
    );
    crate::gl!(gSprites[spriteId].data[1] = TRUE as i16);
    crate::gl!(gSprites[spriteId].set_vFlip(TRUE as u16));
    CreateSprite(
        crate::global::Rom::of(&*sScrollBarSpriteTemplate),
        230,
        20,
        0,
    );
    CreateSprite(
        crate::global::Rom::of(&*sInterfaceTextSpriteTemplate),
        16,
        120,
        0,
    );
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sInterfaceTextSpriteTemplate),
        48,
        120,
        0,
    );
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 3);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sInterfaceTextSpriteTemplate),
        16,
        144,
        0,
    );
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 2);
    crate::gl!(gSprites[spriteId].data[2] = 0x80);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sInterfaceTextSpriteTemplate),
        48,
        144,
        0,
    );
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 1);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sRotatingPokeBallSpriteTemplate),
        0,
        80,
        2,
    );
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(30));
    crate::gl!(gSprites[spriteId].data[0] = 30);
    crate::gl!(gSprites[spriteId].data[1] = 0);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sRotatingPokeBallSpriteTemplate),
        0,
        80,
        2,
    );
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(31));
    crate::gl!(gSprites[spriteId].data[0] = 31);
    crate::gl!(gSprites[spriteId].data[1] = 128);
    if page == PAGE_MAIN {
        let mut drawNextDigit: u32 = 0;
        if IsNationalPokedexEnabled() == 0 {
            CreateSprite(
                crate::global::Rom::of(&*sSeenOwnTextSpriteTemplate),
                32,
                40,
                1,
            );
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sSeenOwnTextSpriteTemplate),
                32,
                72,
                1,
            );
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 1);
            drawNextDigit = FALSE as u32;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennDexSeenOwnNumberSpriteTemplate),
                24,
                48,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).seenCount) as i32 / 100) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            if digitNum != 0 {
                drawNextDigit = TRUE as u32;
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennDexSeenOwnNumberSpriteTemplate),
                32,
                48,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).seenCount) as i32 % 100 / 10) as u16;
            if digitNum != 0 || drawNextDigit != 0 {
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennDexSeenOwnNumberSpriteTemplate),
                40,
                48,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).seenCount) as i32 % 100 % 10) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            drawNextDigit = FALSE as u32;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennDexSeenOwnNumberSpriteTemplate),
                24,
                80,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).ownCount) as i32 / 100) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            if digitNum != 0 {
                drawNextDigit = TRUE as u32;
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennDexSeenOwnNumberSpriteTemplate),
                32,
                80,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).ownCount) as i32 % 100 / 10) as u16;
            if digitNum != 0 || drawNextDigit != 0 {
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennDexSeenOwnNumberSpriteTemplate),
                40,
                80,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).ownCount) as i32 % 100 % 10) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
        } else {
            CreateSprite(
                crate::global::Rom::of(&*sSeenOwnTextSpriteTemplate),
                32,
                40,
                1,
            );
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sSeenOwnTextSpriteTemplate),
                32,
                76,
                1,
            );
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 1);
            CreateSprite(
                crate::global::Rom::of(&*sHoennNationalTextSpriteTemplate),
                17,
                45,
                1,
            );
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennNationalTextSpriteTemplate),
                17,
                55,
                1,
            );
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 1);
            CreateSprite(
                crate::global::Rom::of(&*sHoennNationalTextSpriteTemplate),
                17,
                81,
                1,
            );
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sHoennNationalTextSpriteTemplate),
                17,
                91,
                1,
            );
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 1);
            let mut seenOwnedCount: u16 = GetHoennPokedexCount(FLAG_GET_SEEN);
            drawNextDigit = FALSE as u32;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                40,
                45,
                1,
            );
            digitNum = (seenOwnedCount as i32 / 100) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            if digitNum != 0 {
                drawNextDigit = TRUE as u32;
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                48,
                45,
                1,
            );
            digitNum = (seenOwnedCount as i32 % 100 / 10) as u16;
            if digitNum != 0 || drawNextDigit != 0 {
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                56,
                45,
                1,
            );
            digitNum = (seenOwnedCount as i32 % 100 % 10) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            drawNextDigit = FALSE as u32;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                40,
                55,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).seenCount) as i32 / 100) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            if digitNum != 0 {
                drawNextDigit = TRUE as u32;
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                48,
                55,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).seenCount) as i32 % 100 / 10) as u16;
            if digitNum != 0 || drawNextDigit != 0 {
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                56,
                55,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).seenCount) as i32 % 100 % 10) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            seenOwnedCount = GetHoennPokedexCount(FLAG_GET_CAUGHT);
            drawNextDigit = FALSE as u32;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                40,
                81,
                1,
            );
            digitNum = (seenOwnedCount as i32 / 100) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            if digitNum != 0 {
                drawNextDigit = TRUE as u32;
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                48,
                81,
                1,
            );
            digitNum = (seenOwnedCount as i32 % 100 / 10) as u16;
            if digitNum != 0 || drawNextDigit != 0 {
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                56,
                81,
                1,
            );
            digitNum = (seenOwnedCount as i32 % 100 % 10) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            drawNextDigit = FALSE as u32;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                40,
                91,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).ownCount) as i32 / 100) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            if digitNum != 0 {
                drawNextDigit = TRUE as u32;
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                48,
                91,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).ownCount) as i32 % 100 / 10) as u16;
            if digitNum != 0 || drawNextDigit != 0 {
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
            } else {
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sNationalDexSeenOwnNumberSpriteTemplate),
                56,
                91,
                1,
            );
            digitNum = (crate::gl!((sPokedexView.r()).ownCount) as i32 % 100 % 10) as u16;
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), digitNum as u8);
        }
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sDexListStartMenuCursorSpriteTemplate),
            136,
            96,
            1,
        );
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    } else {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sDexListStartMenuCursorSpriteTemplate),
            136,
            80,
            1,
        );
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    }
}
pub(crate) fn SpriteCB_EndMoveMonForInfoScreen(sprite: &crate::global::Global<Sprite>) {}
pub(crate) fn SpriteCB_SeenOwnInfo(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN {
        DestroySprite(sprite);
    }
}
pub fn SpriteCB_MoveMonForInfoScreen(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_priority(0));
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.y2 = 0);
    if crate::gl!(sprite.x) != MON_PAGE_X || crate::gl!(sprite.y) != MON_PAGE_Y {
        if crate::gl!(sprite.x) > MON_PAGE_X {
            crate::gl!(sprite.x -= 1);
        }
        if crate::gl!(sprite.x) < MON_PAGE_X {
            crate::gl!(sprite.x += 1);
        }
        if crate::gl!(sprite.y) > MON_PAGE_Y {
            crate::gl!(sprite.y -= 1);
        }
        if crate::gl!(sprite.y) < MON_PAGE_Y {
            crate::gl!(sprite.y += 1);
        }
    } else {
        crate::gl!(sprite.callback = Some(SpriteCB_EndMoveMonForInfoScreen));
    }
}
pub(crate) fn SpriteCB_PokedexListMonSprite(sprite: &crate::global::Global<Sprite>) {
    let monId: u8 = crate::gl!(sprite.data[1]) as u8;
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN
        && crate::gl!((sPokedexView.r()).currentPage) != PAGE_SEARCH_RESULTS
    {
        FreeAndDestroyMonPicSprite(crate::gl!((sPokedexView.r()).monSpriteIds[monId]));
        crate::gl!((sPokedexView.r()).monSpriteIds[monId] = 0xFFFF);
    } else {
        crate::gl!(
            sprite.y2 = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(sprite.data[5]) as u8] as i32
                * 76
                / 256) as i16
        );
        let mut var: u32 = (if (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[5]) as i32 + 64]
            != 0
        {
            div_i32(
                0x10000,
                (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[5]) as i32 + 64] as i32,
            )
        } else {
            0
        }) as u32;
        if var > 0xFFFF {
            var = 0xFFFF;
        }
        SetOamMatrix(
            crate::gl!(sprite.data[1]) as u8 + 1,
            0x100,
            0,
            0,
            var as u16,
        );
        crate::gl!(sprite.oam.set_matrixNum(monId as u32 + 1));
        if crate::gl!(sprite.data[5]) > -64 && crate::gl!(sprite.data[5]) < 64 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
            crate::gl!(sprite.data[0] = 1);
        } else {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
        if (crate::gl!(sprite.data[5]) <= -64 || crate::gl!(sprite.data[5]) >= 64)
            && crate::gl!(sprite.data[0]) != 0
        {
            FreeAndDestroyMonPicSprite(crate::gl!((sPokedexView.r()).monSpriteIds[monId]));
            crate::gl!((sPokedexView.r()).monSpriteIds[monId] = 0xFFFF);
        }
    }
}
pub(crate) fn SpriteCB_Scrollbar(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN
        && crate::gl!((sPokedexView.r()).currentPage) != PAGE_SEARCH_RESULTS
    {
        DestroySprite(sprite);
    } else {
        crate::gl!(
            sprite.y2 = div_i32(
                crate::gl!((sPokedexView.r()).selectedPokemon) as i32 * 120,
                crate::gl!((sPokedexView.r()).pokemonListCount) as i32 - 1,
            ) as i16
        );
    }
}
pub(crate) fn SpriteCB_ScrollArrow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN
        && crate::gl!((sPokedexView.r()).currentPage) != PAGE_SEARCH_RESULTS
    {
        DestroySprite(sprite);
    } else {
        let mut r0: u8 = 0;
        if crate::gl!(sprite.data[sIsDownArrow]) != 0 {
            if crate::gl!((sPokedexView.r()).selectedPokemon) as i32
                == crate::gl!((sPokedexView.r()).pokemonListCount) as i32 - 1
            {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            } else {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            }
            r0 = crate::gl!(sprite.data[2]) as u8;
        } else {
            if crate::gl!((sPokedexView.r()).selectedPokemon) == 0 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            } else {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            }
            r0 = crate::gl!(sprite.data[2]) as u8 - 128;
        }
        crate::gl!(
            sprite.y2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[r0] / 64
        );
        crate::gl!(sprite.data[2] += 8);
        if crate::gl!((sPokedexView.r()).menuIsOpen) == 0
            && crate::gl!((sPokedexView.r()).menuY) == 0
            && crate::gl!(sprite.invisible()) == 0
        {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        } else {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
    }
}
pub(crate) fn SpriteCB_DexListInterfaceText(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN
        && crate::gl!((sPokedexView.r()).currentPage) != PAGE_SEARCH_RESULTS
    {
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_RotatingPokeBall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN
        && crate::gl!((sPokedexView.r()).currentPage) != PAGE_SEARCH_RESULTS
    {
        DestroySprite(sprite);
    } else {
        let mut val: u8 =
            crate::gl!((sPokedexView.r()).pokeBallRotation) + crate::gl!(sprite.data[1]) as u8;
        let mut r3: i16 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[val];
        let mut r0: i16 =
            (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[val as i32 + 64];
        SetOamMatrix(
            crate::gl!(sprite.data[0]) as u8,
            r0 as u16,
            r3 as u16,
            (r3 as u16).wrapping_neg(),
            r0 as u16,
        );
        val = crate::gl!((sPokedexView.r()).pokeBallRotation)
            + (crate::gl!(sprite.data[1]) as u8 + 64);
        r3 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[val];
        r0 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[val as i32 + 64];
        crate::gl!(sprite.x2 = (r0 as i32 * 40 / 256) as i16);
        crate::gl!(sprite.y2 = (r3 as i32 * 40 / 256) as i16);
    }
}
pub(crate) fn SpriteCB_DexListStartMenuCursor(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sPokedexView.r()).currentPage) != PAGE_MAIN
        && crate::gl!((sPokedexView.r()).currentPage) != PAGE_SEARCH_RESULTS
    {
        DestroySprite(sprite);
    } else {
        let r1: u16 = (if crate::gl!((sPokedexView.r()).currentPage) == PAGE_MAIN {
            80
        } else {
            96
        }) as u16;
        if crate::gl!((sPokedexView.r()).menuIsOpen) != 0
            && crate::gl!((sPokedexView.r()).menuY) as i32 == r1 as i32
        {
            crate::gl!(sprite.set_invisible(FALSE as u16));
            crate::gl!(sprite.y2 = crate::gl!((sPokedexView.r()).menuCursorPos) as i16 * 16);
            crate::gl!(
                sprite.x2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[2]) as u8]
                    / 64
            );
            crate::gl!(sprite.data[2] += 8);
        } else {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
    }
}
fn PrintInfoScreenText(str: crate::global::Link<u8>, left: u8, top: u8) {
    let mut color: CArray<u8, 3> = zeroed();
    color[0] = 0x0;
    color[1] = TEXT_DYNAMIC_COLOR_6;
    color[2] = TEXT_COLOR_LIGHT_GRAY;
    AddTextPrinterParameterized4(
        0,
        FONT_NORMAL,
        left,
        top,
        0,
        0,
        crate::global::Loan::items(&mut color),
        TEXT_SKIP_DRAW as i8,
        str,
    );
}
fn LoadInfoScreen(item: crate::global::Ref<PokedexListItem>, monSpriteId: u8) -> u8 {
    sPokedexListItem.follow(crate::global::Loan::to(item));
    let taskId: u8 = CreateTask(Some(Task_LoadInfoScreen), 0);
    task_set(taskId, tScrolling, FALSE as i16);
    task_set(taskId, tMonSpriteDone, TRUE as i16);
    task_set(taskId, tBgLoaded, FALSE as i16);
    task_set(taskId, tSkipCry, FALSE as i16);
    task_set(taskId, 4, monSpriteId as i16);
    task_set(taskId, tTrainerSpriteId, SPRITE_NONE as i16);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sInfoScreen_BgTemplate), 4);
    SetBgTilemapBuffer(3, AllocZeroed(BG_SCREEN_SIZE).cast());
    SetBgTilemapBuffer(2, AllocZeroed(BG_SCREEN_SIZE).cast());
    SetBgTilemapBuffer(1, AllocZeroed(BG_SCREEN_SIZE).cast());
    SetBgTilemapBuffer(0, AllocZeroed(BG_SCREEN_SIZE).cast());
    InitWindows(crate::global::Rom::of(&sInfoScreen_WindowTemplates[0]));
    DeactivateAllTextPrinters();
    taskId
}
fn IsInfoScreenScrolling(taskId: u8) -> u8 {
    if task_get(taskId, tScrolling) == 0
        && task_func(taskId) == Some(Task_HandleInfoScreenInput as fn(u8))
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
fn StartInfoScreenScroll(item: crate::global::Ref<PokedexListItem>, taskId: u8) -> u8 {
    sPokedexListItem.follow(crate::global::Loan::to(item));
    task_set(taskId, tScrolling, TRUE as i16);
    task_set(taskId, tMonSpriteDone, FALSE as i16);
    task_set(taskId, tBgLoaded, FALSE as i16);
    task_set(taskId, tSkipCry, FALSE as i16);
    taskId
}
pub(crate) fn Task_LoadInfoScreen(taskId: u8) {
    match crate::gl!(gMain.state) {
        1 => {
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokedexMenu_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokedexInfoScreen_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            FillWindowPixelBuffer(WIN_INFO, 0);
            PutWindowTilemap(WIN_INFO);
            PutWindowTilemap(WIN_FOOTPRINT);
            DrawFootprint(WIN_FOOTPRINT, crate::gl!((sPokedexListItem.r()).dexNum));
            CopyWindowToVram(WIN_FOOTPRINT, COPYWIN_GFX);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            LoadScreenSelectBarMain(0xD);
            HighlightScreenSelectBarItem(crate::gl!((sPokedexView.r()).selectedScreen), 0xD);
            LoadPokedexBgPalette(crate::gl!((sPokedexView.r()).isSearchResults()));
            crate::gl!(gMain.state += 1);
        }
        3 => {
            crate::gl!(gMain.state += 1);
        }
        4 => {
            PrintMonInfo(
                crate::gl!((sPokedexListItem.r()).dexNum) as u32,
                (if crate::gl!((sPokedexView.r()).dexMode) == DEX_MODE_HOENN {
                    0
                } else {
                    TRUE as i32
                }) as u32,
                crate::gl!((sPokedexListItem.r()).owned()) as u32,
                0,
            );
            if crate::gl!((sPokedexListItem.r()).owned()) == 0 {
                LoadPalette(
                    crate::global::Loan::to(
                        crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[1]),
                    )
                    .cast(),
                    49,
                    30,
                );
            }
            CopyWindowToVram(WIN_INFO, COPYWIN_FULL);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            crate::gl!(gMain.state += 1);
        }
        5 => {
            if task_get(taskId, tMonSpriteDone) == 0 {
                task_set(
                    taskId,
                    4,
                    CreateMonSpriteFromNationalDexNumber(
                        crate::gl!((sPokedexListItem.r()).dexNum),
                        MON_PAGE_X,
                        MON_PAGE_Y,
                        0,
                    ) as i16,
                );
                crate::gl!(gSprites[task_get(taskId, 4)].oam.set_priority(0));
            }
            crate::gl!(gMain.state += 1);
        }
        6 => {
            let mut preservedPalettes: u32 = 0;
            if task_get(taskId, tBgLoaded) != 0 {
                preservedPalettes = 0x14;
            }
            if task_get(taskId, tMonSpriteDone) != 0 {
                preservedPalettes |= shl_i32(
                    1,
                    crate::gl!(gSprites[task_get(taskId, 4)].oam.paletteNum()) as u32 + 16,
                ) as u32;
            }
            BeginNormalPaletteFade(!preservedPalettes, 0, 16, 0, 0);
            SetVBlankCallback(crate::gl!(gPokedexVBlankCB));
            crate::gl!(gMain.state += 1);
        }
        7 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            HideBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gMain.state += 1);
        }
        8 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!(gMain.state += 1);
                if task_get(taskId, tSkipCry) == 0 {
                    StopCryAndClearCrySongs();
                    PlayCry_NormalNoDucking(
                        NationalPokedexNumToSpecies(crate::gl!((sPokedexListItem.r()).dexNum)),
                        0,
                        CRY_VOLUME_RS,
                        CRY_PRIORITY_NORMAL,
                    );
                } else {
                    crate::gl!(gMain.state += 1);
                }
            }
        }
        9 => {
            if IsCryPlayingOrClearCrySongs() == 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        10 => {
            task_set(taskId, tScrolling, FALSE as i16);
            task_set(taskId, tMonSpriteDone, FALSE as i16);
            task_set(taskId, tBgLoaded, TRUE as i16);
            task_set(taskId, tSkipCry, TRUE as i16);
            task_set_func(taskId, Some(Task_HandleInfoScreenInput));
            crate::gl!(gMain.state = 0);
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sPokedexView.r()).currentPage = PAGE_INFO);
                crate::gl!(gPokedexVBlankCB = crate::gl!(gMain.vblankCallback));
                SetVBlankCallback(None);
                let mut r2: u16 = 0;
                if task_get(taskId, tMonSpriteDone) != 0 {
                    r2 += DISPCNT_OBJ_ON;
                }
                if task_get(taskId, tBgLoaded) != 0 {
                    r2 |= DISPCNT_BG1_ON;
                }
                ResetOtherVideoRegisters(r2);
                crate::gl!(gMain.state = 1);
            }
        }
    }
}
fn FreeInfoScreenWindowAndBgBuffers() {
    FreeAllWindowBuffers();
    let mut tilemapBuffer: crate::global::Loan<'_, u8> = GetBgTilemapBuffer(0);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(1);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(2);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(3);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
}
pub(crate) fn Task_HandleInfoScreenInput(taskId: u8) {
    if task_get(taskId, tScrolling) != 0 {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        task_set_func(taskId, Some(Task_LoadInfoScreenWaitForFade));
        PlaySE(SE_DEX_SCROLL);
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        task_set_func(taskId, Some(Task_ExitInfoScreen));
        PlaySE(SE_PC_OFF);
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        match crate::gl!((sPokedexView.r()).selectedScreen) {
            AREA_SCREEN => {
                BeginNormalPaletteFade(0xffffffeb, 0, 0, 16, 0);
                crate::gl!((sPokedexView.r()).screenSwitchState = 1);
                task_set_func(taskId, Some(Task_SwitchScreensFromInfoScreen));
                PlaySE(SE_PIN);
            }
            CRY_SCREEN => {
                BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
                crate::gl!((sPokedexView.r()).screenSwitchState = 2);
                task_set_func(taskId, Some(Task_SwitchScreensFromInfoScreen));
                PlaySE(SE_PIN);
            }
            SIZE_SCREEN => {
                if crate::gl!((sPokedexListItem.r()).owned()) == 0 {
                    PlaySE(SE_FAILURE);
                } else {
                    BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
                    crate::gl!((sPokedexView.r()).screenSwitchState = 3);
                    task_set_func(taskId, Some(Task_SwitchScreensFromInfoScreen));
                    PlaySE(SE_PIN);
                }
            }
            CANCEL_SCREEN => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                task_set_func(taskId, Some(Task_ExitInfoScreen));
                PlaySE(SE_PC_OFF);
            }
            _ => {}
        }
        return;
    }
    if (crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
        || crate::gl!(gMain.newKeys) as i32 & L_BUTTON != 0
            && crate::gl!((crate::save_blocks::save2()).optionsButtonMode)
                == OPTIONS_BUTTON_MODE_LR)
        && crate::gl!((sPokedexView.r()).selectedScreen) > 0
    {
        crate::gl!((sPokedexView.r()).selectedScreen -= 1);
        HighlightScreenSelectBarItem(crate::gl!((sPokedexView.r()).selectedScreen), 0xD);
        PlaySE(SE_DEX_PAGE);
        return;
    }
    if (crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
        || crate::gl!(gMain.newKeys) as i32 & R_BUTTON != 0
            && crate::gl!((crate::save_blocks::save2()).optionsButtonMode)
                == OPTIONS_BUTTON_MODE_LR)
        && crate::gl!((sPokedexView.r()).selectedScreen) < CANCEL_SCREEN
    {
        crate::gl!((sPokedexView.r()).selectedScreen += 1);
        HighlightScreenSelectBarItem(crate::gl!((sPokedexView.r()).selectedScreen), 0xD);
        PlaySE(SE_DEX_PAGE);
    }
}
pub(crate) fn Task_SwitchScreensFromInfoScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAndDestroyMonPicSprite(task_get(taskId, 4) as u16);
        match crate::gl!((sPokedexView.r()).screenSwitchState) {
            2 => {
                task_set_func(taskId, Some(Task_LoadCryScreen));
            }
            3 => {
                task_set_func(taskId, Some(Task_LoadSizeScreen));
            }
            _ => {
                task_set_func(taskId, Some(Task_LoadAreaScreen));
            }
        }
    }
}
pub(crate) fn Task_LoadInfoScreenWaitForFade(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAndDestroyMonPicSprite(task_get(taskId, 4) as u16);
        task_set_func(taskId, Some(Task_LoadInfoScreen));
    }
}
pub(crate) fn Task_ExitInfoScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAndDestroyMonPicSprite(task_get(taskId, 4) as u16);
        FreeInfoScreenWindowAndBgBuffers();
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_LoadAreaScreen(taskId: u8) {
    match crate::gl!(gMain.state) {
        1 => {
            LoadScreenSelectBarSubmenu(0xD);
            HighlightSubmenuScreenSelectBarItem(0, 0xD);
            LoadPokedexBgPalette(crate::gl!((sPokedexView.r()).isSearchResults()));
            SetGpuReg(REG_OFFSET_BG1CNT, 3328);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            ShowPokedexAreaScreen(
                NationalPokedexNumToSpecies(crate::gl!((sPokedexListItem.r()).dexNum)),
                crate::global::Loan::to(crate::gl!(&(sPokedexView.r()).screenSwitchState)),
            );
            SetVBlankCallback(crate::gl!(gPokedexVBlankCB));
            crate::gl!((sPokedexView.r()).screenSwitchState = 0);
            crate::gl!(gMain.state = 0);
            task_set_func(taskId, Some(Task_WaitForAreaScreenInput));
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sPokedexView.r()).currentPage = PAGE_AREA);
                crate::gl!(gPokedexVBlankCB = crate::gl!(gMain.vblankCallback));
                SetVBlankCallback(None);
                ResetOtherVideoRegisters(DISPCNT_BG1_ON);
                crate::gl!((sPokedexView.r()).selectedScreen = AREA_SCREEN);
                crate::gl!(gMain.state = 1);
            }
        }
    }
}
pub(crate) fn Task_WaitForAreaScreenInput(taskId: u8) {
    if crate::gl!((sPokedexView.r()).screenSwitchState) != 0 {
        task_set_func(taskId, Some(Task_SwitchScreensFromAreaScreen));
    }
}
pub(crate) fn Task_SwitchScreensFromAreaScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        match crate::gl!((sPokedexView.r()).screenSwitchState) {
            2 => {
                task_set_func(taskId, Some(Task_LoadCryScreen));
            }
            _ => {
                task_set_func(taskId, Some(Task_LoadInfoScreen));
            }
        }
    }
}
pub(crate) fn Task_LoadCryScreen(taskId: u8) {
    match crate::gl!(gMain.state) {
        1 => {
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokedexMenu_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokedexCryScreen_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            FillWindowPixelBuffer(WIN_INFO, 0);
            PutWindowTilemap(WIN_INFO);
            PutWindowTilemap(WIN_VU_METER);
            PutWindowTilemap(WIN_CRY_WAVE);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            LoadScreenSelectBarSubmenu(0xD);
            HighlightSubmenuScreenSelectBarItem(1, 0xD);
            LoadPokedexBgPalette(crate::gl!((sPokedexView.r()).isSearchResults()));
            crate::gl!(gMain.state += 1);
        }
        3 => {
            ResetPaletteFade();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            PrintInfoScreenText(
                crate::global::Link::table(&crate::data::strings::gText_CryOf),
                82,
                33,
            );
            PrintCryScreenSpeciesName(0, crate::gl!((sPokedexListItem.r()).dexNum), 82, 49);
            crate::gl!(gMain.state += 1);
        }
        5 => {
            task_set(
                taskId,
                4,
                CreateMonSpriteFromNationalDexNumber(
                    crate::gl!((sPokedexListItem.r()).dexNum),
                    MON_PAGE_X,
                    MON_PAGE_Y,
                    0,
                ) as i16,
            );
            crate::gl!(gSprites[task_get(taskId, 4)].oam.set_priority(0));
            gDexCryScreenState.set(0);
            crate::gl!(gMain.state += 1);
        }
        6 => {
            let mut waveformWindow: CryScreenWindow = zeroed();
            waveformWindow.unk0 = 0x4020;
            waveformWindow.unk2 = 31;
            waveformWindow.paletteNo = 8;
            waveformWindow.yPos = 30;
            waveformWindow.xPos = 12;
            if LoadCryWaveformWindow(crate::global::lend(&mut waveformWindow), 2) != 0 {
                crate::gl!(gMain.state += 1);
                gDexCryScreenState.set(0);
            }
        }
        7 => {
            let mut cryMeter: CryScreenWindow = zeroed();
            cryMeter.paletteNo = 9;
            cryMeter.xPos = 18;
            cryMeter.yPos = 3;
            if LoadCryMeter(crate::global::lend(&mut cryMeter), 3) != 0 {
                crate::gl!(gMain.state += 1);
            }
            CopyWindowToVram(WIN_VU_METER, COPYWIN_GFX);
            CopyWindowToVram(WIN_INFO, COPYWIN_FULL);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
        }
        8 => {
            BeginNormalPaletteFade(0xffffffeb, 0, 0x10, 0, 0);
            SetVBlankCallback(crate::gl!(gPokedexVBlankCB));
            crate::gl!(gMain.state += 1);
        }
        9 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gMain.state += 1);
        }
        10 => {
            crate::gl!((sPokedexView.r()).screenSwitchState = 0);
            crate::gl!(gMain.state = 0);
            task_set_func(taskId, Some(Task_HandleCryScreenInput));
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                m4aMPlayStop(crate::gl!(&gMPlayInfo_BGM));
                crate::gl!((sPokedexView.r()).currentPage = PAGE_CRY);
                crate::gl!(gPokedexVBlankCB = crate::gl!(gMain.vblankCallback));
                SetVBlankCallback(None);
                ResetOtherVideoRegisters(DISPCNT_BG1_ON);
                crate::gl!((sPokedexView.r()).selectedScreen = CRY_SCREEN);
                crate::gl!(gMain.state = 1);
            }
        }
    }
}
pub(crate) fn Task_HandleCryScreenInput(taskId: u8) {
    UpdateCryWaveformWindow(2);
    if IsCryPlaying() != 0 {
        LoadPlayArrowPalette(TRUE);
    } else {
        LoadPlayArrowPalette(FALSE);
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        LoadPlayArrowPalette(TRUE);
        CryScreenPlayButton(NationalPokedexNumToSpecies(crate::gl!(
            (sPokedexListItem.r()).dexNum
        )));
    } else if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
            m4aMPlayContinue(crate::gl!(&gMPlayInfo_BGM));
            crate::gl!((sPokedexView.r()).screenSwitchState = 1);
            task_set_func(taskId, Some(Task_SwitchScreensFromCryScreen));
            PlaySE(SE_PC_OFF);
            return;
        }
        if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            || crate::gl!(gMain.newKeys) as i32 & L_BUTTON != 0
                && crate::gl!((crate::save_blocks::save2()).optionsButtonMode)
                    == OPTIONS_BUTTON_MODE_LR
        {
            BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
            m4aMPlayContinue(crate::gl!(&gMPlayInfo_BGM));
            crate::gl!((sPokedexView.r()).screenSwitchState = 2);
            task_set_func(taskId, Some(Task_SwitchScreensFromCryScreen));
            PlaySE(SE_DEX_PAGE);
            return;
        }
        if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            || crate::gl!(gMain.newKeys) as i32 & R_BUTTON != 0
                && crate::gl!((crate::save_blocks::save2()).optionsButtonMode)
                    == OPTIONS_BUTTON_MODE_LR
        {
            if crate::gl!((sPokedexListItem.r()).owned()) == 0 {
                PlaySE(SE_FAILURE);
            } else {
                BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
                m4aMPlayContinue(crate::gl!(&gMPlayInfo_BGM));
                crate::gl!((sPokedexView.r()).screenSwitchState = 3);
                task_set_func(taskId, Some(Task_SwitchScreensFromCryScreen));
                PlaySE(SE_DEX_PAGE);
            }
        }
    }
}
pub(crate) fn Task_SwitchScreensFromCryScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeCryScreen();
        FreeAndDestroyMonPicSprite(task_get(taskId, 4) as u16);
        match crate::gl!((sPokedexView.r()).screenSwitchState) {
            2 => {
                task_set_func(taskId, Some(Task_LoadAreaScreen));
            }
            3 => {
                task_set_func(taskId, Some(Task_LoadSizeScreen));
            }
            _ => {
                task_set_func(taskId, Some(Task_LoadInfoScreen));
            }
        }
    }
}
fn LoadPlayArrowPalette(cryPlaying: u8) {
    let mut color: u16 = 0;
    if cryPlaying != 0 {
        color = 914;
    } else {
        color = 687;
    }
    LoadPalette(crate::global::Loan::of(&mut color).cast(), 93, 2);
}
pub(crate) fn Task_LoadSizeScreen(taskId: u8) {
    let mut spriteId: u8 = 0;
    match crate::gl!(gMain.state) {
        1 => {
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokedexMenu_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokedexSizeScreen_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            FillWindowPixelBuffer(WIN_INFO, 0);
            PutWindowTilemap(WIN_INFO);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            LoadScreenSelectBarSubmenu(0xD);
            HighlightSubmenuScreenSelectBarItem(2, 0xD);
            LoadPokedexBgPalette(crate::gl!((sPokedexView.r()).isSearchResults()));
            crate::gl!(gMain.state += 1);
        }
        3 => {
            let mut string: CArray<u8, 64> = zeroed();
            StringCopy(
                crate::global::Loan::items(&mut string),
                crate::global::Link::table(&crate::data::strings::gText_SizeComparedTo),
            );
            StringAppend(
                crate::global::Loan::items(&mut string),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            );
            PrintInfoScreenText(
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(string.as_mut_ptr())
                },
                GetStringCenterAlignXOffset(
                    FONT_NORMAL as i32,
                    unsafe {
                        /* SAFETY: a local, which `GetStringCenterAlignXOffset` doesn't keep. */
                        crate::global::Link::new(string.as_mut_ptr())
                    },
                    DISPLAY_WIDTH as i32,
                ) as u8,
                121,
            );
            crate::gl!(gMain.state += 1);
        }
        4 => {
            ResetPaletteFade();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            spriteId = CreateSizeScreenTrainerPic(
                PlayerGenderToFrontTrainerPicId(crate::gl!(
                    (crate::save_blocks::save2()).playerGender
                )),
                152,
                56,
                0,
            ) as u8;
            crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
            crate::gl!(gSprites[spriteId].oam.set_matrixNum(1));
            crate::gl!(gSprites[spriteId].oam.set_priority(0));
            crate::gl!(
                gSprites[spriteId].y2 =
                    gPokedexEntries[crate::gl!((sPokedexListItem.r()).dexNum)].trainerOffset as i16
            );
            SetOamMatrix(
                1,
                gPokedexEntries[crate::gl!((sPokedexListItem.r()).dexNum)].trainerScale,
                0,
                0,
                gPokedexEntries[crate::gl!((sPokedexListItem.r()).dexNum)].trainerScale,
            );
            LoadPalette(
                crate::global::Rom::of(&*sSizeScreenSilhouette_Pal)
                    .link()
                    .cast(),
                (crate::gl!(gSprites[spriteId].oam.paletteNum()) + 16) * 16,
                32,
            );
            task_set(taskId, tTrainerSpriteId, spriteId as i16);
            crate::gl!(gMain.state += 1);
        }
        6 => {
            spriteId = CreateMonSpriteFromNationalDexNumber(
                crate::gl!((sPokedexListItem.r()).dexNum),
                88,
                56,
                1,
            ) as u8;
            crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
            crate::gl!(gSprites[spriteId].oam.set_matrixNum(2));
            crate::gl!(gSprites[spriteId].oam.set_priority(0));
            crate::gl!(
                gSprites[spriteId].y2 =
                    gPokedexEntries[crate::gl!((sPokedexListItem.r()).dexNum)].pokemonOffset as i16
            );
            SetOamMatrix(
                2,
                gPokedexEntries[crate::gl!((sPokedexListItem.r()).dexNum)].pokemonScale,
                0,
                0,
                gPokedexEntries[crate::gl!((sPokedexListItem.r()).dexNum)].pokemonScale,
            );
            LoadPalette(
                crate::global::Rom::of(&*sSizeScreenSilhouette_Pal)
                    .link()
                    .cast(),
                (crate::gl!(gSprites[spriteId].oam.paletteNum()) + 16) * 16,
                32,
            );
            task_set(taskId, 4, spriteId as i16);
            CopyWindowToVram(WIN_INFO, COPYWIN_FULL);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            BeginNormalPaletteFade(0xffffffeb, 0, 0x10, 0, 0);
            SetVBlankCallback(crate::gl!(gPokedexVBlankCB));
            crate::gl!(gMain.state += 1);
        }
        8 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            HideBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gMain.state += 1);
        }
        9 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sPokedexView.r()).screenSwitchState = 0);
                crate::gl!(gMain.state = 0);
                task_set_func(taskId, Some(Task_HandleSizeScreenInput));
            }
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sPokedexView.r()).currentPage = PAGE_SIZE);
                crate::gl!(gPokedexVBlankCB = crate::gl!(gMain.vblankCallback));
                SetVBlankCallback(None);
                ResetOtherVideoRegisters(DISPCNT_BG1_ON);
                crate::gl!((sPokedexView.r()).selectedScreen = SIZE_SCREEN);
                crate::gl!(gMain.state = 1);
            }
        }
    }
}
pub(crate) fn Task_HandleSizeScreenInput(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
        crate::gl!((sPokedexView.r()).screenSwitchState = 1);
        task_set_func(taskId, Some(Task_SwitchScreensFromSizeScreen));
        PlaySE(SE_PC_OFF);
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
        || crate::gl!(gMain.newKeys) as i32 & L_BUTTON != 0
            && crate::gl!((crate::save_blocks::save2()).optionsButtonMode) == OPTIONS_BUTTON_MODE_LR
    {
        BeginNormalPaletteFade(0xffffffeb, 0, 0, 0x10, 0);
        crate::gl!((sPokedexView.r()).screenSwitchState = 2);
        task_set_func(taskId, Some(Task_SwitchScreensFromSizeScreen));
        PlaySE(SE_DEX_PAGE);
    }
}
pub(crate) fn Task_SwitchScreensFromSizeScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAndDestroyMonPicSprite(task_get(taskId, 4) as u16);
        FreeAndDestroyTrainerPicSprite(task_get(taskId, tTrainerSpriteId) as u16);
        match crate::gl!((sPokedexView.r()).screenSwitchState) {
            2 => {
                task_set_func(taskId, Some(Task_LoadCryScreen));
            }
            _ => {
                task_set_func(taskId, Some(Task_LoadInfoScreen));
            }
        }
    }
}
fn LoadScreenSelectBarMain(unused: u16) {
    CopyToBgTilemapBuffer(
        1,
        {
            crate::global::Link::<u32>::table(
                &crate::data::graphics::gPokedexScreenSelectBarMain_Tilemap,
            )
            .cast()
        },
        0,
        0,
    );
}
fn LoadScreenSelectBarSubmenu(unused: u16) {
    CopyToBgTilemapBuffer(
        1,
        {
            crate::global::Link::<u32>::table(
                &crate::data::graphics::gPokedexScreenSelectBarSubmenu_Tilemap,
            )
            .cast()
        },
        0,
        0,
    );
}
fn HighlightScreenSelectBarItem(selectedScreen: u8, unused: u16) {
    let ptr: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(1).cast();
    for i in 0..SCREEN_COUNT {
        let row: u8 = i * 7 + 1;
        let mut newPalette: u16 = 0x4000;
        if i == selectedScreen {
            newPalette = 0x2000;
        }
        for j in 0..7u8 {
            *ptr.at(row as i32 + j as i32) =
                (*ptr.at(row as i32 + j as i32) as i32 % 4096) as u16 | newPalette;
            *ptr.at(row as i32 + j as i32 + 0x20) =
                (*ptr.at(row as i32 + j as i32 + 0x20) as i32 % 4096) as u16 | newPalette;
        }
    }
    CopyBgTilemapBufferToVram(1);
}
fn HighlightSubmenuScreenSelectBarItem(a: u8, b: u16) {
    let ptr: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(1).cast();
    for i in 0..4u8 {
        let row: u8 = i * 7 + 1;
        let mut newPalette: u32 = 0;
        if i == a || i == 3 {
            newPalette = 0x2000;
        } else {
            newPalette = 0x4000;
        }
        for j in 0..7u8 {
            *ptr.at(row as i32 + j as i32) =
                (*ptr.at(row as i32 + j as i32) as i32 % 4096) as u16 | newPalette as u16;
            *ptr.at(row as i32 + j as i32 + 0x20) =
                (*ptr.at(row as i32 + j as i32 + 0x20) as i32 % 4096) as u16 | newPalette as u16;
        }
    }
    CopyBgTilemapBufferToVram(1);
}
pub fn DisplayCaughtMonDexPage(dexNum: u16, otId: u32, personality: u32) -> u8 {
    let taskId: u8 = CreateTask(Some(Task_DisplayCaughtMonDexPage), 0);
    task_set(taskId, tState, 0);
    task_set(taskId, tDexNum, dexNum as i16);
    task_set(taskId, tOtIdLo, otId as i16);
    task_set(taskId, tOtIdHi, (otId >> 16) as i16);
    task_set(taskId, tPersonalityLo, personality as i16);
    task_set(taskId, tPersonalityHi, (personality >> 16) as i16);
    taskId
}
pub(crate) fn Task_DisplayCaughtMonDexPage(taskId: u8) {
    let mut spriteId: u8 = 0;
    let dexNum: u16 = task_get(taskId, tDexNum) as u16;
    match task_get(taskId, tState) {
        1 => {
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gPokedexMenu_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokedexInfoScreen_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            FillWindowPixelBuffer(WIN_INFO, 0);
            PutWindowTilemap(WIN_INFO);
            PutWindowTilemap(WIN_FOOTPRINT);
            DrawFootprint(WIN_FOOTPRINT, task_get(taskId, tDexNum) as u16);
            CopyWindowToVram(WIN_FOOTPRINT, COPYWIN_GFX);
            ResetPaletteFade();
            LoadPokedexBgPalette(FALSE);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        2 => {
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        3 => {
            PrintMonInfo(dexNum as u32, IsNationalPokedexEnabled(), 1, 1);
            CopyWindowToVram(WIN_INFO, COPYWIN_FULL);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        4 => {
            spriteId =
                CreateMonSpriteFromNationalDexNumber(dexNum, MON_PAGE_X, MON_PAGE_Y, 0) as u8;
            crate::gl!(gSprites[spriteId].oam.set_priority(0));
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            SetVBlankCallback(crate::gl!(gPokedexVBlankCB));
            task_set(taskId, 3, spriteId as i16);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        5 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            ShowBg(2);
            ShowBg(3);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        6 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                PlayCry_Normal(NationalPokedexNumToSpecies(dexNum), 0);
                task_set(taskId, tPalTimer, 0);
                task_set_func(taskId, Some(Task_HandleCaughtMonPageInput));
            }
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!(gPokedexVBlankCB = crate::gl!(gMain.vblankCallback));
                SetVBlankCallback(None);
                ResetOtherVideoRegisters(DISPCNT_BG0_ON);
                ResetBgsAndClearDma3BusyFlags(0);
                InitBgsFromTemplates(
                    0,
                    crate::global::Link::first(&sNewEntryInfoScreen_BgTemplate),
                    2,
                );
                SetBgTilemapBuffer(3, AllocZeroed(BG_SCREEN_SIZE).cast());
                SetBgTilemapBuffer(2, AllocZeroed(BG_SCREEN_SIZE).cast());
                InitWindows(crate::global::Rom::of(
                    &sNewEntryInfoScreen_WindowTemplates[0],
                ));
                DeactivateAllTextPrinters();
                task_set(taskId, tState, 1);
            }
        }
    }
}
pub(crate) fn Task_HandleCaughtMonPageInput(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        BeginNormalPaletteFade(PALETTES_BG, 0, 0, 16, 0);
        {
            let gl_i8 = task_get(taskId, 3);
            crate::gl!(gSprites[gl_i8].callback = Some(SpriteCB_SlideCaughtMonToCenter))
        };
        task_set_func(taskId, Some(Task_ExitCaughtMonPage));
    } else if ({
        task_set(taskId, tPalTimer, task_get(taskId, tPalTimer) + 1);
        task_get(taskId, tPalTimer)
    }) as i32
        & 16
        != 0
    {
        LoadPalette(
            {
                crate::global::Link::<u16>::table(&crate::data::graphics::gPokedexBgHoenn_Pal)
                    .at(1)
                    .cast()
            },
            49,
            14,
        );
    } else {
        LoadPalette(
            {
                crate::global::Link::<u16>::table(&crate::data::graphics::gPokedexBgHoenn_Pal)
                    .at(49)
                    .cast()
            },
            49,
            14,
        );
    }
}
pub(crate) fn Task_ExitCaughtMonPage(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let mut paletteNum: u8 = 0;
        SetGpuReg(REG_OFFSET_DISPCNT, 4160);
        FreeAllWindowBuffers();
        let mut buffer: crate::global::Loan<'_, u8> = GetBgTilemapBuffer(2);
        if !buffer.is_null() {
            Free(buffer.cast());
        }
        buffer = GetBgTilemapBuffer(3);
        if !buffer.is_null() {
            Free(buffer.cast());
        }
        let species: u16 = NationalPokedexNumToSpecies(task_get(taskId, tDexNum) as u16);
        let otId: u32 = (task_get(taskId, tOtIdHi) as u16 as u32) << 16
            | task_get(taskId, tOtIdLo) as u16 as u32;
        let personality: u32 = (task_get(taskId, tPersonalityHi) as u16 as u32) << 16
            | task_get(taskId, tPersonalityLo) as u16 as u32;
        paletteNum = crate::gl!(gSprites[task_get(taskId, 3)].oam.paletteNum()) as u8;
        let lzPaletteData: crate::global::Loan<'_, u32> =
            GetMonSpritePalFromSpeciesAndPersonality(species, otId, personality);
        LoadCompressedPalette(lzPaletteData, 0x100 + paletteNum as u16 * 16, 32);
        DestroyTask(taskId);
    }
}
pub(crate) fn SpriteCB_SlideCaughtMonToCenter(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x) < 120 {
        crate::gl!(sprite.x += 2);
    }
    if crate::gl!(sprite.x) > 120 {
        crate::gl!(sprite.x -= 2);
    }
    if crate::gl!(sprite.y) < 80 {
        crate::gl!(sprite.y += 1);
    }
    if crate::gl!(sprite.y) > 80 {
        crate::gl!(sprite.y -= 1);
    }
}
pub(crate) fn PrintMonInfo(num: u32, mut value: u32, owned: u32, newEntry: u32) {
    let mut str: CArray<u8, 16> = zeroed();
    let mut str2: CArray<u8, 32> = zeroed();
    let mut name: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut category: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut description: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if newEntry != 0 {
        PrintInfoScreenText(
            crate::global::Link::table(&crate::data::strings::gText_PokedexRegistration),
            GetStringCenterAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Link::table(&crate::data::strings::gText_PokedexRegistration),
                DISPLAY_WIDTH as i32,
            ) as u8,
            0,
        );
    }
    if value == 0 {
        value = NationalToHoennOrder(num as u16) as u32;
    } else {
        value = num;
    }
    ConvertIntToDecimalStringN(
        StringCopy(
            crate::global::Loan::items(&mut str),
            crate::global::Link::table(&crate::data::strings::gText_NumberClear01),
        ),
        value as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        3,
    );
    PrintInfoScreenText(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        0x60,
        0x19,
    );
    let natNum: u16 = NationalPokedexNumToSpecies(num as u16);
    if natNum != 0 {
        name = crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[natNum],
        );
    } else {
        name = crate::global::Link::first(&sText_TenDashes2);
    }
    PrintInfoScreenText(name, 0x84, 0x19);
    if owned != 0 {
        CopyMonCategoryText(num as i32, crate::global::Loan::items(&mut str2));
        category = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str2.as_mut_ptr())
        };
    } else {
        category = crate::global::Link::table(&crate::data::strings::gText_5MarksPokemon);
    }
    PrintInfoScreenText(category, 0x64, 0x29);
    PrintInfoScreenText(
        crate::global::Link::table(&crate::data::strings::gText_HTHeight),
        0x60,
        0x39,
    );
    PrintInfoScreenText(
        crate::global::Link::table(&crate::data::strings::gText_WTWeight),
        0x60,
        0x49,
    );
    if owned != 0 {
        PrintMonHeight(gPokedexEntries[num].height, 0x81, 0x39);
        PrintMonWeight(gPokedexEntries[num].weight, 0x81, 0x49);
    } else {
        PrintInfoScreenText(
            crate::global::Link::table(&crate::data::strings::gText_UnkHeight),
            0x81,
            0x39,
        );
        PrintInfoScreenText(
            crate::global::Link::table(&crate::data::strings::gText_UnkWeight),
            0x81,
            0x49,
        );
    }
    if owned != 0 {
        description = gPokedexEntries[num].description;
    } else {
        description = crate::global::Link::first(&sExpandedPlaceholder_PokedexDescription);
    }
    PrintInfoScreenText(
        description,
        GetStringCenterAlignXOffset(FONT_NORMAL as i32, description, DISPLAY_WIDTH as i32) as u8,
        95,
    );
}
fn PrintMonHeight(height: u16, left: u8, top: u8) {
    let mut buffer: CArray<u8, 16> = zeroed();
    let mut i: u8 = 0;
    let mut inches: u32 = (height as i32 * 10000 / 254) as u32;
    if inches % 10 >= 5 {
        inches += 10;
    }
    let feet: u32 = inches / 120;
    inches = (inches - feet * 120) / 10;
    buffer[{
        let t1 = i;
        i += 1;
        t1
    }] = EXT_CTRL_CODE_BEGIN;
    buffer[{
        let t2 = i;
        i += 1;
        t2
    }] = EXT_CTRL_CODE_CLEAR_TO;
    if feet / 10 == 0 {
        buffer[{
            let t3 = i;
            i += 1;
            t3
        }] = 18;
        buffer[{
            let t4 = i;
            i += 1;
            t4
        }] = feet as u8 + CHAR_0;
    } else {
        buffer[{
            let t5 = i;
            i += 1;
            t5
        }] = 12;
        buffer[{
            let t6 = i;
            i += 1;
            t6
        }] = (feet / 10) as u8 + CHAR_0;
        buffer[{
            let t7 = i;
            i += 1;
            t7
        }] = (feet % 10) as u8 + CHAR_0;
    }
    buffer[{
        let t8 = i;
        i += 1;
        t8
    }] = CHAR_SGL_QUOTE_RIGHT;
    buffer[{
        let t9 = i;
        i += 1;
        t9
    }] = (inches / 10) as u8 + CHAR_0;
    buffer[{
        let t10 = i;
        i += 1;
        t10
    }] = (inches % 10) as u8 + CHAR_0;
    buffer[{
        let t11 = i;
        i += 1;
        t11
    }] = CHAR_DBL_QUOTE_RIGHT;
    buffer[{
        let t12 = i;
        i += 1;
        t12
    }] = EOS;
    PrintInfoScreenText(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.as_mut_ptr())
        },
        left,
        top,
    );
}
fn PrintMonWeight(weight: u16, left: u8, top: u8) {
    let mut buffer: CArray<u8, 16> = zeroed();
    let mut lbs: u32 = (weight as i32 * 100000 / 4536) as u32;
    if lbs % 10 >= 5 {
        lbs += 10;
    }
    let mut i: u8 = 0;
    let mut output: u8 = FALSE;
    if ({
        buffer[i] = (lbs / 0x186a0) as u8 + CHAR_0;
        buffer[i]
    }) == CHAR_0
        && output == 0
    {
        buffer[{
            let t1 = i;
            i += 1;
            t1
        }] = CHAR_SPACER;
    } else {
        output = TRUE;
        i += 1;
    }
    lbs %= 0x186a0;
    if ({
        buffer[i] = (lbs / 10000) as u8 + CHAR_0;
        buffer[i]
    }) == CHAR_0
        && output == 0
    {
        buffer[{
            let t2 = i;
            i += 1;
            t2
        }] = CHAR_SPACER;
    } else {
        output = TRUE;
        i += 1;
    }
    lbs %= 10000;
    if ({
        buffer[i] = (lbs / 1000) as u8 + CHAR_0;
        buffer[i]
    }) == CHAR_0
        && output == 0
    {
        buffer[{
            let t3 = i;
            i += 1;
            t3
        }] = CHAR_SPACER;
    } else {
        i += 1;
    }
    lbs %= 1000;
    buffer[{
        let t4 = i;
        i += 1;
        t4
    }] = (lbs / 100) as u8 + CHAR_0;
    lbs %= 100;
    buffer[{
        let t5 = i;
        i += 1;
        t5
    }] = CHAR_PERIOD;
    buffer[{
        let t6 = i;
        i += 1;
        t6
    }] = (lbs / 10) as u8 + CHAR_0;
    buffer[{
        let t7 = i;
        i += 1;
        t7
    }] = CHAR_SPACE;
    buffer[{
        let t8 = i;
        i += 1;
        t8
    }] = CHAR_l;
    buffer[{
        let t9 = i;
        i += 1;
        t9
    }] = CHAR_b;
    buffer[{
        let t10 = i;
        i += 1;
        t10
    }] = CHAR_s;
    buffer[{
        let t11 = i;
        i += 1;
        t11
    }] = CHAR_PERIOD;
    buffer[{
        let t12 = i;
        i += 1;
        t12
    }] = EOS;
    PrintInfoScreenText(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.as_mut_ptr())
        },
        left,
        top,
    );
}
pub fn GetPokedexCategoryName(dexNum: u16) -> crate::global::Link<u8> {
    crate::global::Link::first(&gPokedexEntries[dexNum].categoryName)
}
#[unsafe(no_mangle)]
pub fn GetPokedexHeightWeight(dexNum: u16, data: u8) -> u16 {
    match data {
        0 => {
            return gPokedexEntries[dexNum].height;
        }
        1 => {
            return gPokedexEntries[dexNum].weight;
        }
        _ => {
            return 1;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn GetSetPokedexFlag(mut nationalDexNo: u16, caseID: u8) -> i8 {
    nationalDexNo -= 1;
    let index: u8 = (nationalDexNo as i32 / 8) as u8;
    let bit: u8 = (nationalDexNo as i32 % 8) as u8;
    let mask: u8 = shl_i32(1, bit as u32) as u8;
    let mut retVal: i8 = 0;
    match caseID {
        FLAG_GET_SEEN => {
            if crate::gl!((crate::save_blocks::save2()).pokedex.seen[index]) as i32 & mask as i32
                != 0
            {
                if crate::gl!((crate::save_blocks::save2()).pokedex.seen[index]) as i32
                    & mask as i32
                    == crate::gl!((crate::save_blocks::save1()).seen1[index]) as i32 & mask as i32
                    && crate::gl!((crate::save_blocks::save2()).pokedex.seen[index]) as i32
                        & mask as i32
                        == crate::gl!((crate::save_blocks::save1()).seen2[index]) as i32
                            & mask as i32
                {
                    retVal = 1;
                } else {
                    crate::gl!((crate::save_blocks::save2()).pokedex.seen[index] &= !mask);
                    crate::gl!((crate::save_blocks::save1()).seen1[index] &= !mask);
                    crate::gl!((crate::save_blocks::save1()).seen2[index] &= !mask);
                    retVal = 0;
                }
            }
        }
        FLAG_GET_CAUGHT => {
            if crate::gl!((crate::save_blocks::save2()).pokedex.owned[index]) as i32 & mask as i32
                != 0
            {
                if crate::gl!((crate::save_blocks::save2()).pokedex.owned[index]) as i32
                    & mask as i32
                    == crate::gl!((crate::save_blocks::save2()).pokedex.seen[index]) as i32
                        & mask as i32
                    && crate::gl!((crate::save_blocks::save2()).pokedex.owned[index]) as i32
                        & mask as i32
                        == crate::gl!((crate::save_blocks::save1()).seen1[index]) as i32
                            & mask as i32
                    && crate::gl!((crate::save_blocks::save2()).pokedex.owned[index]) as i32
                        & mask as i32
                        == crate::gl!((crate::save_blocks::save1()).seen2[index]) as i32
                            & mask as i32
                {
                    retVal = 1;
                } else {
                    crate::gl!((crate::save_blocks::save2()).pokedex.owned[index] &= !mask);
                    crate::gl!((crate::save_blocks::save2()).pokedex.seen[index] &= !mask);
                    crate::gl!((crate::save_blocks::save1()).seen1[index] &= !mask);
                    crate::gl!((crate::save_blocks::save1()).seen2[index] &= !mask);
                    retVal = 0;
                }
            }
        }
        FLAG_SET_SEEN => {
            crate::gl!((crate::save_blocks::save2()).pokedex.seen[index] |= mask);
            crate::gl!((crate::save_blocks::save1()).seen1[index] |= mask);
            crate::gl!((crate::save_blocks::save1()).seen2[index] |= mask);
        }
        FLAG_SET_CAUGHT => {
            crate::gl!((crate::save_blocks::save2()).pokedex.owned[index] |= mask);
        }
        _ => {}
    }
    retVal
}
pub fn GetNationalPokedexCount(caseID: u8) -> u16 {
    let mut count: u16 = 0;
    for i in 0..NATIONAL_DEX_DEOXYS {
        match caseID {
            FLAG_GET_SEEN => {
                if GetSetPokedexFlag(i + 1, FLAG_GET_SEEN) != 0 {
                    count += 1;
                }
            }
            FLAG_GET_CAUGHT if GetSetPokedexFlag(i + 1, FLAG_GET_CAUGHT) != 0 => {
                count += 1;
            }
            _ => {}
        }
    }
    count
}
pub fn GetHoennPokedexCount(caseID: u8) -> u16 {
    let mut count: u16 = 0;
    for i in 0..HOENN_DEX_DEOXYS {
        match caseID {
            FLAG_GET_SEEN => {
                if GetSetPokedexFlag(HoennToNationalOrder(i + 1), FLAG_GET_SEEN) != 0 {
                    count += 1;
                }
            }
            FLAG_GET_CAUGHT
                if GetSetPokedexFlag(HoennToNationalOrder(i + 1), FLAG_GET_CAUGHT) != 0 =>
            {
                count += 1;
            }
            _ => {}
        }
    }
    count
}
pub fn GetKantoPokedexCount(caseID: u8) -> u16 {
    let mut count: u16 = 0;
    for i in 0..NATIONAL_DEX_MEW {
        match caseID {
            FLAG_GET_SEEN => {
                if GetSetPokedexFlag(i + 1, FLAG_GET_SEEN) != 0 {
                    count += 1;
                }
            }
            FLAG_GET_CAUGHT if GetSetPokedexFlag(i + 1, FLAG_GET_CAUGHT) != 0 => {
                count += 1;
            }
            _ => {}
        }
    }
    count
}
#[unsafe(no_mangle)]
pub fn HasAllHoennMons() -> u16 {
    for i in 0..200u16 {
        if GetSetPokedexFlag(HoennToNationalOrder(i + 1), FLAG_GET_CAUGHT) == 0 {
            return FALSE as u16;
        }
    }
    TRUE as u16
}
pub fn HasAllKantoMons() -> u8 {
    for i in 0..150u16 {
        if GetSetPokedexFlag(i + 1, FLAG_GET_CAUGHT) == 0 {
            return FALSE;
        }
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn HasAllMons() -> u16 {
    for i in 0..150u16 {
        if GetSetPokedexFlag(i + 1, FLAG_GET_CAUGHT) == 0 {
            return FALSE as u16;
        }
    }
    let mut i: u16 = NATIONAL_DEX_MEW;
    while i < 248 {
        if GetSetPokedexFlag(i + 1, FLAG_GET_CAUGHT) == 0 {
            return FALSE as u16;
        }
        i += 1;
    }
    for i in NATIONAL_DEX_CELEBI..384 {
        if GetSetPokedexFlag(i + 1, FLAG_GET_CAUGHT) == 0 {
            return FALSE as u16;
        }
    }
    TRUE as u16
}
fn ResetOtherVideoRegisters(regBits: u16) {
    if regBits as i32 & DISPCNT_BG0_ON as i32 == 0 {
        ClearGpuRegBits(0, DISPCNT_BG0_ON);
        SetGpuReg(REG_OFFSET_BG0CNT, 0);
        SetGpuReg(REG_OFFSET_BG0HOFS, 0);
        SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    }
    if regBits as i32 & DISPCNT_BG1_ON as i32 == 0 {
        ClearGpuRegBits(0, DISPCNT_BG1_ON);
        SetGpuReg(REG_OFFSET_BG1CNT, 0);
        SetGpuReg(REG_OFFSET_BG1HOFS, 0);
        SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    }
    if regBits as i32 & DISPCNT_BG2_ON as i32 == 0 {
        ClearGpuRegBits(0, DISPCNT_BG2_ON);
        SetGpuReg(REG_OFFSET_BG2CNT, 0);
        SetGpuReg(REG_OFFSET_BG2HOFS, 0);
        SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    }
    if regBits as i32 & DISPCNT_BG3_ON == 0 {
        ClearGpuRegBits(0, DISPCNT_BG3_ON as u16);
        SetGpuReg(REG_OFFSET_BG3CNT, 0);
        SetGpuReg(REG_OFFSET_BG3HOFS, 0);
        SetGpuReg(REG_OFFSET_BG3VOFS, 0);
    }
    if regBits as i32 & DISPCNT_OBJ_ON as i32 == 0 {
        ClearGpuRegBits(0, DISPCNT_OBJ_ON);
        ResetSpriteData();
        FreeAllSpritePalettes();
        gReservedSpritePaletteCount.set(8);
    }
}
fn PrintInfoSubMenuText(windowId: u8, str: crate::global::Link<u8>, left: u8, top: u8) {
    let mut color: CArray<u8, 3> = zeroed();
    color[0] = 0x0;
    color[1] = TEXT_DYNAMIC_COLOR_6;
    color[2] = TEXT_COLOR_LIGHT_GRAY;
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        left,
        top,
        0,
        0,
        crate::global::Loan::items(&mut color),
        TEXT_SKIP_DRAW as i8,
        str,
    );
}
fn UnusedPrintNum(windowId: u8, num: u16, left: u8, top: u8) {
    let mut str: CArray<u8, 4> = zeroed();
    str[0] = CHAR_0 + (num as i32 / 100) as u8;
    str[1] = CHAR_0 + (num as i32 % 100 / 10) as u8;
    str[2] = CHAR_0 + (num as i32 % 100 % 10) as u8;
    str[3] = EOS;
    PrintInfoSubMenuText(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        left,
        top,
    );
}
fn PrintCryScreenSpeciesName(windowId: u8, mut num: u16, left: u8, top: u8) -> u8 {
    let mut str: CArray<u8, 11> = zeroed();
    let mut i: u8 = 0;
    while i < 11 {
        str[i] = EOS;
        i += 1;
    }
    num = NationalPokedexNumToSpecies(num);
    match num {
        0 => {
            i = 0;
            while i < 5 {
                str[i] = CHAR_HYPHEN;
                i += 1;
            }
        }
        _ => {
            i = 0;
            while (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[num][i]
                != EOS
                && i < POKEMON_NAME_LENGTH as u8
            {
                str[i] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[num][i];
                i += 1;
            }
        }
    }
    PrintInfoSubMenuText(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        left,
        top,
    );
    i
}
fn UnusedPrintMonName(windowId: u8, name: crate::global::Loan<'_, u8>, left: u8, top: u8) {
    let mut str: CArray<u8, 11> = zeroed();
    let mut i: u8 = 0;
    while i < 11 {
        str[i] = CHAR_SPACE;
        i += 1;
    }
    let mut nameLength: u8 = 0;
    while *name.at(nameLength) != 0x00 && nameLength < 11 {
        nameLength += 1;
    }
    for i in 0..nameLength {
        str[11 - nameLength as u32 + i as u32] = *name.at(i);
    }
    str[10] = EOS;
    PrintInfoSubMenuText(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        left,
        top,
    );
}
fn PrintDecimalNum(windowId: u8, num: u16, left: u8, top: u8) {
    let mut str: CArray<u8, 6> = zeroed();
    let mut outputted: u8 = FALSE;
    let mut result: u8 = (num as i32 / 1000) as u8;
    if result == 0 {
        str[0] = CHAR_SPACER;
        outputted = FALSE;
    } else {
        str[0] = CHAR_0 + result;
        outputted = TRUE;
    }
    result = (num as i32 % 1000 / 100) as u8;
    if result == 0 && outputted == 0 {
        str[1] = CHAR_SPACER;
    } else {
        str[1] = CHAR_0 + result;
    }
    str[2] = CHAR_0 + (num as i32 % 1000 % 100 / 10) as u8;
    str[3] = CHAR_DEC_SEPARATOR;
    str[4] = CHAR_0 + (num as i32 % 1000 % 100 % 10) as u8;
    str[5] = EOS;
    PrintInfoSubMenuText(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
        left,
        top,
    );
}
fn DrawFootprint(windowId: u8, dexNum: u16) {
    let mut footprint4bpp: CArray<u8, 128> = zeroed();
    let footprintGfx: crate::global::Loan<'_, u8> =
        gMonFootprintTable[NationalPokedexNumToSpecies(dexNum)];
    let mut tileIdx: u16 = 0;
    for i in 0..32u16 {
        let footprint1bpp: u8 = *footprintGfx.at(i);
        for j in 0..4u16 {
            let mut tile: u8 = 0;
            if footprint1bpp as i32 & shl_i32(1, 2 * j as u32) != 0 {
                tile |= FOOTPRINT_COLOR_IDX;
            }
            if footprint1bpp as i32 & shl_i32(2, 2 * j as u32) != 0 {
                tile |= 32;
            }
            footprint4bpp[tileIdx] = tile;
            tileIdx += 1;
        }
    }
    CopyToWindowPixelBuffer(
        windowId,
        crate::global::Loan::items(&mut footprint4bpp).cast(),
        128,
        0,
    );
}
fn RS_DrawFootprint(offset: u16, tileNum: u16) {
    *crate::global::Link::<u16>::video((VRAM + offset as i32 * 0x800 + 0x232) as usize) =
        0xF000 + tileNum;
    *crate::global::Link::<u16>::video((VRAM + offset as i32 * 0x800 + 0x234) as usize) =
        0xF000 + tileNum + 1;
    *crate::global::Link::<u16>::video((VRAM + offset as i32 * 0x800 + 0x272) as usize) =
        0xF000 + tileNum + 2;
    *crate::global::Link::<u16>::video((VRAM + offset as i32 * 0x800 + 0x274) as usize) =
        0xF000 + tileNum + 3;
}
fn GetNextPosition(direction: u8, mut position: u16, min: u16, max: u16) -> u16 {
    match direction {
        1 => {
            if position > min {
                position -= 1;
            }
        }
        0 => {
            if position < max {
                position += 1;
            }
        }
        3 => {
            if position > min {
                position -= 1;
            } else {
                position = max;
            }
        }
        2 => {
            if position < max {
                position += 1;
            } else {
                position = min;
            }
        }
        _ => {}
    }
    position
}
fn GetPokedexMonPersonality(species: u16) -> u32 {
    if species == SPECIES_UNOWN || species == SPECIES_SPINDA {
        if species == SPECIES_UNOWN {
            return crate::gl!((crate::save_blocks::save2()).pokedex.unownPersonality);
        } else {
            return crate::gl!((crate::save_blocks::save2()).pokedex.spindaPersonality);
        }
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn CreateMonSpriteFromNationalDexNumber(
    mut nationalNum: u16,
    x: i16,
    y: i16,
    paletteSlot: u16,
) -> u16 {
    nationalNum = NationalPokedexNumToSpecies(nationalNum);
    CreateMonPicSprite_HandleDeoxys(
        nationalNum,
        SHINY_ODDS,
        GetPokedexMonPersonality(nationalNum),
        TRUE,
        x,
        y,
        paletteSlot as u8,
        TAG_NONE,
    )
}
fn CreateSizeScreenTrainerPic(species: u16, x: i16, y: i16, paletteSlot: i8) -> u16 {
    CreateTrainerPicSprite(species, TRUE, x, y, paletteSlot as u8, TAG_NONE)
}
fn DoPokedexSearch(
    dexMode: u8,
    order: u8,
    abcGroup: u8,
    bodyColor: u8,
    mut type1: u8,
    mut type2: u8,
) -> i32 {
    let mut species: u16 = 0;
    let mut types: CArray<u8, 2> = zeroed();
    CreatePokedexList(dexMode, order);
    let mut i: u16 = 0;
    let mut resultsCount: u16 = 0;
    while i < NATIONAL_DEX_DEOXYS {
        if crate::gl!((sPokedexView.r()).pokedexList[i].seen()) != 0 {
            crate::gl!(
                (sPokedexView.r()).pokedexList[resultsCount] =
                    crate::gl!((sPokedexView.r()).pokedexList[i])
            );
            resultsCount += 1;
        }
        i += 1;
    }
    crate::gl!((sPokedexView.r()).pokemonListCount = resultsCount);
    if abcGroup != 0xFF {
        i = 0;
        resultsCount = 0;
        while i < crate::gl!((sPokedexView.r()).pokemonListCount) {
            species =
                NationalPokedexNumToSpecies(crate::gl!((sPokedexView.r()).pokedexList[i].dexNum));
            let firstLetter: u8 = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][0];
            if firstLetter >= sLetterSearchRanges[abcGroup][0]
                && (firstLetter as i32)
                    < sLetterSearchRanges[abcGroup][0] as i32
                        + sLetterSearchRanges[abcGroup][1] as i32
                || firstLetter >= sLetterSearchRanges[abcGroup][2]
                    && (firstLetter as i32)
                        < sLetterSearchRanges[abcGroup][2] as i32
                            + sLetterSearchRanges[abcGroup][3] as i32
            {
                crate::gl!(
                    (sPokedexView.r()).pokedexList[resultsCount] =
                        crate::gl!((sPokedexView.r()).pokedexList[i])
                );
                resultsCount += 1;
            }
            i += 1;
        }
        crate::gl!((sPokedexView.r()).pokemonListCount = resultsCount);
    }
    if bodyColor != 0xFF {
        i = 0;
        resultsCount = 0;
        while i < crate::gl!((sPokedexView.r()).pokemonListCount) {
            species =
                NationalPokedexNumToSpecies(crate::gl!((sPokedexView.r()).pokedexList[i].dexNum));
            if bodyColor
                == (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[species]
                    .bodyColor()
            {
                crate::gl!(
                    (sPokedexView.r()).pokedexList[resultsCount] =
                        crate::gl!((sPokedexView.r()).pokedexList[i])
                );
                resultsCount += 1;
            }
            i += 1;
        }
        crate::gl!((sPokedexView.r()).pokemonListCount = resultsCount);
    }
    if type1 != TYPE_NONE || type2 != TYPE_NONE {
        if type1 == TYPE_NONE {
            type1 = type2;
            type2 = TYPE_NONE;
        }
        if type2 == TYPE_NONE {
            i = 0;
            resultsCount = 0;
            while i < crate::gl!((sPokedexView.r()).pokemonListCount) {
                if crate::gl!((sPokedexView.r()).pokedexList[i].owned()) != 0 {
                    species = NationalPokedexNumToSpecies(crate::gl!(
                        (sPokedexView.r()).pokedexList[i].dexNum
                    ));
                    types[0] = (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[species]
                        .types[0];
                    types[1] = (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[species]
                        .types[1];
                    if types[0] == type1 || types[1] == type1 {
                        crate::gl!(
                            (sPokedexView.r()).pokedexList[resultsCount] =
                                crate::gl!((sPokedexView.r()).pokedexList[i])
                        );
                        resultsCount += 1;
                    }
                }
                i += 1;
            }
        } else {
            i = 0;
            resultsCount = 0;
            while i < crate::gl!((sPokedexView.r()).pokemonListCount) {
                if crate::gl!((sPokedexView.r()).pokedexList[i].owned()) != 0 {
                    species = NationalPokedexNumToSpecies(crate::gl!(
                        (sPokedexView.r()).pokedexList[i].dexNum
                    ));
                    types[0] = (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[species]
                        .types[0];
                    types[1] = (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[species]
                        .types[1];
                    if types[0] == type1 && types[1] == type2
                        || types[0] == type2 && types[1] == type1
                    {
                        crate::gl!(
                            (sPokedexView.r()).pokedexList[resultsCount] =
                                crate::gl!((sPokedexView.r()).pokedexList[i])
                        );
                        resultsCount += 1;
                    }
                }
                i += 1;
            }
        }
        crate::gl!((sPokedexView.r()).pokemonListCount = resultsCount);
    }
    if crate::gl!((sPokedexView.r()).pokemonListCount) != 0 {
        for i in crate::gl!((sPokedexView.r()).pokemonListCount)..NATIONAL_DEX_DEOXYS {
            crate::gl!((sPokedexView.r()).pokedexList[i].dexNum = 0xFFFF);
            crate::gl!((sPokedexView.r()).pokedexList[i].set_seen(FALSE as u16));
            crate::gl!((sPokedexView.r()).pokedexList[i].set_owned(FALSE as u16));
        }
    }
    resultsCount as i32
}
fn LoadSearchMenu() -> u8 {
    CreateTask(Some(Task_LoadSearchMenu), 0)
}
fn PrintSearchText(str: crate::global::Link<u8>, x: u32, y: u32) {
    let mut color: CArray<u8, 3> = zeroed();
    color[0] = 0x0;
    color[1] = TEXT_DYNAMIC_COLOR_6;
    color[2] = 0x2;
    AddTextPrinterParameterized4(
        0,
        FONT_NORMAL,
        x as u8,
        y as u8,
        0,
        0,
        crate::global::Loan::items(&mut color),
        TEXT_SKIP_DRAW as i8,
        str,
    );
}
fn ClearSearchMenuRect(x: u32, y: u32, width: u32, height: u32) {
    FillWindowPixelRect(0, 0, x as u16, y as u16, width as u16, height as u16);
}
pub(crate) fn Task_LoadSearchMenu(taskId: u8) {
    match crate::gl!(gMain.state) {
        1 => {
            LoadCompressedSpriteSheet(crate::global::Rom::first(&sInterfaceSpriteSheet).link().r());
            LoadSpritePalettes(crate::global::Link::first(&sInterfaceSpritePalette));
            CreateSearchParameterScrollArrows(taskId);
            for i in 0..(NUM_TASK_DATA as u16) {
                task_set(taskId, i, 0);
            }
            SetDefaultSearchModeAndOrder(taskId);
            HighlightSelectedSearchTopBarItem(SEARCH_TOPBAR_SEARCH);
            PrintSelectedSearchParameters(taskId);
            CopyWindowToVram(0, COPYWIN_FULL);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gMain.state += 1);
        }
        3 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            HideBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gMain.state += 1);
        }
        4 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set_func(taskId, Some(Task_SwitchToSearchMenuTopBar));
                crate::gl!(gMain.state = 0);
            }
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sPokedexView.r()).currentPage = PAGE_SEARCH);
                ResetOtherVideoRegisters(0);
                ResetBgsAndClearDma3BusyFlags(0);
                InitBgsFromTemplates(0, crate::global::Link::first(&sSearchMenu_BgTemplate), 4);
                SetBgTilemapBuffer(3, AllocZeroed(BG_SCREEN_SIZE).cast());
                SetBgTilemapBuffer(2, AllocZeroed(BG_SCREEN_SIZE).cast());
                SetBgTilemapBuffer(1, AllocZeroed(BG_SCREEN_SIZE).cast());
                SetBgTilemapBuffer(0, AllocZeroed(BG_SCREEN_SIZE).cast());
                InitWindows(crate::global::Rom::of(&sSearchMenu_WindowTemplate[0]));
                DeactivateAllTextPrinters();
                PutWindowTilemap(0);
                DecompressAndLoadBgGfxUsingHeap(
                    3,
                    {
                        crate::global::Link::<u32>::table(
                            &crate::data::graphics::gPokedexSearchMenu_Gfx,
                        )
                        .cast()
                    },
                    0x2000,
                    0,
                    0,
                );
                if IsNationalPokedexEnabled() == 0 {
                    CopyToBgTilemapBuffer(
                        3,
                        {
                            crate::global::Link::<u32>::table(
                                &crate::data::graphics::gPokedexSearchMenuHoenn_Tilemap,
                            )
                            .cast()
                        },
                        0,
                        0,
                    );
                } else {
                    CopyToBgTilemapBuffer(
                        3,
                        {
                            crate::global::Link::<u32>::table(
                                &crate::data::graphics::gPokedexSearchMenuNational_Tilemap,
                            )
                            .cast()
                        },
                        0,
                        0,
                    );
                }
                LoadPalette(
                    {
                        crate::global::Link::<u16>::table(
                            &crate::data::graphics::gPokedexSearchMenu_Pal,
                        )
                        .at(1)
                        .cast()
                    },
                    1,
                    126,
                );
                crate::gl!(gMain.state = 1);
            }
        }
    }
}
fn FreeSearchWindowAndBgBuffers() {
    FreeAllWindowBuffers();
    let mut tilemapBuffer: crate::global::Loan<'_, u8> = GetBgTilemapBuffer(0);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(1);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(2);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
    tilemapBuffer = GetBgTilemapBuffer(3);
    if !tilemapBuffer.is_null() {
        Free(tilemapBuffer.cast());
    }
}
pub(crate) fn Task_SwitchToSearchMenuTopBar(taskId: u8) {
    HighlightSelectedSearchTopBarItem(task_get(taskId, tTopBarItem) as u8);
    PrintSelectedSearchParameters(taskId);
    CopyWindowToVram(0, COPYWIN_GFX);
    CopyBgTilemapBufferToVram(3);
    task_set_func(taskId, Some(Task_HandleSearchTopBarInput));
}
pub(crate) fn Task_HandleSearchTopBarInput(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_PC_OFF);
        task_set_func(taskId, Some(Task_ExitSearch));
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        match task_get(taskId, tTopBarItem) {
            0 => {
                PlaySE(SE_PIN);
                task_set(taskId, tMenuItem, SEARCH_NAME as i16);
                task_set_func(taskId, Some(Task_SwitchToSearchMenu));
            }
            1 => {
                PlaySE(SE_PIN);
                task_set(taskId, tMenuItem, SEARCH_ORDER as i16);
                task_set_func(taskId, Some(Task_SwitchToSearchMenu));
            }
            2 => {
                PlaySE(SE_PC_OFF);
                task_set_func(taskId, Some(Task_ExitSearch));
            }
            _ => {}
        }
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
        && task_get(taskId, tTopBarItem) > SEARCH_TOPBAR_SEARCH as i16
    {
        PlaySE(SE_DEX_PAGE);
        task_set(taskId, tTopBarItem, task_get(taskId, tTopBarItem) - 1);
        HighlightSelectedSearchTopBarItem(task_get(taskId, tTopBarItem) as u8);
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
        && task_get(taskId, tTopBarItem) < SEARCH_TOPBAR_CANCEL as i16
    {
        PlaySE(SE_DEX_PAGE);
        task_set(taskId, tTopBarItem, task_get(taskId, tTopBarItem) + 1);
        HighlightSelectedSearchTopBarItem(task_get(taskId, tTopBarItem) as u8);
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
    }
}
pub(crate) fn Task_SwitchToSearchMenu(taskId: u8) {
    HighlightSelectedSearchMenuItem(
        task_get(taskId, tTopBarItem) as u8,
        task_get(taskId, tMenuItem) as u8,
    );
    PrintSelectedSearchParameters(taskId);
    CopyWindowToVram(0, COPYWIN_GFX);
    CopyBgTilemapBufferToVram(3);
    task_set_func(taskId, Some(Task_HandleSearchMenuInput));
}
pub(crate) fn Task_HandleSearchMenuInput(taskId: u8) {
    let mut movementMap: crate::global::Loan<'_, CArray<u8, 4>> = crate::global::Link::NULL;
    if task_get(taskId, tTopBarItem) != SEARCH_TOPBAR_SEARCH as i16 {
        if IsNationalPokedexEnabled() == 0 {
            movementMap = crate::global::Rom::of(&*sSearchMovementMap_ShiftHoennDex)
                .link()
                .cast();
        } else {
            movementMap = crate::global::Rom::of(&*sSearchMovementMap_ShiftNatDex)
                .link()
                .cast();
        }
    } else {
        if IsNationalPokedexEnabled() == 0 {
            movementMap = crate::global::Rom::of(&*sSearchMovementMap_SearchHoennDex)
                .link()
                .cast();
        } else {
            movementMap = crate::global::Rom::of(&*sSearchMovementMap_SearchNatDex)
                .link()
                .cast();
        }
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_BALL);
        SetDefaultSearchModeAndOrder(taskId);
        task_set_func(taskId, Some(Task_SwitchToSearchMenuTopBar));
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        if task_get(taskId, tMenuItem) == SEARCH_OK {
            if task_get(taskId, tTopBarItem) != SEARCH_TOPBAR_SEARCH as i16 {
                sPokeBallRotation.set(POKEBALL_ROTATION_TOP);
                crate::gl!(
                    (sPokedexView.r()).pokeBallRotationBackup = POKEBALL_ROTATION_TOP as u16
                );
                sLastSelectedPokemon.set(0);
                crate::gl!((sPokedexView.r()).selectedPokemonBackup = 0);
                crate::gl!(
                    (crate::save_blocks::save2()).pokedex.mode =
                        GetSearchModeSelection(taskId, SEARCH_MODE)
                );
                if IsNationalPokedexEnabled() == 0 {
                    crate::gl!((crate::save_blocks::save2()).pokedex.mode = DEX_MODE_HOENN as u8);
                }
                crate::gl!(
                    (sPokedexView.r()).dexModeBackup =
                        crate::gl!((crate::save_blocks::save2()).pokedex.mode) as u16
                );
                crate::gl!(
                    (crate::save_blocks::save2()).pokedex.order =
                        GetSearchModeSelection(taskId, SEARCH_ORDER)
                );
                crate::gl!(
                    (sPokedexView.r()).dexOrderBackup =
                        crate::gl!((crate::save_blocks::save2()).pokedex.order) as u16
                );
                PlaySE(SE_PC_OFF);
                task_set_func(taskId, Some(Task_ExitSearch));
            } else {
                EraseAndPrintSearchTextBox(crate::global::Link::table(
                    &crate::data::strings::gText_SearchingPleaseWait,
                ));
                task_set_func(taskId, Some(Task_StartPokedexSearch));
                PlaySE(SE_DEX_SEARCH);
                CopyWindowToVram(0, COPYWIN_GFX);
            }
        } else {
            PlaySE(SE_PIN);
            task_set_func(taskId, Some(Task_SelectSearchMenuItem));
        }
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
        && (*movementMap.at(task_get(taskId, tMenuItem)))[0] != 0xFF
    {
        PlaySE(SE_SELECT);
        task_set(
            taskId,
            tMenuItem,
            (*movementMap.at(task_get(taskId, tMenuItem)))[0] as i16,
        );
        HighlightSelectedSearchMenuItem(
            task_get(taskId, tTopBarItem) as u8,
            task_get(taskId, tMenuItem) as u8,
        );
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
        && (*movementMap.at(task_get(taskId, tMenuItem)))[1] != 0xFF
    {
        PlaySE(SE_SELECT);
        task_set(
            taskId,
            tMenuItem,
            (*movementMap.at(task_get(taskId, tMenuItem)))[1] as i16,
        );
        HighlightSelectedSearchMenuItem(
            task_get(taskId, tTopBarItem) as u8,
            task_get(taskId, tMenuItem) as u8,
        );
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0
        && (*movementMap.at(task_get(taskId, tMenuItem)))[2] != 0xFF
    {
        PlaySE(SE_SELECT);
        task_set(
            taskId,
            tMenuItem,
            (*movementMap.at(task_get(taskId, tMenuItem)))[2] as i16,
        );
        HighlightSelectedSearchMenuItem(
            task_get(taskId, tTopBarItem) as u8,
            task_get(taskId, tMenuItem) as u8,
        );
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
        && (*movementMap.at(task_get(taskId, tMenuItem)))[3] != 0xFF
    {
        PlaySE(SE_SELECT);
        task_set(
            taskId,
            tMenuItem,
            (*movementMap.at(task_get(taskId, tMenuItem)))[3] as i16,
        );
        HighlightSelectedSearchMenuItem(
            task_get(taskId, tTopBarItem) as u8,
            task_get(taskId, tMenuItem) as u8,
        );
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
    }
}
pub(crate) fn Task_StartPokedexSearch(taskId: u8) {
    let dexMode: u8 = GetSearchModeSelection(taskId, SEARCH_MODE);
    let order: u8 = GetSearchModeSelection(taskId, SEARCH_ORDER);
    let abcGroup: u8 = GetSearchModeSelection(taskId, SEARCH_NAME);
    let bodyColor: u8 = GetSearchModeSelection(taskId, SEARCH_COLOR);
    let type1: u8 = GetSearchModeSelection(taskId, SEARCH_TYPE_LEFT);
    let type2: u8 = GetSearchModeSelection(taskId, SEARCH_TYPE_RIGHT);
    DoPokedexSearch(dexMode, order, abcGroup, bodyColor, type1, type2);
    task_set_func(taskId, Some(Task_WaitAndCompleteSearch));
}
pub(crate) fn Task_WaitAndCompleteSearch(taskId: u8) {
    if IsSEPlaying() == 0 {
        if crate::gl!((sPokedexView.r()).pokemonListCount) != 0 {
            PlaySE(SE_SUCCESS);
            EraseAndPrintSearchTextBox(crate::global::Link::table(
                &crate::data::strings::gText_SearchCompleted,
            ));
        } else {
            PlaySE(SE_FAILURE);
            EraseAndPrintSearchTextBox(crate::global::Link::table(
                &crate::data::strings::gText_NoMatchingPkmnWereFound,
            ));
        }
        task_set_func(taskId, Some(Task_SearchCompleteWaitForInput));
        CopyWindowToVram(0, COPYWIN_GFX);
    }
}
pub(crate) fn Task_SearchCompleteWaitForInput(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        if crate::gl!((sPokedexView.r()).pokemonListCount) != 0 {
            crate::gl!((sPokedexView.r()).screenSwitchState = 1);
            crate::gl!(
                (sPokedexView.r()).dexMode = GetSearchModeSelection(taskId, SEARCH_MODE) as u16
            );
            crate::gl!(
                (sPokedexView.r()).dexOrder = GetSearchModeSelection(taskId, SEARCH_ORDER) as u16
            );
            task_set_func(taskId, Some(Task_ExitSearch));
            PlaySE(SE_PC_OFF);
        } else {
            task_set_func(taskId, Some(Task_SwitchToSearchMenu));
            PlaySE(SE_BALL);
        }
    }
}
pub(crate) fn Task_SelectSearchMenuItem(taskId: u8) {
    DrawOrEraseSearchParameterBox(FALSE);
    let menuItem: u8 = task_get(taskId, tMenuItem) as u8;
    let cursorPos: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[menuItem].taskDataCursorPos).cast();
    let scrollOffset: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[menuItem].taskDataScrollOffset).cast();
    task_set(taskId, tCursorPos, *cursorPos as i16);
    task_set(taskId, tScrollOffset, *scrollOffset as i16);
    PrintSearchParameterText(taskId);
    PrintSelectorArrow(*cursorPos as u32);
    task_set_func(taskId, Some(Task_HandleSearchParameterInput));
    CopyWindowToVram(0, COPYWIN_GFX);
    CopyBgTilemapBufferToVram(3);
}
pub(crate) fn Task_HandleSearchParameterInput(taskId: u8) {
    let mut texts: crate::global::Loan<'_, SearchOptionText> = crate::global::Link::NULL;
    let menuItem: u8 = task_get(taskId, tMenuItem) as u8;
    texts = sSearchOptions[menuItem].texts;
    let mut cursorPos: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[menuItem].taskDataCursorPos).cast();
    let mut scrollOffset: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[menuItem].taskDataScrollOffset).cast();
    let maxOption: u16 = sSearchOptions[menuItem].numOptions - 1;
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_PIN);
        ClearSearchParameterBoxText();
        DrawOrEraseSearchParameterBox(TRUE);
        task_set_func(taskId, Some(Task_SwitchToSearchMenu));
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_BALL);
        ClearSearchParameterBoxText();
        DrawOrEraseSearchParameterBox(TRUE);
        *cursorPos = task_get(taskId, tCursorPos) as u16;
        *scrollOffset = task_get(taskId, tScrollOffset) as u16;
        task_set_func(taskId, Some(Task_SwitchToSearchMenu));
        CopyWindowToVram(0, COPYWIN_GFX);
        CopyBgTilemapBufferToVram(3);
        return;
    }
    let mut moved: u8 = FALSE;
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        if *cursorPos != 0 {
            EraseSelectorArrow(*cursorPos as u32);
            *cursorPos -= 1;
            PrintSelectorArrow(*cursorPos as u32);
            moved = TRUE;
        } else if *scrollOffset != 0 {
            *scrollOffset -= 1;
            PrintSearchParameterText(taskId);
            PrintSelectorArrow(*cursorPos as u32);
            moved = TRUE;
        }
        if moved != 0 {
            PlaySE(SE_SELECT);
            EraseAndPrintSearchTextBox(
                (*texts.at(*cursorPos as i32 + *scrollOffset as i32)).description,
            );
            CopyWindowToVram(0, COPYWIN_GFX);
        }
        return;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        if *cursorPos < MAX_SEARCH_PARAM_CURSOR_POS && *cursorPos < maxOption {
            EraseSelectorArrow(*cursorPos as u32);
            *cursorPos += 1;
            PrintSelectorArrow(*cursorPos as u32);
            moved = TRUE;
        } else if maxOption > MAX_SEARCH_PARAM_CURSOR_POS
            && (*scrollOffset as i32) < maxOption as i32 - MAX_SEARCH_PARAM_CURSOR_POS as i32
        {
            *scrollOffset += 1;
            PrintSearchParameterText(taskId);
            PrintSelectorArrow(5);
            moved = TRUE;
        }
        if moved != 0 {
            PlaySE(SE_SELECT);
            EraseAndPrintSearchTextBox(
                (*texts.at(*cursorPos as i32 + *scrollOffset as i32)).description,
            );
            CopyWindowToVram(0, COPYWIN_GFX);
        }
    }
}
pub(crate) fn Task_ExitSearch(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ExitSearchWaitForFade));
}
pub(crate) fn Task_ExitSearchWaitForFade(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeSearchWindowAndBgBuffers();
        DestroyTask(taskId);
    }
}
pub fn SetSearchRectHighlight(flags: u8, x: u8, y: u8, width: u8) {
    let mut temp: u16 = 0;
    let ptr: u32 = GetBgTilemapBuffer(3).addr() as u32;
    for i in 0..(width as u16) {
        temp = unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *((ptr + (y as u32) * 64 + (x as u32 + i as u32) * 2) as usize as *mut u16)
        };
        temp &= 0x0fff;
        temp |= (flags as u16) << 12;
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *((ptr + (y as u32) * 64 + (x as u32 + i as u32) * 2) as usize as *mut u16) = temp
        };
        temp = unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *((ptr + (y as u32 + 1) * 64 + (x as u32 + i as u32) * 2) as usize as *mut u16)
        };
        temp &= 0x0fff;
        temp |= (flags as u16) << 12;
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *((ptr + (y as u32 + 1) * 64 + (x as u32 + i as u32) * 2) as usize as *mut u16) = temp
        };
    }
}
fn DrawSearchMenuItemBgHighlight(searchBg: u8, unselected: u8, disabled: u8) {
    let highlightFlags: u8 = unselected & 1 | (disabled & 1) << 1;
    'l1: {
        let sw1: u8 = searchBg;
        let mut fall = false;
        if sw1 == SEARCH_TOPBAR_SEARCH || sw1 == SEARCH_TOPBAR_SHIFT || sw1 == SEARCH_TOPBAR_CANCEL
        {
            SetSearchRectHighlight(
                highlightFlags,
                sSearchMenuTopBarItems[searchBg].highlightX,
                sSearchMenuTopBarItems[searchBg].highlightY,
                sSearchMenuTopBarItems[searchBg].highlightWidth,
            );
            break 'l1;
        }
        if sw1 == 3 || sw1 == 4 || sw1 == 7 || sw1 == 8 {
            fall = true;
            SetSearchRectHighlight(
                highlightFlags,
                sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgX,
                sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgY,
                sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgWidth,
            );
        }
        if fall || sw1 == 5 || sw1 == 6 {
            SetSearchRectHighlight(
                highlightFlags,
                sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].selectionBgX,
                sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].selectionBgY,
                sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].selectionBgWidth,
            );
            break 'l1;
        }
        if sw1 == 10 {
            SetSearchRectHighlight(
                highlightFlags,
                sSearchMenuItems[2].titleBgX,
                sSearchMenuItems[2].titleBgY,
                sSearchMenuItems[2].titleBgWidth,
            );
            break 'l1;
        }
        if sw1 == 9 {
            if IsNationalPokedexEnabled() == 0 {
                SetSearchRectHighlight(
                    highlightFlags,
                    sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgX,
                    sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgY - 2,
                    sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgWidth,
                );
            } else {
                SetSearchRectHighlight(
                    highlightFlags,
                    sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgX,
                    sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgY,
                    sSearchMenuItems[searchBg as i32 - SEARCH_TOPBAR_COUNT].titleBgWidth,
                );
            }
            break 'l1;
        }
    }
}
fn SetInitialSearchMenuBgHighlights(topBarItem: u8) {
    match topBarItem {
        SEARCH_TOPBAR_SEARCH => {
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_SEARCH, FALSE, FALSE);
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_SHIFT, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_CANCEL, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(3, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(4, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(10, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(5, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(6, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(7, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(8, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(9, TRUE, FALSE);
        }
        SEARCH_TOPBAR_SHIFT => {
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_SEARCH, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_SHIFT, FALSE, FALSE);
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_CANCEL, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(3, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(4, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(10, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(5, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(6, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(7, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(8, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(9, TRUE, FALSE);
        }
        SEARCH_TOPBAR_CANCEL => {
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_SEARCH, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_SHIFT, TRUE, FALSE);
            DrawSearchMenuItemBgHighlight(SEARCH_TOPBAR_CANCEL, FALSE, FALSE);
            DrawSearchMenuItemBgHighlight(3, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(4, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(10, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(5, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(6, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(7, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(8, TRUE, TRUE);
            DrawSearchMenuItemBgHighlight(9, TRUE, TRUE);
        }
        _ => {}
    }
}
fn HighlightSelectedSearchTopBarItem(topBarItem: u8) {
    SetInitialSearchMenuBgHighlights(topBarItem);
    EraseAndPrintSearchTextBox(sSearchMenuTopBarItems[topBarItem].description);
}
fn HighlightSelectedSearchMenuItem(topBarItem: u8, menuItem: u8) {
    SetInitialSearchMenuBgHighlights(topBarItem);
    match menuItem {
        SEARCH_NAME => {
            DrawSearchMenuItemBgHighlight(3, FALSE, FALSE);
        }
        SEARCH_COLOR => {
            DrawSearchMenuItemBgHighlight(4, FALSE, FALSE);
        }
        SEARCH_TYPE_LEFT => {
            DrawSearchMenuItemBgHighlight(10, FALSE, FALSE);
            DrawSearchMenuItemBgHighlight(5, FALSE, FALSE);
        }
        SEARCH_TYPE_RIGHT => {
            DrawSearchMenuItemBgHighlight(10, FALSE, FALSE);
            DrawSearchMenuItemBgHighlight(6, FALSE, FALSE);
        }
        SEARCH_ORDER => {
            DrawSearchMenuItemBgHighlight(7, FALSE, FALSE);
        }
        SEARCH_MODE => {
            DrawSearchMenuItemBgHighlight(8, FALSE, FALSE);
        }
        6 => {
            DrawSearchMenuItemBgHighlight(9, FALSE, FALSE);
        }
        _ => {}
    }
    EraseAndPrintSearchTextBox(sSearchMenuItems[menuItem].description);
}
fn PrintSelectedSearchParameters(taskId: u8) {
    ClearSearchMenuRect(40, 16, 96, 80);
    let mut searchParamId: u16 =
        task_get(taskId, tCursorPos_Name) as u16 + task_get(taskId, tScrollOffset_Name) as u16;
    PrintSearchText(sDexSearchNameOptions[searchParamId].title, 0x2D, 0x11);
    searchParamId =
        task_get(taskId, tCursorPos_Color) as u16 + task_get(taskId, tScrollOffset_Color) as u16;
    PrintSearchText(sDexSearchColorOptions[searchParamId].title, 0x2D, 0x21);
    searchParamId = task_get(taskId, tCursorPos_TypeLeft) as u16
        + task_get(taskId, tScrollOffset_TypeLeft) as u16;
    PrintSearchText(sDexSearchTypeOptions[searchParamId].title, 0x2D, 0x31);
    searchParamId = task_get(taskId, tCursorPos_TypeRight) as u16
        + task_get(taskId, tScrollOffset_TypeRight) as u16;
    PrintSearchText(sDexSearchTypeOptions[searchParamId].title, 0x5D, 0x31);
    searchParamId =
        task_get(taskId, tCursorPos_Order) as u16 + task_get(taskId, tScrollOffset_Order) as u16;
    PrintSearchText(sDexOrderOptions[searchParamId].title, 0x2D, 0x41);
    if IsNationalPokedexEnabled() != 0 {
        searchParamId =
            task_get(taskId, tCursorPos_Mode) as u16 + task_get(taskId, tScrollOffset_Mode) as u16;
        PrintSearchText(sDexModeOptions[searchParamId].title, 0x2D, 0x51);
    }
}
fn DrawOrEraseSearchParameterBox(erase: u8) {
    let mut i: u16 = 0;
    let ptr: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(3).cast();
    if erase == 0 {
        *ptr.at(17) = 0xC0B;
        i = 0x12;
        while i < 0x1F {
            *ptr.at(i) = 0x80D;
            i += 1;
        }
        for j in 1..13u16 {
            *ptr.at(17).at(j as i32 * 32) = 0x40A;
            for i in 0x12..0x1F {
                *ptr.at(j as i32 * 32).at(i) = 2;
            }
        }
        *ptr.at(433) = 0x40B;
        for i in 0x12..0x1F {
            *ptr.at(416).at(i) = 0xD;
        }
    } else {
        for j in 0..14u16 {
            for i in 0x11..0x1E {
                *ptr.at(j as i32 * 32).at(i) = 0x4F;
            }
        }
    }
}
fn PrintSearchParameterText(taskId: u8) {
    let texts: crate::global::Loan<'_, SearchOptionText> =
        sSearchOptions[task_get(taskId, tMenuItem)].texts;
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gTasks[taskId].data[sSearchOptions[task_get(taskId, tMenuItem)].taskDataCursorPos]
    ))
    .cast();
    let scrollOffset: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gTasks[taskId].data[sSearchOptions[task_get(taskId, tMenuItem)].taskDataScrollOffset]
    ))
    .cast();
    ClearSearchParameterBoxText();
    let mut i: u16 = 0;
    let mut j: u16 = *scrollOffset;
    while i < MAX_SEARCH_PARAM_ON_SCREEN && !(*texts.at(j)).title.is_null() {
        PrintSearchParameterTitle(i as u32, (*texts.at(j)).title);
        i += 1;
        j += 1;
    }
    EraseAndPrintSearchTextBox((*texts.at(*cursorPos as i32 + *scrollOffset as i32)).description);
}
fn GetSearchModeSelection(taskId: u8, option: u8) -> u8 {
    let cursorPos: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[option].taskDataCursorPos).cast();
    let scrollOffset: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[option].taskDataScrollOffset).cast();
    let id: u16 = *cursorPos + *scrollOffset;
    'l1: {
        let sw1: u8 = option;
        let matched = sw1 == SEARCH_MODE
            || sw1 == SEARCH_ORDER
            || sw1 == SEARCH_NAME
            || sw1 == SEARCH_COLOR
            || sw1 == SEARCH_TYPE_LEFT
            || sw1 == SEARCH_TYPE_RIGHT;
        let fall = false;
        if !matched {
            return 0;
        }
        if sw1 == SEARCH_MODE {
            return sPokedexModes[id];
        }
        if sw1 == SEARCH_ORDER {
            return sOrderOptions[id];
        }
        if sw1 == SEARCH_NAME {
            if id == 0 {
                return 0xFF;
            } else {
                return id as u8;
            }
        }
        if fall || sw1 == SEARCH_COLOR {
            if id == 0 {
                return 0xFF;
            } else {
                return id as u8 - 1;
            }
        }
        if fall || sw1 == SEARCH_TYPE_LEFT || sw1 == SEARCH_TYPE_RIGHT {
            return sDexSearchTypeIds[id];
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetDefaultSearchModeAndOrder(taskId: u8) {
    let mut selected: u16 = 0;
    match crate::gl!((sPokedexView.r()).dexModeBackup) {
        DEX_MODE_NATIONAL => {
            selected = DEX_MODE_NATIONAL;
        }
        _ => {
            selected = DEX_MODE_HOENN;
        }
    }
    task_set(taskId, tCursorPos_Mode, selected as i16);
    match crate::gl!((sPokedexView.r()).dexOrderBackup) {
        ORDER_ALPHABETICAL => {
            selected = ORDER_ALPHABETICAL;
        }
        ORDER_HEAVIEST => {
            selected = ORDER_HEAVIEST;
        }
        ORDER_LIGHTEST => {
            selected = ORDER_LIGHTEST;
        }
        ORDER_TALLEST => {
            selected = ORDER_TALLEST;
        }
        ORDER_SMALLEST => {
            selected = ORDER_SMALLEST;
        }
        _ => {
            selected = ORDER_NUMERICAL;
        }
    }
    task_set(taskId, tCursorPos_Order, selected as i16);
}
fn SearchParamCantScrollUp(taskId: u8) -> u8 {
    let menuItem: u8 = task_get(taskId, tMenuItem) as u8;
    let scrollOffset: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[menuItem].taskDataScrollOffset).cast();
    let lastOption: u16 = sSearchOptions[menuItem].numOptions - 1;
    if lastOption > MAX_SEARCH_PARAM_CURSOR_POS && *scrollOffset != 0 {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SearchParamCantScrollDown(taskId: u8) -> u8 {
    let menuItem: u8 = task_get(taskId, tMenuItem) as u8;
    let scrollOffset: crate::global::Loan<'_, u16> =
        task_data_ptr(taskId, sSearchOptions[menuItem].taskDataScrollOffset).cast();
    let lastOption: u16 = sSearchOptions[menuItem].numOptions - 1;
    if lastOption > MAX_SEARCH_PARAM_CURSOR_POS
        && (*scrollOffset as i32) < lastOption as i32 - MAX_SEARCH_PARAM_CURSOR_POS as i32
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
pub(crate) fn SpriteCB_SearchParameterScrollArrow(sprite: &crate::global::Global<Sprite>) {
    if task_func(crate::gl!(sprite.data[sTaskId]))
        == Some(Task_HandleSearchParameterInput as fn(u8))
    {
        if crate::gl!(sprite.data[sIsDownArrow]) != 0 {
            if SearchParamCantScrollDown(crate::gl!(sprite.data[sTaskId]) as u8) != 0 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            } else {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            }
        } else {
            if SearchParamCantScrollUp(crate::gl!(sprite.data[sTaskId]) as u8) != 0 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            } else {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            }
        }
        let val: u8 =
            crate::gl!(sprite.data[2]) as u8 + crate::gl!(sprite.data[sIsDownArrow]) as u8 * 128;
        crate::gl!(
            sprite.y2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[val] / 128
        );
        crate::gl!(sprite.data[2] += 8);
    } else {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
}
fn CreateSearchParameterScrollArrows(taskId: u8) {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sScrollArrowSpriteTemplate),
        184,
        4,
        0,
    );
    {
        let gl_i9 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i9] = taskId as i16)
    };
    {
        let gl_i10 = sIsDownArrow;
        crate::gl!(gSprites[spriteId].data[gl_i10] = FALSE as i16)
    };
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_SearchParameterScrollArrow));
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sScrollArrowSpriteTemplate),
        184,
        108,
        0,
    );
    {
        let gl_i11 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i11] = taskId as i16)
    };
    {
        let gl_i12 = sIsDownArrow;
        crate::gl!(gSprites[spriteId].data[gl_i12] = TRUE as i16)
    };
    crate::gl!(gSprites[spriteId].set_vFlip(TRUE as u16));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_SearchParameterScrollArrow));
}
fn EraseAndPrintSearchTextBox(str: crate::global::Link<u8>) {
    ClearSearchMenuRect(8, 120, 224, 32);
    PrintSearchText(str, 8, 121);
}
fn EraseSelectorArrow(y: u32) {
    ClearSearchMenuRect(144, y * 16 + 8, 8, 16);
}
pub(crate) fn PrintSelectorArrow(y: u32) {
    PrintSearchText(
        crate::global::Link::table(&crate::data::strings::gText_SelectorArrow),
        144,
        y * 16 + 9,
    );
}
fn PrintSearchParameterTitle(y: u32, str: crate::global::Link<u8>) {
    PrintSearchText(str, 152, y * 16 + 9);
}
fn ClearSearchParameterBoxText() {
    ClearSearchMenuRect(144, 8, 96, 96);
}
