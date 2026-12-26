//! Translated from `src/pokemon_summary_screen.c` by tools/rustport/c2rs.py.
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
    clippy::if_same_then_else,
    clippy::manual_swap,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_anim_throw::ItemIdToBallId;
use crate::battle_factory::InBattleFactory;
use crate::battle_gfx_sfx_util::ShouldPlayNormalMonCry;
use crate::battle_main::{gBattleTypeFlags, gMonSpritesGfxPtr};
use crate::battle_message::GetCurrentPPToMaxPPState;
use crate::battle_tent::InSlateportBattleTent;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{ChangeBgX, ResetBgsAndClearDma3BusyFlags, SetBgAttribute, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::ffi::gSpecialVar_0x8005;
use crate::gpu_regs::SetGpuReg;
use crate::item::CopyItemName;
use crate::link::{GetMultiplayerId, gLinkPlayers};
use crate::m4a::{gMPlayInfo_BGM, m4aMPlayVolumeControl};
use crate::menu::{
    AddTextPrinterParameterized4, ClearScheduledBgCopiesToVram, DecompressAndCopyTileDataToVram,
    DoScheduledBgTilemapCopiesToVram, FreeTempTileDataBuffersIfPossible, ResetTempTileDataBuffers,
    ScheduleBgCopyTilemapToVram, SetBgTilemapPalette,
};
use crate::menu_helpers::{
    GetLRKeysPressed, MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv,
    ResetAllBgsCoordinates, ResetVramOamAndBgCntRegs, SetVBlankHBlankCallbacksToNull,
};
use crate::mon_markings::CreateMonMarkingAllCombosSprite;
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::party_menu::{GetMonAilment, GetMonNickname, IsMoveHm, IsMultiBattle};
use crate::pokeball::LoadBallGfx;
use crate::pokemon::{
    BoxMonToMon, CalculatePPWithBonus, CheckPartyHasHadPokerus, CheckPartyPokerus,
    CreateMonSpritesGfxManager, DestroyMonSpritesGfxManager, GetAbilityBySpecies, GetMonData2,
    GetMonData3, GetMonGender, GetMonSpritePalStructFromOtIdPersonality, GetNature, IsMonShiny,
    IsMonSpriteNotFlipped, MonSpritesGfxManager_GetSpritePtr, PokemonSummaryDoMonAnimation,
    SetMonData, SetMultiuseSpriteTemplateToPokemon, ShouldIgnoreDeoxysForm, SpeciesToPokedexNum,
    StopPokemonAnimationDelayTask, gEnemyParty, gMultiuseSpriteTemplate, gPlayerParty,
};
use crate::pokemon_storage_system::AdvanceStorageMonIndex;
use crate::region_map::GetMapNameHandleAquaHideout;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::{PlayCry_ByMode, PlaySE, StopCryAndClearCrySongs};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeSpriteTilesByTag, LoadOam,
    ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::ConvertInternationalString;
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, RunTasks, SwitchTaskToFollowupFunc};
use crate::task::{gTasks, task_func, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::tv::GetPlayerIDAsU32;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    FreeAllWindowBuffers, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

/// `gAbilityDescriptionPointers`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gAbilityDescriptionPointers: crate::c::Table<
    crate::c::CArray<crate::global::Link<u8>, 78>,
> = crate::c::Table((&raw const crate::data::battle_main::gAbilityDescriptionPointers).cast());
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
/// `DynamicPlaceholderTextUtil_ExpandPlaceholders` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_ExpandPlaceholders(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
) -> crate::global::Link<u8> {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_ExpandPlaceholders(
            a0 as _,
            a1.rom().cast(),
        )
        .cast()
    }
}
/// `DynamicPlaceholderTextUtil_SetPlaceholderPtr` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_SetPlaceholderPtr(a0: u8, a1: crate::global::Link<u8>) {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            a0,
            a1.rom().cast(),
        );
    }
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
/// `SetBoxMonData` with this module's view of its types.
#[inline]
fn SetBoxMonData(a0: &crate::global::Global<BoxPokemon>, a1: i32, a2: crate::global::Loan<'_, u8>) {
    {
        crate::box_mon::SetBoxMonData(a0 as _, a1, a2.rom());
    }
}
/// `SetTaskFuncWithFollowupFunc` with this module's view of its types.
#[inline]
fn SetTaskFuncWithFollowupFunc(a0: u8, a1: Option<fn(u8)>, a2: Option<fn(u8)>) {
    crate::task::SetTaskFuncWithFollowupFunc(
        a0,
        a1.unwrap_or_else(|| crate::c::missing()),
        a2.unwrap_or_else(|| crate::c::missing()),
    );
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
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const tScrollingSpeed: usize = 0;
const tVisibleColumns: usize = 1;
const tMove: usize = 2;
// Data tables (translate with cdata.py): sNullDescription sPoundDescription sKarateChopDescription sDoubleSlapDescription sCometPunchDescription sMegaPunchDescription sPayDayDescription sFirePunchDescription sIcePunchDescription sThunderPunchDescription sScratchDescription sViceGripDescription sGuillotineDescription sRazorWindDescription sSwordsDanceDescription sCutDescription sGustDescription sWingAttackDescription sWhirlwindDescription sFlyDescription sBindDescription sSlamDescription sVineWhipDescription sStompDescription sDoubleKickDescription sMegaKickDescription sJumpKickDescription sRollingKickDescription sSandAttackDescription sHeadbuttDescription sHornAttackDescription sFuryAttackDescription sHornDrillDescription sTackleDescription sBodySlamDescription sWrapDescription sTakeDownDescription sThrashDescription sDoubleEdgeDescription sTailWhipDescription sPoisonStingDescription sTwineedleDescription sPinMissileDescription sLeerDescription sBiteDescription sGrowlDescription sRoarDescription sSingDescription sSupersonicDescription sSonicBoomDescription sDisableDescription sAcidDescription sEmberDescription sFlamethrowerDescription sMistDescription sWaterGunDescription sHydroPumpDescription sSurfDescription sIceBeamDescription sBlizzardDescription sPsybeamDescription sBubbleBeamDescription sAuroraBeamDescription sHyperBeamDescription sPeckDescription sDrillPeckDescription sSubmissionDescription sLowKickDescription sCounterDescription sSeismicTossDescription sStrengthDescription sAbsorbDescription sMegaDrainDescription sLeechSeedDescription sGrowthDescription sRazorLeafDescription sSolarBeamDescription sPoisonPowderDescription sStunSporeDescription sSleepPowderDescription sPetalDanceDescription sStringShotDescription sDragonRageDescription sFireSpinDescription sThunderShockDescription sThunderboltDescription sThunderWaveDescription sThunderDescription sRockThrowDescription sEarthquakeDescription sFissureDescription sDigDescription sToxicDescription sConfusionDescription sPsychicDescription sHypnosisDescription sMeditateDescription sAgilityDescription sQuickAttackDescription sRageDescription sTeleportDescription sNightShadeDescription sMimicDescription sScreechDescription sDoubleTeamDescription sRecoverDescription sHardenDescription sMinimizeDescription sSmokescreenDescription sConfuseRayDescription sWithdrawDescription sDefenseCurlDescription sBarrierDescription sLightScreenDescription sHazeDescription sReflectDescription sFocusEnergyDescription sBideDescription sMetronomeDescription sMirrorMoveDescription sSelfDestructDescription sEggBombDescription sLickDescription sSmogDescription sSludgeDescription sBoneClubDescription sFireBlastDescription sWaterfallDescription sClampDescription sSwiftDescription sSkullBashDescription sSpikeCannonDescription sConstrictDescription sAmnesiaDescription sKinesisDescription sSoftBoiledDescription sHiJumpKickDescription sGlareDescription sDreamEaterDescription sPoisonGasDescription sBarrageDescription sLeechLifeDescription sLovelyKissDescription sSkyAttackDescription sTransformDescription sBubbleDescription sDizzyPunchDescription sSporeDescription sFlashDescription sPsywaveDescription sSplashDescription sAcidArmorDescription sCrabhammerDescription sExplosionDescription sFurySwipesDescription sBonemerangDescription sRestDescription sRockSlideDescription sHyperFangDescription sSharpenDescription sConversionDescription sTriAttackDescription sSuperFangDescription sSlashDescription sSubstituteDescription sStruggleDescription sSketchDescription sTripleKickDescription sThiefDescription sSpiderWebDescription sMindReaderDescription sNightmareDescription sFlameWheelDescription sSnoreDescription sCurseDescription sFlailDescription sConversion2Description sAeroblastDescription sCottonSporeDescription sReversalDescription sSpiteDescription sPowderSnowDescription sProtectDescription sMachPunchDescription sScaryFaceDescription sFaintAttackDescription sSweetKissDescription sBellyDrumDescription sSludgeBombDescription sMudSlapDescription sOctazookaDescription sSpikesDescription sZapCannonDescription sForesightDescription sDestinyBondDescription sPerishSongDescription sIcyWindDescription sDetectDescription sBoneRushDescription sLockOnDescription sOutrageDescription sSandstormDescription sGigaDrainDescription sEndureDescription sCharmDescription sRolloutDescription sFalseSwipeDescription sSwaggerDescription sMilkDrinkDescription sSparkDescription sFuryCutterDescription sSteelWingDescription sMeanLookDescription sAttractDescription sSleepTalkDescription sHealBellDescription sReturnDescription sPresentDescription sFrustrationDescription sSafeguardDescription sPainSplitDescription sSacredFireDescription sMagnitudeDescription sDynamicPunchDescription sMegahornDescription sDragonBreathDescription sBatonPassDescription sEncoreDescription sPursuitDescription sRapidSpinDescription sSweetScentDescription sIronTailDescription sMetalClawDescription sVitalThrowDescription sMorningSunDescription sSynthesisDescription sMoonlightDescription sHiddenPowerDescription sCrossChopDescription sTwisterDescription sRainDanceDescription sSunnyDayDescription sCrunchDescription sMirrorCoatDescription sPsychUpDescription sExtremeSpeedDescription sAncientPowerDescription sShadowBallDescription sFutureSightDescription sRockSmashDescription sWhirlpoolDescription sBeatUpDescription sFakeOutDescription sUproarDescription sStockpileDescription sSpitUpDescription sSwallowDescription sHeatWaveDescription sHailDescription sTormentDescription sFlatterDescription sWillOWispDescription sMementoDescription sFacadeDescription sFocusPunchDescription sSmellingSaltDescription sFollowMeDescription sNaturePowerDescription sChargeDescription sTauntDescription sHelpingHandDescription sTrickDescription sRolePlayDescription sWishDescription sAssistDescription sIngrainDescription sSuperpowerDescription sMagicCoatDescription sRecycleDescription sRevengeDescription sBrickBreakDescription sYawnDescription sKnockOffDescription sEndeavorDescription sEruptionDescription sSkillSwapDescription sImprisonDescription sRefreshDescription sGrudgeDescription sSnatchDescription sSecretPowerDescription sDiveDescription sArmThrustDescription sCamouflageDescription sTailGlowDescription sLusterPurgeDescription sMistBallDescription sFeatherDanceDescription sTeeterDanceDescription sBlazeKickDescription sMudSportDescription sIceBallDescription sNeedleArmDescription sSlackOffDescription sHyperVoiceDescription sPoisonFangDescription sCrushClawDescription sBlastBurnDescription sHydroCannonDescription sMeteorMashDescription sAstonishDescription sWeatherBallDescription sAromatherapyDescription sFakeTearsDescription sAirCutterDescription sOverheatDescription sOdorSleuthDescription sRockTombDescription sSilverWindDescription sMetalSoundDescription sGrassWhistleDescription sTickleDescription sCosmicPowerDescription sWaterSpoutDescription sSignalBeamDescription sShadowPunchDescription sExtrasensoryDescription sSkyUppercutDescription sSandTombDescription sSheerColdDescription sMuddyWaterDescription sBulletSeedDescription sAerialAceDescription sIcicleSpearDescription sIronDefenseDescription sBlockDescription sHowlDescription sDragonClawDescription sFrenzyPlantDescription sBulkUpDescription sBounceDescription sMudShotDescription sPoisonTailDescription sCovetDescription sVoltTackleDescription sMagicalLeafDescription sWaterSportDescription sCalmMindDescription sLeafBladeDescription sDragonDanceDescription sRockBlastDescription sShockWaveDescription sWaterPulseDescription sDoomDesireDescription sPsychoBoostDescription gMoveDescriptionPointers sHardyNatureName sLonelyNatureName sBraveNatureName sAdamantNatureName sNaughtyNatureName sBoldNatureName sDocileNatureName sRelaxedNatureName sImpishNatureName sLaxNatureName sTimidNatureName sHastyNatureName sSeriousNatureName sJollyNatureName sNaiveNatureName sModestNatureName sMildNatureName sQuietNatureName sBashfulNatureName sRashNatureName sCalmNatureName sGentleNatureName sSassyNatureName sCarefulNatureName sQuirkyNatureName gNatureNamePointers sBgTemplates sStatusTilemap sStatusSlidingWindow1 sStatusSlidingWindow2 sPowerAccSlidingWindow sAppealJamSlidingWindow sMultiBattleOrder sSummaryTemplate sPageInfoTemplate sPageSkillsTemplate sPageMovesTemplate sTextColors sButtons_Gfx sTextPrinterFunctions sTextPrinterTasks sMemoNatureTextColor sMemoMiscTextColor sStatsLeftColumnLayout sStatsRightColumnLayout sMovesPPLayout sOamData_MoveTypes sSpriteAnim_TypeNormal sSpriteAnim_TypeFighting sSpriteAnim_TypeFlying sSpriteAnim_TypePoison sSpriteAnim_TypeGround sSpriteAnim_TypeRock sSpriteAnim_TypeBug sSpriteAnim_TypeGhost sSpriteAnim_TypeSteel sSpriteAnim_TypeMystery sSpriteAnim_TypeFire sSpriteAnim_TypeWater sSpriteAnim_TypeGrass sSpriteAnim_TypeElectric sSpriteAnim_TypePsychic sSpriteAnim_TypeIce sSpriteAnim_TypeDragon sSpriteAnim_TypeDark sSpriteAnim_CategoryCool sSpriteAnim_CategoryBeauty sSpriteAnim_CategoryCute sSpriteAnim_CategorySmart sSpriteAnim_CategoryTough sSpriteAnimTable_MoveTypes sSpriteSheet_MoveTypes sSpriteTemplate_MoveTypes sMoveTypeToOamPaletteNum sOamData_MoveSelector sSpriteAnim_MoveSelector0 sSpriteAnim_MoveSelector1 sSpriteAnim_MoveSelector2 sSpriteAnim_MoveSelector3 sSpriteAnim_MoveSelectorLeft sSpriteAnim_MoveSelectorRight sSpriteAnim_MoveSelectorMiddle sSpriteAnim_MoveSelector7 sSpriteAnim_MoveSelector8 sSpriteAnim_MoveSelector9 sSpriteAnimTable_MoveSelector sMoveSelectorSpriteSheet sMoveSelectorSpritePal sMoveSelectorSpriteTemplate sOamData_StatusCondition sSpriteAnim_StatusPoison sSpriteAnim_StatusParalyzed sSpriteAnim_StatusSleep sSpriteAnim_StatusFrozen sSpriteAnim_StatusBurn sSpriteAnim_StatusPokerus sSpriteAnim_StatusFaint sSpriteAnimTable_StatusCondition sStatusIconsSpriteSheet sStatusIconsSpritePalette sSpriteTemplate_StatusCondition sMarkings_Pal

/// `struct PokemonSummaryScreenData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonSummaryScreenData {
    pub monList: PokemonSummaryScreenData_monList,
    pub callback: Option<fn()>,
    pub markingsSprite: crate::global::Link<Sprite>,
    pub currentMon: Pokemon,
    pub summary: PokeSummary,
    pub bgTilemapBuffers: CArray<CArray<CArray<u16, 1024>, 2>, 4>,
    pub mode: u8,
    pub isBoxMon: u8,
    pub curMonIndex: u8,
    pub maxMonIndex: u8,
    pub currPageIndex: u8,
    pub minPageIndex: u8,
    pub maxPageIndex: u8,
    pub lockMonFlag: u8,
    pub newMove: u16,
    pub firstMoveIndex: u8,
    pub secondMoveIndex: u8,
    pub lockMovesFlag: u8,
    pub bgDisplayOrder: u8,
    pub filler40CA: u8,
    pub windowIds: CArray<u8, 8>,
    pub spriteIds: CArray<u8, 28>,
    pub handleDeoxys: u8,
    pub switchCounter: i16,
    pub unk_filler4: CArray<u8, 6>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonSummaryScreenData {}

unsafe impl Sync for PokemonSummaryScreenData {}

/// `struct PokeSummary`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeSummary {
    pub species: u16,
    pub species2: u16,
    pub isEgg: u8,
    pub level: u8,
    pub ribbonCount: u8,
    pub ailment: u8,
    pub abilityNum: u8,
    pub metLocation: u8,
    pub metLevel: u8,
    pub metGame: u8,
    pub pid: u32,
    pub exp: u32,
    pub moves: CArray<u16, 4>,
    pub pp: CArray<u8, 4>,
    pub currentHP: u16,
    pub maxHP: u16,
    pub atk: u16,
    pub def: u16,
    pub spatk: u16,
    pub spdef: u16,
    pub speed: u16,
    pub item: u16,
    pub friendship: u16,
    pub OTGender: u8,
    pub nature: u8,
    pub ppBonuses: u8,
    pub sanity: u8,
    pub OTName: CArray<u8, 17>,
    pub OTID: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokeSummary {}

unsafe impl Sync for PokeSummary {}

/// `struct SlidingWindow`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlidingWindow {
    pub gfx: crate::global::Link<u16>,
    pub defaultTile: u16,
    pub width: u8,
    pub height: u8,
    pub left: u8,
    pub top: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SlidingWindow {}

unsafe impl Sync for SlidingWindow {}

/// The anonymous type of `PokemonSummaryScreenData::monList`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union PokemonSummaryScreenData_monList {
    pub mons: crate::global::Link<Pokemon>,
    pub boxMons: crate::global::Link<BoxPokemon>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonSummaryScreenData_monList {}

unsafe impl Sync for PokemonSummaryScreenData_monList {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokemonSummaryScreenData>() == 16632);
    assert!(offset_of!(PokemonSummaryScreenData, monList) == 0);
    assert!(offset_of!(PokemonSummaryScreenData, callback) == 4);
    assert!(offset_of!(PokemonSummaryScreenData, markingsSprite) == 8);
    assert!(offset_of!(PokemonSummaryScreenData, currentMon) == 12);
    assert!(offset_of!(PokemonSummaryScreenData, summary) == 112);
    assert!(offset_of!(PokemonSummaryScreenData, bgTilemapBuffers) == 188);
    assert!(offset_of!(PokemonSummaryScreenData, mode) == 16572);
    assert!(offset_of!(PokemonSummaryScreenData, isBoxMon) == 16573);
    assert!(offset_of!(PokemonSummaryScreenData, curMonIndex) == 16574);
    assert!(offset_of!(PokemonSummaryScreenData, maxMonIndex) == 16575);
    assert!(offset_of!(PokemonSummaryScreenData, currPageIndex) == 16576);
    assert!(offset_of!(PokemonSummaryScreenData, minPageIndex) == 16577);
    assert!(offset_of!(PokemonSummaryScreenData, maxPageIndex) == 16578);
    assert!(offset_of!(PokemonSummaryScreenData, lockMonFlag) == 16579);
    assert!(offset_of!(PokemonSummaryScreenData, newMove) == 16580);
    assert!(offset_of!(PokemonSummaryScreenData, firstMoveIndex) == 16582);
    assert!(offset_of!(PokemonSummaryScreenData, secondMoveIndex) == 16583);
    assert!(offset_of!(PokemonSummaryScreenData, lockMovesFlag) == 16584);
    assert!(offset_of!(PokemonSummaryScreenData, bgDisplayOrder) == 16585);
    assert!(offset_of!(PokemonSummaryScreenData, filler40CA) == 16586);
    assert!(offset_of!(PokemonSummaryScreenData, windowIds) == 16587);
    assert!(offset_of!(PokemonSummaryScreenData, spriteIds) == 16595);
    assert!(offset_of!(PokemonSummaryScreenData, handleDeoxys) == 16623);
    assert!(offset_of!(PokemonSummaryScreenData, switchCounter) == 16624);
    assert!(offset_of!(PokemonSummaryScreenData, unk_filler4) == 16626);
    assert!(size_of::<PokeSummary>() == 76);
    assert!(offset_of!(PokeSummary, species) == 0);
    assert!(offset_of!(PokeSummary, species2) == 2);
    assert!(offset_of!(PokeSummary, isEgg) == 4);
    assert!(offset_of!(PokeSummary, level) == 5);
    assert!(offset_of!(PokeSummary, ribbonCount) == 6);
    assert!(offset_of!(PokeSummary, ailment) == 7);
    assert!(offset_of!(PokeSummary, abilityNum) == 8);
    assert!(offset_of!(PokeSummary, metLocation) == 9);
    assert!(offset_of!(PokeSummary, metLevel) == 10);
    assert!(offset_of!(PokeSummary, metGame) == 11);
    assert!(offset_of!(PokeSummary, pid) == 12);
    assert!(offset_of!(PokeSummary, exp) == 16);
    assert!(offset_of!(PokeSummary, moves) == 20);
    assert!(offset_of!(PokeSummary, pp) == 28);
    assert!(offset_of!(PokeSummary, currentHP) == 32);
    assert!(offset_of!(PokeSummary, maxHP) == 34);
    assert!(offset_of!(PokeSummary, atk) == 36);
    assert!(offset_of!(PokeSummary, def) == 38);
    assert!(offset_of!(PokeSummary, spatk) == 40);
    assert!(offset_of!(PokeSummary, spdef) == 42);
    assert!(offset_of!(PokeSummary, speed) == 44);
    assert!(offset_of!(PokeSummary, item) == 46);
    assert!(offset_of!(PokeSummary, friendship) == 48);
    assert!(offset_of!(PokeSummary, OTGender) == 50);
    assert!(offset_of!(PokeSummary, nature) == 51);
    assert!(offset_of!(PokeSummary, ppBonuses) == 52);
    assert!(offset_of!(PokeSummary, sanity) == 53);
    assert!(offset_of!(PokeSummary, OTName) == 54);
    assert!(offset_of!(PokeSummary, OTID) == 72);
    assert!(size_of::<SlidingWindow>() == 12);
    assert!(offset_of!(SlidingWindow, gfx) == 0);
    assert!(offset_of!(SlidingWindow, defaultTile) == 4);
    assert!(offset_of!(SlidingWindow, width) == 6);
    assert!(offset_of!(SlidingWindow, height) == 7);
    assert!(offset_of!(SlidingWindow, left) == 8);
    assert!(offset_of!(SlidingWindow, top) == 9);
    assert!(size_of::<PokemonSummaryScreenData_monList>() == 4);
};

const MOVE_SELECTOR_SPRITES_COUNT: u8 = 10;
const PSS_DATA_WINDOW_EXP: u8 = 4;
const PSS_DATA_WINDOW_INFO_ABILITY: u8 = 2;
const PSS_DATA_WINDOW_INFO_MEMO: u8 = 3;
const PSS_DATA_WINDOW_INFO_ORIGINAL_TRAINER: u8 = 0;
const PSS_DATA_WINDOW_MOVE_DESCRIPTION: u8 = 2;
const PSS_DATA_WINDOW_MOVE_NAMES: u8 = 0;
const PSS_DATA_WINDOW_MOVE_PP: u8 = 1;
const PSS_DATA_WINDOW_SKILLS_STATS_LEFT: u8 = 2;
const PSS_DATA_WINDOW_SKILLS_STATS_RIGHT: u8 = 3;
const PSS_LABEL_WINDOW_BATTLE_MOVES_TITLE: u8 = 2;
const PSS_LABEL_WINDOW_CONTEST_MOVES_TITLE: u8 = 3;
const PSS_LABEL_WINDOW_END: u8 = 20;
const PSS_LABEL_WINDOW_MOVES_APPEAL_JAM: u8 = 15;
const PSS_LABEL_WINDOW_MOVES_POWER_ACC: u8 = 14;
const PSS_LABEL_WINDOW_POKEMON_INFO_RENTAL: u8 = 8;
const PSS_LABEL_WINDOW_POKEMON_INFO_TITLE: u8 = 0;
const PSS_LABEL_WINDOW_POKEMON_INFO_TYPE: u8 = 9;
const PSS_LABEL_WINDOW_POKEMON_SKILLS_EXP: u8 = 12;
const PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_LEFT: u8 = 10;
const PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_RIGHT: u8 = 11;
const PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS: u8 = 13;
const PSS_LABEL_WINDOW_POKEMON_SKILLS_TITLE: u8 = 1;
const PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER: u8 = 17;
const PSS_LABEL_WINDOW_PORTRAIT_NICKNAME: u8 = 18;
const PSS_LABEL_WINDOW_PORTRAIT_SPECIES: u8 = 19;
const PSS_LABEL_WINDOW_PROMPT_CANCEL: u8 = 4;
const PSS_LABEL_WINDOW_PROMPT_INFO: u8 = 5;
const PSS_LABEL_WINDOW_PROMPT_SWITCH: u8 = 6;
const PSS_PAGE_BATTLE_MOVES: u8 = 2;
const PSS_PAGE_CONTEST_MOVES: u8 = 3;
const PSS_PAGE_COUNT: u8 = 4;
const PSS_PAGE_INFO: u8 = 0;
const PSS_PAGE_SKILLS: u8 = 1;
const SPRITE_ARR_ID_BALL: i32 = 1;
const SPRITE_ARR_ID_MON: i32 = 0;
const SPRITE_ARR_ID_MOVE_SELECTOR1: u8 = 8;
const SPRITE_ARR_ID_MOVE_SELECTOR2: u8 = 18;
const SPRITE_ARR_ID_STATUS: u8 = 2;
const SPRITE_ARR_ID_TYPE: u8 = 3;
const TAG_MON_MARKINGS: u16 = 30003;
const TILE_EMPTY_APPEAL_HEART: u16 = 4153;
const TILE_EMPTY_JAM_HEART: u16 = 4157;
const TILE_FILLED_APPEAL_HEART: u16 = 4154;
const TILE_FILLED_JAM_HEART: u16 = 4156;
const TYPE_ICON_SPRITE_COUNT: i32 = 5;

pub(crate) static gMoveDescriptionPointers: Table<CArray<crate::global::Link<u8>, 354>> =
    Table((&raw const crate::data::pokemon_summary_screen::gMoveDescriptionPointers).cast());
pub(crate) static gNatureNamePointers: Table<CArray<crate::global::Link<u8>, 25>> =
    Table((&raw const crate::data::pokemon_summary_screen::gNatureNamePointers).cast());
static sAppealJamSlidingWindow: Table<SlidingWindow> =
    Table((&raw const crate::data::pokemon_summary_screen::sAppealJamSlidingWindow).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::pokemon_summary_screen::sBgTemplates).cast());
static sButtons_Gfx: Table<CArray<CArray<u8, 128>, 2>> =
    Table((&raw const crate::data::pokemon_summary_screen::sButtons_Gfx).cast());
static sMarkings_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_summary_screen::sMarkings_Pal).cast());
static sMemoMiscTextColor: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::pokemon_summary_screen::sMemoMiscTextColor).cast());
static sMemoNatureTextColor: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::pokemon_summary_screen::sMemoNatureTextColor).cast());
static sMoveSelectorSpritePal: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::pokemon_summary_screen::sMoveSelectorSpritePal).cast());
static sMoveSelectorSpriteSheet: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokemon_summary_screen::sMoveSelectorSpriteSheet).cast());
static sMoveSelectorSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_summary_screen::sMoveSelectorSpriteTemplate).cast());
static sMoveTypeToOamPaletteNum: Table<CArray<u8, 23>> =
    Table((&raw const crate::data::pokemon_summary_screen::sMoveTypeToOamPaletteNum).cast());
static sMovesPPLayout: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::pokemon_summary_screen::sMovesPPLayout).cast());
static sMultiBattleOrder: Table<CArray<i8, 6>> =
    Table((&raw const crate::data::pokemon_summary_screen::sMultiBattleOrder).cast());
static sPageInfoTemplate: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::pokemon_summary_screen::sPageInfoTemplate).cast());
static sPageMovesTemplate: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::pokemon_summary_screen::sPageMovesTemplate).cast());
static sPageSkillsTemplate: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::pokemon_summary_screen::sPageSkillsTemplate).cast());
static sPowerAccSlidingWindow: Table<SlidingWindow> =
    Table((&raw const crate::data::pokemon_summary_screen::sPowerAccSlidingWindow).cast());
static sSpriteSheet_MoveTypes: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokemon_summary_screen::sSpriteSheet_MoveTypes).cast());
static sSpriteTemplate_MoveTypes: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_summary_screen::sSpriteTemplate_MoveTypes).cast());
static sSpriteTemplate_StatusCondition: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_summary_screen::sSpriteTemplate_StatusCondition).cast());
static sStatsLeftColumnLayout: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::pokemon_summary_screen::sStatsLeftColumnLayout).cast());
static sStatsRightColumnLayout: Table<CArray<u8, 9>> =
    Table((&raw const crate::data::pokemon_summary_screen::sStatsRightColumnLayout).cast());
static sStatusIconsSpritePalette: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::pokemon_summary_screen::sStatusIconsSpritePalette).cast());
static sStatusIconsSpriteSheet: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokemon_summary_screen::sStatusIconsSpriteSheet).cast());
static sStatusSlidingWindow1: Table<SlidingWindow> =
    Table((&raw const crate::data::pokemon_summary_screen::sStatusSlidingWindow1).cast());
static sStatusSlidingWindow2: Table<SlidingWindow> =
    Table((&raw const crate::data::pokemon_summary_screen::sStatusSlidingWindow2).cast());
static sSummaryTemplate: Table<CArray<WindowTemplate, 21>> =
    Table((&raw const crate::data::pokemon_summary_screen::sSummaryTemplate).cast());
static sTextColors: Table<CArray<CArray<u8, 3>, 13>> =
    Table((&raw const crate::data::pokemon_summary_screen::sTextColors).cast());
static sTextPrinterFunctions: Table<CArray<Option<fn()>, 4>> =
    Table((&raw const crate::data::pokemon_summary_screen::sTextPrinterFunctions).cast());
static sTextPrinterTasks: Table<CArray<Option<fn(u8)>, 4>> =
    Table((&raw const crate::data::pokemon_summary_screen::sTextPrinterTasks).cast());

pub(crate) static sMonSummaryScreen: crate::global::Slot<PokemonSummaryScreenData> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gLastViewedMonIndex: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMoveSlotToReplace: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAnimDelayTaskId: crate::global::Global<u8> = crate::global::Global::new(0);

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
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}
/// `GetItemName` with this module's view of its types.
#[inline]
fn GetItemName(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemName(a0).link().cast()
}

pub fn ShowPokemonSummaryScreen(
    mode: u8,
    mons: crate::global::Link<u8>,
    monIndex: u8,
    maxMonIndex: u8,
    callback: Option<fn()>,
) {
    sMonSummaryScreen.alloc_zeroed(16632);
    crate::gl!((sMonSummaryScreen.r()).mode = mode);
    crate::gl!((sMonSummaryScreen.r()).monList.mons = mons.cast());
    crate::gl!((sMonSummaryScreen.r()).curMonIndex = monIndex);
    crate::gl!((sMonSummaryScreen.r()).maxMonIndex = maxMonIndex);
    crate::gl!((sMonSummaryScreen.r()).callback = callback);
    if mode == SUMMARY_MODE_BOX {
        crate::gl!((sMonSummaryScreen.r()).isBoxMon = TRUE);
    } else {
        crate::gl!((sMonSummaryScreen.r()).isBoxMon = FALSE);
    }
    match mode {
        SUMMARY_MODE_NORMAL | SUMMARY_MODE_BOX => {
            crate::gl!((sMonSummaryScreen.r()).minPageIndex = 0);
            crate::gl!((sMonSummaryScreen.r()).maxPageIndex = 3);
        }
        SUMMARY_MODE_LOCK_MOVES => {
            crate::gl!((sMonSummaryScreen.r()).minPageIndex = 0);
            crate::gl!((sMonSummaryScreen.r()).maxPageIndex = 3);
            crate::gl!((sMonSummaryScreen.r()).lockMovesFlag = TRUE);
        }
        SUMMARY_MODE_SELECT_MOVE => {
            crate::gl!((sMonSummaryScreen.r()).minPageIndex = PSS_PAGE_BATTLE_MOVES);
            crate::gl!((sMonSummaryScreen.r()).maxPageIndex = 3);
            crate::gl!((sMonSummaryScreen.r()).lockMonFlag = TRUE);
        }
        _ => {}
    }
    crate::gl!(
        (sMonSummaryScreen.r()).currPageIndex = crate::gl!((sMonSummaryScreen.r()).minPageIndex)
    );
    SummaryScreen_SetAnimDelayTaskId(TASK_NONE);
    if gMonSpritesGfxPtr.link().is_null() {
        CreateMonSpritesGfxManager(MON_SPR_GFX_MANAGER_A, MON_SPR_GFX_MODE_NORMAL as u8);
    }
    SetMainCallback2(Some(CB2_InitSummaryScreen));
}
pub fn ShowSelectMovePokemonSummaryScreen(
    mons: crate::global::Link<Pokemon>,
    monIndex: u8,
    maxMonIndex: u8,
    callback: Option<fn()>,
    newMove: u16,
) {
    ShowPokemonSummaryScreen(
        SUMMARY_MODE_SELECT_MOVE,
        mons.cast(),
        monIndex,
        maxMonIndex,
        callback,
    );
    crate::gl!((sMonSummaryScreen.r()).newMove = newMove);
}
pub fn ShowPokemonSummaryScreenHandleDeoxys(
    mode: u8,
    mons: crate::global::Link<BoxPokemon>,
    monIndex: u8,
    maxMonIndex: u8,
    callback: Option<fn()>,
) {
    ShowPokemonSummaryScreen(mode, mons.cast(), monIndex, maxMonIndex, callback);
    crate::gl!((sMonSummaryScreen.r()).handleDeoxys = TRUE);
}
pub(crate) fn MainCB2() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlank() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_InitSummaryScreen() {
    while MenuHelpers_ShouldWaitForLinkRecv() != TRUE
        && LoadGraphics() != TRUE
        && MenuHelpers_IsLinkActive() != TRUE
    {}
}
fn LoadGraphics() -> u8 {
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankHBlankCallbacksToNull();
            ResetVramOamAndBgCntRegs();
            ClearScheduledBgCopiesToVram();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ScanlineEffect_Stop();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            ResetPaletteFade();
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(1));
            crate::gl!(gMain.state += 1);
        }
        3 => {
            ResetSpriteData();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            FreeAllSpritePalettes();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            InitBGs();
            crate::gl!((sMonSummaryScreen.r()).switchCounter = 0);
            crate::gl!(gMain.state += 1);
        }
        6 => {
            if DecompressGraphics() != FALSE {
                crate::gl!(gMain.state += 1);
            }
        }
        7 => {
            ResetWindows();
            crate::gl!(gMain.state += 1);
        }
        8 => {
            DrawPagination();
            crate::gl!(gMain.state += 1);
        }
        9 => {
            CopyMonToSummaryStruct(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
            crate::gl!((sMonSummaryScreen.r()).switchCounter = 0);
            crate::gl!(gMain.state += 1);
        }
        10 => {
            if ExtractMonDataToSummaryStruct(crate::gl!(&(sMonSummaryScreen.r()).currentMon)) != 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        11 => {
            PrintMonInfo();
            crate::gl!(gMain.state += 1);
        }
        12 => {
            PrintPageNamesAndStats();
            crate::gl!(gMain.state += 1);
        }
        13 => {
            PrintPageSpecificText(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
            crate::gl!(gMain.state += 1);
        }
        14 => {
            SetDefaultTilemaps();
            crate::gl!(gMain.state += 1);
        }
        15 => {
            PutPageWindowTilemaps(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
            crate::gl!(gMain.state += 1);
        }
        16 => {
            ResetSpriteIds();
            CreateMoveTypeIcons();
            crate::gl!((sMonSummaryScreen.r()).switchCounter = 0);
            crate::gl!(gMain.state += 1);
        }
        17 => {
            crate::gl!(
                (sMonSummaryScreen.r()).spriteIds[0] = LoadMonGfxAndSprite(
                    crate::gl!(&(sMonSummaryScreen.r()).currentMon),
                    crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).switchCounter)),
                )
            );
            if crate::gl!((sMonSummaryScreen.r()).spriteIds[0]) != SPRITE_NONE {
                crate::gl!((sMonSummaryScreen.r()).switchCounter = 0);
                crate::gl!(gMain.state += 1);
            }
        }
        18 => {
            CreateMonMarkingsSprite(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
            crate::gl!(gMain.state += 1);
        }
        19 => {
            CreateCaughtBallSprite(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
            crate::gl!(gMain.state += 1);
        }
        20 => {
            CreateSetStatusSprite();
            crate::gl!(gMain.state += 1);
        }
        21 => {
            SetTypeIcons();
            crate::gl!(gMain.state += 1);
        }
        22 => {
            if crate::gl!((sMonSummaryScreen.r()).mode) != SUMMARY_MODE_SELECT_MOVE {
                CreateTask(Some(Task_HandleInput), 0);
            } else {
                CreateTask(Some(Task_SetHandleReplaceMoveInput), 0);
            }
            crate::gl!(gMain.state += 1);
        }
        23 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            crate::gl!(gMain.state += 1);
        }
        24 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(0));
            crate::gl!(gMain.state += 1);
        }
        _ => {
            SetVBlankCallback(Some(VBlank));
            SetMainCallback2(Some(MainCB2));
            return TRUE;
        }
    }
    FALSE
}
fn InitBGs() {
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
        ))
        .cast(),
    );
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[1][0][0]
        ))
        .cast(),
    );
    SetBgTilemapBuffer(
        3,
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[0][0][0]
        ))
        .cast(),
    );
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    ScheduleBgCopyTilemapToVram(3);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
}
fn DecompressGraphics() -> u8 {
    match crate::gl!((sMonSummaryScreen.r()).switchCounter) {
        0 => {
            ResetTempTileDataBuffers();
            DecompressAndCopyTileDataToVram(
                1,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gSummaryScreen_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != 1 {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gSummaryPage_Info_Tilemap),
                    crate::global::Loan::to(crate::gl!(
                        &(sMonSummaryScreen.r()).bgTilemapBuffers[0][0][0]
                    ))
                    .cast(),
                );
                crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
            }
        }
        2 => {
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gSummaryPage_InfoEgg_Tilemap),
                crate::global::Loan::to(crate::gl!(
                    &(sMonSummaryScreen.r()).bgTilemapBuffers[0][1][0]
                ))
                .cast(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        3 => {
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gSummaryPage_Skills_Tilemap),
                crate::global::Loan::to(crate::gl!(
                    &(sMonSummaryScreen.r()).bgTilemapBuffers[1][1][0]
                ))
                .cast(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        4 => {
            LZDecompressWram(
                crate::global::Link::table(
                    &crate::data::graphics::gSummaryPage_BattleMoves_Tilemap,
                ),
                crate::global::Loan::to(crate::gl!(
                    &(sMonSummaryScreen.r()).bgTilemapBuffers[2][1][0]
                ))
                .cast(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        5 => {
            LZDecompressWram(
                crate::global::Link::table(
                    &crate::data::graphics::gSummaryPage_ContestMoves_Tilemap,
                ),
                crate::global::Loan::to(crate::gl!(
                    &(sMonSummaryScreen.r()).bgTilemapBuffers[3][1][0]
                ))
                .cast(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        6 => {
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gSummaryScreen_Pal),
                0,
                256,
            );
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(&crate::data::graphics::gPPTextPalette).cast()
                },
                129,
                30,
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        7 => {
            LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_MoveTypes).link().r());
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        8 => {
            LoadCompressedSpriteSheet(
                crate::global::Rom::of(&*sMoveSelectorSpriteSheet)
                    .link()
                    .r(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        9 => {
            LoadCompressedSpriteSheet(crate::global::Rom::of(&*sStatusIconsSpriteSheet).link().r());
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        10 => {
            LoadCompressedSpritePalette(
                crate::global::Rom::of(&*sStatusIconsSpritePalette)
                    .link()
                    .r(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        11 => {
            LoadCompressedSpritePalette(
                crate::global::Rom::of(&*sMoveSelectorSpritePal).link().r(),
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
        }
        12 => {
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gMoveTypes_Pal),
                464,
                96,
            );
            crate::gl!((sMonSummaryScreen.r()).switchCounter = 0);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
fn CopyMonToSummaryStruct(mon: &crate::global::Global<Pokemon>) {
    if crate::gl!((sMonSummaryScreen.r()).isBoxMon) == 0 {
        let partyMon: crate::global::Loan<'_, Pokemon> =
            crate::gl!((sMonSummaryScreen.r()).monList.mons);
        mon.set(*partyMon.at(crate::gl!((sMonSummaryScreen.r()).curMonIndex)));
    } else {
        let boxMon: crate::global::Loan<'_, BoxPokemon> =
            crate::gl!((sMonSummaryScreen.r()).monList.boxMons);
        BoxMonToMon(
            (boxMon.at(crate::gl!((sMonSummaryScreen.r()).curMonIndex))).r(),
            mon,
        );
    }
}
fn ExtractMonDataToSummaryStruct(mon: &crate::global::Global<Pokemon>) -> u8 {
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    match crate::gl!((sMonSummaryScreen.r()).switchCounter) {
        0 => {
            crate::gl!(sum.species = GetMonData2(mon, MON_DATA_SPECIES) as u16);
            crate::gl!(sum.species2 = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16);
            crate::gl!(sum.exp = GetMonData2(mon, MON_DATA_EXP));
            crate::gl!(sum.level = GetMonData2(mon, MON_DATA_LEVEL) as u8);
            crate::gl!(sum.abilityNum = GetMonData2(mon, MON_DATA_ABILITY_NUM) as u8);
            crate::gl!(sum.item = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16);
            crate::gl!(sum.pid = GetMonData2(mon, MON_DATA_PERSONALITY));
            crate::gl!(sum.sanity = GetMonData2(mon, MON_DATA_SANITY_IS_BAD_EGG) as u8);
            if crate::gl!(sum.sanity) != 0 {
                crate::gl!(sum.isEgg = TRUE);
            } else {
                crate::gl!(sum.isEgg = GetMonData2(mon, MON_DATA_IS_EGG) as u8);
            }
        }
        1 => {
            for i in 0..(MAX_MON_MOVES as u32) {
                crate::gl!(sum.moves[i] = GetMonData2(mon, MON_DATA_MOVE1 + i as i32) as u16);
                crate::gl!(sum.pp[i] = GetMonData2(mon, MON_DATA_PP1 + i as i32) as u8);
            }
            crate::gl!(sum.ppBonuses = GetMonData2(mon, MON_DATA_PP_BONUSES) as u8);
        }
        2 => {
            if crate::gl!((sMonSummaryScreen.r()).monList.mons)
                == crate::global::Loan::to(crate::gl!(&gPlayerParty[0]))
                || crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_BOX
                || crate::gl!((sMonSummaryScreen.r()).handleDeoxys) == TRUE
            {
                crate::gl!(sum.nature = GetNature(mon));
                crate::gl!(sum.currentHP = GetMonData2(mon, MON_DATA_HP) as u16);
                crate::gl!(sum.maxHP = GetMonData2(mon, MON_DATA_MAX_HP) as u16);
                crate::gl!(sum.atk = GetMonData2(mon, MON_DATA_ATK) as u16);
                crate::gl!(sum.def = GetMonData2(mon, MON_DATA_DEF) as u16);
                crate::gl!(sum.spatk = GetMonData2(mon, MON_DATA_SPATK) as u16);
                crate::gl!(sum.spdef = GetMonData2(mon, MON_DATA_SPDEF) as u16);
                crate::gl!(sum.speed = GetMonData2(mon, MON_DATA_SPEED) as u16);
            } else {
                crate::gl!(sum.nature = GetNature(mon));
                crate::gl!(sum.currentHP = GetMonData2(mon, MON_DATA_HP) as u16);
                crate::gl!(sum.maxHP = GetMonData2(mon, MON_DATA_MAX_HP) as u16);
                crate::gl!(sum.atk = GetMonData2(mon, MON_DATA_ATK2) as u16);
                crate::gl!(sum.def = GetMonData2(mon, MON_DATA_DEF2) as u16);
                crate::gl!(sum.spatk = GetMonData2(mon, MON_DATA_SPATK2) as u16);
                crate::gl!(sum.spdef = GetMonData2(mon, MON_DATA_SPDEF2) as u16);
                crate::gl!(sum.speed = GetMonData2(mon, MON_DATA_SPEED2) as u16);
            }
        }
        3 => {
            GetMonData3(
                mon,
                MON_DATA_OT_NAME,
                crate::global::Loan::to(crate::gl!(&sum.OTName[0])),
            );
            ConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&sum.OTName[0])),
                GetMonData2(mon, MON_DATA_LANGUAGE) as u8,
            );
            crate::gl!(sum.ailment = GetMonAilment(mon));
            crate::gl!(sum.OTGender = GetMonData2(mon, MON_DATA_OT_GENDER) as u8);
            crate::gl!(sum.OTID = GetMonData2(mon, MON_DATA_OT_ID));
            crate::gl!(sum.metLocation = GetMonData2(mon, MON_DATA_MET_LOCATION) as u8);
            crate::gl!(sum.metLevel = GetMonData2(mon, MON_DATA_MET_LEVEL) as u8);
            crate::gl!(sum.metGame = GetMonData2(mon, MON_DATA_MET_GAME) as u8);
            crate::gl!(sum.friendship = GetMonData2(mon, MON_DATA_FRIENDSHIP) as u16);
        }
        _ => {
            crate::gl!(sum.ribbonCount = GetMonData2(mon, MON_DATA_RIBBON_COUNT) as u8);
            return TRUE;
        }
    }
    crate::gl!((sMonSummaryScreen.r()).switchCounter += 1);
    FALSE
}
fn SetDefaultTilemaps() {
    if crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_BATTLE_MOVES
        && crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_CONTEST_MOVES
    {
        PositionPowerAccSlidingWindow(0, 0xFF);
        PositionAppealJamSlidingWindow(0, 0xFF, 0);
    } else {
        DrawContestMoveHearts(crate::gl!(
            (sMonSummaryScreen.r()).summary.moves
                [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
        ));
        TilemapFiveMovesDisplay(
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
            )),
            3,
            0,
        );
        TilemapFiveMovesDisplay(
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[3][0][0]
            )),
            1,
            0,
        );
        SetBgTilemapBuffer(
            1,
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[3][0][0]
            ))
            .cast(),
        );
        SetBgTilemapBuffer(
            2,
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
            ))
            .cast(),
        );
        ChangeBgX(2, 0x10000, BG_COORD_ADD);
        ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
        ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
    }
    if crate::gl!((sMonSummaryScreen.r()).summary.ailment) == AILMENT_NONE {
        PositionStatusSlidingWindow(0, 0xFF);
    } else if crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_BATTLE_MOVES
        && crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_CONTEST_MOVES
    {
        PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
    }
    LimitEggSummaryPageDisplay();
    DrawPokerusCuredSymbol(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
}
fn FreeSummaryScreen() {
    FreeAllWindowBuffers();
    Free(sMonSummaryScreen.link().cast());
}
fn BeginCloseSummaryScreen(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(CloseSummaryScreen));
}
pub(crate) fn CloseSummaryScreen(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE && crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(crate::gl!((sMonSummaryScreen.r()).callback));
        gLastViewedMonIndex.set(crate::gl!((sMonSummaryScreen.r()).curMonIndex));
        SummaryScreen_DestroyAnimDelayTask();
        ResetSpriteData();
        FreeAllSpritePalettes();
        StopCryAndClearCrySongs();
        m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 0x100);
        if gMonSpritesGfxPtr.link().is_null() {
            DestroyMonSpritesGfxManager(MON_SPR_GFX_MANAGER_A);
        }
        FreeSummaryScreen();
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_HandleInput(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE && crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            ChangeSummaryPokemon(taskId, -1);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            ChangeSummaryPokemon(taskId, 1);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            || GetLRKeysPressed() == MENU_L_PRESSED
        {
            ChangePage(taskId, -1);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            || GetLRKeysPressed() == MENU_R_PRESSED
        {
            ChangePage(taskId, 1);
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            if crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_SKILLS {
                if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_INFO {
                    StopPokemonAnimations();
                    PlaySE(SE_SELECT);
                    BeginCloseSummaryScreen(taskId);
                } else {
                    PlaySE(SE_SELECT);
                    SwitchToMoveSelection(taskId);
                }
            }
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            StopPokemonAnimations();
            PlaySE(SE_SELECT);
            BeginCloseSummaryScreen(taskId);
        }
    }
}
fn ChangeSummaryPokemon(taskId: u8, mut delta: i8) {
    let mut monId: i8 = 0;
    if crate::gl!((sMonSummaryScreen.r()).lockMonFlag) == 0 {
        if crate::gl!((sMonSummaryScreen.r()).isBoxMon) == TRUE {
            if crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_INFO {
                if delta == 1 {
                    delta = 0;
                } else {
                    delta = 2;
                }
            } else {
                if delta == 1 {
                    delta = 1;
                } else {
                    delta = 3;
                }
            }
            monId = AdvanceStorageMonIndex(
                crate::gl!((sMonSummaryScreen.r()).monList.boxMons),
                crate::gl!((sMonSummaryScreen.r()).curMonIndex),
                crate::gl!((sMonSummaryScreen.r()).maxMonIndex),
                delta as u8,
            ) as i8;
        } else if IsMultiBattle() == TRUE {
            monId = AdvanceMultiBattleMonIndex(delta);
        } else {
            monId = AdvanceMonIndex(delta);
        }
        if monId != -1 {
            PlaySE(SE_SELECT);
            if crate::gl!((sMonSummaryScreen.r()).summary.ailment) != AILMENT_NONE {
                SetSpriteInvisibility(SPRITE_ARR_ID_STATUS, TRUE);
                ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
                ScheduleBgCopyTilemapToVram(0);
                PositionStatusSlidingWindow(0, 2);
            }
            crate::gl!((sMonSummaryScreen.r()).curMonIndex = monId as u8);
            task_set(taskId, 0, 0);
            task_set_func(taskId, Some(Task_ChangeSummaryMon));
        }
    }
}
pub(crate) fn Task_ChangeSummaryMon(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            StopCryAndClearCrySongs();
        }
        1 => {
            SummaryScreen_DestroyAnimDelayTask();
            DestroySpriteAndFreeResources({
                let gl_i0 = crate::gl!((sMonSummaryScreen.r()).spriteIds[0]);
                crate::gl!(&gSprites[gl_i0])
            });
        }
        2 => {
            DestroySpriteAndFreeResources({
                let gl_i1 = crate::gl!((sMonSummaryScreen.r()).spriteIds[1]);
                crate::gl!(&gSprites[gl_i1])
            });
        }
        3 => {
            CopyMonToSummaryStruct(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
            crate::gl!((sMonSummaryScreen.r()).switchCounter = 0);
        }
        4 => {
            if ExtractMonDataToSummaryStruct(crate::gl!(&(sMonSummaryScreen.r()).currentMon))
                == FALSE
            {
                return;
            }
        }
        5 => {
            RemoveAndCreateMonMarkingsSprite(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
        }
        6 => {
            CreateCaughtBallSprite(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
        }
        7 => {
            if crate::gl!((sMonSummaryScreen.r()).summary.ailment) != AILMENT_NONE {
                PositionStatusSlidingWindow(10, -2);
            }
            DrawPokerusCuredSymbol(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
            *data.at(1) = 0;
        }
        8 => {
            crate::gl!(
                (sMonSummaryScreen.r()).spriteIds[0] = LoadMonGfxAndSprite(
                    crate::gl!(&(sMonSummaryScreen.r()).currentMon),
                    data.at(1),
                )
            );
            if crate::gl!((sMonSummaryScreen.r()).spriteIds[0]) == SPRITE_NONE {
                return;
            }
            {
                let gl_i2 = crate::gl!((sMonSummaryScreen.r()).spriteIds[0]);
                crate::gl!(gSprites[gl_i2].data[2] = 1)
            };
            TryDrawExperienceProgressBar();
            *data.at(1) = 0;
        }
        9 => {
            SetTypeIcons();
        }
        10 => {
            PrintMonInfo();
        }
        11 => {
            PrintPageSpecificText(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
            LimitEggSummaryPageDisplay();
        }
        12 => {
            {
                let gl_i3 = crate::gl!((sMonSummaryScreen.r()).spriteIds[0]);
                crate::gl!(gSprites[gl_i3].data[2] = 0)
            };
        }
        _ => {
            if MenuHelpers_ShouldWaitForLinkRecv() == 0
                && FuncIsActiveTask(Some(Task_SlideStatusWindow)) == 0
            {
                *data = 0;
                task_set_func(taskId, Some(Task_HandleInput));
            }
            return;
        }
    }
    *data += 1;
}
fn AdvanceMonIndex(delta: i8) -> i8 {
    let mon: crate::global::Loan<'_, Pokemon> = crate::gl!((sMonSummaryScreen.r()).monList.mons);
    if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_INFO {
        if delta == -1 && crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 0 {
            return -1;
        } else if delta == 1
            && crate::gl!((sMonSummaryScreen.r()).curMonIndex)
                >= crate::gl!((sMonSummaryScreen.r()).maxMonIndex)
        {
            return -1;
        } else {
            return crate::gl!((sMonSummaryScreen.r()).curMonIndex) as i8 + delta;
        }
    } else {
        let mut index: i8 = crate::gl!((sMonSummaryScreen.r()).curMonIndex) as i8;
        loop {
            index += delta;
            if index < 0 || index as i32 > crate::gl!((sMonSummaryScreen.r()).maxMonIndex) as i32 {
                return -1;
            }
            if GetMonData2((mon.at(index)).r(), MON_DATA_IS_EGG) == 0 {
                break;
            }
        }
        return index;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn AdvanceMultiBattleMonIndex(delta: i8) -> i8 {
    let mons: crate::global::Loan<'_, Pokemon> = crate::gl!((sMonSummaryScreen.r()).monList.mons);
    let mut index: i8 = 0;
    let mut arrId: i8 = 0;
    for i in 0..(PARTY_SIZE as u8) {
        if sMultiBattleOrder[i] as i32 == crate::gl!((sMonSummaryScreen.r()).curMonIndex) as i32 {
            arrId = i as i8;
            break;
        }
    }
    loop {
        let order: crate::global::Loan<'_, i8> = crate::global::Link::first(&sMultiBattleOrder);
        arrId += delta;
        if arrId < 0 || arrId >= PARTY_SIZE as i8 {
            return -1;
        }
        index = *order.at(arrId);
        if IsValidToViewInMulti((mons.at(index)).r()) == TRUE {
            return index;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsValidToViewInMulti(mon: &crate::global::Global<Pokemon>) -> u8 {
    if GetMonData2(mon, MON_DATA_SPECIES) == SPECIES_NONE as u32 {
        return FALSE;
    } else if crate::gl!((sMonSummaryScreen.r()).curMonIndex) != 0
        || GetMonData2(mon, MON_DATA_IS_EGG) == 0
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
fn ChangePage(taskId: u8, delta: i8) {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(summary.isEgg) != 0 {
        return;
    } else if delta == -1
        && crate::gl!((sMonSummaryScreen.r()).currPageIndex)
            == crate::gl!((sMonSummaryScreen.r()).minPageIndex)
    {
        return;
    } else if delta == 1
        && crate::gl!((sMonSummaryScreen.r()).currPageIndex)
            == crate::gl!((sMonSummaryScreen.r()).maxPageIndex)
    {
        return;
    }
    PlaySE(SE_SELECT);
    ClearPageWindowTilemaps(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
    crate::gl!((sMonSummaryScreen.r()).currPageIndex += delta as u8);
    *data = 0;
    if delta == 1 {
        SetTaskFuncWithFollowupFunc(taskId, Some(PssScrollRight), task_func(taskId));
    } else {
        SetTaskFuncWithFollowupFunc(taskId, Some(PssScrollLeft), task_func(taskId));
    }
    CreateTextPrinterTask(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
    HidePageSpecificSprites();
}
pub(crate) fn PssScrollRight(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data == 0 {
        if crate::gl!((sMonSummaryScreen.r()).bgDisplayOrder) == 0 {
            *data.at(1) = 1;
            SetBgAttribute(1, BG_ATTR_PRIORITY, 1);
            SetBgAttribute(2, BG_ATTR_PRIORITY, 2);
            ScheduleBgCopyTilemapToVram(1);
        } else {
            *data.at(1) = 2;
            SetBgAttribute(2, BG_ATTR_PRIORITY, 1);
            SetBgAttribute(1, BG_ATTR_PRIORITY, 2);
            ScheduleBgCopyTilemapToVram(2);
        }
        ChangeBgX(*data.at(1) as u8, 0, BG_COORD_SET);
        SetBgTilemapBuffer(
            *data.at(1) as u8,
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers
                    [crate::gl!((sMonSummaryScreen.r()).currPageIndex)][0][0]
            ))
            .cast(),
        );
        ShowBg(1);
        ShowBg(2);
    }
    ChangeBgX(*data.at(1) as u8, 0x2000, BG_COORD_ADD);
    *data += 32;
    if *data > 0xFF {
        task_set_func(taskId, Some(PssScrollRightEnd));
    }
}
pub(crate) fn PssScrollRightEnd(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    crate::gl!((sMonSummaryScreen.r()).bgDisplayOrder ^= 1);
    *data.at(1) = 0;
    *data = 0;
    DrawPagination();
    PutPageWindowTilemaps(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
    SetTypeIcons();
    TryDrawExperienceProgressBar();
    SwitchTaskToFollowupFunc(taskId);
}
pub(crate) fn PssScrollLeft(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data == 0 {
        if crate::gl!((sMonSummaryScreen.r()).bgDisplayOrder) == 0 {
            *data.at(1) = 2;
        } else {
            *data.at(1) = 1;
        }
        ChangeBgX(*data.at(1) as u8, 0x10000, BG_COORD_SET);
    }
    ChangeBgX(*data.at(1) as u8, 0x2000, BG_COORD_SUB);
    *data += 32;
    if *data > 0xFF {
        task_set_func(taskId, Some(PssScrollLeftEnd));
    }
}
pub(crate) fn PssScrollLeftEnd(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!((sMonSummaryScreen.r()).bgDisplayOrder) == 0 {
        SetBgAttribute(1, BG_ATTR_PRIORITY, 1);
        SetBgAttribute(2, BG_ATTR_PRIORITY, 2);
        ScheduleBgCopyTilemapToVram(2);
    } else {
        SetBgAttribute(2, BG_ATTR_PRIORITY, 1);
        SetBgAttribute(1, BG_ATTR_PRIORITY, 2);
        ScheduleBgCopyTilemapToVram(1);
    }
    if crate::gl!((sMonSummaryScreen.r()).currPageIndex) > 1 {
        SetBgTilemapBuffer(
            *data.at(1) as u8,
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers
                    [crate::gl!((sMonSummaryScreen.r()).currPageIndex) as i32 - 1][0][0]
            ))
            .cast(),
        );
        ChangeBgX(*data.at(1) as u8, 0x10000, BG_COORD_SET);
    }
    ShowBg(1);
    ShowBg(2);
    crate::gl!((sMonSummaryScreen.r()).bgDisplayOrder ^= 1);
    *data.at(1) = 0;
    *data = 0;
    DrawPagination();
    PutPageWindowTilemaps(crate::gl!((sMonSummaryScreen.r()).currPageIndex));
    SetTypeIcons();
    TryDrawExperienceProgressBar();
    SwitchTaskToFollowupFunc(taskId);
}
fn TryDrawExperienceProgressBar() {
    if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_SKILLS {
        DrawExperienceProgressBar(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
    }
}
fn SwitchToMoveSelection(taskId: u8) {
    crate::gl!((sMonSummaryScreen.r()).firstMoveIndex = 0);
    let r#move: u16 = crate::gl!(
        (sMonSummaryScreen.r()).summary.moves[crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
    );
    ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
    if crate::gl!(gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible()) == 0 {
        ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
    }
    PositionPowerAccSlidingWindow(9, -3);
    PositionAppealJamSlidingWindow(9, -3, r#move);
    if crate::gl!((sMonSummaryScreen.r()).lockMovesFlag) == 0 {
        ClearWindowTilemap(PSS_LABEL_WINDOW_PROMPT_INFO);
        PutWindowTilemap(PSS_LABEL_WINDOW_PROMPT_SWITCH);
    }
    TilemapFiveMovesDisplay(
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
        )),
        3,
        0,
    );
    TilemapFiveMovesDisplay(
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[3][0][0]
        )),
        1,
        0,
    );
    PrintMoveDetails(r#move);
    PrintNewMoveDetailsOrCancelText();
    SetNewMoveTypeIcon();
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    CreateMoveSelectorSprites(SPRITE_ARR_ID_MOVE_SELECTOR1);
    task_set_func(taskId, Some(Task_HandleInput_MoveSelect));
}
pub(crate) fn Task_HandleInput_MoveSelect(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            *data = 4;
            ChangeSelectedMove(
                data,
                -1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex)),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            *data = 4;
            ChangeSelectedMove(
                data,
                1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex)),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            if crate::gl!((sMonSummaryScreen.r()).lockMovesFlag) == TRUE
                || crate::gl!((sMonSummaryScreen.r()).newMove) == MOVE_NONE
                    && crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) == MAX_MON_MOVES as u8
            {
                PlaySE(SE_SELECT);
                CloseMoveSelectMode(taskId);
            } else if HasMoreThanOneMove() == TRUE {
                PlaySE(SE_SELECT);
                SwitchToMovePositionSwitchMode(taskId);
            } else {
                PlaySE(SE_FAILURE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            CloseMoveSelectMode(taskId);
        }
    }
}
fn HasMoreThanOneMove() -> u8 {
    for i in 1..(MAX_MON_MOVES as u8) {
        if crate::gl!((sMonSummaryScreen.r()).summary.moves[i]) != 0 {
            return TRUE;
        }
    }
    FALSE
}
fn ChangeSelectedMove(
    taskData: crate::global::Loan<'_, i16>,
    direction: i8,
    mut moveIndexPtr: crate::global::Loan<'_, u8>,
) {
    let mut r#move: u16 = 0;
    PlaySE(SE_SELECT);
    let mut newMoveIndex: i8 = *moveIndexPtr as i8;
    for i in 0..(MAX_MON_MOVES as i8) {
        newMoveIndex += direction;
        if newMoveIndex as i16 > *taskData {
            newMoveIndex = 0;
        } else if newMoveIndex < 0 {
            newMoveIndex = *taskData as i8;
        }
        if newMoveIndex == MAX_MON_MOVES as i8 {
            r#move = crate::gl!((sMonSummaryScreen.r()).newMove);
            break;
        }
        r#move = crate::gl!((sMonSummaryScreen.r()).summary.moves[newMoveIndex]);
        if r#move != 0 {
            break;
        }
    }
    DrawContestMoveHearts(r#move);
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    PrintMoveDetails(r#move);
    if *moveIndexPtr == MAX_MON_MOVES as u8
        && crate::gl!((sMonSummaryScreen.r()).newMove) == MOVE_NONE
        || *taskData.at(1) == 1
    {
        ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
        if crate::gl!(gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible()) == 0 {
            ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
        }
        ScheduleBgCopyTilemapToVram(0);
        PositionPowerAccSlidingWindow(9, -3);
        PositionAppealJamSlidingWindow(9, -3, r#move);
    }
    if *moveIndexPtr != MAX_MON_MOVES as u8
        && newMoveIndex == MAX_MON_MOVES as i8
        && crate::gl!((sMonSummaryScreen.r()).newMove) == MOVE_NONE
    {
        ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_POWER_ACC);
        ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_APPEAL_JAM);
        ScheduleBgCopyTilemapToVram(0);
        PositionPowerAccSlidingWindow(0, 3);
        PositionAppealJamSlidingWindow(0, 3, 0);
    }
    *moveIndexPtr = newMoveIndex as u8;
    if moveIndexPtr == crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex))
    {
        KeepMoveSelectorVisible(SPRITE_ARR_ID_MOVE_SELECTOR1);
    } else {
        KeepMoveSelectorVisible(SPRITE_ARR_ID_MOVE_SELECTOR2);
    }
}
fn CloseMoveSelectMode(taskId: u8) {
    DestroyMoveSelectorSprites(SPRITE_ARR_ID_MOVE_SELECTOR1);
    ClearWindowTilemap(PSS_LABEL_WINDOW_PROMPT_SWITCH);
    PutWindowTilemap(PSS_LABEL_WINDOW_PROMPT_INFO);
    PrintMoveDetails(0);
    TilemapFiveMovesDisplay(
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
        )),
        3,
        TRUE,
    );
    TilemapFiveMovesDisplay(
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[3][0][0]
        )),
        1,
        1,
    );
    AddAndFillMoveNamesWindow();
    if crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8 {
        ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_POWER_ACC);
        ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_APPEAL_JAM);
        PositionPowerAccSlidingWindow(0, 3);
        PositionAppealJamSlidingWindow(0, 3, 0);
    }
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_HandleInput));
}
fn SwitchToMovePositionSwitchMode(taskId: u8) {
    crate::gl!(
        (sMonSummaryScreen.r()).secondMoveIndex =
            crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)
    );
    SetMainMoveSelectorColor(1);
    CreateMoveSelectorSprites(SPRITE_ARR_ID_MOVE_SELECTOR2);
    task_set_func(taskId, Some(Task_HandleInput_MovePositionSwitch));
}
pub(crate) fn Task_HandleInput_MovePositionSwitch(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            *data = 3;
            ChangeSelectedMove(
                data,
                -1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).secondMoveIndex)),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            *data = 3;
            ChangeSelectedMove(
                data,
                1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).secondMoveIndex)),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            if crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)
                == crate::gl!((sMonSummaryScreen.r()).secondMoveIndex)
            {
                ExitMovePositionSwitchMode(taskId, FALSE);
            } else {
                ExitMovePositionSwitchMode(taskId, TRUE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            ExitMovePositionSwitchMode(taskId, FALSE);
        }
    }
}
fn ExitMovePositionSwitchMode(taskId: u8, swapMoves: u8) {
    PlaySE(SE_SELECT);
    SetMainMoveSelectorColor(0);
    DestroyMoveSelectorSprites(SPRITE_ARR_ID_MOVE_SELECTOR2);
    if swapMoves == TRUE {
        if crate::gl!((sMonSummaryScreen.r()).isBoxMon) == 0 {
            let mon: crate::global::Loan<'_, Pokemon> =
                crate::gl!((sMonSummaryScreen.r()).monList.mons);
            SwapMonMoves(
                (mon.at(crate::gl!((sMonSummaryScreen.r()).curMonIndex))).r(),
                crate::gl!((sMonSummaryScreen.r()).firstMoveIndex),
                crate::gl!((sMonSummaryScreen.r()).secondMoveIndex),
            );
        } else {
            let boxMon: crate::global::Loan<'_, BoxPokemon> =
                crate::gl!((sMonSummaryScreen.r()).monList.boxMons);
            SwapBoxMonMoves(
                (boxMon.at(crate::gl!((sMonSummaryScreen.r()).curMonIndex))).r(),
                crate::gl!((sMonSummaryScreen.r()).firstMoveIndex),
                crate::gl!((sMonSummaryScreen.r()).secondMoveIndex),
            );
        }
        CopyMonToSummaryStruct(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
        SwapMovesNamesPP(
            crate::gl!((sMonSummaryScreen.r()).firstMoveIndex),
            crate::gl!((sMonSummaryScreen.r()).secondMoveIndex),
        );
        SwapMovesTypeSprites(
            crate::gl!((sMonSummaryScreen.r()).firstMoveIndex),
            crate::gl!((sMonSummaryScreen.r()).secondMoveIndex),
        );
        crate::gl!(
            (sMonSummaryScreen.r()).firstMoveIndex =
                crate::gl!((sMonSummaryScreen.r()).secondMoveIndex)
        );
    }
    let r#move: u16 = crate::gl!(
        (sMonSummaryScreen.r()).summary.moves[crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
    );
    PrintMoveDetails(r#move);
    DrawContestMoveHearts(r#move);
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    task_set_func(taskId, Some(Task_HandleInput_MoveSelect));
}
fn SwapMonMoves(mon: &crate::global::Global<Pokemon>, moveIndex1: u8, moveIndex2: u8) {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let mut move1: u16 = crate::gl!(summary.moves[moveIndex1]);
    let mut move2: u16 = crate::gl!(summary.moves[moveIndex2]);
    let mut move1pp: u8 = crate::gl!(summary.pp[moveIndex1]);
    let mut move2pp: u8 = crate::gl!(summary.pp[moveIndex2]);
    let mut ppBonuses: u8 = crate::gl!(summary.ppBonuses);
    let ppUpMask1: u8 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gPPUpGetMask))[moveIndex1];
    let ppBonusMove1: u8 =
        shr_i32(ppBonuses as i32 & ppUpMask1 as i32, moveIndex1 as u32 * 2) as u8;
    let ppUpMask2: u8 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gPPUpGetMask))[moveIndex2];
    let ppBonusMove2: u8 =
        shr_i32(ppBonuses as i32 & ppUpMask2 as i32, moveIndex2 as u32 * 2) as u8;
    ppBonuses &= !ppUpMask1;
    ppBonuses &= !ppUpMask2;
    ppBonuses |= shl_i32(ppBonusMove1 as i32, moveIndex2 as u32 * 2) as u8
        + shl_i32(ppBonusMove2 as i32, moveIndex1 as u32 * 2) as u8;
    SetMonData(
        mon,
        MON_DATA_MOVE1 + moveIndex1 as i32,
        crate::global::Loan::of(&mut move2).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_MOVE1 + moveIndex2 as i32,
        crate::global::Loan::of(&mut move1).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_PP1 + moveIndex1 as i32,
        crate::global::Loan::of(&mut move2pp).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_PP1 + moveIndex2 as i32,
        crate::global::Loan::of(&mut move1pp).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_PP_BONUSES,
        crate::global::Loan::of(&mut ppBonuses).cast(),
    );
    crate::gl!(summary.moves[moveIndex1] = move2);
    crate::gl!(summary.moves[moveIndex2] = move1);
    crate::gl!(summary.pp[moveIndex1] = move2pp);
    crate::gl!(summary.pp[moveIndex2] = move1pp);
    crate::gl!(summary.ppBonuses = ppBonuses);
}
fn SwapBoxMonMoves(mon: &crate::global::Global<BoxPokemon>, moveIndex1: u8, moveIndex2: u8) {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let mut move1: u16 = crate::gl!(summary.moves[moveIndex1]);
    let mut move2: u16 = crate::gl!(summary.moves[moveIndex2]);
    let mut move1pp: u8 = crate::gl!(summary.pp[moveIndex1]);
    let mut move2pp: u8 = crate::gl!(summary.pp[moveIndex2]);
    let mut ppBonuses: u8 = crate::gl!(summary.ppBonuses);
    let ppUpMask1: u8 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gPPUpGetMask))[moveIndex1];
    let ppBonusMove1: u8 =
        shr_i32(ppBonuses as i32 & ppUpMask1 as i32, moveIndex1 as u32 * 2) as u8;
    let ppUpMask2: u8 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gPPUpGetMask))[moveIndex2];
    let ppBonusMove2: u8 =
        shr_i32(ppBonuses as i32 & ppUpMask2 as i32, moveIndex2 as u32 * 2) as u8;
    ppBonuses &= !ppUpMask1;
    ppBonuses &= !ppUpMask2;
    ppBonuses |= shl_i32(ppBonusMove1 as i32, moveIndex2 as u32 * 2) as u8
        + shl_i32(ppBonusMove2 as i32, moveIndex1 as u32 * 2) as u8;
    SetBoxMonData(
        mon,
        MON_DATA_MOVE1 + moveIndex1 as i32,
        crate::global::Loan::of(&mut move2).cast(),
    );
    SetBoxMonData(
        mon,
        MON_DATA_MOVE1 + moveIndex2 as i32,
        crate::global::Loan::of(&mut move1).cast(),
    );
    SetBoxMonData(
        mon,
        MON_DATA_PP1 + moveIndex1 as i32,
        crate::global::Loan::of(&mut move2pp).cast(),
    );
    SetBoxMonData(
        mon,
        MON_DATA_PP1 + moveIndex2 as i32,
        crate::global::Loan::of(&mut move1pp).cast(),
    );
    SetBoxMonData(
        mon,
        MON_DATA_PP_BONUSES,
        crate::global::Loan::of(&mut ppBonuses).cast(),
    );
    crate::gl!(summary.moves[moveIndex1] = move2);
    crate::gl!(summary.moves[moveIndex2] = move1);
    crate::gl!(summary.pp[moveIndex1] = move2pp);
    crate::gl!(summary.pp[moveIndex2] = move1pp);
    crate::gl!(summary.ppBonuses = ppBonuses);
}
pub(crate) fn Task_SetHandleReplaceMoveInput(taskId: u8) {
    SetNewMoveTypeIcon();
    CreateMoveSelectorSprites(SPRITE_ARR_ID_MOVE_SELECTOR1);
    task_set_func(taskId, Some(Task_HandleReplaceMoveInput));
}
pub(crate) fn Task_HandleReplaceMoveInput(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE
        && crate::gl!(gPaletteFade.active()) != TRUE as u16
    {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            *data = 4;
            ChangeSelectedMove(
                data,
                -1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex)),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            *data = 4;
            ChangeSelectedMove(
                data,
                1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex)),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            || GetLRKeysPressed() == MENU_L_PRESSED
        {
            ChangePage(taskId, -1);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            || GetLRKeysPressed() == MENU_R_PRESSED
        {
            ChangePage(taskId, 1);
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            if CanReplaceMove() == TRUE {
                StopPokemonAnimations();
                PlaySE(SE_SELECT);
                sMoveSlotToReplace.set(crate::gl!((sMonSummaryScreen.r()).firstMoveIndex));
                gSpecialVar_0x8005.set(sMoveSlotToReplace.get() as u16);
                BeginCloseSummaryScreen(taskId);
            } else {
                PlaySE(SE_FAILURE);
                ShowCantForgetHMsWindow(taskId);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            StopPokemonAnimations();
            PlaySE(SE_SELECT);
            sMoveSlotToReplace.set(MAX_MON_MOVES as u8);
            gSpecialVar_0x8005.set(MAX_MON_MOVES as u16);
            BeginCloseSummaryScreen(taskId);
        }
    }
}
fn CanReplaceMove() -> u8 {
    if crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) == MAX_MON_MOVES as u8
        || crate::gl!((sMonSummaryScreen.r()).newMove) == MOVE_NONE
        || IsMoveHm(crate::gl!(
            (sMonSummaryScreen.r()).summary.moves
                [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
        )) != TRUE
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
fn ShowCantForgetHMsWindow(taskId: u8) {
    ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_POWER_ACC);
    ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_APPEAL_JAM);
    ScheduleBgCopyTilemapToVram(0);
    PositionPowerAccSlidingWindow(0, 3);
    PositionAppealJamSlidingWindow(0, 3, 0);
    PrintHMMovesCantBeForgotten();
    task_set_func(taskId, Some(Task_HandleInputCantForgetHMsMoves));
}
pub(crate) fn Task_HandleInputCantForgetHMsMoves(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut r#move: u16 = 0;
    if FuncIsActiveTask(Some(Task_SlidePowerAccWindow)) != 1 {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            *data.at(1) = 1;
            *data = 4;
            ChangeSelectedMove(
                data,
                -1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex)),
            );
            *data.at(1) = 0;
            task_set_func(taskId, Some(Task_HandleReplaceMoveInput));
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            *data.at(1) = 1;
            *data = 4;
            ChangeSelectedMove(
                data,
                1,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).firstMoveIndex)),
            );
            *data.at(1) = 0;
            task_set_func(taskId, Some(Task_HandleReplaceMoveInput));
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            || GetLRKeysPressed() == MENU_L_PRESSED
        {
            if crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_BATTLE_MOVES {
                ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
                if crate::gl!(
                    gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible()
                ) == 0
                {
                    ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
                }
                r#move = crate::gl!(
                    (sMonSummaryScreen.r()).summary.moves
                        [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
                );
                task_set_func(taskId, Some(Task_HandleReplaceMoveInput));
                ChangePage(taskId, -1);
                PositionPowerAccSlidingWindow(9, -2);
                PositionAppealJamSlidingWindow(9, -2, r#move);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            || GetLRKeysPressed() == MENU_R_PRESSED
        {
            if crate::gl!((sMonSummaryScreen.r()).currPageIndex) != PSS_PAGE_CONTEST_MOVES {
                ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
                if crate::gl!(
                    gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible()
                ) == 0
                {
                    ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
                }
                r#move = crate::gl!(
                    (sMonSummaryScreen.r()).summary.moves
                        [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
                );
                task_set_func(taskId, Some(Task_HandleReplaceMoveInput));
                ChangePage(taskId, 1);
                PositionPowerAccSlidingWindow(9, -2);
                PositionAppealJamSlidingWindow(9, -2, r#move);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
            ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
            if crate::gl!(gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible())
                == 0
            {
                ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
            }
            r#move = crate::gl!(
                (sMonSummaryScreen.r()).summary.moves
                    [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
            );
            PrintMoveDetails(r#move);
            ScheduleBgCopyTilemapToVram(0);
            PositionPowerAccSlidingWindow(9, -3);
            PositionAppealJamSlidingWindow(9, -3, r#move);
            task_set_func(taskId, Some(Task_HandleReplaceMoveInput));
        }
    }
}
pub fn GetMoveSlotToReplace() -> u8 {
    sMoveSlotToReplace.get()
}
fn DrawPagination() {
    let tilemap: crate::global::Loan<'_, u16> = Alloc(32).cast();
    for i in 0..PSS_PAGE_COUNT {
        let j: u8 = i * 2;
        if i < crate::gl!((sMonSummaryScreen.r()).minPageIndex) {
            *tilemap.at(j as i32) = 0x40;
            *tilemap.at(j as i32 + 1) = 0x40;
            *tilemap.at(j as i32 + 8) = 0x50;
            *tilemap.at(j as i32 + 8 + 1) = 0x50;
        } else if i > crate::gl!((sMonSummaryScreen.r()).maxPageIndex) {
            *tilemap.at(j as i32) = 0x4A;
            *tilemap.at(j as i32 + 1) = 0x4A;
            *tilemap.at(j as i32 + 8) = 0x5A;
            *tilemap.at(j as i32 + 8 + 1) = 0x5A;
        } else if i < crate::gl!((sMonSummaryScreen.r()).currPageIndex) {
            *tilemap.at(j as i32) = 0x46;
            *tilemap.at(j as i32 + 1) = 0x47;
            *tilemap.at(j as i32 + 8) = 0x56;
            *tilemap.at(j as i32 + 8 + 1) = 0x57;
        } else if i == crate::gl!((sMonSummaryScreen.r()).currPageIndex) {
            if i != crate::gl!((sMonSummaryScreen.r()).maxPageIndex) {
                *tilemap.at(j as i32) = 0x41;
                *tilemap.at(j as i32 + 1) = 0x42;
                *tilemap.at(j as i32 + 8) = 0x51;
                *tilemap.at(j as i32 + 8 + 1) = 0x52;
            } else {
                *tilemap.at(j as i32) = 0x4B;
                *tilemap.at(j as i32 + 1) = 0x4C;
                *tilemap.at(j as i32 + 8) = 0x5B;
                *tilemap.at(j as i32 + 8 + 1) = 0x5C;
            }
        } else if i != crate::gl!((sMonSummaryScreen.r()).maxPageIndex) {
            *tilemap.at(j as i32) = 0x43;
            *tilemap.at(j as i32 + 1) = 0x44;
            *tilemap.at(j as i32 + 8) = 0x53;
            *tilemap.at(j as i32 + 8 + 1) = 0x54;
        } else {
            *tilemap.at(j as i32) = 0x48;
            *tilemap.at(j as i32 + 1) = 0x49;
            *tilemap.at(j as i32 + 8) = 0x58;
            *tilemap.at(j as i32 + 8 + 1) = 0x59;
        }
    }
    CopyToBgTilemapBufferRect_ChangePalette(3, tilemap.cast(), 11, 0, 8, 2, 16);
    ScheduleBgCopyTilemapToVram(3);
    Free(tilemap.cast());
}
fn CopyNColumnsToTilemap(
    slidingWindow: &crate::global::Global<SlidingWindow>,
    tilemapDest: crate::global::Loan<'_, u16>,
    visibleColumns: u8,
    isOpeningToTheLeft: u8,
) {
    let mut i: u16 = 0;
    let alloced: crate::global::Loan<'_, u16> =
        Alloc(crate::gl!(slidingWindow.width) as u32 * 2 * crate::gl!(slidingWindow.height) as u32)
            .cast();
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, crate::gl!(slidingWindow.defaultTile));
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                alloced.cast(),
                0x1000000
                    | (crate::gl!(slidingWindow.width) as i32
                        * 2
                        * crate::gl!(slidingWindow.height) as i32
                        / 2) as u32
                        & 0x1FFFFF,
            );
        }
    }
    if crate::gl!(slidingWindow.width) != visibleColumns {
        if isOpeningToTheLeft == 0 {
            i = 0;
            while i < crate::gl!(slidingWindow.height) as u16 {
                CpuSet(
                    {
                        crate::gl!(slidingWindow.gfx)
                            .at(visibleColumns as i32
                                + crate::gl!(slidingWindow.width) as i32 * i as i32)
                            .cast()
                    },
                    (alloced.at(crate::gl!(slidingWindow.width) as i32 * i as i32)).cast(),
                    ((crate::gl!(slidingWindow.width) as i32 - visibleColumns as i32) * 2 / 2)
                        as u32
                        & 0x1FFFFF,
                );
                i += 1;
            }
        } else {
            i = 0;
            while i < crate::gl!(slidingWindow.height) as u16 {
                CpuSet(
                    {
                        crate::gl!(slidingWindow.gfx)
                            .at(crate::gl!(slidingWindow.width) as i32 * i as i32)
                            .cast()
                    },
                    {
                        (alloced.at(visibleColumns as i32
                            + crate::gl!(slidingWindow.width) as i32 * i as i32))
                        .cast()
                    },
                    ((crate::gl!(slidingWindow.width) as i32 - visibleColumns as i32) * 2 / 2)
                        as u32
                        & 0x1FFFFF,
                );
                i += 1;
            }
        }
    }
    i = 0;
    while i < crate::gl!(slidingWindow.height) as u16 {
        CpuSet(
            (alloced.at(crate::gl!(slidingWindow.width) as i32 * i as i32)).cast(),
            {
                (tilemapDest.at((crate::gl!(slidingWindow.top) as i32 + i as i32) * 32
                    + crate::gl!(slidingWindow.left) as i32))
                .cast()
            },
            (crate::gl!(slidingWindow.width) as i32 * 2 / 2) as u32 & 0x1FFFFF,
        );
        i += 1;
    }
    Free(alloced.cast());
}
fn PositionPowerAccSlidingWindow(visibleColumns: u16, mut speed: i16) {
    if speed > sPowerAccSlidingWindow.width as i16 {
        speed = sPowerAccSlidingWindow.width as i16;
    }
    if speed == 0 || speed == sPowerAccSlidingWindow.width as i16 {
        CopyNColumnsToTilemap(
            crate::global::Rom::of(&*sPowerAccSlidingWindow).link().r(),
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
            )),
            speed as u8,
            TRUE,
        );
    } else {
        let mut taskId: u8 = FindTaskIdByFunc(Some(Task_SlidePowerAccWindow));
        if taskId == TASK_NONE {
            taskId = CreateTask(Some(Task_SlidePowerAccWindow), 8);
        }
        task_set(taskId, tScrollingSpeed, speed);
        task_set(taskId, tVisibleColumns, visibleColumns as i16);
    }
}
pub(crate) fn Task_SlidePowerAccWindow(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += *data;
    if *data.at(1) < 0 {
        *data.at(1) = 0;
    } else if *data.at(1) > sPowerAccSlidingWindow.width as i16 {
        *data.at(1) = sPowerAccSlidingWindow.width as i16;
    }
    CopyNColumnsToTilemap(
        crate::global::Rom::of(&*sPowerAccSlidingWindow).link().r(),
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[2][0][0]
        )),
        *data.at(1) as u8,
        TRUE,
    );
    if *data.at(1) <= 0 || *data.at(1) >= sPowerAccSlidingWindow.width as i16 {
        if *data < 0 {
            if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_BATTLE_MOVES {
                PutWindowTilemap(PSS_LABEL_WINDOW_MOVES_POWER_ACC);
            }
        } else {
            if crate::gl!(gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible())
                == 0
            {
                PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
            }
            PutWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
        }
        ScheduleBgCopyTilemapToVram(0);
        DestroyTask(taskId);
    }
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
}
fn PositionAppealJamSlidingWindow(visibleColumns: u16, mut speed: i16, r#move: u16) {
    if speed > sAppealJamSlidingWindow.width as i16 {
        speed = sAppealJamSlidingWindow.width as i16;
    }
    if speed == 0 || speed == sAppealJamSlidingWindow.width as i16 {
        CopyNColumnsToTilemap(
            crate::global::Rom::of(&*sAppealJamSlidingWindow).link().r(),
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[3][0][0]
            )),
            speed as u8,
            TRUE,
        );
    } else {
        let mut taskId: u8 = FindTaskIdByFunc(Some(Task_SlideAppealJamWindow));
        if taskId == TASK_NONE {
            taskId = CreateTask(Some(Task_SlideAppealJamWindow), 8);
        }
        task_set(taskId, tScrollingSpeed, speed);
        task_set(taskId, tVisibleColumns, visibleColumns as i16);
        task_set(taskId, tMove, r#move as i16);
    }
}
pub(crate) fn Task_SlideAppealJamWindow(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += *data;
    if *data.at(1) < 0 {
        *data.at(1) = 0;
    } else if *data.at(1) > sAppealJamSlidingWindow.width as i16 {
        *data.at(1) = sAppealJamSlidingWindow.width as i16;
    }
    CopyNColumnsToTilemap(
        crate::global::Rom::of(&*sAppealJamSlidingWindow).link().r(),
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[3][0][0]
        )),
        *data.at(1) as u8,
        TRUE,
    );
    if *data.at(1) <= 0 || *data.at(1) >= sAppealJamSlidingWindow.width as i16 {
        if *data < 0 {
            if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_CONTEST_MOVES
                && FuncIsActiveTask(Some(PssScrollRight)) == 0
            {
                PutWindowTilemap(PSS_LABEL_WINDOW_MOVES_APPEAL_JAM);
            }
            DrawContestMoveHearts(*data.at(2) as u16);
        } else {
            if crate::gl!(gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[2])].invisible())
                == 0
            {
                PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
            }
            PutWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
        }
        ScheduleBgCopyTilemapToVram(0);
        DestroyTask(taskId);
    }
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
}
fn PositionStatusSlidingWindow(visibleColumns: u16, mut speed: i16) {
    if speed > sStatusSlidingWindow1.width as i16 {
        speed = sStatusSlidingWindow1.width as i16;
    }
    if speed == 0 || speed == sStatusSlidingWindow1.width as i16 {
        CopyNColumnsToTilemap(
            crate::global::Rom::of(&*sStatusSlidingWindow1).link().r(),
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[0][0][0]
            )),
            speed as u8,
            0,
        );
        CopyNColumnsToTilemap(
            crate::global::Rom::of(&*sStatusSlidingWindow2).link().r(),
            crate::global::Loan::to(crate::gl!(
                &(sMonSummaryScreen.r()).bgTilemapBuffers[0][0][0]
            )),
            speed as u8,
            0,
        );
    } else {
        let taskId: u8 = CreateTask(Some(Task_SlideStatusWindow), 8);
        task_set(taskId, tScrollingSpeed, speed);
        task_set(taskId, tVisibleColumns, visibleColumns as i16);
    }
}
pub(crate) fn Task_SlideStatusWindow(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += *data;
    if *data.at(1) < 0 {
        *data.at(1) = 0;
    } else if *data.at(1) > sStatusSlidingWindow1.width as i16 {
        *data.at(1) = sStatusSlidingWindow1.width as i16;
    }
    CopyNColumnsToTilemap(
        crate::global::Rom::of(&*sStatusSlidingWindow1).link().r(),
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[0][0][0]
        )),
        *data.at(1) as u8,
        0,
    );
    CopyNColumnsToTilemap(
        crate::global::Rom::of(&*sStatusSlidingWindow2).link().r(),
        crate::global::Loan::to(crate::gl!(
            &(sMonSummaryScreen.r()).bgTilemapBuffers[0][0][0]
        )),
        *data.at(1) as u8,
        0,
    );
    ScheduleBgCopyTilemapToVram(3);
    if *data.at(1) <= 0 || *data.at(1) >= sStatusSlidingWindow1.width as i16 {
        if *data < 0 {
            CreateSetStatusSprite();
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS);
            ScheduleBgCopyTilemapToVram(0);
        }
        DestroyTask(taskId);
    }
}
fn TilemapFiveMovesDisplay(dst: crate::global::Loan<'_, u16>, mut palette: u16, remove: u8) {
    palette *= 0x1000;
    let id: u16 = 0x56A;
    if remove == 0 {
        for i in 0..20u16 {
            *dst.at(id as i32 + i as i32) = (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::graphics::gSummaryScreen_MoveEffect_Cancel_Tilemap,
            ))[i]
                + palette;
            *dst.at(id as i32 + i as i32 + 0x20) = (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::graphics::gSummaryScreen_MoveEffect_Cancel_Tilemap,
            ))[i]
                + palette;
            *dst.at(id as i32 + i as i32 + 0x40) = (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::graphics::gSummaryScreen_MoveEffect_Cancel_Tilemap,
            ))[i as i32 + 20]
                + palette;
        }
    } else {
        for i in 0..20u16 {
            *dst.at(id as i32 + i as i32) = (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::graphics::gSummaryScreen_MoveEffect_Cancel_Tilemap,
            ))[i as i32 + 20]
                + palette;
            *dst.at(id as i32 + i as i32 + 0x20) = (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::graphics::gSummaryScreen_MoveEffect_Cancel_Tilemap,
            ))[i as i32 + 40]
                + palette;
            *dst.at(id as i32 + i as i32 + 0x40) = (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::data::graphics::gSummaryScreen_MoveEffect_Cancel_Tilemap,
            ))[i as i32 + 40]
                + palette;
        }
    }
}
fn DrawPokerusCuredSymbol(mon: &crate::global::Global<Pokemon>) {
    if CheckPartyPokerus(crate::global::Loan::to(mon), 0) == 0
        && CheckPartyHasHadPokerus(crate::global::Loan::to(mon), 0) != 0
    {
        crate::gl!((sMonSummaryScreen.r()).bgTilemapBuffers[0][0][547] = 0x2C);
        crate::gl!((sMonSummaryScreen.r()).bgTilemapBuffers[0][1][547] = 0x2C);
    } else {
        crate::gl!((sMonSummaryScreen.r()).bgTilemapBuffers[0][0][547] = 0x81A);
        crate::gl!((sMonSummaryScreen.r()).bgTilemapBuffers[0][1][547] = 0x81A);
    }
    ScheduleBgCopyTilemapToVram(3);
}
fn SetMonPicBackgroundPalette(isMonShiny: u8) {
    if isMonShiny == 0 {
        SetBgTilemapPalette(3, 1, 4, 8, 8, 0);
    } else {
        SetBgTilemapPalette(3, 1, 4, 8, 8, 5);
    }
    ScheduleBgCopyTilemapToVram(3);
}
fn DrawExperienceProgressBar(unused: &crate::global::Global<Pokemon>) {
    let mut numExpProgressBarTicks: i64 = 0;
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!(summary.level) < MAX_LEVEL as u8 {
        let expBetweenLevels: u32 = (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
            &crate::data::pokemon::gExperienceTables,
        ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [crate::gl!(summary.species)]
        .growthRate][crate::gl!(summary.level) as i32 + 1]
            - (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
                &crate::data::pokemon::gExperienceTables,
            ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [crate::gl!(summary.species)]
            .growthRate][crate::gl!(summary.level)];
        let expSinceLastLevel: u32 = crate::gl!(summary.exp)
            - (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
                &crate::data::pokemon::gExperienceTables,
            ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [crate::gl!(summary.species)]
            .growthRate][crate::gl!(summary.level)];
        numExpProgressBarTicks = div_u32(expSinceLastLevel * 64, expBetweenLevels) as i64;
        if numExpProgressBarTicks == 0 && expSinceLastLevel != 0 {
            numExpProgressBarTicks = 1;
        }
    } else {
        numExpProgressBarTicks = 0;
    }
    let dst: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(sMonSummaryScreen.r()).bgTilemapBuffers[1][1][597]
    ));
    for i in 0..8u8 {
        if numExpProgressBarTicks > 7 {
            *dst.at(i) = 0x206A;
        } else {
            *dst.at(i) = 0x2062 + (numExpProgressBarTicks % 8) as u16;
        }
        numExpProgressBarTicks -= 8;
        if numExpProgressBarTicks < 0 {
            numExpProgressBarTicks = 0;
        }
    }
    if core::ptr::addr_eq(
        GetBgTilemapBuffer(1).ptr(),
        crate::gl!(&raw(sMonSummaryScreen.r()).bgTilemapBuffers[1][0][0]),
    ) {
        ScheduleBgCopyTilemapToVram(1);
    } else {
        ScheduleBgCopyTilemapToVram(2);
    }
}
fn DrawContestMoveHearts(r#move: u16) {
    let tilemap: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(sMonSummaryScreen.r()).bgTilemapBuffers[3][1][0]
    ));
    let mut i: u8 = 0;
    if r#move != MOVE_NONE {
        let mut effectValue: u8 = (*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects,
        ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect]
            .appeal;
        if effectValue != 0xFF {
            effectValue = (effectValue as i32 / 10) as u8;
        }
        i = 0;
        while i < MAX_CONTEST_MOVE_HEARTS {
            if effectValue != 0xFF && i < effectValue {
                *tilemap.at(i as i32 / 4 * 32 + (i as i32 & 3) + 0x1E6) = TILE_FILLED_APPEAL_HEART;
            } else {
                *tilemap.at(i as i32 / 4 * 32 + (i as i32 & 3) + 0x1E6) = TILE_EMPTY_APPEAL_HEART;
            }
            i += 1;
        }
        effectValue = (*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects,
        ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect]
            .jam;
        if effectValue != 0xFF {
            effectValue = (effectValue as i32 / 10) as u8;
        }
        for i in 0..MAX_CONTEST_MOVE_HEARTS {
            if effectValue != 0xFF && i < effectValue {
                *tilemap.at(i as i32 / 4 * 32 + (i as i32 & 3) + 0x226) = TILE_FILLED_JAM_HEART;
            } else {
                *tilemap.at(i as i32 / 4 * 32 + (i as i32 & 3) + 0x226) = TILE_EMPTY_JAM_HEART;
            }
        }
    }
}
fn LimitEggSummaryPageDisplay() {
    if crate::gl!((sMonSummaryScreen.r()).summary.isEgg) != 0 {
        ChangeBgX(3, 0x10000, BG_COORD_SET);
    } else {
        ChangeBgX(3, 0, BG_COORD_SET);
    }
}
fn ResetWindows() {
    InitWindows(crate::global::Rom::of(&sSummaryTemplate[0]));
    DeactivateAllTextPrinters();
    for i in 0..PSS_LABEL_WINDOW_END {
        FillWindowPixelBuffer(i, 0);
    }
    for i in 0..8u8 {
        crate::gl!((sMonSummaryScreen.r()).windowIds[i] = WINDOW_NONE);
    }
}
fn PrintTextOnWindow(
    windowId: u8,
    string: crate::global::Link<u8>,
    x: u8,
    y: u8,
    lineSpacing: u8,
    colorId: u8,
) {
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x,
        y,
        0,
        lineSpacing,
        crate::global::Link::first(&sTextColors[colorId]),
        0,
        string,
    );
}
pub(crate) fn PrintMonInfo() {
    FillWindowPixelBuffer(PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER, 0);
    FillWindowPixelBuffer(PSS_LABEL_WINDOW_PORTRAIT_NICKNAME, 0);
    FillWindowPixelBuffer(PSS_LABEL_WINDOW_PORTRAIT_SPECIES, 0);
    if crate::gl!((sMonSummaryScreen.r()).summary.isEgg) == 0 {
        PrintNotEggInfo();
    } else {
        PrintEggInfo();
    }
    ScheduleBgCopyTilemapToVram(0);
}
fn PrintNotEggInfo() {
    let mut strArray: CArray<u8, 16> = zeroed();
    let mon: &crate::global::Global<Pokemon> = crate::gl!(&(sMonSummaryScreen.r()).currentMon);
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let dexNum: u16 = SpeciesToPokedexNum(crate::gl!(summary.species));
    if dexNum != 0xFFFF {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<u8, 0>, _>(&crate::data::strings::gText_NumberClear01))
                    [0],
            )
            .link(),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            dexNum as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            3,
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
        if IsMonShiny(mon) == 0 {
            PrintTextOnWindow(
                PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER,
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                0,
                1,
                0,
                1,
            );
            SetMonPicBackgroundPalette(FALSE);
        } else {
            PrintTextOnWindow(
                PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER,
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                0,
                1,
                0,
                7,
            );
            SetMonPicBackgroundPalette(TRUE);
        }
        PutWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER);
    } else {
        ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER);
        if IsMonShiny(mon) == 0 {
            SetMonPicBackgroundPalette(FALSE);
        } else {
            SetMonPicBackgroundPalette(TRUE);
        }
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Link::table(&crate::data::strings::gText_LevelSymbol),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::gl!(summary.level) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PORTRAIT_SPECIES,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        24,
        17,
        0,
        1,
    );
    GetMonNickname(mon, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PORTRAIT_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        0,
        1,
        0,
        1,
    );
    strArray[0] = CHAR_SLASH;
    StringCopy(
        crate::global::Loan::items(&mut strArray).at(1),
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[crate::gl!(summary.species2)][0],
        )
        .link(),
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PORTRAIT_SPECIES,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(strArray.as_mut_ptr())
        },
        0,
        1,
        0,
        1,
    );
    PrintGenderSymbol(mon, crate::gl!(summary.species2));
    PutWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_NICKNAME);
    PutWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
}
fn PrintEggInfo() {
    GetMonNickname(
        crate::gl!(&(sMonSummaryScreen.r()).currentMon),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PORTRAIT_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        0,
        1,
        0,
        1,
    );
    PutWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_NICKNAME);
    ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_DEX_NUMBER);
    ClearWindowTilemap(PSS_LABEL_WINDOW_PORTRAIT_SPECIES);
}
fn PrintGenderSymbol(mon: &crate::global::Global<Pokemon>, species: u16) {
    if species != SPECIES_NIDORAN_M && species != SPECIES_NIDORAN_F {
        match GetMonGender(mon) {
            MON_MALE => {
                PrintTextOnWindow(
                    PSS_LABEL_WINDOW_PORTRAIT_SPECIES,
                    crate::global::Link::table(&crate::data::strings::gText_MaleSymbol),
                    57,
                    17,
                    0,
                    3,
                );
            }
            MON_FEMALE => {
                PrintTextOnWindow(
                    PSS_LABEL_WINDOW_PORTRAIT_SPECIES,
                    crate::global::Link::table(&crate::data::strings::gText_FemaleSymbol),
                    57,
                    17,
                    0,
                    4,
                );
            }
            _ => {}
        }
    }
}
fn PrintAOrBButtonIcon(windowId: u8, bButton: u8, x: u32) {
    let mut button: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if bButton == 0 {
        button = crate::global::Link::first(&sButtons_Gfx[0]);
    } else {
        button = crate::global::Link::first(&sButtons_Gfx[1]);
    }
    BlitBitmapToWindow(windowId, button, x as u16, 0, 16, 16);
}
fn PrintPageNamesAndStats() {
    PrintTextOnWindow(
        0,
        crate::global::Link::table(&crate::data::strings::gText_PkmnInfo),
        2,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        1,
        crate::global::Link::table(&crate::data::strings::gText_PkmnSkills),
        2,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        2,
        crate::global::Link::table(&crate::data::strings::gText_BattleMoves),
        2,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_CONTEST_MOVES_TITLE,
        crate::global::Link::table(&crate::data::strings::gText_ContestMoves),
        2,
        1,
        0,
        1,
    );
    let mut stringXPos: i32 = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_Cancel2),
        62,
    );
    let mut iconXPos: i32 = stringXPos - 16;
    if iconXPos < 0 {
        iconXPos = 0;
    }
    PrintAOrBButtonIcon(PSS_LABEL_WINDOW_PROMPT_CANCEL, FALSE, iconXPos as u32);
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PROMPT_CANCEL,
        crate::global::Link::table(&crate::data::strings::gText_Cancel2),
        stringXPos as u8,
        1,
        0,
        0,
    );
    stringXPos = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_Info),
        62,
    );
    iconXPos = stringXPos - 16;
    if iconXPos < 0 {
        iconXPos = 0;
    }
    PrintAOrBButtonIcon(PSS_LABEL_WINDOW_PROMPT_INFO, FALSE, iconXPos as u32);
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PROMPT_INFO,
        crate::global::Link::table(&crate::data::strings::gText_Info),
        stringXPos as u8,
        1,
        0,
        0,
    );
    stringXPos = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_Switch),
        62,
    );
    iconXPos = stringXPos - 16;
    if iconXPos < 0 {
        iconXPos = 0;
    }
    PrintAOrBButtonIcon(PSS_LABEL_WINDOW_PROMPT_SWITCH, FALSE, iconXPos as u32);
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_PROMPT_SWITCH,
        crate::global::Link::table(&crate::data::strings::gText_Switch),
        stringXPos as u8,
        1,
        0,
        0,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_INFO_RENTAL,
        crate::global::Link::table(&crate::data::strings::gText_RentalPkmn),
        0,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_INFO_TYPE,
        crate::global::Link::table(&crate::data::strings::gText_TypeSlash),
        0,
        1,
        0,
        0,
    );
    let mut statsXPos: i32 = 6 + GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_HP4),
        42,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_LEFT,
        crate::global::Link::table(&crate::data::strings::gText_HP4),
        statsXPos as u8,
        1,
        0,
        1,
    );
    statsXPos = 6 + GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_Attack3),
        42,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_LEFT,
        crate::global::Link::table(&crate::data::strings::gText_Attack3),
        statsXPos as u8,
        17,
        0,
        1,
    );
    statsXPos = 6 + GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_Defense3),
        42,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_LEFT,
        crate::global::Link::table(&crate::data::strings::gText_Defense3),
        statsXPos as u8,
        33,
        0,
        1,
    );
    statsXPos = 2 + GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_SpAtk4),
        36,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_RIGHT,
        crate::global::Link::table(&crate::data::strings::gText_SpAtk4),
        statsXPos as u8,
        1,
        0,
        1,
    );
    statsXPos = 2 + GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_SpDef4),
        36,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_RIGHT,
        crate::global::Link::table(&crate::data::strings::gText_SpDef4),
        statsXPos as u8,
        17,
        0,
        1,
    );
    statsXPos = 2 + GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_Speed2),
        36,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_RIGHT,
        crate::global::Link::table(&crate::data::strings::gText_Speed2),
        statsXPos as u8,
        33,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_EXP,
        crate::global::Link::table(&crate::data::strings::gText_ExpPoints),
        6,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_EXP,
        crate::global::Link::table(&crate::data::strings::gText_NextLv),
        6,
        17,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_POKEMON_SKILLS_STATUS,
        crate::global::Link::table(&crate::data::strings::gText_Status),
        2,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_MOVES_POWER_ACC,
        crate::global::Link::table(&crate::data::strings::gText_Power),
        0,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_MOVES_POWER_ACC,
        crate::global::Link::table(&crate::data::strings::gText_Accuracy2),
        0,
        17,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_MOVES_APPEAL_JAM,
        crate::global::Link::table(&crate::data::strings::gText_Appeal),
        0,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        PSS_LABEL_WINDOW_MOVES_APPEAL_JAM,
        crate::global::Link::table(&crate::data::strings::gText_Jam),
        0,
        17,
        0,
        1,
    );
}
fn PutPageWindowTilemaps(page: u8) {
    ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_INFO_TITLE);
    ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_TITLE);
    ClearWindowTilemap(PSS_LABEL_WINDOW_BATTLE_MOVES_TITLE);
    ClearWindowTilemap(PSS_LABEL_WINDOW_CONTEST_MOVES_TITLE);
    match page {
        PSS_PAGE_INFO => {
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_INFO_TITLE);
            PutWindowTilemap(PSS_LABEL_WINDOW_PROMPT_CANCEL);
            if InBattleFactory() == TRUE || InSlateportBattleTent() == TRUE {
                PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_INFO_RENTAL);
            }
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_INFO_TYPE);
        }
        PSS_PAGE_SKILLS => {
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_TITLE);
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_LEFT);
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_RIGHT);
            PutWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_EXP);
        }
        PSS_PAGE_BATTLE_MOVES => {
            PutWindowTilemap(PSS_LABEL_WINDOW_BATTLE_MOVES_TITLE);
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                if crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE
                    || crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8
                {
                    PutWindowTilemap(PSS_LABEL_WINDOW_MOVES_POWER_ACC);
                }
            } else {
                PutWindowTilemap(PSS_LABEL_WINDOW_PROMPT_INFO);
            }
        }
        PSS_PAGE_CONTEST_MOVES => {
            PutWindowTilemap(PSS_LABEL_WINDOW_CONTEST_MOVES_TITLE);
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                if crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE
                    || crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8
                {
                    PutWindowTilemap(PSS_LABEL_WINDOW_MOVES_APPEAL_JAM);
                }
            } else {
                PutWindowTilemap(PSS_LABEL_WINDOW_PROMPT_INFO);
            }
        }
        _ => {}
    }
    for i in 0..8u8 {
        PutWindowTilemap(crate::gl!((sMonSummaryScreen.r()).windowIds[i]));
    }
    ScheduleBgCopyTilemapToVram(0);
}
fn ClearPageWindowTilemaps(page: u8) {
    match page {
        PSS_PAGE_INFO => {
            ClearWindowTilemap(PSS_LABEL_WINDOW_PROMPT_CANCEL);
            if InBattleFactory() == TRUE || InSlateportBattleTent() == TRUE {
                ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_INFO_RENTAL);
            }
            ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_INFO_TYPE);
        }
        PSS_PAGE_SKILLS => {
            ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_LEFT);
            ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_STATS_RIGHT);
            ClearWindowTilemap(PSS_LABEL_WINDOW_POKEMON_SKILLS_EXP);
        }
        PSS_PAGE_BATTLE_MOVES => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                if crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE
                    || crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8
                {
                    ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_POWER_ACC);
                }
            } else {
                ClearWindowTilemap(PSS_LABEL_WINDOW_PROMPT_INFO);
            }
        }
        PSS_PAGE_CONTEST_MOVES => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                if crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE
                    || crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8
                {
                    ClearWindowTilemap(PSS_LABEL_WINDOW_MOVES_APPEAL_JAM);
                }
            } else {
                ClearWindowTilemap(PSS_LABEL_WINDOW_PROMPT_INFO);
            }
        }
        _ => {}
    }
    for i in 0..8u8 {
        RemoveWindowByIndex(i);
    }
    ScheduleBgCopyTilemapToVram(0);
}
fn AddWindowFromTemplateList(
    template: crate::global::Loan<'_, WindowTemplate>,
    templateId: u8,
) -> u8 {
    let mut windowIdPtr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).windowIds[templateId]));
    if *windowIdPtr == WINDOW_NONE {
        *windowIdPtr = AddWindow(&(template.at(templateId)).r().get()) as u8;
        FillWindowPixelBuffer(*windowIdPtr, 0);
    }
    *windowIdPtr
}
fn RemoveWindowByIndex(windowIndex: u8) {
    let mut windowIdPtr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).windowIds[windowIndex]));
    if *windowIdPtr != WINDOW_NONE {
        ClearWindowTilemap(*windowIdPtr);
        RemoveWindow(*windowIdPtr);
        *windowIdPtr = WINDOW_NONE;
    }
}
fn PrintPageSpecificText(pageIndex: u8) {
    for i in 0..8u16 {
        if crate::gl!((sMonSummaryScreen.r()).windowIds[i]) != WINDOW_NONE {
            FillWindowPixelBuffer(crate::gl!((sMonSummaryScreen.r()).windowIds[i]), 0);
        }
    }
    sTextPrinterFunctions[pageIndex].unwrap_or_else(|| crate::c::missing())();
}
fn CreateTextPrinterTask(pageIndex: u8) {
    CreateTask(sTextPrinterTasks[pageIndex], 16);
}
pub(crate) fn PrintInfoPageText() {
    if crate::gl!((sMonSummaryScreen.r()).summary.isEgg) != 0 {
        PrintEggOTName();
        PrintEggOTID();
        PrintEggState();
        PrintEggMemo();
    } else {
        PrintMonOTName();
        PrintMonOTID();
        PrintMonAbilityName();
        PrintMonAbilityDescription();
        BufferMonTrainerMemo();
        PrintMonTrainerMemo();
    }
}
pub(crate) fn Task_PrintInfoPage(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        1 => {
            PrintMonOTName();
        }
        2 => {
            PrintMonOTID();
        }
        3 => {
            PrintMonAbilityName();
        }
        4 => {
            PrintMonAbilityDescription();
        }
        5 => {
            BufferMonTrainerMemo();
        }
        6 => {
            PrintMonTrainerMemo();
        }
        7 => {
            DestroyTask(taskId);
            return;
        }
        _ => {}
    }
    *data += 1;
}
fn PrintMonOTName() {
    let mut x: i32 = 0;
    let mut windowId: i32 = 0;
    if InBattleFactory() != TRUE && InSlateportBattleTent() != TRUE {
        windowId = AddWindowFromTemplateList(
            crate::global::Link::first(&sPageInfoTemplate),
            PSS_DATA_WINDOW_INFO_ORIGINAL_TRAINER,
        ) as i32;
        PrintTextOnWindow(
            windowId as u8,
            crate::global::Link::table(&crate::data::strings::gText_OTSlash),
            0,
            1,
            0,
            1,
        );
        x = GetStringWidth(
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_OTSlash),
            0,
        );
        if crate::gl!((sMonSummaryScreen.r()).summary.OTGender) == 0 {
            PrintTextOnWindow(
                windowId as u8,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).summary.OTName[0])),
                x as u8,
                1,
                0,
                5,
            );
        } else {
            PrintTextOnWindow(
                windowId as u8,
                crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).summary.OTName[0])),
                x as u8,
                1,
                0,
                6,
            );
        }
    }
}
fn PrintMonOTID() {
    let mut xPos: i32 = 0;
    if InBattleFactory() != TRUE && InSlateportBattleTent() != TRUE {
        ConvertIntToDecimalStringN(
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Link::table(&crate::data::strings::gText_IDNumber2),
            ),
            crate::gl!((sMonSummaryScreen.r()).summary.OTID) as u16 as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            5,
        );
        xPos = GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            56,
        );
        PrintTextOnWindow(
            AddWindowFromTemplateList(crate::global::Link::first(&sPageInfoTemplate), 1),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            xPos as u8,
            1,
            0,
            1,
        );
    }
}
fn PrintMonAbilityName() {
    let ability: u8 = GetAbilityBySpecies(
        crate::gl!((sMonSummaryScreen.r()).summary.species),
        crate::gl!((sMonSummaryScreen.r()).summary.abilityNum),
    );
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageInfoTemplate),
            PSS_DATA_WINDOW_INFO_ABILITY,
        ),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                &crate::data::battle_main::gAbilityNames,
            ))[ability],
        ),
        0,
        1,
        0,
        1,
    );
}
fn PrintMonAbilityDescription() {
    let ability: u8 = GetAbilityBySpecies(
        crate::gl!((sMonSummaryScreen.r()).summary.species),
        crate::gl!((sMonSummaryScreen.r()).summary.abilityNum),
    );
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageInfoTemplate),
            PSS_DATA_WINDOW_INFO_ABILITY,
        ),
        crate::pokemon_summary_screen::gAbilityDescriptionPointers[ability],
        0,
        17,
        0,
        0,
    );
}
fn BufferMonTrainerMemo() {
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::Link::first(&sMemoNatureTextColor),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        1,
        crate::global::Link::first(&sMemoMiscTextColor),
    );
    BufferNatureString();
    if InBattleFactory() == TRUE || InSlateportBattleTent() == TRUE || IsInGamePartnerMon() == TRUE
    {
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_XNature),
        );
    } else {
        let metLevelString: crate::global::Loan<'_, u8> = Alloc(32);
        let metLocationString: crate::global::Loan<'_, u8> = Alloc(32);
        GetMetLevelString(metLevelString);
        if crate::gl!(sum.metLocation) < MAPSEC_NONE as u8 {
            GetMapNameHandleAquaHideout(metLocationString, crate::gl!(sum.metLocation) as u16);
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(4, metLocationString);
        }
        if DoesMonOTMatchOwner() == TRUE {
            if crate::gl!(sum.metLevel) == 0 {
                text = if crate::gl!(sum.metLocation) >= MAPSEC_NONE as u8 {
                    crate::global::Link::table(
                        &crate::data::strings::gText_XNatureHatchedSomewhereAt,
                    )
                } else {
                    crate::global::Link::table(&crate::data::strings::gText_XNatureHatchedAtYZ)
                };
            } else {
                text = if crate::gl!(sum.metLocation) >= MAPSEC_NONE as u8 {
                    crate::global::Link::table(&crate::data::strings::gText_XNatureMetSomewhereAt)
                } else {
                    crate::global::Link::table(&crate::data::strings::gText_XNatureMetAtYZ)
                };
            }
        } else if crate::gl!(sum.metLocation) == METLOC_FATEFUL_ENCOUNTER {
            text = crate::global::Link::table(&crate::data::strings::gText_XNatureFatefulEncounter);
        } else if crate::gl!(sum.metLocation) != METLOC_IN_GAME_TRADE
            && DidMonComeFromGBAGames() != 0
        {
            text = if crate::gl!(sum.metLocation) >= MAPSEC_NONE as u8 {
                crate::global::Link::table(&crate::data::strings::gText_XNatureObtainedInTrade)
            } else {
                crate::global::Link::table(&crate::data::strings::gText_XNatureProbablyMetAt)
            };
        } else {
            text = crate::global::Link::table(&crate::data::strings::gText_XNatureObtainedInTrade);
        }
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            text,
        );
        Free(metLevelString.cast());
        Free(metLocationString.cast());
    }
}
fn PrintMonTrainerMemo() {
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageInfoTemplate),
            PSS_DATA_WINDOW_INFO_MEMO,
        ),
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        0,
    );
}
fn BufferNatureString() {
    let sumStruct: &crate::global::Global<PokemonSummaryScreenData> = sMonSummaryScreen.r();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        2,
        gNatureNamePointers[crate::gl!(sumStruct.summary.nature)],
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        5,
        crate::global::Link::table(&crate::data::strings::gText_EmptyString5),
    );
}
fn GetMetLevelString(output: crate::global::Link<u8>) {
    let mut level: u8 = crate::gl!((sMonSummaryScreen.r()).summary.metLevel);
    if level == 0 {
        level = EGG_HATCH_LEVEL;
    }
    ConvertIntToDecimalStringN(output, level as i32, STR_CONV_MODE_LEFT_ALIGN, 3);
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(3, output);
}
fn DoesMonOTMatchOwner() -> u8 {
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let mut trainerId: u32 = 0;
    let mut gender: u8 = 0;
    if crate::gl!((sMonSummaryScreen.r()).monList.mons)
        == crate::global::Loan::to(crate::gl!(&gEnemyParty[0]))
    {
        let multiID: u8 = GetMultiplayerId() ^ 1;
        trainerId = crate::gl!(gLinkPlayers[multiID].trainerId) & 0xFFFF;
        gender = crate::gl!(gLinkPlayers[multiID].gender);
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&gLinkPlayers[multiID].name[0])),
        );
    } else {
        trainerId = GetPlayerIDAsU32() & 0xFFFF;
        gender = crate::gl!((crate::save_blocks::save2()).playerGender);
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
    }
    if gender != crate::gl!(sum.OTGender)
        || trainerId != crate::gl!(sum.OTID) & 0xFFFF
        || StringCompareWithoutExtCtrlCodes(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&sum.OTName[0])),
        ) != 0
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
fn DidMonComeFromGBAGames() -> u8 {
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!(sum.metGame) > 0 && crate::gl!(sum.metGame) <= VERSION_LEAF_GREEN as u8 {
        return TRUE;
    }
    FALSE
}
pub fn DidMonComeFromRSE() -> u8 {
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!(sum.metGame) > 0 && crate::gl!(sum.metGame) <= VERSION_EMERALD {
        return TRUE;
    }
    FALSE
}
fn IsInGamePartnerMon() -> u8 {
    if gBattleTypeFlags.get() & BATTLE_TYPE_INGAME_PARTNER != 0
        && crate::gl!(gMain.inBattle()) != 0
        && (crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 1
            || crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 4
            || crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 5)
    {
        return TRUE;
    }
    FALSE
}
fn PrintEggOTName() {
    let windowId: u32 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageInfoTemplate),
        PSS_DATA_WINDOW_INFO_ORIGINAL_TRAINER,
    ) as u32;
    let width: u32 = GetStringWidth(
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OTSlash),
        0,
    ) as u32;
    PrintTextOnWindow(
        windowId as u8,
        crate::global::Link::table(&crate::data::strings::gText_OTSlash),
        0,
        1,
        0,
        1,
    );
    PrintTextOnWindow(
        windowId as u8,
        crate::global::Link::table(&crate::data::strings::gText_FiveMarks),
        width as u8,
        1,
        0,
        1,
    );
}
fn PrintEggOTID() {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Link::table(&crate::data::strings::gText_IDNumber2),
    );
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Link::table(&crate::data::strings::gText_FiveMarks),
    );
    let x: i32 = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        56,
    );
    PrintTextOnWindow(
        AddWindowFromTemplateList(crate::global::Link::first(&sPageInfoTemplate), 1),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        x as u8,
        1,
        0,
        1,
    );
}
fn PrintEggState() {
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!((sMonSummaryScreen.r()).summary.sanity) == TRUE {
        text = crate::global::Link::table(&crate::data::strings::gText_EggWillTakeALongTime);
    } else if crate::gl!(sum.friendship) <= 5 {
        text = crate::global::Link::table(&crate::data::strings::gText_EggAboutToHatch);
    } else if crate::gl!(sum.friendship) <= 10 {
        text = crate::global::Link::table(&crate::data::strings::gText_EggWillHatchSoon);
    } else if crate::gl!(sum.friendship) <= 40 {
        text = crate::global::Link::table(&crate::data::strings::gText_EggWillTakeSomeTime);
    } else {
        text = crate::global::Link::table(&crate::data::strings::gText_EggWillTakeALongTime);
    }
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageInfoTemplate),
            PSS_DATA_WINDOW_INFO_ABILITY,
        ),
        text,
        0,
        1,
        0,
        0,
    );
}
fn PrintEggMemo() {
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!((sMonSummaryScreen.r()).summary.sanity) != 1 {
        if crate::gl!(sum.metLocation) == METLOC_FATEFUL_ENCOUNTER {
            text = crate::global::Link::table(&crate::data::strings::gText_PeculiarEggNicePlace);
        } else if DidMonComeFromGBAGames() == FALSE || DoesMonOTMatchOwner() == FALSE {
            text = crate::global::Link::table(&crate::data::strings::gText_PeculiarEggTrade);
        } else if crate::gl!(sum.metLocation) == METLOC_SPECIAL_EGG {
            text = if DidMonComeFromRSE() == TRUE {
                crate::global::Link::table(&crate::data::strings::gText_EggFromHotSprings)
            } else {
                crate::global::Link::table(&crate::data::strings::gText_EggFromTraveler)
            };
        } else {
            text = crate::global::Link::table(&crate::data::strings::gText_OddEggFoundByCouple);
        }
    } else {
        text = crate::global::Link::table(&crate::data::strings::gText_OddEggFoundByCouple);
    }
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageInfoTemplate),
            PSS_DATA_WINDOW_INFO_MEMO,
        ),
        text,
        0,
        1,
        0,
        0,
    );
}
pub(crate) fn PrintSkillsPageText() {
    PrintHeldItemName();
    PrintRibbonCount();
    BufferLeftColumnStats();
    PrintLeftColumnStats();
    BufferRightColumnStats();
    PrintRightColumnStats();
    PrintExpPointsNextLevel();
}
pub(crate) fn Task_PrintSkillsPage(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        1 => {
            PrintHeldItemName();
        }
        2 => {
            PrintRibbonCount();
        }
        3 => {
            BufferLeftColumnStats();
        }
        4 => {
            PrintLeftColumnStats();
        }
        5 => {
            BufferRightColumnStats();
        }
        6 => {
            PrintRightColumnStats();
        }
        7 => {
            PrintExpPointsNextLevel();
        }
        8 => {
            DestroyTask(taskId);
            return;
        }
        _ => {}
    }
    *data += 1;
}
fn PrintHeldItemName() {
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!((sMonSummaryScreen.r()).summary.item) == ITEM_ENIGMA_BERRY
        && IsMultiBattle() == TRUE
        && (crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 1
            || crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 4
            || crate::gl!((sMonSummaryScreen.r()).curMonIndex) == 5)
    {
        text = GetItemName(ITEM_ENIGMA_BERRY);
    } else if crate::gl!((sMonSummaryScreen.r()).summary.item) == ITEM_NONE {
        text = crate::global::Link::table(&crate::data::strings::gText_None);
    } else {
        CopyItemName(
            crate::gl!((sMonSummaryScreen.r()).summary.item),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        text = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
    }
    let x: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, text, 72) + 6;
    PrintTextOnWindow(
        AddWindowFromTemplateList(crate::global::Link::first(&sPageSkillsTemplate), 0),
        text,
        x as u8,
        1,
        0,
        0,
    );
}
fn PrintRibbonCount() {
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!((sMonSummaryScreen.r()).summary.ribbonCount) == 0 {
        text = crate::global::Link::table(&crate::data::strings::gText_None);
    } else {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((sMonSummaryScreen.r()).summary.ribbonCount) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_RibbonsVar1),
        );
        text = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
    }
    let x: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, text, 70) + 6;
    PrintTextOnWindow(
        AddWindowFromTemplateList(crate::global::Link::first(&sPageSkillsTemplate), 1),
        text,
        x as u8,
        1,
        0,
        0,
    );
}
fn BufferLeftColumnStats() {
    let currentHPString: crate::global::Loan<'_, u8> = Alloc(8);
    let maxHPString: crate::global::Loan<'_, u8> = Alloc(8);
    let attackString: crate::global::Loan<'_, u8> = Alloc(8);
    let defenseString: crate::global::Loan<'_, u8> = Alloc(8);
    ConvertIntToDecimalStringN(
        currentHPString,
        crate::gl!((sMonSummaryScreen.r()).summary.currentHP) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    ConvertIntToDecimalStringN(
        maxHPString,
        crate::gl!((sMonSummaryScreen.r()).summary.maxHP) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    ConvertIntToDecimalStringN(
        attackString,
        crate::gl!((sMonSummaryScreen.r()).summary.atk) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        7,
    );
    ConvertIntToDecimalStringN(
        defenseString,
        crate::gl!((sMonSummaryScreen.r()).summary.def) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        7,
    );
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(0, currentHPString);
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(1, maxHPString);
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(2, attackString);
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(3, defenseString);
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::first(&sStatsLeftColumnLayout),
    );
    Free(currentHPString.cast());
    Free(maxHPString.cast());
    Free(attackString.cast());
    Free(defenseString.cast());
}
fn PrintLeftColumnStats() {
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageSkillsTemplate),
            PSS_DATA_WINDOW_SKILLS_STATS_LEFT,
        ),
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        4,
        1,
        0,
        0,
    );
}
fn BufferRightColumnStats() {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((sMonSummaryScreen.r()).summary.spatk) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::gl!((sMonSummaryScreen.r()).summary.spdef) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        crate::gl!((sMonSummaryScreen.r()).summary.speed) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        1,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        2,
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
    );
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::first(&sStatsRightColumnLayout),
    );
}
fn PrintRightColumnStats() {
    PrintTextOnWindow(
        AddWindowFromTemplateList(
            crate::global::Link::first(&sPageSkillsTemplate),
            PSS_DATA_WINDOW_SKILLS_STATS_RIGHT,
        ),
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        2,
        1,
        0,
        0,
    );
}
fn PrintExpPointsNextLevel() {
    let sum: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let windowId: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageSkillsTemplate),
        PSS_DATA_WINDOW_EXP,
    );
    let mut expToNextLevel: u32 = 0;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!(sum.exp) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        7,
    );
    let mut x: i32 = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        42,
    ) + 2;
    PrintTextOnWindow(
        windowId,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        x as u8,
        1,
        0,
        0,
    );
    if crate::gl!(sum.level) < MAX_LEVEL as u8 {
        expToNextLevel = (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
            &crate::data::pokemon::gExperienceTables,
        ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [crate::gl!(sum.species)]
        .growthRate][crate::gl!(sum.level) as i32 + 1]
            - crate::gl!(sum.exp);
    } else {
        expToNextLevel = 0;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        expToNextLevel as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        6,
    );
    x = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        42,
    ) + 2;
    PrintTextOnWindow(
        windowId,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        x as u8,
        17,
        0,
        0,
    );
}
pub(crate) fn PrintBattleMoves() {
    PrintMoveNameAndPP(0);
    PrintMoveNameAndPP(1);
    PrintMoveNameAndPP(2);
    PrintMoveNameAndPP(3);
    if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
        PrintNewMoveDetailsOrCancelText();
        if crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) == MAX_MON_MOVES as u8 {
            if crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE {
                PrintMoveDetails(crate::gl!((sMonSummaryScreen.r()).newMove));
            }
        } else {
            PrintMoveDetails(crate::gl!(
                (sMonSummaryScreen.r()).summary.moves
                    [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
            ));
        }
    }
}
pub(crate) fn Task_PrintBattleMoves(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        1 => {
            PrintMoveNameAndPP(0);
        }
        2 => {
            PrintMoveNameAndPP(1);
        }
        3 => {
            PrintMoveNameAndPP(2);
        }
        4 => {
            PrintMoveNameAndPP(3);
        }
        5 => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                PrintNewMoveDetailsOrCancelText();
            }
        }
        6 => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                if crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) == MAX_MON_MOVES as u8 {
                    *data.at(1) = crate::gl!((sMonSummaryScreen.r()).newMove) as i16;
                } else {
                    *data.at(1) = crate::gl!(
                        (sMonSummaryScreen.r()).summary.moves
                            [crate::gl!((sMonSummaryScreen.r()).firstMoveIndex)]
                    ) as i16;
                }
            }
        }
        7 => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE
                && (crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE
                    || crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8)
            {
                PrintMoveDetails(*data.at(1) as u16);
            }
        }
        8 => {
            DestroyTask(taskId);
            return;
        }
        _ => {}
    }
    *data += 1;
}
fn PrintMoveNameAndPP(moveIndex: u8) {
    let mut pp: u8 = 0;
    let mut ppState: i32 = 0;
    let mut x: i32 = 0;
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let moveNameWindowId: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_NAMES,
    );
    let ppValueWindowId: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_PP,
    );
    let r#move: u16 = crate::gl!(summary.moves[moveIndex]);
    if r#move != 0 {
        pp = CalculatePPWithBonus(r#move, crate::gl!(summary.ppBonuses), moveIndex);
        PrintTextOnWindow(
            moveNameWindowId,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[r#move],
            ),
            0,
            moveIndex * 16 + 1,
            0,
            1,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!(summary.pp[moveIndex]) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            pp as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        DynamicPlaceholderTextUtil_Reset();
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            0,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            1,
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::first(&sMovesPPLayout),
        );
        text = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
        ppState = GetCurrentPPToMaxPPState(crate::gl!(summary.pp[moveIndex]), pp) as i32 + 9;
        x = GetStringRightAlignXOffset(FONT_NORMAL as i32, text, 44);
    } else {
        PrintTextOnWindow(
            moveNameWindowId,
            crate::global::Link::table(&crate::data::strings::gText_OneDash),
            0,
            moveIndex * 16 + 1,
            0,
            1,
        );
        text = crate::global::Link::table(&crate::data::strings::gText_TwoDashes);
        ppState = 12;
        x = GetStringCenterAlignXOffset(FONT_NORMAL as i32, text, 44);
    }
    PrintTextOnWindow(
        ppValueWindowId,
        text,
        x as u8,
        moveIndex * 16 + 1,
        0,
        ppState as u8,
    );
}
fn PrintMovePowerAndAccuracy(moveIndex: u16) {
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if moveIndex != 0 {
        FillWindowPixelRect(PSS_LABEL_WINDOW_MOVES_POWER_ACC, 0, 53, 0, 19, 32);
        if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
            [moveIndex]
            .power
            < 2
        {
            text = crate::global::Link::table(&crate::data::strings::gText_ThreeDashes);
        } else {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [moveIndex]
                    .power as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                3,
            );
            text = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
        }
        PrintTextOnWindow(PSS_LABEL_WINDOW_MOVES_POWER_ACC, text, 53, 1, 0, 0);
        if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
            [moveIndex]
            .accuracy
            == 0
        {
            text = crate::global::Link::table(&crate::data::strings::gText_ThreeDashes);
        } else {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [moveIndex]
                    .accuracy as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                3,
            );
            text = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
        }
        PrintTextOnWindow(PSS_LABEL_WINDOW_MOVES_POWER_ACC, text, 53, 17, 0, 0);
    }
}
pub(crate) fn PrintContestMoves() {
    PrintMoveNameAndPP(0);
    PrintMoveNameAndPP(1);
    PrintMoveNameAndPP(2);
    PrintMoveNameAndPP(3);
    if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
        PrintNewMoveDetailsOrCancelText();
        PrintContestMoveDescription(crate::gl!((sMonSummaryScreen.r()).firstMoveIndex));
    }
}
pub(crate) fn Task_PrintContestMoves(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        1 => {
            PrintMoveNameAndPP(0);
        }
        2 => {
            PrintMoveNameAndPP(1);
        }
        3 => {
            PrintMoveNameAndPP(2);
        }
        4 => {
            PrintMoveNameAndPP(3);
        }
        5 => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE {
                PrintNewMoveDetailsOrCancelText();
            }
        }
        6 => {
            if crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_SELECT_MOVE
                && (crate::gl!((sMonSummaryScreen.r()).newMove) != MOVE_NONE
                    || crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) != MAX_MON_MOVES as u8)
            {
                PrintContestMoveDescription(crate::gl!((sMonSummaryScreen.r()).firstMoveIndex));
            }
        }
        7 => {
            DestroyTask(taskId);
            return;
        }
        _ => {}
    }
    *data += 1;
}
pub(crate) fn PrintContestMoveDescription(moveSlot: u8) {
    let mut r#move: u16 = 0;
    if moveSlot == MAX_MON_MOVES as u8 {
        r#move = crate::gl!((sMonSummaryScreen.r()).newMove);
    } else {
        r#move = crate::gl!((sMonSummaryScreen.r()).summary.moves[moveSlot]);
    }
    if r#move != MOVE_NONE {
        let windowId: u8 = AddWindowFromTemplateList(
            crate::global::Link::first(&sPageMovesTemplate),
            PSS_DATA_WINDOW_MOVE_DESCRIPTION,
        );
        PrintTextOnWindow(
            windowId,
            crate::contest::gContestEffectDescriptionPointers[(*crate::c::view::<
                CArray<ContestMove, 0>,
                _,
            >(
                &crate::data::contest_effect::gContestMoves,
            ))[r#move]
                .effect],
            6,
            1,
            0,
            0,
        );
    }
}
fn PrintMoveDetails(r#move: u16) {
    let windowId: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_DESCRIPTION,
    );
    FillWindowPixelBuffer(windowId, 0);
    if r#move != MOVE_NONE {
        if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_BATTLE_MOVES {
            PrintMovePowerAndAccuracy(r#move);
            PrintTextOnWindow(
                windowId,
                gMoveDescriptionPointers[r#move as i32 - 1],
                6,
                1,
                0,
                0,
            );
        } else {
            PrintTextOnWindow(
                windowId,
                crate::contest::gContestEffectDescriptionPointers[(*crate::c::view::<
                    CArray<ContestMove, 0>,
                    _,
                >(
                    &crate::data::contest_effect::gContestMoves,
                ))[r#move]
                    .effect],
                6,
                1,
                0,
                0,
            );
        }
        PutWindowTilemap(windowId);
    } else {
        ClearWindowTilemap(windowId);
    }
    ScheduleBgCopyTilemapToVram(0);
}
fn PrintNewMoveDetailsOrCancelText() {
    let windowId1: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_NAMES,
    );
    let windowId2: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_PP,
    );
    if crate::gl!((sMonSummaryScreen.r()).newMove) == MOVE_NONE {
        PrintTextOnWindow(
            windowId1,
            crate::global::Link::table(&crate::data::strings::gText_Cancel),
            0,
            65,
            0,
            1,
        );
    } else {
        let r#move: u16 = crate::gl!((sMonSummaryScreen.r()).newMove);
        if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_BATTLE_MOVES {
            PrintTextOnWindow(
                windowId1,
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[r#move],
                ),
                0,
                65,
                0,
                6,
            );
        } else {
            PrintTextOnWindow(
                windowId1,
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[r#move],
                ),
                0,
                65,
                0,
                5,
            );
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                [r#move]
                .pp as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        DynamicPlaceholderTextUtil_Reset();
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            0,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            1,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::first(&sMovesPPLayout),
        );
        PrintTextOnWindow(
            windowId2,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                44,
            ) as u8,
            65,
            0,
            12,
        );
    }
}
fn AddAndFillMoveNamesWindow() {
    let windowId: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_NAMES,
    );
    FillWindowPixelRect(windowId, 0, 0, 66, 72, 16);
    CopyWindowToVram(windowId, COPYWIN_GFX);
}
fn SwapMovesNamesPP(moveIndex1: u8, moveIndex2: u8) {
    let windowId1: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_NAMES,
    );
    let windowId2: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_PP,
    );
    FillWindowPixelRect(windowId1, 0, 0, moveIndex1 as u16 * 16, 72, 16);
    FillWindowPixelRect(windowId1, 0, 0, moveIndex2 as u16 * 16, 72, 16);
    FillWindowPixelRect(windowId2, 0, 0, moveIndex1 as u16 * 16, 48, 16);
    FillWindowPixelRect(windowId2, 0, 0, moveIndex2 as u16 * 16, 48, 16);
    PrintMoveNameAndPP(moveIndex1);
    PrintMoveNameAndPP(moveIndex2);
}
fn PrintHMMovesCantBeForgotten() {
    let windowId: u8 = AddWindowFromTemplateList(
        crate::global::Link::first(&sPageMovesTemplate),
        PSS_DATA_WINDOW_MOVE_DESCRIPTION,
    );
    FillWindowPixelBuffer(windowId, 0);
    PrintTextOnWindow(
        windowId,
        crate::global::Link::table(&crate::data::strings::gText_HMMovesCantBeForgotten2),
        6,
        1,
        0,
        0,
    );
}
fn ResetSpriteIds() {
    for i in 0..28u8 {
        crate::gl!((sMonSummaryScreen.r()).spriteIds[i] = SPRITE_NONE);
    }
}
fn DestroySpriteInArray(spriteArrayId: u8) {
    if crate::gl!((sMonSummaryScreen.r()).spriteIds[spriteArrayId]) != SPRITE_NONE {
        DestroySprite({
            let gl_i4 = crate::gl!((sMonSummaryScreen.r()).spriteIds[spriteArrayId]);
            crate::gl!(&gSprites[gl_i4])
        });
        crate::gl!((sMonSummaryScreen.r()).spriteIds[spriteArrayId] = SPRITE_NONE);
    }
}
fn SetSpriteInvisibility(spriteArrayId: u8, invisible: u8) {
    crate::gl!(
        gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[spriteArrayId])]
            .set_invisible(invisible as u16)
    );
}
fn HidePageSpecificSprites() {
    for i in SPRITE_ARR_ID_TYPE..28 {
        if crate::gl!((sMonSummaryScreen.r()).spriteIds[i]) != SPRITE_NONE {
            SetSpriteInvisibility(i, TRUE);
        }
    }
}
fn SetTypeIcons() {
    match crate::gl!((sMonSummaryScreen.r()).currPageIndex) {
        PSS_PAGE_INFO => {
            SetMonTypeIcons();
        }
        PSS_PAGE_BATTLE_MOVES => {
            SetMoveTypeIcons();
            SetNewMoveTypeIcon();
        }
        PSS_PAGE_CONTEST_MOVES => {
            SetContestMoveTypeIcons();
            SetNewMoveTypeIcon();
        }
        _ => {}
    }
}
fn CreateMoveTypeIcons() {
    for i in SPRITE_ARR_ID_TYPE..8 {
        if crate::gl!((sMonSummaryScreen.r()).spriteIds[i]) == SPRITE_NONE {
            crate::gl!(
                (sMonSummaryScreen.r()).spriteIds[i] =
                    CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_MoveTypes), 0, 0, 2)
            );
        }
        SetSpriteInvisibility(i, TRUE);
    }
}
fn SetTypeSpritePosAndPal(typeId: u8, x: u8, y: u8, spriteArrayId: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i5 = crate::gl!((sMonSummaryScreen.r()).spriteIds[spriteArrayId]);
        crate::gl!(&gSprites[gl_i5])
    };
    StartSpriteAnim(sprite, typeId);
    crate::gl!(
        sprite
            .oam
            .set_paletteNum(sMoveTypeToOamPaletteNum[typeId] as u16)
    );
    crate::gl!(sprite.x = x as i16 + 16);
    crate::gl!(sprite.y = y as i16 + 8);
    SetSpriteInvisibility(spriteArrayId, FALSE);
}
fn SetMonTypeIcons() {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!(summary.isEgg) != 0 {
        SetTypeSpritePosAndPal(TYPE_MYSTERY, 120, 48, SPRITE_ARR_ID_TYPE);
        SetSpriteInvisibility(4, 1);
    } else {
        SetTypeSpritePosAndPal(
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [crate::gl!(summary.species)]
            .types[0],
            120,
            48,
            SPRITE_ARR_ID_TYPE,
        );
        if (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [crate::gl!(summary.species)]
        .types[0]
            != (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [crate::gl!(summary.species)]
            .types[1]
        {
            SetTypeSpritePosAndPal(
                (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                    [crate::gl!(summary.species)]
                .types[1],
                160,
                48,
                4,
            );
            SetSpriteInvisibility(4, FALSE);
        } else {
            SetSpriteInvisibility(4, 1);
        }
    }
}
fn SetMoveTypeIcons() {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    for i in 0..(MAX_MON_MOVES as u8) {
        if crate::gl!(summary.moves[i]) != MOVE_NONE {
            SetTypeSpritePosAndPal(
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [crate::gl!(summary.moves[i])]
                .r#type,
                85,
                32 + i * 16,
                i + SPRITE_ARR_ID_TYPE,
            );
        } else {
            SetSpriteInvisibility(i + SPRITE_ARR_ID_TYPE, TRUE);
        }
    }
}
fn SetContestMoveTypeIcons() {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    for i in 0..(MAX_MON_MOVES as u8) {
        if crate::gl!(summary.moves[i]) != MOVE_NONE {
            SetTypeSpritePosAndPal(
                NUMBER_OF_MON_TYPES
                    + (*crate::c::view::<CArray<ContestMove, 0>, _>(
                        &crate::data::contest_effect::gContestMoves,
                    ))[crate::gl!(summary.moves[i])]
                    .contestCategory(),
                85,
                32 + i * 16,
                i + SPRITE_ARR_ID_TYPE,
            );
        } else {
            SetSpriteInvisibility(i + SPRITE_ARR_ID_TYPE, TRUE);
        }
    }
}
fn SetNewMoveTypeIcon() {
    if crate::gl!((sMonSummaryScreen.r()).newMove) == MOVE_NONE {
        SetSpriteInvisibility(7, TRUE);
    } else {
        if crate::gl!((sMonSummaryScreen.r()).currPageIndex) == PSS_PAGE_BATTLE_MOVES {
            SetTypeSpritePosAndPal(
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [crate::gl!((sMonSummaryScreen.r()).newMove)]
                .r#type,
                85,
                96,
                7,
            );
        } else {
            SetTypeSpritePosAndPal(
                NUMBER_OF_MON_TYPES
                    + (*crate::c::view::<CArray<ContestMove, 0>, _>(
                        &crate::data::contest_effect::gContestMoves,
                    ))[crate::gl!((sMonSummaryScreen.r()).newMove)]
                    .contestCategory(),
                85,
                96,
                7,
            );
        }
    }
}
fn SwapMovesTypeSprites(moveIndex1: u8, moveIndex2: u8) {
    let sprite1: &crate::global::Global<Sprite> = {
        let gl_i6 = crate::gl!(
            (sMonSummaryScreen.r()).spriteIds[moveIndex1 as i32 + SPRITE_ARR_ID_TYPE as i32]
        );
        crate::gl!(&gSprites[gl_i6])
    };
    let sprite2: &crate::global::Global<Sprite> = {
        let gl_i7 = crate::gl!(
            (sMonSummaryScreen.r()).spriteIds[moveIndex2 as i32 + SPRITE_ARR_ID_TYPE as i32]
        );
        crate::gl!(&gSprites[gl_i7])
    };
    let mut temp: u8 = crate::gl!(sprite1.animNum);
    crate::gl!(sprite1.animNum = crate::gl!(sprite2.animNum));
    crate::gl!(sprite2.animNum = temp);
    temp = crate::gl!(sprite1.oam.paletteNum()) as u8;
    crate::gl!(
        sprite1
            .oam
            .set_paletteNum(crate::gl!(sprite2.oam.paletteNum()))
    );
    crate::gl!(sprite2.oam.set_paletteNum(temp as u16));
    crate::gl!(sprite1.set_animBeginning(TRUE as u16));
    crate::gl!(sprite1.set_animEnded(FALSE as u16));
    crate::gl!(sprite2.set_animBeginning(TRUE as u16));
    crate::gl!(sprite2.set_animEnded(FALSE as u16));
}
fn LoadMonGfxAndSprite(
    mon: &crate::global::Global<Pokemon>,
    mut state: crate::global::Loan<'_, i16>,
) -> u8 {
    let mut pal: &crate::global::Global<CompressedSpritePalette> = crate::global::nothing();
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    match *state {
        0 => {
            if crate::gl!(gMain.inBattle()) != 0 {
                if ShouldIgnoreDeoxysForm(3, crate::gl!((sMonSummaryScreen.r()).curMonIndex)) != 0 {
                    HandleLoadSpecialPokePic_DontHandleDeoxys(
                        crate::global::Rom::of(
                            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                                &crate::data::data_tables::gMonFrontPicTable,
                            ))[crate::gl!(summary.species2)],
                        )
                        .link()
                        .r(),
                        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
                        crate::gl!(summary.species2) as i32,
                        crate::gl!(summary.pid),
                    );
                } else {
                    HandleLoadSpecialPokePic_2(
                        crate::global::Rom::of(
                            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                                &crate::data::data_tables::gMonFrontPicTable,
                            ))[crate::gl!(summary.species2)],
                        )
                        .link()
                        .r(),
                        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
                        crate::gl!(summary.species2) as i32,
                        crate::gl!(summary.pid),
                    );
                }
            } else {
                if !gMonSpritesGfxPtr.link().is_null() {
                    if crate::gl!((sMonSummaryScreen.r()).monList.mons)
                        == crate::global::Loan::to(crate::gl!(&gPlayerParty[0]))
                        || crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_BOX
                        || crate::gl!((sMonSummaryScreen.r()).handleDeoxys) == TRUE
                    {
                        HandleLoadSpecialPokePic_2(
                            crate::global::Rom::of(
                                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                                    &crate::data::data_tables::gMonFrontPicTable,
                                ))[crate::gl!(summary.species2)],
                            )
                            .link()
                            .r(),
                            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
                            crate::gl!(summary.species2) as i32,
                            crate::gl!(summary.pid),
                        );
                    } else {
                        HandleLoadSpecialPokePic_DontHandleDeoxys(
                            crate::global::Rom::of(
                                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                                    &crate::data::data_tables::gMonFrontPicTable,
                                ))[crate::gl!(summary.species2)],
                            )
                            .link()
                            .r(),
                            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
                            crate::gl!(summary.species2) as i32,
                            crate::gl!(summary.pid),
                        );
                    }
                } else {
                    if crate::gl!((sMonSummaryScreen.r()).monList.mons)
                        == crate::global::Loan::to(crate::gl!(&gPlayerParty[0]))
                        || crate::gl!((sMonSummaryScreen.r()).mode) == SUMMARY_MODE_BOX
                        || crate::gl!((sMonSummaryScreen.r()).handleDeoxys) == TRUE
                    {
                        HandleLoadSpecialPokePic_2(
                            crate::global::Rom::of(
                                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                                    &crate::data::data_tables::gMonFrontPicTable,
                                ))[crate::gl!(summary.species2)],
                            )
                            .link()
                            .r(),
                            (MonSpritesGfxManager_GetSpritePtr(
                                MON_SPR_GFX_MANAGER_A,
                                B_POSITION_OPPONENT_LEFT,
                            ))
                            .cast(),
                            crate::gl!(summary.species2) as i32,
                            crate::gl!(summary.pid),
                        );
                    } else {
                        HandleLoadSpecialPokePic_DontHandleDeoxys(
                            crate::global::Rom::of(
                                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                                    &crate::data::data_tables::gMonFrontPicTable,
                                ))[crate::gl!(summary.species2)],
                            )
                            .link()
                            .r(),
                            (MonSpritesGfxManager_GetSpritePtr(
                                MON_SPR_GFX_MANAGER_A,
                                B_POSITION_OPPONENT_LEFT,
                            ))
                            .cast(),
                            crate::gl!(summary.species2) as i32,
                            crate::gl!(summary.pid),
                        );
                    }
                }
            }
            *state += 1;
            return 0xFF;
        }
        1 => {
            pal = (GetMonSpritePalStructFromOtIdPersonality(
                crate::gl!(summary.species2),
                crate::gl!(summary.OTID),
                crate::gl!(summary.pid),
            ))
            .r();
            LoadCompressedSpritePalette(pal);
            SetMultiuseSpriteTemplateToPokemon(crate::gl!(pal.tag), B_POSITION_OPPONENT_LEFT);
            *state += 1;
            return 0xFF;
        }
        _ => {
            return CreateMonSprite(mon);
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PlayMonCry() {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!(summary.isEgg) == 0 {
        if ShouldPlayNormalMonCry(crate::gl!(&(sMonSummaryScreen.r()).currentMon)) == TRUE as u32 {
            PlayCry_ByMode(crate::gl!(summary.species2), 0, 0);
        } else {
            PlayCry_ByMode(crate::gl!(summary.species2), 0, CRY_MODE_WEAK);
        }
    }
}
pub(crate) fn CreateMonSprite(unused: &crate::global::Global<Pokemon>) -> u8 {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    let spriteId: u8 = CreateSprite(
        crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
        40,
        64,
        5,
    );
    FreeSpriteOamMatrix(crate::gl!(&gSprites[spriteId]));
    crate::gl!(gSprites[spriteId].data[0] = crate::gl!(summary.species2) as i16);
    crate::gl!(gSprites[spriteId].data[2] = 0);
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_Pokemon));
    crate::gl!(gSprites[spriteId].oam.set_priority(0));
    if IsMonSpriteNotFlipped(crate::gl!(summary.species2)) == 0 {
        crate::gl!(gSprites[spriteId].set_hFlip(TRUE as u16));
    } else {
        crate::gl!(gSprites[spriteId].set_hFlip(FALSE as u16));
    }
    spriteId
}
pub(crate) fn SpriteCB_Pokemon(sprite: &crate::global::Global<Sprite>) {
    let summary: &crate::global::Global<PokeSummary> = crate::gl!(&(sMonSummaryScreen.r()).summary);
    if crate::gl!(gPaletteFade.active()) == 0 && crate::gl!(sprite.data[2]) != 1 {
        crate::gl!(
            sprite.data[1] = IsMonSpriteNotFlipped(crate::gl!(sprite.data[0]) as u16) as i16
        );
        PlayMonCry();
        PokemonSummaryDoMonAnimation(
            crate::global::Loan::to(sprite),
            crate::gl!(sprite.data[0]) as u16,
            crate::gl!(summary.isEgg),
        );
    }
}
pub fn SummaryScreen_SetAnimDelayTaskId(taskId: u8) {
    sAnimDelayTaskId.set(taskId);
}
fn SummaryScreen_DestroyAnimDelayTask() {
    if sAnimDelayTaskId.get() != TASK_NONE {
        DestroyTask(sAnimDelayTaskId.get());
        sAnimDelayTaskId.set(TASK_NONE);
    }
}
fn IsMonAnimationFinished() -> u32 {
    if ({
        let gl_i8 = crate::gl!((sMonSummaryScreen.r()).spriteIds[0]);
        crate::gl!(gSprites[gl_i8].callback)
    }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
    {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn StopPokemonAnimations() {
    crate::gl!(gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[0])].set_animPaused(TRUE));
    {
        let gl_i9 = crate::gl!((sMonSummaryScreen.r()).spriteIds[0]);
        crate::gl!(gSprites[gl_i9].callback = Some(SpriteCallbackDummy))
    };
    StopPokemonAnimationDelayTask();
    let paletteIndex: u16 = 0x100
        + crate::gl!(
            gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[0])]
                .oam
                .paletteNum()
        ) * 16;
    for i in 0..16u16 {
        let id: u16 = i + paletteIndex;
        crate::gl!(gPlttBufferUnfaded[id] = crate::gl!(gPlttBufferFaded[id]));
    }
}
fn CreateMonMarkingsSprite(mon: &crate::global::Global<Pokemon>) {
    let sprite: crate::global::Loan<'_, Sprite> = CreateMonMarkingAllCombosSprite(
        TAG_MON_MARKINGS,
        TAG_MON_MARKINGS,
        crate::global::Link::first(&sMarkings_Pal),
    );
    crate::gl!((sMonSummaryScreen.r()).markingsSprite = sprite);
    if !sprite.is_null() {
        StartSpriteAnim(sprite.r(), GetMonData2(mon, MON_DATA_MARKINGS) as u8);
        (*crate::gl!((sMonSummaryScreen.r()).markingsSprite)).x = 60;
        (*crate::gl!((sMonSummaryScreen.r()).markingsSprite)).y = 26;
        (*crate::gl!((sMonSummaryScreen.r()).markingsSprite))
            .oam
            .set_priority(1);
    }
}
fn RemoveAndCreateMonMarkingsSprite(mon: &crate::global::Global<Pokemon>) {
    DestroySprite(crate::gl!((sMonSummaryScreen.r()).markingsSprite).r());
    FreeSpriteTilesByTag(TAG_MON_MARKINGS);
    CreateMonMarkingsSprite(mon);
}
fn CreateCaughtBallSprite(mon: &crate::global::Global<Pokemon>) {
    let ball: u8 = ItemIdToBallId(GetMonData2(mon, MON_DATA_POKEBALL) as u16);
    LoadBallGfx(ball);
    crate::gl!(
        (sMonSummaryScreen.r()).spriteIds[1] = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(
                    (&raw const (*crate::global::Rom::of(
                        &crate::data::pokeball::gBallSpriteTemplates,
                    )
                    .cast::<CArray<SpriteTemplate, 0>>())[ball])
                        .cast_mut(),
                )
            },
            16,
            136,
            0,
        )
    );
    {
        let gl_i10 = crate::gl!((sMonSummaryScreen.r()).spriteIds[1]);
        crate::gl!(gSprites[gl_i10].callback = Some(SpriteCallbackDummy))
    };
    crate::gl!(
        gSprites[crate::gl!((sMonSummaryScreen.r()).spriteIds[1])]
            .oam
            .set_priority(3)
    );
}
fn CreateSetStatusSprite() {
    let mut spriteId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).spriteIds[2]));
    if *spriteId == SPRITE_NONE {
        *spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_StatusCondition),
            64,
            152,
            0,
        );
    }
    let statusAnim: u8 = GetMonAilment(crate::gl!(&(sMonSummaryScreen.r()).currentMon));
    if statusAnim != 0 {
        StartSpriteAnim(
            {
                let gl_i11 = *spriteId;
                crate::gl!(&gSprites[gl_i11])
            },
            statusAnim - 1,
        );
        SetSpriteInvisibility(SPRITE_ARR_ID_STATUS, FALSE);
    } else {
        SetSpriteInvisibility(SPRITE_ARR_ID_STATUS, TRUE);
    }
}
fn CreateMoveSelectorSprites(idArrayStart: u8) {
    let spriteIds: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).spriteIds[idArrayStart]));
    if crate::gl!((sMonSummaryScreen.r()).currPageIndex) >= PSS_PAGE_BATTLE_MOVES {
        let mut subpriority: u8 = 0;
        if idArrayStart == SPRITE_ARR_ID_MOVE_SELECTOR1 {
            subpriority = 1;
        }
        for i in 0..MOVE_SELECTOR_SPRITES_COUNT {
            *spriteIds.at(i) = CreateSprite(
                crate::global::Rom::of(&*sMoveSelectorSpriteTemplate),
                i as i16 * 16 + 89,
                40,
                subpriority,
            );
            if i == 0 {
                StartSpriteAnim(
                    {
                        let gl_i12 = *spriteIds.at(i);
                        crate::gl!(&gSprites[gl_i12])
                    },
                    4,
                );
            } else if i == 9 {
                StartSpriteAnim(
                    {
                        let gl_i13 = *spriteIds.at(i);
                        crate::gl!(&gSprites[gl_i13])
                    },
                    5,
                );
            } else {
                StartSpriteAnim(
                    {
                        let gl_i14 = *spriteIds.at(i);
                        crate::gl!(&gSprites[gl_i14])
                    },
                    6,
                );
            }
            {
                let gl_i15 = *spriteIds.at(i);
                crate::gl!(gSprites[gl_i15].callback = Some(SpriteCB_MoveSelector))
            };
            {
                let gl_i16 = *spriteIds.at(i);
                crate::gl!(gSprites[gl_i16].data[0] = idArrayStart as i16)
            };
            {
                let gl_i17 = *spriteIds.at(i);
                crate::gl!(gSprites[gl_i17].data[1] = 0)
            };
        }
    }
}
pub(crate) fn SpriteCB_MoveSelector(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animNum) > 3 && crate::gl!(sprite.animNum) < 7 {
        crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 1) & 0x1F);
        if crate::gl!(sprite.data[1]) > 24 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        } else {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
    } else {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
    if crate::gl!(sprite.data[0]) == SPRITE_ARR_ID_MOVE_SELECTOR1 as i16 {
        crate::gl!(sprite.y2 = crate::gl!((sMonSummaryScreen.r()).firstMoveIndex) as i16 * 16);
    } else {
        crate::gl!(sprite.y2 = crate::gl!((sMonSummaryScreen.r()).secondMoveIndex) as i16 * 16);
    }
}
fn DestroyMoveSelectorSprites(firstArrayId: u8) {
    for i in 0..MOVE_SELECTOR_SPRITES_COUNT {
        DestroySpriteInArray(firstArrayId + i);
    }
}
fn SetMainMoveSelectorColor(mut which: u8) {
    let spriteIds: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sMonSummaryScreen.r()).spriteIds[8]));
    which *= 3;
    for i in 0..MOVE_SELECTOR_SPRITES_COUNT {
        if i == 0 {
            StartSpriteAnim(
                {
                    let gl_i18 = *spriteIds.at(i);
                    crate::gl!(&gSprites[gl_i18])
                },
                which + 4,
            );
        } else if i == 9 {
            StartSpriteAnim(
                {
                    let gl_i19 = *spriteIds.at(i);
                    crate::gl!(&gSprites[gl_i19])
                },
                which + 5,
            );
        } else {
            StartSpriteAnim(
                {
                    let gl_i20 = *spriteIds.at(i);
                    crate::gl!(&gSprites[gl_i20])
                },
                which + 6,
            );
        }
    }
}
fn KeepMoveSelectorVisible(firstSpriteId: u8) {
    let spriteIds: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(sMonSummaryScreen.r()).spriteIds[firstSpriteId]
    ));
    for i in 0..MOVE_SELECTOR_SPRITES_COUNT {
        {
            let gl_i21 = *spriteIds.at(i);
            crate::gl!(gSprites[gl_i21].data[1] = 0)
        };
        crate::gl!(gSprites[*spriteIds.at(i)].set_invisible(FALSE as u16));
    }
}
