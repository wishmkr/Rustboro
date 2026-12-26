//! Translated from `src/battle_message.c` by tools/rustport/c2rs.py.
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
    clippy::eq_op,
    clippy::if_same_then_else,
    clippy::missing_transmute_annotations,
    unused_assignments,
    unused_variables
)]

use crate::battle_anim_mons::{GetBattlerAtPosition, GetBattlerPosition, GetBattlerSide};
use crate::battle_main::{
    GetBattleWindowTemplatePixelWidth, gActiveBattler, gBattleResources, gBattleScripting,
    gBattleStruct, gBattleTypeFlags, gBattlerAttacker, gBattlerTarget, gEffectBattler,
    gEnigmaBerries, gLastUsedAbility, gLastUsedItem, gPotentialItemEffectBattler,
};
use crate::battle_main::{
    gBattleBufferA, gBattleTextBuff1, gBattleTextBuff2, gBattleTextBuff3, gBattlerPartyIndexes,
    gDisplayedStringBattle, gMoveSelectionCursor,
};
use crate::battle_setup::{
    GetTrainerALoseText, GetTrainerBLoseText, gPartnerTrainerId, gTrainerBattleOpponent_A,
    gTrainerBattleOpponent_B,
};
use crate::battle_tower::{
    GetEreaderTrainerClassId, GetEreaderTrainerName, GetFrontierOpponentClass,
    GetFrontierTrainerName,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::FlagGet;
use crate::frontier_util::{
    CopyFrontierBrainTrainerName, CopyFrontierTrainerText, GetFrontierBrainTrainerClass,
};
use crate::international_string_util::GetStringCenterAlignXOffsetWithLetterSpacing;
use crate::item::CopyItemName;
use crate::link::{GetMultiplayerId, gLinkPlayers};
use crate::menu::GetPlayerTextSpeedDelay;
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokemon::{
    GetBattlerMultiplayerId, GetMonData3, GetSecretBaseTrainerClass, GetSpeciesName,
    GetUnionRoomTrainerClass, gEnemyParty, gPlayerParty,
};
use crate::recorded_battle::{GetTextSpeedInRecordedBattle, gRecordedBattleMultiplayerId};
use crate::string_util::{ConvertIntToDecimalStringN, StringAppend, StringCopy};
use crate::string_util::{ConvertInternationalString, StringGet_Nickname};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::text::AddTextPrinter;
use crate::trainer_hill::{
    CopyTrainerHillTrainerText, GetTrainerHillOpponentClass, GetTrainerHillTrainerName,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sText_Trainer1LoseText sText_PkmnGainedEXP sText_EmptyString4 sText_ABoosted sText_PkmnGrewToLv sText_PkmnLearnedMove sText_TryToLearnMove1 sText_TryToLearnMove2 sText_TryToLearnMove3 sText_PkmnForgotMove sText_StopLearningMove sText_DidNotLearnMove sText_UseNextPkmn sText_AttackMissed sText_PkmnProtectedItself sText_AvoidedDamage sText_PkmnMakesGroundMiss sText_PkmnAvoidedAttack sText_ItDoesntAffect sText_AttackerFainted sText_TargetFainted sText_PlayerGotMoney sText_PlayerWhiteout sText_PlayerWhiteout2 sText_PreventsEscape sText_CantEscape2 sText_AttackerCantEscape sText_HitXTimes sText_PkmnFellAsleep sText_PkmnMadeSleep sText_PkmnAlreadyAsleep sText_PkmnAlreadyAsleep2 sText_PkmnWasntAffected sText_PkmnWasPoisoned sText_PkmnPoisonedBy sText_PkmnHurtByPoison sText_PkmnAlreadyPoisoned sText_PkmnBadlyPoisoned sText_PkmnEnergyDrained sText_PkmnWasBurned sText_PkmnBurnedBy sText_PkmnHurtByBurn sText_PkmnAlreadyHasBurn sText_PkmnWasFrozen sText_PkmnFrozenBy sText_PkmnIsFrozen sText_PkmnWasDefrosted sText_PkmnWasDefrosted2 sText_PkmnWasDefrostedBy sText_PkmnWasParalyzed sText_PkmnWasParalyzedBy sText_PkmnIsParalyzed sText_PkmnIsAlreadyParalyzed sText_PkmnHealedParalysis sText_PkmnDreamEaten sText_StatsWontIncrease sText_StatsWontDecrease sText_TeamStoppedWorking sText_FoeStoppedWorking sText_PkmnIsConfused sText_PkmnHealedConfusion sText_PkmnWasConfused sText_PkmnAlreadyConfused sText_PkmnFellInLove sText_PkmnInLove sText_PkmnImmobilizedByLove sText_PkmnBlownAway sText_PkmnChangedType sText_PkmnFlinched sText_PkmnRegainedHealth sText_PkmnHPFull sText_PkmnRaisedSpDef sText_PkmnRaisedSpDefALittle sText_PkmnRaisedDef sText_PkmnRaisedDefALittle sText_PkmnCoveredByVeil sText_PkmnUsedSafeguard sText_PkmnSafeguardExpired sText_PkmnWentToSleep sText_PkmnSleptHealthy sText_PkmnWhippedWhirlwind sText_PkmnTookSunlight sText_PkmnLoweredHead sText_PkmnIsGlowing sText_PkmnFlewHigh sText_PkmnDugHole sText_PkmnHidUnderwater sText_PkmnSprangUp sText_PkmnSqueezedByBind sText_PkmnTrappedInVortex sText_PkmnTrappedBySandTomb sText_PkmnWrappedBy sText_PkmnClamped sText_PkmnHurtBy sText_PkmnFreedFrom sText_PkmnCrashed gText_PkmnShroudedInMist sText_PkmnProtectedByMist gText_PkmnGettingPumped sText_PkmnHitWithRecoil sText_PkmnProtectedItself2 sText_PkmnBuffetedBySandstorm sText_PkmnPeltedByHail sText_PkmnsXWoreOff sText_PkmnSeeded sText_PkmnEvadedAttack sText_PkmnSappedByLeechSeed sText_PkmnFastAsleep sText_PkmnWokeUp sText_PkmnUproarKeptAwake sText_PkmnWokeUpInUproar sText_PkmnCausedUproar sText_PkmnMakingUproar sText_PkmnCalmedDown sText_PkmnCantSleepInUproar sText_PkmnStockpiled sText_PkmnCantStockpile sText_PkmnCantSleepInUproar2 sText_UproarKeptPkmnAwake sText_PkmnStayedAwakeUsing sText_PkmnStoringEnergy sText_PkmnUnleashedEnergy sText_PkmnFatigueConfusion sText_PlayerPickedUpMoney sText_PkmnUnaffected sText_PkmnTransformedInto sText_PkmnMadeSubstitute sText_PkmnHasSubstitute sText_SubstituteDamaged sText_PkmnSubstituteFaded sText_PkmnMustRecharge sText_PkmnRageBuilding sText_PkmnMoveWasDisabled sText_PkmnMoveDisabledNoMore sText_PkmnGotEncore sText_PkmnEncoreEnded sText_PkmnTookAim sText_PkmnSketchedMove sText_PkmnTryingToTakeFoe sText_PkmnTookFoe sText_PkmnReducedPP sText_PkmnStoleItem sText_TargetCantEscapeNow sText_PkmnFellIntoNightmare sText_PkmnLockedInNightmare sText_PkmnLaidCurse sText_PkmnAfflictedByCurse sText_SpikesScattered sText_PkmnHurtBySpikes sText_PkmnIdentified sText_PkmnPerishCountFell sText_PkmnBracedItself sText_PkmnEnduredHit sText_MagnitudeStrength sText_PkmnCutHPMaxedAttack sText_PkmnCopiedStatChanges sText_PkmnGotFree sText_PkmnShedLeechSeed sText_PkmnBlewAwaySpikes sText_PkmnFledFromBattle sText_PkmnForesawAttack sText_PkmnTookAttack sText_PkmnChoseXAsDestiny sText_PkmnAttack sText_PkmnCenterAttention sText_PkmnChargingPower sText_NaturePowerTurnedInto sText_PkmnStatusNormal sText_PkmnSubjectedToTorment sText_PkmnTighteningFocus sText_PkmnFellForTaunt sText_PkmnReadyToHelp sText_PkmnSwitchedItems sText_PkmnObtainedX sText_PkmnObtainedX2 sText_PkmnObtainedXYObtainedZ sText_PkmnCopiedFoe sText_PkmnMadeWish sText_PkmnWishCameTrue sText_PkmnPlantedRoots sText_PkmnAbsorbedNutrients sText_PkmnAnchoredItself sText_PkmnWasMadeDrowsy sText_PkmnKnockedOff sText_PkmnSwappedAbilities sText_PkmnSealedOpponentMove sText_PkmnWantsGrudge sText_PkmnLostPPGrudge sText_PkmnShroudedItself sText_PkmnMoveBounced sText_PkmnWaitsForTarget sText_PkmnSnatchedMove sText_ElectricityWeakened sText_FireWeakened sText_XFoundOneY sText_SoothingAroma sText_ItemsCantBeUsedNow sText_ForXCommaYZ sText_PkmnUsedXToGetPumped sText_PkmnLostFocus sText_PkmnWasDraggedOut sText_TheWallShattered sText_ButNoEffect sText_PkmnHasNoMovesLeft sText_PkmnMoveIsDisabled sText_PkmnCantUseMoveTorment sText_PkmnCantUseMoveTaunt sText_PkmnCantUseMoveSealed sText_PkmnMadeItRain sText_PkmnRaisedSpeed sText_PkmnProtectedBy sText_PkmnPreventsUsage sText_PkmnRestoredHPUsing sText_PkmnsXMadeYUseless sText_PkmnChangedTypeWith sText_PkmnPreventsParalysisWith sText_PkmnPreventsRomanceWith sText_PkmnPreventsPoisoningWith sText_PkmnPreventsConfusionWith sText_PkmnRaisedFirePowerWith sText_PkmnAnchorsItselfWith sText_PkmnCutsAttackWith sText_PkmnPreventsStatLossWith sText_PkmnHurtsWith sText_PkmnTraced sText_PkmnsXPreventsBurns sText_PkmnsXBlocksY sText_PkmnsXBlocksY2 sText_PkmnsXRestoredHPALittle2 sText_PkmnsXWhippedUpSandstorm sText_PkmnsXIntensifiedSun sText_PkmnsXPreventsYLoss sText_PkmnsXInfatuatedY sText_PkmnsXMadeYIneffective sText_PkmnsXCuredYProblem sText_ItSuckedLiquidOoze sText_PkmnTransformed sText_PkmnsXTookAttack gText_PkmnsXPreventsSwitching sText_PreventedFromWorking sText_PkmnsXMadeItIneffective sText_PkmnsXPreventsFlinching sText_PkmnsXPreventsYsZ sText_PkmnsXCuredItsYProblem sText_PkmnsXHadNoEffectOnY sText_StatSharply gText_StatRose sText_StatHarshly sText_StatFell sText_AttackersStatRose gText_DefendersStatRose sText_UsingItemTheStatOfPkmnRose sText_AttackersStatFell sText_DefendersStatFell sText_StatsWontIncrease2 sText_StatsWontDecrease2 sText_CriticalHit sText_OneHitKO sText_123Poof sText_AndEllipsis sText_HMMovesCantBeForgotten sText_NotVeryEffective sText_SuperEffective sText_GotAwaySafely sText_PkmnFledUsingIts sText_PkmnFledUsing sText_WildPkmnFled sText_PlayerDefeatedLinkTrainer sText_TwoLinkTrainersDefeated sText_PlayerLostAgainstLinkTrainer sText_PlayerLostToTwo sText_PlayerBattledToDrawLinkTrainer sText_PlayerBattledToDrawVsTwo sText_WildFled sText_TwoWildFled sText_NoRunningFromTrainers sText_CantEscape sText_DontLeaveBirch sText_ButNothingHappened sText_ButItFailed sText_ItHurtConfusion sText_MirrorMoveFailed sText_StartedToRain sText_DownpourStarted sText_RainContinues sText_DownpourContinues sText_RainStopped sText_SandstormBrewed sText_SandstormRages sText_SandstormSubsided sText_SunlightGotBright sText_SunlightStrong sText_SunlightFaded sText_StartedHail sText_HailContinues sText_HailStopped sText_FailedToSpitUp sText_FailedToSwallow sText_WindBecameHeatWave sText_StatChangesGone sText_CoinsScattered sText_TooWeakForSubstitute sText_SharedPain sText_BellChimed sText_FaintInThree sText_NoPPLeft sText_ButNoPPLeft sText_PkmnIgnoresAsleep sText_PkmnIgnoredOrders sText_PkmnBeganToNap sText_PkmnLoafing sText_PkmnWontObey sText_PkmnTurnedAway sText_PkmnPretendNotNotice sText_EnemyAboutToSwitchPkmn sText_PkmnLearnedMove2 sText_PlayerDefeatedLinkTrainerTrainer1 sText_CreptCloser sText_CantGetCloser sText_PkmnWatchingCarefully sText_PkmnCuriousAboutX sText_PkmnEnthralledByX sText_PkmnIgnoredX sText_ThrewPokeblockAtPkmn sText_OutOfSafariBalls sText_OpponentMon1Appeared sText_WildPkmnAppeared sText_LegendaryPkmnAppeared sText_WildPkmnAppearedPause sText_TwoWildPkmnAppeared sText_Trainer1WantsToBattle sText_LinkTrainerWantsToBattle sText_TwoLinkTrainersWantToBattle sText_Trainer1SentOutPkmn sText_Trainer1SentOutTwoPkmn sText_Trainer1SentOutPkmn2 sText_LinkTrainerSentOutPkmn sText_LinkTrainerSentOutTwoPkmn sText_TwoLinkTrainersSentOutPkmn sText_LinkTrainerSentOutPkmn2 sText_LinkTrainerMultiSentOutPkmn sText_GoPkmn sText_GoTwoPkmn sText_GoPkmn2 sText_DoItPkmn sText_GoForItPkmn sText_YourFoesWeakGetEmPkmn sText_LinkPartnerSentOutPkmnGoPkmn sText_PkmnThatsEnough sText_PkmnComeBack sText_PkmnOkComeBack sText_PkmnGoodComeBack sText_Trainer1WithdrewPkmn sText_LinkTrainer1WithdrewPkmn sText_LinkTrainer2WithdrewPkmn sText_WildPkmnPrefix sText_FoePkmnPrefix sText_EmptyString8 sText_FoePkmnPrefix2 sText_AllyPkmnPrefix sText_FoePkmnPrefix3 sText_AllyPkmnPrefix2 sText_FoePkmnPrefix4 sText_AllyPkmnPrefix3 sText_AttackerUsedX sText_ExclamationMark sText_ExclamationMark2 sText_ExclamationMark3 sText_ExclamationMark4 sText_ExclamationMark5 sText_HP2 sText_Attack2 sText_Defense2 sText_Speed sText_SpAtk2 sText_SpDef2 sText_Accuracy sText_Evasiveness gStatNamesTable sText_PokeblockWasTooSpicy sText_PokeblockWasTooDry sText_PokeblockWasTooSweet sText_PokeblockWasTooBitter sText_PokeblockWasTooSour gPokeblockWasTooXStringTable sText_PlayerUsedItem sText_WallyUsedItem sText_Trainer1UsedItem sText_TrainerBlockedBall sText_DontBeAThief sText_ItDodgedBall sText_YouMissedPkmn sText_PkmnBrokeFree sText_ItAppearedCaught sText_AarghAlmostHadIt sText_ShootSoClose sText_GotchaPkmnCaughtPlayer sText_GotchaPkmnCaughtWally sText_GiveNicknameCaptured sText_PkmnSentToPC sText_Someones sText_Lanettes sText_PkmnDataAddedToDex sText_ItIsRaining sText_SandstormIsRaging sText_BoxIsFull sText_EnigmaBerry sText_BerrySuffix sText_PkmnsItemCuredParalysis sText_PkmnsItemCuredPoison sText_PkmnsItemHealedBurn sText_PkmnsItemDefrostedIt sText_PkmnsItemWokeIt sText_PkmnsItemSnappedOut sText_PkmnsItemCuredProblem sText_PkmnsItemNormalizedStatus sText_PkmnsItemRestoredHealth sText_PkmnsItemRestoredPP sText_PkmnsItemRestoredStatus sText_PkmnsItemRestoredHPALittle sText_ItemAllowsOnlyYMove sText_PkmnHungOnWithX gText_EmptyString3 sText_YouThrowABallNowRight sText_PkmnIncapableOfPower sText_GlintAppearsInEye sText_PkmnGettingIntoPosition sText_PkmnBeganGrowlingDeeply sText_PkmnEagerForMore sText_DefeatedOpponentByReferee sText_LostToOpponentByReferee sText_TiedOpponentByReferee sText_QuestionForfeitMatch sText_ForfeitedMatch sText_Trainer1WinText sText_Trainer2WinText sText_TwoInGameTrainersDefeated sText_Trainer2LoseText gBattleStringsTable gMissStringIds gNoEscapeStringIds gMoveWeatherChangeStringIds gSandStormHailContinuesStringIds gSandStormHailDmgStringIds gSandStormHailEndStringIds gRainContinuesStringIds gProtectLikeUsedStringIds gReflectLightScreenSafeguardStringIds gLeechSeedStringIds gRestUsedStringIds gUproarOverTurnStringIds gStockpileUsedStringIds gWokeUpStringIds gSwallowFailStringIds gUproarAwakeStringIds gStatUpStringIds gStatDownStringIds gFirstTurnOfTwoStringIds gWrappedStringIds gMistUsedStringIds gFocusEnergyUsedStringIds gTransformUsedStringIds gSubstituteUsedStringIds gGotPoisonedStringIds gGotParalyzedStringIds gFellAsleepStringIds gGotBurnedStringIds gGotFrozenStringIds gGotDefrostedStringIds gKOFailedStringIds gAttractUsedStringIds gAbsorbDrainStringIds gSportsUsedStringIds gPartyStatusHealStringIds gFutureMoveUsedStringIds gBallEscapeStringIds gWeatherStartsStringIds gInobedientStringIds gSafariGetNearStringIds gSafariPokeblockResultStringIds gTrainerItemCuredStatusStringIds gBerryEffectStringIds gBRNPreventionStringIds gPRLZPreventionStringIds gPSNPreventionStringIds gItemSwapStringIds gFlashFireStringIds gCaughtMonStringIds gTrappingMoves gText_PkmnIsEvolving gText_CongratsPkmnEvolved gText_PkmnStoppedEvolving gText_EllipsisQuestionMark gText_WhatWillPkmnDo gText_WhatWillPkmnDo2 gText_WhatWillWallyDo gText_LinkStandby gText_BattleMenu gText_SafariZoneMenu gText_MoveInterfacePP gText_MoveInterfaceType gText_MoveInterfacePPType gText_MoveInterfaceDynamicColors gText_WhichMoveToForget4 gText_BattleYesNoChoice gText_BattleSwitchWhich gText_BattleSwitchWhich2 gText_BattleSwitchWhich3 gText_BattleSwitchWhich4 gText_BattleSwitchWhich5 sText_HP sText_Attack sText_Defense sText_SpAtk sText_SpDef sStatNamesTable2 gText_SafariBalls gText_SafariBallLeft gText_Sleep gText_Poison gText_Burn gText_Paralysis gText_Ice gText_Confusion gText_Love gText_SpaceAndSpace gText_CommaSpace gText_Space2 gText_LineBreak gText_NewLine gText_Are gText_Are2 gText_BadEgg gText_BattleWallyName gText_Win gText_Loss gText_Draw sText_SpaceIs sText_ApostropheS sATypeMove_Table gText_BattleTourney sText_Round1 sText_Round2 sText_Semifinal sText_Final gRoundsStringTable gText_TheGreatNewHope gText_WillChampionshipDreamComeTrue gText_AFormerChampion gText_ThePreviousChampion gText_TheUnbeatenChampion gText_PlayerMon1Name gText_Vs gText_OpponentMon1Name gText_Mind gText_Skill gText_Body gText_Judgment sText_TwoTrainersSentPkmn sText_Trainer2SentOutPkmn sText_TwoTrainersWantToBattle sText_InGamePartnerSentOutZGoN sText_TwoInGameTrainersDefeated sText_Trainer2LoseText sText_PkmnIncapableOfPower sText_GlintAppearsInEye sText_PkmnGettingIntoPosition sText_PkmnBeganGrowlingDeeply sText_PkmnEagerForMore gBattlePalaceFlavorTextTable sText_RefIfNothingIsDecided sText_RefThatsIt sText_RefJudgeMind sText_RefJudgeSkill sText_RefJudgeBody sText_RefPlayerWon sText_RefOpponentWon sText_RefDraw sText_DefeatedOpponentByReferee sText_LostToOpponentByReferee sText_TiedOpponentByReferee sText_RefCommenceBattle gRefereeStringsTable sText_QuestionForfeitMatch sText_ForfeitedMatch sText_Trainer1WinText sText_Trainer2WinText sText_Trainer1Fled sText_PlayerLostAgainstTrainer1 sText_PlayerBattledToDrawTrainer1 gText_RecordBattleToPass gText_BattleRecordedOnPass sText_LinkTrainerWantsToBattlePause sText_TwoLinkTrainersWantToBattlePause sGrammarMoveUsedTable sText_EmptyStatus sTextOnWindowsInfo_Normal sTextOnWindowsInfo_Arena sBattleTextOnWindowsInfo sRecordedBattleTextSpeeds

/// `struct BattleWindowText`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BattleWindowText {
    pub fillValue: u8,
    pub fontId: u8,
    pub x: u8,
    pub y: u8,
    pub letterSpacing: u8,
    pub lineSpacing: u8,
    pub speed: u8,
    pub fgColor: u8,
    pub bgColor: u8,
    pub shadowColor: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BattleWindowText {}

unsafe impl Sync for BattleWindowText {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<BattleWindowText>() == 12);
    assert!(offset_of!(BattleWindowText, fillValue) == 0);
    assert!(offset_of!(BattleWindowText, fontId) == 1);
    assert!(offset_of!(BattleWindowText, x) == 2);
    assert!(offset_of!(BattleWindowText, y) == 3);
    assert!(offset_of!(BattleWindowText, letterSpacing) == 4);
    assert!(offset_of!(BattleWindowText, lineSpacing) == 5);
    assert!(offset_of!(BattleWindowText, speed) == 6);
    assert!(offset_of!(BattleWindowText, fgColor) == 7);
    assert!(offset_of!(BattleWindowText, bgColor) == 8);
    assert!(offset_of!(BattleWindowText, shadowColor) == 9);
};

pub(crate) static gBattleStringsTable: Table<CArray<crate::global::Link<u8>, 369>> =
    Table((&raw const crate::data::battle_message::gBattleStringsTable).cast());
pub(crate) static gPokeblockWasTooXStringTable: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::battle_message::gPokeblockWasTooXStringTable).cast());
pub(crate) static gStatNamesTable: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::battle_message::gStatNamesTable).cast());
static sATypeMove_Table: Table<CArray<CArray<u8, 17>, 18>> =
    Table((&raw const crate::data::battle_message::sATypeMove_Table).cast());
static sBattleTextOnWindowsInfo: Table<CArray<crate::global::Link<BattleWindowText>, 2>> =
    Table((&raw const crate::data::battle_message::sBattleTextOnWindowsInfo).cast());
static sGrammarMoveUsedTable: Table<CArray<u16, 118>> =
    Table((&raw const crate::data::battle_message::sGrammarMoveUsedTable).cast());
static sRecordedBattleTextSpeeds: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_message::sRecordedBattleTextSpeeds).cast());
static sText_AllyPkmnPrefix: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_message::sText_AllyPkmnPrefix).cast());
static sText_AllyPkmnPrefix2: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_message::sText_AllyPkmnPrefix2).cast());
static sText_AllyPkmnPrefix3: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_message::sText_AllyPkmnPrefix3).cast());
static sText_ApostropheS: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_message::sText_ApostropheS).cast());
static sText_AttackerUsedX: Table<CArray<u8, 11>> =
    Table((&raw const crate::data::battle_message::sText_AttackerUsedX).cast());
static sText_BerrySuffix: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::battle_message::sText_BerrySuffix).cast());
static sText_DoItPkmn: Table<CArray<u8, 11>> =
    Table((&raw const crate::data::battle_message::sText_DoItPkmn).cast());
static sText_EmptyStatus: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::battle_message::sText_EmptyStatus).cast());
static sText_EnigmaBerry: Table<CArray<u8, 13>> =
    Table((&raw const crate::data::battle_message::sText_EnigmaBerry).cast());
static sText_ExclamationMark: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_message::sText_ExclamationMark).cast());
static sText_ExclamationMark2: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_message::sText_ExclamationMark2).cast());
static sText_ExclamationMark3: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_message::sText_ExclamationMark3).cast());
static sText_ExclamationMark4: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_message::sText_ExclamationMark4).cast());
static sText_ExclamationMark5: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_message::sText_ExclamationMark5).cast());
static sText_FoePkmnPrefix: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_message::sText_FoePkmnPrefix).cast());
static sText_FoePkmnPrefix2: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_message::sText_FoePkmnPrefix2).cast());
static sText_FoePkmnPrefix3: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_message::sText_FoePkmnPrefix3).cast());
static sText_FoePkmnPrefix4: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_message::sText_FoePkmnPrefix4).cast());
static sText_GoForItPkmn: Table<CArray<u8, 15>> =
    Table((&raw const crate::data::battle_message::sText_GoForItPkmn).cast());
static sText_GoPkmn: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::battle_message::sText_GoPkmn).cast());
static sText_GoPkmn2: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::battle_message::sText_GoPkmn2).cast());
static sText_GoTwoPkmn: Table<CArray<u8, 15>> =
    Table((&raw const crate::data::battle_message::sText_GoTwoPkmn).cast());
static sText_GotAwaySafely: Table<CArray<u8, 22>> =
    Table((&raw const crate::data::battle_message::sText_GotAwaySafely).cast());
static sText_InGamePartnerSentOutZGoN: Table<CArray<u8, 27>> =
    Table((&raw const crate::data::battle_message::sText_InGamePartnerSentOutZGoN).cast());
static sText_Lanettes: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::battle_message::sText_Lanettes).cast());
static sText_LegendaryPkmnAppeared: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_LegendaryPkmnAppeared).cast());
static sText_LinkPartnerSentOutPkmnGoPkmn: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::battle_message::sText_LinkPartnerSentOutPkmnGoPkmn).cast());
static sText_LinkTrainer1WithdrewPkmn: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainer1WithdrewPkmn).cast());
static sText_LinkTrainer2WithdrewPkmn: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainer2WithdrewPkmn).cast());
static sText_LinkTrainerMultiSentOutPkmn: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainerMultiSentOutPkmn).cast());
static sText_LinkTrainerSentOutPkmn: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainerSentOutPkmn).cast());
static sText_LinkTrainerSentOutPkmn2: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainerSentOutPkmn2).cast());
static sText_LinkTrainerSentOutTwoPkmn: Table<CArray<u8, 23>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainerSentOutTwoPkmn).cast());
static sText_LinkTrainerWantsToBattle: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainerWantsToBattle).cast());
static sText_LinkTrainerWantsToBattlePause: Table<CArray<u8, 23>> =
    Table((&raw const crate::data::battle_message::sText_LinkTrainerWantsToBattlePause).cast());
static sText_PkmnComeBack: Table<CArray<u8, 15>> =
    Table((&raw const crate::data::battle_message::sText_PkmnComeBack).cast());
static sText_PkmnGoodComeBack: Table<CArray<u8, 21>> =
    Table((&raw const crate::data::battle_message::sText_PkmnGoodComeBack).cast());
static sText_PkmnOkComeBack: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_PkmnOkComeBack).cast());
static sText_PkmnThatsEnough: Table<CArray<u8, 30>> =
    Table((&raw const crate::data::battle_message::sText_PkmnThatsEnough).cast());
static sText_PlayerBattledToDrawLinkTrainer: Table<CArray<u8, 37>> =
    Table((&raw const crate::data::battle_message::sText_PlayerBattledToDrawLinkTrainer).cast());
static sText_PlayerBattledToDrawTrainer1: Table<CArray<u8, 40>> =
    Table((&raw const crate::data::battle_message::sText_PlayerBattledToDrawTrainer1).cast());
static sText_PlayerBattledToDrawVsTwo: Table<CArray<u8, 44>> =
    Table((&raw const crate::data::battle_message::sText_PlayerBattledToDrawVsTwo).cast());
static sText_PlayerDefeatedLinkTrainer: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_message::sText_PlayerDefeatedLinkTrainer).cast());
static sText_PlayerDefeatedLinkTrainerTrainer1: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::battle_message::sText_PlayerDefeatedLinkTrainerTrainer1).cast());
static sText_PlayerLostAgainstLinkTrainer: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::battle_message::sText_PlayerLostAgainstLinkTrainer).cast());
static sText_PlayerLostAgainstTrainer1: Table<CArray<u8, 27>> =
    Table((&raw const crate::data::battle_message::sText_PlayerLostAgainstTrainer1).cast());
static sText_PlayerLostToTwo: Table<CArray<u8, 26>> =
    Table((&raw const crate::data::battle_message::sText_PlayerLostToTwo).cast());
static sText_Someones: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::battle_message::sText_Someones).cast());
static sText_SpaceIs: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_message::sText_SpaceIs).cast());
static sText_Trainer1SentOutPkmn: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_Trainer1SentOutPkmn).cast());
static sText_Trainer1SentOutPkmn2: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_Trainer1SentOutPkmn2).cast());
static sText_Trainer1SentOutTwoPkmn: Table<CArray<u8, 26>> =
    Table((&raw const crate::data::battle_message::sText_Trainer1SentOutTwoPkmn).cast());
static sText_Trainer1WantsToBattle: Table<CArray<u8, 29>> =
    Table((&raw const crate::data::battle_message::sText_Trainer1WantsToBattle).cast());
static sText_Trainer1WithdrewPkmn: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_Trainer1WithdrewPkmn).cast());
static sText_Trainer2SentOutPkmn: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_Trainer2SentOutPkmn).cast());
static sText_TwoInGameTrainersDefeated: Table<CArray<u8, 32>> =
    Table((&raw const crate::data::battle_message::sText_TwoInGameTrainersDefeated).cast());
static sText_TwoLinkTrainersDefeated: Table<CArray<u8, 23>> =
    Table((&raw const crate::data::battle_message::sText_TwoLinkTrainersDefeated).cast());
static sText_TwoLinkTrainersSentOutPkmn: Table<CArray<u8, 32>> =
    Table((&raw const crate::data::battle_message::sText_TwoLinkTrainersSentOutPkmn).cast());
static sText_TwoLinkTrainersWantToBattle: Table<CArray<u8, 26>> =
    Table((&raw const crate::data::battle_message::sText_TwoLinkTrainersWantToBattle).cast());
static sText_TwoLinkTrainersWantToBattlePause: Table<CArray<u8, 29>> =
    Table((&raw const crate::data::battle_message::sText_TwoLinkTrainersWantToBattlePause).cast());
static sText_TwoTrainersSentPkmn: Table<CArray<u8, 38>> =
    Table((&raw const crate::data::battle_message::sText_TwoTrainersSentPkmn).cast());
static sText_TwoTrainersWantToBattle: Table<CArray<u8, 33>> =
    Table((&raw const crate::data::battle_message::sText_TwoTrainersWantToBattle).cast());
static sText_TwoWildFled: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_message::sText_TwoWildFled).cast());
static sText_TwoWildPkmnAppeared: Table<CArray<u8, 26>> =
    Table((&raw const crate::data::battle_message::sText_TwoWildPkmnAppeared).cast());
static sText_WildFled: Table<CArray<u8, 13>> =
    Table((&raw const crate::data::battle_message::sText_WildFled).cast());
static sText_WildPkmnAppeared: Table<CArray<u8, 19>> =
    Table((&raw const crate::data::battle_message::sText_WildPkmnAppeared).cast());
static sText_WildPkmnAppearedPause: Table<CArray<u8, 21>> =
    Table((&raw const crate::data::battle_message::sText_WildPkmnAppearedPause).cast());
static sText_WildPkmnPrefix: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::battle_message::sText_WildPkmnPrefix).cast());
static sText_YourFoesWeakGetEmPkmn: Table<CArray<u8, 30>> =
    Table((&raw const crate::data::battle_message::sText_YourFoesWeakGetEmPkmn).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattlerAbilities: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBattleMsgDataPtr: crate::global::Slot<BattleMsgData> = crate::global::Slot::new();

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn BufferStringBattle(stringID: u16) {
    let mut stringPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        gBattleMsgDataPtr.point_to(
            ({
                let gl_i0 = gActiveBattler.get();
                crate::gl!(&raw gBattleBufferA[gl_i0][4])
            }) as *mut BattleMsgData,
        )
    };
    gLastUsedItem.set(crate::gl!((gBattleMsgDataPtr.r()).lastItem));
    gLastUsedAbility.set(crate::gl!((gBattleMsgDataPtr.r()).lastAbility));
    crate::gl!(gBattleScripting.battler = crate::gl!((gBattleMsgDataPtr.r()).scrActive));
    crate::gl!(
        (gBattleStruct.r()).scriptPartyIdx = crate::gl!((gBattleMsgDataPtr.r()).bakScriptPartyIdx)
    );
    crate::gl!((gBattleStruct.r()).hpScale = crate::gl!((gBattleMsgDataPtr.r()).hpScale));
    gPotentialItemEffectBattler.set(crate::gl!((gBattleMsgDataPtr.r()).itemEffectBattler));
    crate::gl!((gBattleStruct.r()).stringMoveType = crate::gl!((gBattleMsgDataPtr.r()).moveType));
    for i in 0..(MAX_BATTLERS_COUNT as i32) {
        crate::gl!(sBattlerAbilities[i] = crate::gl!((gBattleMsgDataPtr.r()).abilities[i]));
    }
    let mut i: i32 = 0;
    while i
        < (if 16 >= (if 14 >= 11 { 14 } else { 11 }) {
            16
        } else {
            if 14 >= 11 { 14 } else { 11 }
        })
    {
        crate::gl!(gBattleTextBuff1[i] = crate::gl!((gBattleMsgDataPtr.r()).textBuffs[0][i]));
        crate::gl!(gBattleTextBuff2[i] = crate::gl!((gBattleMsgDataPtr.r()).textBuffs[1][i]));
        crate::gl!(gBattleTextBuff3[i] = crate::gl!((gBattleMsgDataPtr.r()).textBuffs[2][i]));
        i += 1;
    }
    match stringID {
        STRINGID_INTROMSG => {
            if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER != 0 {
                if gBattleTypeFlags.get() & 0x2000002 != 0 {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_TOWER_LINK_MULTI != 0 {
                        stringPtr = crate::global::Link::first(&sText_TwoTrainersWantToBattle);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                            stringPtr =
                                crate::global::Link::first(&sText_TwoLinkTrainersWantToBattlePause);
                        } else {
                            stringPtr =
                                crate::global::Link::first(&sText_TwoLinkTrainersWantToBattle);
                        }
                    } else {
                        if gTrainerBattleOpponent_A.get() == TRAINER_UNION_ROOM {
                            stringPtr = crate::global::Link::first(&sText_Trainer1WantsToBattle);
                        } else if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                            stringPtr =
                                crate::global::Link::first(&sText_LinkTrainerWantsToBattlePause);
                        } else {
                            stringPtr = crate::global::Link::first(&sText_LinkTrainerWantsToBattle);
                        }
                    }
                } else {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_INGAME_PARTNER != 0 {
                        stringPtr = crate::global::Link::first(&sText_TwoTrainersWantToBattle);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TWO_OPPONENTS != 0 {
                        stringPtr = crate::global::Link::first(&sText_TwoTrainersWantToBattle);
                    } else {
                        stringPtr = crate::global::Link::first(&sText_Trainer1WantsToBattle);
                    }
                }
            } else {
                if gBattleTypeFlags.get() & BATTLE_TYPE_LEGENDARY != 0 {
                    stringPtr = crate::global::Link::first(&sText_LegendaryPkmnAppeared);
                } else if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0 {
                    stringPtr = crate::global::Link::first(&sText_TwoWildPkmnAppeared);
                } else if gBattleTypeFlags.get() & BATTLE_TYPE_WALLY_TUTORIAL != 0 {
                    stringPtr = crate::global::Link::first(&sText_WildPkmnAppearedPause);
                } else {
                    stringPtr = crate::global::Link::first(&sText_WildPkmnAppeared);
                }
            }
        }
        STRINGID_INTROSENDOUT => {
            if GetBattlerSide(gActiveBattler.get()) == B_SIDE_PLAYER {
                if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0 {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_INGAME_PARTNER != 0 {
                        stringPtr = crate::global::Link::first(&sText_InGamePartnerSentOutZGoN);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TWO_OPPONENTS != 0 {
                        stringPtr = crate::global::Link::first(&sText_GoTwoPkmn);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                        stringPtr = crate::global::Link::first(&sText_LinkPartnerSentOutPkmnGoPkmn);
                    } else {
                        stringPtr = crate::global::Link::first(&sText_GoTwoPkmn);
                    }
                } else {
                    stringPtr = crate::global::Link::first(&sText_GoPkmn);
                }
            } else {
                if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0 {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_TWO_OPPONENTS != 0 {
                        stringPtr = crate::global::Link::first(&sText_TwoTrainersSentPkmn);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TOWER_LINK_MULTI != 0 {
                        stringPtr = crate::global::Link::first(&sText_TwoTrainersSentPkmn);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                        stringPtr = crate::global::Link::first(&sText_TwoLinkTrainersSentOutPkmn);
                    } else if gBattleTypeFlags.get() & 0x2000002 != 0 {
                        stringPtr = crate::global::Link::first(&sText_LinkTrainerSentOutTwoPkmn);
                    } else {
                        stringPtr = crate::global::Link::first(&sText_Trainer1SentOutTwoPkmn);
                    }
                } else {
                    if gBattleTypeFlags.get() & 0x2000002 == 0 {
                        stringPtr = crate::global::Link::first(&sText_Trainer1SentOutPkmn);
                    } else if gTrainerBattleOpponent_A.get() == TRAINER_UNION_ROOM {
                        stringPtr = crate::global::Link::first(&sText_Trainer1SentOutPkmn);
                    } else {
                        stringPtr = crate::global::Link::first(&sText_LinkTrainerSentOutPkmn);
                    }
                }
            }
        }
        STRINGID_RETURNMON => {
            if GetBattlerSide(gActiveBattler.get()) == B_SIDE_PLAYER {
                if crate::gl!((gBattleStruct.r()).hpScale) == 0 {
                    stringPtr = crate::global::Link::first(&sText_PkmnThatsEnough);
                } else if crate::gl!((gBattleStruct.r()).hpScale) == 1
                    || gBattleTypeFlags.get() & 1 != 0
                {
                    stringPtr = crate::global::Link::first(&sText_PkmnComeBack);
                } else if crate::gl!((gBattleStruct.r()).hpScale) == 2 {
                    stringPtr = crate::global::Link::first(&sText_PkmnOkComeBack);
                } else {
                    stringPtr = crate::global::Link::first(&sText_PkmnGoodComeBack);
                }
            } else {
                if gTrainerBattleOpponent_A.get() == TRAINER_LINK_OPPONENT
                    || gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED_LINK != 0
                {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                        stringPtr = crate::global::Link::first(&sText_LinkTrainer2WithdrewPkmn);
                    } else {
                        stringPtr = crate::global::Link::first(&sText_LinkTrainer1WithdrewPkmn);
                    }
                } else {
                    stringPtr = crate::global::Link::first(&sText_Trainer1WithdrewPkmn);
                }
            }
        }
        STRINGID_SWITCHINMON => {
            if GetBattlerSide(crate::gl!(gBattleScripting.battler)) == B_SIDE_PLAYER {
                if crate::gl!((gBattleStruct.r()).hpScale) == 0
                    || gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0
                {
                    stringPtr = crate::global::Link::first(&sText_GoPkmn2);
                } else if crate::gl!((gBattleStruct.r()).hpScale) == 1 {
                    stringPtr = crate::global::Link::first(&sText_DoItPkmn);
                } else if crate::gl!((gBattleStruct.r()).hpScale) == 2 {
                    stringPtr = crate::global::Link::first(&sText_GoForItPkmn);
                } else {
                    stringPtr = crate::global::Link::first(&sText_YourFoesWeakGetEmPkmn);
                }
            } else {
                if gBattleTypeFlags.get() & 0x2000002 != 0 {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_TOWER_LINK_MULTI != 0 {
                        if crate::gl!(gBattleScripting.battler) == 1 {
                            stringPtr = crate::global::Link::first(&sText_Trainer1SentOutPkmn2);
                        } else {
                            stringPtr = crate::global::Link::first(&sText_Trainer2SentOutPkmn);
                        }
                    } else {
                        if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                            stringPtr =
                                crate::global::Link::first(&sText_LinkTrainerMultiSentOutPkmn);
                        } else if gTrainerBattleOpponent_A.get() == TRAINER_UNION_ROOM {
                            stringPtr = crate::global::Link::first(&sText_Trainer1SentOutPkmn2);
                        } else {
                            stringPtr = crate::global::Link::first(&sText_LinkTrainerSentOutPkmn2);
                        }
                    }
                } else {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_TWO_OPPONENTS != 0 {
                        if crate::gl!(gBattleScripting.battler) == 1 {
                            stringPtr = crate::global::Link::first(&sText_Trainer1SentOutPkmn2);
                        } else {
                            stringPtr = crate::global::Link::first(&sText_Trainer2SentOutPkmn);
                        }
                    } else {
                        stringPtr = crate::global::Link::first(&sText_Trainer1SentOutPkmn2);
                    }
                }
            }
        }
        STRINGID_USEDMOVE => {
            ChooseMoveUsedParticle(crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0])));
            if crate::gl!((gBattleMsgDataPtr.r()).currentMove) >= MOVES_COUNT {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gBattleTextBuff2[0])),
                    crate::global::Rom::first(
                        &sATypeMove_Table[crate::gl!((gBattleStruct.r()).stringMoveType)],
                    ),
                );
            } else {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gBattleTextBuff2[0])),
                    crate::global::Rom::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                            &crate::data::data_tables::gMoveNames,
                        ))[crate::gl!((gBattleMsgDataPtr.r()).currentMove)],
                    ),
                );
            }
            ChooseTypeOfMoveUsedString(crate::global::Loan::to(crate::gl!(&gBattleTextBuff2[0])));
            stringPtr = crate::global::Link::first(&sText_AttackerUsedX);
        }
        STRINGID_BATTLEEND => {
            if crate::gl!(gBattleTextBuff1[0]) as i32 & B_OUTCOME_LINK_BATTLE_RAN != 0 {
                crate::gl!(gBattleTextBuff1[0] &= 127);
                if GetBattlerSide(gActiveBattler.get()) == B_SIDE_OPPONENT
                    && crate::gl!(gBattleTextBuff1[0]) != B_OUTCOME_DREW
                {
                    crate::gl!(gBattleTextBuff1[0] ^= 3);
                }
                if crate::gl!(gBattleTextBuff1[0]) == B_OUTCOME_LOST
                    || crate::gl!(gBattleTextBuff1[0]) == B_OUTCOME_DREW
                {
                    stringPtr = crate::global::Link::first(&sText_GotAwaySafely);
                } else if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                    stringPtr = crate::global::Link::first(&sText_TwoWildFled);
                } else {
                    stringPtr = crate::global::Link::first(&sText_WildFled);
                }
            } else {
                if GetBattlerSide(gActiveBattler.get()) == B_SIDE_OPPONENT
                    && crate::gl!(gBattleTextBuff1[0]) != B_OUTCOME_DREW
                {
                    crate::gl!(gBattleTextBuff1[0] ^= 3);
                }
                if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                    match crate::gl!(gBattleTextBuff1[0]) {
                        B_OUTCOME_WON => {
                            if gBattleTypeFlags.get() & BATTLE_TYPE_TOWER_LINK_MULTI != 0 {
                                stringPtr =
                                    crate::global::Link::first(&sText_TwoInGameTrainersDefeated);
                            } else {
                                stringPtr =
                                    crate::global::Link::first(&sText_TwoLinkTrainersDefeated);
                            }
                        }
                        B_OUTCOME_LOST => {
                            stringPtr = crate::global::Link::first(&sText_PlayerLostToTwo);
                        }
                        B_OUTCOME_DREW => {
                            stringPtr = crate::global::Link::first(&sText_PlayerBattledToDrawVsTwo);
                        }
                        _ => {}
                    }
                } else if gTrainerBattleOpponent_A.get() == TRAINER_UNION_ROOM {
                    match crate::gl!(gBattleTextBuff1[0]) {
                        B_OUTCOME_WON => {
                            stringPtr = crate::global::Link::first(
                                &sText_PlayerDefeatedLinkTrainerTrainer1,
                            );
                        }
                        B_OUTCOME_LOST => {
                            stringPtr =
                                crate::global::Link::first(&sText_PlayerLostAgainstTrainer1);
                        }
                        B_OUTCOME_DREW => {
                            stringPtr =
                                crate::global::Link::first(&sText_PlayerBattledToDrawTrainer1);
                        }
                        _ => {}
                    }
                } else {
                    match crate::gl!(gBattleTextBuff1[0]) {
                        B_OUTCOME_WON => {
                            stringPtr =
                                crate::global::Link::first(&sText_PlayerDefeatedLinkTrainer);
                        }
                        B_OUTCOME_LOST => {
                            stringPtr =
                                crate::global::Link::first(&sText_PlayerLostAgainstLinkTrainer);
                        }
                        B_OUTCOME_DREW => {
                            stringPtr =
                                crate::global::Link::first(&sText_PlayerBattledToDrawLinkTrainer);
                        }
                        _ => {}
                    }
                }
            }
        }
        _ => {
            if stringID >= BATTLESTRINGS_COUNT {
                crate::gl!(gDisplayedStringBattle[0] = EOS);
                return;
            } else {
                stringPtr = gBattleStringsTable[stringID as i32 - BATTLESTRINGS_TABLE_START];
            }
        }
    }
    BattleStringExpandPlaceholdersToDisplayedString(stringPtr);
}
pub fn BattleStringExpandPlaceholdersToDisplayedString(src: crate::global::Loan<'_, u8>) -> u32 {
    BattleStringExpandPlaceholders(
        src,
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
    )
}
fn TryGetStatusString(mut src: crate::global::Loan<'_, u8>) -> crate::global::Link<u8> {
    let mut status: CArray<u8, 8> = zeroed();
    crate::c::copy(&mut status, &sText_EmptyStatus, if 8 < 8 { 8 } else { 8 });
    let mut statusPtr: crate::global::Loan<'_, u8> = crate::global::Loan::items(&mut status);
    for i in 0..8u32 {
        if *src == EOS {
            break;
        }
        *statusPtr = *src;
        src = src.at(1);
        statusPtr = statusPtr.at(1);
    }
    let chars1: u32 = unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        *(&raw mut status[0] as *mut u32)
    };
    let chars2: u32 = unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        *(&raw mut status[4] as *mut u32)
    };
    for i in 0..7u32 {
        if chars1
            == unsafe {
                /* SAFETY: a pointer the game made itself, as in C. */
                *((*crate::c::view::<CArray<CArray<*mut u8, 2>, 7>, _>(
                    &crate::data::battle_main::gStatusConditionStringsTable,
                ))[i][0] as *mut u32)
            }
            && chars2
                == unsafe {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    *((*crate::c::view::<CArray<CArray<*mut u8, 2>, 7>, _>(
                        &crate::data::battle_main::gStatusConditionStringsTable,
                    ))[i][0]
                        .at(4) as *mut u32)
                }
        {
            return unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    (*crate::c::view::<CArray<CArray<*mut u8, 2>, 7>, _>(
                        &crate::data::battle_main::gStatusConditionStringsTable,
                    ))[i][1],
                )
            };
        }
    }
    crate::global::Link::NULL
}
pub fn BattleStringExpandPlaceholders(
    mut src: crate::global::Loan<'_, u8>,
    dst: crate::global::Loan<'_, u8>,
) -> u32 {
    let mut dstID: u32 = 0;
    let mut toCpy: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut text: CArray<u8, 32> = zeroed();
    let mut multiplayerId: u8 = 0;
    let mut i: i32 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED_LINK != 0 {
        multiplayerId = gRecordedBattleMultiplayerId.get();
    } else {
        multiplayerId = GetMultiplayerId();
    }
    while *src != EOS {
        if *src == PLACEHOLDER_BEGIN {
            src = src.at(1);
            match *src {
                B_TXT_BUFF1 => {
                    if crate::gl!(gBattleTextBuff1[0]) == B_BUFF_PLACEHOLDER_BEGIN {
                        ExpandBattleTextBuffPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0])),
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
                    } else {
                        toCpy = TryGetStatusString(crate::global::Loan::to(crate::gl!(
                            &gBattleTextBuff1[0]
                        )));
                        if toCpy.is_null() {
                            toCpy = crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0]));
                        }
                    }
                }
                B_TXT_BUFF2 => {
                    if crate::gl!(gBattleTextBuff2[0]) == B_BUFF_PLACEHOLDER_BEGIN {
                        ExpandBattleTextBuffPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gBattleTextBuff2[0])),
                            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar2[0]));
                    } else {
                        toCpy = crate::global::Loan::to(crate::gl!(&gBattleTextBuff2[0]));
                    }
                }
                B_TXT_BUFF3 => {
                    if crate::gl!(gBattleTextBuff3[0]) == B_BUFF_PLACEHOLDER_BEGIN {
                        ExpandBattleTextBuffPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gBattleTextBuff3[0])),
                            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar3[0]));
                    } else {
                        toCpy = crate::global::Loan::to(crate::gl!(&gBattleTextBuff3[0]));
                    }
                }
                B_TXT_COPY_VAR_1 => {
                    toCpy = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
                }
                B_TXT_COPY_VAR_2 => {
                    toCpy = crate::global::Loan::to(crate::gl!(&gStringVar2[0]));
                }
                B_TXT_COPY_VAR_3 => {
                    toCpy = crate::global::Loan::to(crate::gl!(&gStringVar3[0]));
                }
                B_TXT_PLAYER_MON1_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i1 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
                                crate::gl!(gBattlerPartyIndexes[gl_i1])
                            }]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_OPPONENT_MON1_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gEnemyParty[{
                                let gl_i2 = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
                                crate::gl!(gBattlerPartyIndexes[gl_i2])
                            }]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_PLAYER_MON2_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i3 = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
                                crate::gl!(gBattlerPartyIndexes[gl_i3])
                            }]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_OPPONENT_MON2_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gEnemyParty[{
                                let gl_i4 = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
                                crate::gl!(gBattlerPartyIndexes[gl_i4])
                            }]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_LINK_PLAYER_MON1_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gPlayerParty[crate::gl!(
                                gBattlerPartyIndexes[crate::gl!(gLinkPlayers[multiplayerId].id)]
                            )]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_LINK_OPPONENT_MON1_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gEnemyParty[crate::gl!(
                                gBattlerPartyIndexes
                                    [crate::gl!(gLinkPlayers[multiplayerId].id) as i32 ^ 1]
                            )]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_LINK_PLAYER_MON2_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gPlayerParty[crate::gl!(
                                gBattlerPartyIndexes
                                    [crate::gl!(gLinkPlayers[multiplayerId].id) as i32 ^ 2]
                            )]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_LINK_OPPONENT_MON2_NAME => {
                    GetMonData3(
                        crate::gl!(
                            &gEnemyParty[crate::gl!(
                                gBattlerPartyIndexes
                                    [crate::gl!(gLinkPlayers[multiplayerId].id) as i32 ^ 3]
                            )]
                        ),
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut text),
                    );
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_ATK_NAME_WITH_PREFIX_MON1 => {
                    if GetBattlerSide(gBattlerAttacker.get()) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i5 = GetBattlerAtPosition(
                                        GetBattlerPosition(gBattlerAttacker.get()) & 1,
                                    );
                                    crate::gl!(gBattlerPartyIndexes[gl_i5])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i6 = GetBattlerAtPosition(
                                        GetBattlerPosition(gBattlerAttacker.get()) & 1,
                                    );
                                    crate::gl!(gBattlerPartyIndexes[gl_i6])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_ATK_PARTNER_NAME => {
                    if GetBattlerSide(gBattlerAttacker.get()) == B_SIDE_PLAYER {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i7 = GetBattlerAtPosition(
                                        GetBattlerPosition(gBattlerAttacker.get()) & 1,
                                    ) as i32
                                        + 2;
                                    crate::gl!(gBattlerPartyIndexes[gl_i7])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i8 = GetBattlerAtPosition(
                                        GetBattlerPosition(gBattlerAttacker.get()) & 1,
                                    ) as i32
                                        + 2;
                                    crate::gl!(gBattlerPartyIndexes[gl_i8])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_ATK_NAME_WITH_PREFIX => {
                    if GetBattlerSide(gBattlerAttacker.get()) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i9 = gBattlerAttacker.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i9])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i10 = gBattlerAttacker.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i10])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_DEF_NAME_WITH_PREFIX => {
                    if GetBattlerSide(gBattlerTarget.get()) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i11 = gBattlerTarget.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i11])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i12 = gBattlerTarget.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i12])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_EFF_NAME_WITH_PREFIX => {
                    if GetBattlerSide(gEffectBattler.get()) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i13 = gEffectBattler.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i13])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i14 = gEffectBattler.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i14])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_ACTIVE_NAME_WITH_PREFIX => {
                    if GetBattlerSide(gActiveBattler.get()) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i15 = gActiveBattler.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i15])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i16 = gActiveBattler.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i16])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_SCR_ACTIVE_NAME_WITH_PREFIX => {
                    if GetBattlerSide(crate::gl!(gBattleScripting.battler)) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i17 = crate::gl!(gBattleScripting.battler);
                                    crate::gl!(gBattlerPartyIndexes[gl_i17])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i18 = crate::gl!(gBattleScripting.battler);
                                    crate::gl!(gBattlerPartyIndexes[gl_i18])
                                }]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_CURRENT_MOVE => {
                    if crate::gl!((gBattleMsgDataPtr.r()).currentMove) >= MOVES_COUNT {
                        toCpy = crate::global::Link::first(
                            &sATypeMove_Table[crate::gl!((gBattleStruct.r()).stringMoveType)],
                        );
                    } else {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                &crate::data::data_tables::gMoveNames,
                            ))[crate::gl!((gBattleMsgDataPtr.r()).currentMove)],
                        );
                    }
                }
                B_TXT_LAST_MOVE => {
                    if crate::gl!((gBattleMsgDataPtr.r()).originallyUsedMove) >= MOVES_COUNT {
                        toCpy = crate::global::Link::first(
                            &sATypeMove_Table[crate::gl!((gBattleStruct.r()).stringMoveType)],
                        );
                    } else {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                &crate::data::data_tables::gMoveNames,
                            ))[crate::gl!((gBattleMsgDataPtr.r()).originallyUsedMove)],
                        );
                    }
                }
                B_TXT_LAST_ITEM => {
                    if gBattleTypeFlags.get() & 0x2000002 != 0 {
                        if gLastUsedItem.get() == ITEM_ENIGMA_BERRY {
                            if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI == 0 {
                                if crate::gl!(gBattleScripting.multiplayerId) != 0
                                    && gPotentialItemEffectBattler.get() as i32 & BIT_SIDE as i32
                                        != 0
                                    || crate::gl!(gBattleScripting.multiplayerId) == 0
                                        && gPotentialItemEffectBattler.get() as i32
                                            & BIT_SIDE as i32
                                            == 0
                                {
                                    StringCopy(
                                        crate::global::Loan::items(&mut text),
                                        crate::global::View::of_cell(crate::gl!(
                                            &gEnigmaBerries[gPotentialItemEffectBattler.get()].name
                                                [0]
                                        )),
                                    );
                                    StringAppend(
                                        crate::global::Loan::items(&mut text),
                                        crate::global::Rom::first(&sText_BerrySuffix),
                                    );
                                    toCpy = crate::global::Loan::items(&mut text);
                                } else {
                                    toCpy = crate::global::Link::first(&sText_EnigmaBerry);
                                }
                            } else {
                                if ({
                                    let gl_i19 = crate::gl!(gBattleScripting.multiplayerId);
                                    crate::gl!(gLinkPlayers[gl_i19].id)
                                }) == gPotentialItemEffectBattler.get() as u16
                                {
                                    StringCopy(
                                        crate::global::Loan::items(&mut text),
                                        crate::global::View::of_cell(crate::gl!(
                                            &gEnigmaBerries[gPotentialItemEffectBattler.get()].name
                                                [0]
                                        )),
                                    );
                                    StringAppend(
                                        crate::global::Loan::items(&mut text),
                                        crate::global::Rom::first(&sText_BerrySuffix),
                                    );
                                    toCpy = crate::global::Loan::items(&mut text);
                                } else {
                                    toCpy = crate::global::Link::first(&sText_EnigmaBerry);
                                }
                            }
                        } else {
                            CopyItemName(
                                gLastUsedItem.get(),
                                crate::global::Loan::items(&mut text),
                            );
                            toCpy = crate::global::Loan::items(&mut text);
                        }
                    } else {
                        CopyItemName(gLastUsedItem.get(), crate::global::Loan::items(&mut text));
                        toCpy = crate::global::Loan::items(&mut text);
                    }
                }
                B_TXT_LAST_ABILITY => {
                    toCpy = crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::battle_main::gAbilityNames,
                        ))[gLastUsedAbility.get()],
                    );
                }
                B_TXT_ATK_ABILITY => {
                    toCpy = crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::battle_main::gAbilityNames,
                        ))[{
                            let gl_i0 = gBattlerAttacker.get();
                            crate::gl!(sBattlerAbilities[gl_i0])
                        }],
                    );
                }
                B_TXT_DEF_ABILITY => {
                    toCpy = crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::battle_main::gAbilityNames,
                        ))[{
                            let gl_i1 = gBattlerTarget.get();
                            crate::gl!(sBattlerAbilities[gl_i1])
                        }],
                    );
                }
                B_TXT_SCR_ACTIVE_ABILITY => {
                    toCpy = crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::battle_main::gAbilityNames,
                        ))[crate::gl!(sBattlerAbilities[crate::gl!(gBattleScripting.battler)])],
                    );
                }
                B_TXT_EFF_ABILITY => {
                    toCpy = crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::battle_main::gAbilityNames,
                        ))[{
                            let gl_i2 = gEffectBattler.get();
                            crate::gl!(sBattlerAbilities[gl_i2])
                        }],
                    );
                }
                B_TXT_TRAINER1_CLASS => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_SECRET_BASE != 0 {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetSecretBaseTrainerClass()],
                        );
                    } else if gTrainerBattleOpponent_A.get() == TRAINER_UNION_ROOM {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetUnionRoomTrainerClass()],
                        );
                    } else if gTrainerBattleOpponent_A.get() == TRAINER_FRONTIER_BRAIN {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetFrontierBrainTrainerClass()],
                        );
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetFrontierOpponentClass(gTrainerBattleOpponent_A.get())],
                        );
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetTrainerHillOpponentClass(gTrainerBattleOpponent_A.get())],
                        );
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_EREADER_TRAINER != 0 {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetEreaderTrainerClassId()],
                        );
                    } else {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[(*crate::c::view::<CArray<Trainer, 0>, _>(
                                &crate::data::data_tables::gTrainers,
                            ))[gTrainerBattleOpponent_A.get()]
                            .trainerClass],
                        );
                    }
                }
                B_TXT_TRAINER1_NAME => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_SECRET_BASE != 0 {
                        i = 0;
                        while i < 7 {
                            text[i] = crate::gl!(
                                (crate::gl!((gBattleResources.r()).secretBase).r()).trainerName[i]
                            );
                            i += 1;
                        }
                        text[i] = EOS;
                        ConvertInternationalString(
                            crate::global::Loan::items(&mut text),
                            crate::gl!(
                                (crate::gl!((gBattleResources.r()).secretBase).r()).language
                            ),
                        );
                        toCpy = crate::global::Loan::items(&mut text);
                    } else if gTrainerBattleOpponent_A.get() == TRAINER_UNION_ROOM {
                        toCpy = crate::global::Loan::to(crate::gl!(
                            &gLinkPlayers[multiplayerId as i32 ^ BIT_SIDE as i32].name[0]
                        ));
                    } else if gTrainerBattleOpponent_A.get() == TRAINER_FRONTIER_BRAIN {
                        CopyFrontierBrainTrainerName(crate::global::Loan::items(&mut text));
                        toCpy = crate::global::Loan::items(&mut text);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        GetFrontierTrainerName(
                            crate::global::Loan::items(&mut text),
                            gTrainerBattleOpponent_A.get(),
                        );
                        toCpy = crate::global::Loan::items(&mut text);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        GetTrainerHillTrainerName(
                            crate::global::Loan::items(&mut text),
                            gTrainerBattleOpponent_A.get(),
                        );
                        toCpy = crate::global::Loan::items(&mut text);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_EREADER_TRAINER != 0 {
                        GetEreaderTrainerName(crate::global::Loan::items(&mut text));
                        toCpy = crate::global::Loan::items(&mut text);
                    } else {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<Trainer, 0>, _>(
                                &crate::data::data_tables::gTrainers,
                            ))[gTrainerBattleOpponent_A.get()]
                            .trainerName,
                        );
                    }
                }
                B_TXT_LINK_PLAYER_NAME => {
                    toCpy =
                        crate::global::Loan::to(crate::gl!(&gLinkPlayers[multiplayerId].name[0]));
                }
                B_TXT_LINK_PARTNER_NAME => {
                    toCpy = crate::global::Loan::to(crate::gl!(
                        &gLinkPlayers[GetBattlerMultiplayerId(
                            crate::gl!(gLinkPlayers[multiplayerId].id) ^ 2
                        )]
                        .name[0]
                    ));
                }
                B_TXT_LINK_OPPONENT1_NAME => {
                    toCpy = crate::global::Loan::to(crate::gl!(
                        &gLinkPlayers[GetBattlerMultiplayerId(
                            crate::gl!(gLinkPlayers[multiplayerId].id) ^ 1
                        )]
                        .name[0]
                    ));
                }
                B_TXT_LINK_OPPONENT2_NAME => {
                    toCpy = crate::global::Loan::to(crate::gl!(
                        &gLinkPlayers[GetBattlerMultiplayerId(
                            crate::gl!(gLinkPlayers[multiplayerId].id) ^ 1 ^ 2,
                        )]
                        .name[0]
                    ));
                }
                B_TXT_LINK_SCR_TRAINER_NAME => {
                    toCpy = crate::global::Loan::to(crate::gl!(
                        &gLinkPlayers
                            [GetBattlerMultiplayerId(crate::gl!(gBattleScripting.battler) as u16)]
                        .name[0]
                    ));
                }
                B_TXT_PLAYER_NAME => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
                        toCpy = crate::global::Loan::to(crate::gl!(&gLinkPlayers[0].name[0]));
                    } else {
                        toCpy = crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save2()).playerName[0]
                        ));
                    }
                }
                B_TXT_TRAINER1_LOSE_TEXT => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        CopyFrontierTrainerText(
                            FRONTIER_PLAYER_WON_TEXT,
                            gTrainerBattleOpponent_A.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        CopyTrainerHillTrainerText(
                            TRAINER_HILL_TEXT_PLAYER_WON,
                            gTrainerBattleOpponent_A.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    } else {
                        toCpy = GetTrainerALoseText();
                    }
                }
                B_TXT_TRAINER1_WIN_TEXT => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        CopyFrontierTrainerText(
                            FRONTIER_PLAYER_LOST_TEXT,
                            gTrainerBattleOpponent_A.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        CopyTrainerHillTrainerText(
                            TRAINER_HILL_TEXT_PLAYER_LOST,
                            gTrainerBattleOpponent_A.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    }
                }
                B_TXT_26 => {
                    if GetBattlerSide(crate::gl!(gBattleScripting.battler)) != 0 {
                        if gBattleTypeFlags.get() & 8 != 0 {
                            toCpy = crate::global::Link::first(&sText_FoePkmnPrefix);
                        } else {
                            toCpy = crate::global::Link::first(&sText_WildPkmnPrefix);
                        }
                        while *toCpy != 0xFF {
                            *dst.at(dstID) = *toCpy;
                            dstID += 1;
                            toCpy = toCpy.at(1);
                        }
                        GetMonData3(
                            crate::gl!(
                                &gEnemyParty[crate::gl!((gBattleStruct.r()).scriptPartyIdx)]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    } else {
                        GetMonData3(
                            crate::gl!(
                                &gPlayerParty[crate::gl!((gBattleStruct.r()).scriptPartyIdx)]
                            ),
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut text),
                        );
                    }
                    StringGet_Nickname(crate::global::Loan::items(&mut text));
                    toCpy = crate::global::Loan::items(&mut text);
                }
                B_TXT_PC_CREATOR_NAME => {
                    if FlagGet(FLAG_SYS_PC_LANETTE) != 0 {
                        toCpy = crate::global::Link::first(&sText_Lanettes);
                    } else {
                        toCpy = crate::global::Link::first(&sText_Someones);
                    }
                }
                B_TXT_ATK_PREFIX2 => {
                    if GetBattlerSide(gBattlerAttacker.get()) == B_SIDE_PLAYER {
                        toCpy = crate::global::Link::first(&sText_AllyPkmnPrefix2);
                    } else {
                        toCpy = crate::global::Link::first(&sText_FoePkmnPrefix3);
                    }
                }
                B_TXT_DEF_PREFIX2 => {
                    if GetBattlerSide(gBattlerTarget.get()) == B_SIDE_PLAYER {
                        toCpy = crate::global::Link::first(&sText_AllyPkmnPrefix2);
                    } else {
                        toCpy = crate::global::Link::first(&sText_FoePkmnPrefix3);
                    }
                }
                B_TXT_ATK_PREFIX1 => {
                    if GetBattlerSide(gBattlerAttacker.get()) == B_SIDE_PLAYER {
                        toCpy = crate::global::Link::first(&sText_AllyPkmnPrefix);
                    } else {
                        toCpy = crate::global::Link::first(&sText_FoePkmnPrefix2);
                    }
                }
                B_TXT_DEF_PREFIX1 => {
                    if GetBattlerSide(gBattlerTarget.get()) == B_SIDE_PLAYER {
                        toCpy = crate::global::Link::first(&sText_AllyPkmnPrefix);
                    } else {
                        toCpy = crate::global::Link::first(&sText_FoePkmnPrefix2);
                    }
                }
                B_TXT_ATK_PREFIX3 => {
                    if GetBattlerSide(gBattlerAttacker.get()) == B_SIDE_PLAYER {
                        toCpy = crate::global::Link::first(&sText_AllyPkmnPrefix3);
                    } else {
                        toCpy = crate::global::Link::first(&sText_FoePkmnPrefix4);
                    }
                }
                B_TXT_DEF_PREFIX3 => {
                    if GetBattlerSide(gBattlerTarget.get()) == B_SIDE_PLAYER {
                        toCpy = crate::global::Link::first(&sText_AllyPkmnPrefix3);
                    } else {
                        toCpy = crate::global::Link::first(&sText_FoePkmnPrefix4);
                    }
                }
                B_TXT_TRAINER2_CLASS => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetFrontierOpponentClass(gTrainerBattleOpponent_B.get())],
                        );
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[GetTrainerHillOpponentClass(gTrainerBattleOpponent_B.get())],
                        );
                    } else {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                                &crate::data::data_tables::gTrainerClassNames,
                            ))[(*crate::c::view::<CArray<Trainer, 0>, _>(
                                &crate::data::data_tables::gTrainers,
                            ))[gTrainerBattleOpponent_B.get()]
                            .trainerClass],
                        );
                    }
                }
                B_TXT_TRAINER2_NAME => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        GetFrontierTrainerName(
                            crate::global::Loan::items(&mut text),
                            gTrainerBattleOpponent_B.get(),
                        );
                        toCpy = crate::global::Loan::items(&mut text);
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        GetTrainerHillTrainerName(
                            crate::global::Loan::items(&mut text),
                            gTrainerBattleOpponent_B.get(),
                        );
                        toCpy = crate::global::Loan::items(&mut text);
                    } else {
                        toCpy = crate::global::Link::first(
                            &(*crate::c::view::<CArray<Trainer, 0>, _>(
                                &crate::data::data_tables::gTrainers,
                            ))[gTrainerBattleOpponent_B.get()]
                            .trainerName,
                        );
                    }
                }
                B_TXT_TRAINER2_LOSE_TEXT => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        CopyFrontierTrainerText(
                            FRONTIER_PLAYER_WON_TEXT,
                            gTrainerBattleOpponent_B.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        CopyTrainerHillTrainerText(
                            TRAINER_HILL_TEXT_PLAYER_WON,
                            gTrainerBattleOpponent_B.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    } else {
                        toCpy = GetTrainerBLoseText();
                    }
                }
                B_TXT_TRAINER2_WIN_TEXT => {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
                        CopyFrontierTrainerText(
                            FRONTIER_PLAYER_LOST_TEXT,
                            gTrainerBattleOpponent_B.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    } else if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER_HILL != 0 {
                        CopyTrainerHillTrainerText(
                            TRAINER_HILL_TEXT_PLAYER_LOST,
                            gTrainerBattleOpponent_B.get(),
                        );
                        toCpy = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
                    }
                }
                B_TXT_PARTNER_CLASS => {
                    toCpy = crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::data_tables::gTrainerClassNames,
                        ))[GetFrontierOpponentClass(gPartnerTrainerId.get())],
                    );
                }
                B_TXT_PARTNER_NAME => {
                    GetFrontierTrainerName(
                        crate::global::Loan::items(&mut text),
                        gPartnerTrainerId.get(),
                    );
                    toCpy = crate::global::Loan::items(&mut text);
                }
                _ => {}
            }
            while *toCpy != EOS {
                *dst.at(dstID) = *toCpy;
                dstID += 1;
                toCpy = toCpy.at(1);
            }
            if *src == B_TXT_TRAINER1_LOSE_TEXT
                || *src == B_TXT_TRAINER2_LOSE_TEXT
                || *src == B_TXT_TRAINER1_WIN_TEXT
                || *src == B_TXT_TRAINER2_WIN_TEXT
            {
                *dst.at(dstID) = EXT_CTRL_CODE_BEGIN;
                dstID += 1;
                *dst.at(dstID) = EXT_CTRL_CODE_PAUSE_UNTIL_PRESS;
                dstID += 1;
            }
        } else {
            *dst.at(dstID) = *src;
            dstID += 1;
        }
        src = src.at(1);
    }
    *dst.at(dstID) = *src;
    dstID += 1;
    dstID
}
fn ExpandBattleTextBuffPlaceholders(
    src: crate::global::Loan<'_, u8>,
    mut dst: crate::global::Loan<'_, u8>,
) {
    let mut srcID: u32 = 1;
    let mut value: u32 = 0;
    let mut nickname: CArray<u8, 11> = zeroed();
    let mut hword: u16 = 0;
    *dst = EOS;
    while *src.at(srcID) != B_BUFF_EOS {
        match *src.at(srcID) {
            B_BUFF_STRING => {
                hword = *src.at(srcID + 1) as u16 | (*src.at(srcID + 1).at(1) as u16) << 8;
                StringAppend(
                    dst,
                    gBattleStringsTable[hword as i32 - BATTLESTRINGS_TABLE_START].rom(),
                );
                srcID += 3;
            }
            B_BUFF_NUMBER => {
                match *src.at(srcID + 1) {
                    1 => {
                        value = *src.at(srcID + 3) as u32;
                    }
                    2 => {
                        value = *src.at(srcID + 3) as u32 | (*src.at(srcID + 3).at(1) as u32) << 8;
                    }
                    4 => {
                        value = *src.at(srcID + 3) as u32
                            | (*src.at(srcID + 3).at(1) as u32) << 8
                            | (*src.at(srcID + 3).at(2) as u32) << 16
                            | (*src.at(srcID + 3).at(3) as u32) << 24;
                    }
                    _ => {}
                }
                ConvertIntToDecimalStringN(
                    dst,
                    value as i32,
                    STR_CONV_MODE_LEFT_ALIGN,
                    *src.at(srcID + 2),
                );
                srcID += *src.at(srcID + 1) as u32 + 3;
            }
            B_BUFF_MOVE => {
                StringAppend(
                    dst,
                    crate::global::Rom::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                            &crate::data::data_tables::gMoveNames,
                        ))
                            [*src.at(srcID + 1) as i32 | (*src.at(srcID + 1).at(1) as i32) << 8],
                    ),
                );
                srcID += 3;
            }
            B_BUFF_TYPE => {
                StringAppend(
                    dst,
                    crate::global::Rom::first(
                        &(*crate::c::view::<CArray<CArray<u8, 7>, 18>, _>(
                            &crate::data::battle_main::gTypeNames,
                        ))[*src.at(srcID + 1)],
                    ),
                );
                srcID += 2;
            }
            B_BUFF_MON_NICK_WITH_PREFIX => {
                if GetBattlerSide(*src.at(srcID + 1)) == B_SIDE_PLAYER {
                    GetMonData3(
                        {
                            let gl_i20 = *src.at(srcID + 2);
                            crate::gl!(&gPlayerParty[gl_i20])
                        },
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut nickname),
                    );
                } else {
                    if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER != 0 {
                        StringAppend(dst, crate::global::Rom::first(&sText_FoePkmnPrefix));
                    } else {
                        StringAppend(dst, crate::global::Rom::first(&sText_WildPkmnPrefix));
                    }
                    GetMonData3(
                        {
                            let gl_i21 = *src.at(srcID + 2);
                            crate::gl!(&gEnemyParty[gl_i21])
                        },
                        MON_DATA_NICKNAME,
                        crate::global::Loan::items(&mut nickname),
                    );
                }
                StringGet_Nickname(crate::global::Loan::items(&mut nickname));
                StringAppend(dst, crate::global::Loan::items(&mut nickname).rom());
                srcID += 3;
            }
            B_BUFF_STAT => {
                StringAppend(dst, gStatNamesTable[*src.at(srcID + 1)].rom());
                srcID += 2;
            }
            B_BUFF_SPECIES => {
                GetSpeciesName(
                    dst,
                    *src.at(srcID + 1) as u16 | (*src.at(srcID + 1).at(1) as u16) << 8,
                );
                srcID += 3;
            }
            B_BUFF_MON_NICK => {
                if GetBattlerSide(*src.at(srcID + 1)) == B_SIDE_PLAYER {
                    GetMonData3(
                        {
                            let gl_i22 = *src.at(srcID + 2);
                            crate::gl!(&gPlayerParty[gl_i22])
                        },
                        MON_DATA_NICKNAME,
                        dst,
                    );
                } else {
                    GetMonData3(
                        {
                            let gl_i23 = *src.at(srcID + 2);
                            crate::gl!(&gEnemyParty[gl_i23])
                        },
                        MON_DATA_NICKNAME,
                        dst,
                    );
                }
                StringGet_Nickname(dst);
                srcID += 3;
            }
            B_BUFF_NEGATIVE_FLAVOR => {
                StringAppend(dst, gPokeblockWasTooXStringTable[*src.at(srcID + 1)].rom());
                srcID += 2;
            }
            B_BUFF_ABILITY => {
                StringAppend(
                    dst,
                    crate::global::Rom::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                            &crate::data::battle_main::gAbilityNames,
                        ))[*src.at(srcID + 1)],
                    ),
                );
                srcID += 2;
            }
            B_BUFF_ITEM => {
                hword = *src.at(srcID + 1) as u16 | (*src.at(srcID + 1).at(1) as u16) << 8;
                if gBattleTypeFlags.get() & 0x2000002 != 0 {
                    if hword == ITEM_ENIGMA_BERRY {
                        if ({
                            let gl_i24 = crate::gl!(gBattleScripting.multiplayerId);
                            crate::gl!(gLinkPlayers[gl_i24].id)
                        }) == gPotentialItemEffectBattler.get() as u16
                        {
                            StringCopy(
                                dst,
                                crate::global::View::of_cell(crate::gl!(
                                    &gEnigmaBerries[gPotentialItemEffectBattler.get()].name[0]
                                )),
                            );
                            StringAppend(dst, crate::global::Rom::first(&sText_BerrySuffix));
                        } else {
                            StringAppend(dst, crate::global::Rom::first(&sText_EnigmaBerry));
                        }
                    } else {
                        CopyItemName(hword, dst);
                    }
                } else {
                    CopyItemName(hword, dst);
                }
                srcID += 3;
            }
            _ => {}
        }
    }
}
fn ChooseMoveUsedParticle(textBuff: crate::global::Loan<'_, u8>) {
    let mut counter: i32 = 0;
    let mut i: u32 = 0;
    while counter != MAX_MON_MOVES {
        if sGrammarMoveUsedTable[i] == 0 {
            counter += 1;
        }
        if sGrammarMoveUsedTable[{
            let t1 = i;
            i += 1;
            t1
        }] == crate::gl!((gBattleMsgDataPtr.r()).currentMove)
        {
            break;
        }
    }
    if counter >= 0 {
        if counter <= 2 {
            StringCopy(textBuff, crate::global::Rom::first(&sText_SpaceIs));
        } else if counter <= MAX_MON_MOVES {
            StringCopy(textBuff, crate::global::Rom::first(&sText_ApostropheS));
        }
    }
}
fn ChooseTypeOfMoveUsedString(mut dst: crate::global::Loan<'_, u8>) {
    let mut counter: i32 = 0;
    let mut i: i32 = 0;
    while *dst != EOS {
        dst = dst.at(1);
    }
    while counter != MAX_MON_MOVES {
        if sGrammarMoveUsedTable[i] == MOVE_NONE {
            counter += 1;
        }
        if sGrammarMoveUsedTable[{
            let t1 = i;
            i += 1;
            t1
        }] == crate::gl!((gBattleMsgDataPtr.r()).currentMove)
        {
            break;
        }
    }
    match counter {
        0 => {
            StringCopy(dst, crate::global::Rom::first(&sText_ExclamationMark));
        }
        1 => {
            StringCopy(dst, crate::global::Rom::first(&sText_ExclamationMark2));
        }
        2 => {
            StringCopy(dst, crate::global::Rom::first(&sText_ExclamationMark3));
        }
        3 => {
            StringCopy(dst, crate::global::Rom::first(&sText_ExclamationMark4));
        }
        4 => {
            StringCopy(dst, crate::global::Rom::first(&sText_ExclamationMark5));
        }
        _ => {}
    }
}
pub fn BattlePutTextOnWindow(text: crate::global::Link<u8>, mut windowId: u8) {
    let textInfo: crate::global::Loan<'_, BattleWindowText> =
        sBattleTextOnWindowsInfo[crate::gl!(gBattleScripting.windowsType)];
    let mut copyToVram: u32 = 0;
    let mut printerTemplate: TextPrinterTemplate = zeroed();
    let mut speed: u8 = 0;
    if windowId as i32 & B_WIN_COPYTOVRAM != 0 {
        windowId &= 127;
        copyToVram = FALSE as u32;
    } else {
        FillWindowPixelBuffer(windowId, (*textInfo.at(windowId)).fillValue);
        copyToVram = TRUE as u32;
    }
    printerTemplate.currentChar = text.rom();
    printerTemplate.windowId = windowId;
    printerTemplate.fontId = (*textInfo.at(windowId)).fontId;
    printerTemplate.x = (*textInfo.at(windowId)).x;
    printerTemplate.y = (*textInfo.at(windowId)).y;
    printerTemplate.currentX = printerTemplate.x;
    printerTemplate.currentY = printerTemplate.y;
    printerTemplate.letterSpacing = (*textInfo.at(windowId)).letterSpacing;
    printerTemplate.lineSpacing = (*textInfo.at(windowId)).lineSpacing;
    printerTemplate.set_unk(0);
    printerTemplate.set_fgColor((*textInfo.at(windowId)).fgColor);
    printerTemplate.set_bgColor((*textInfo.at(windowId)).bgColor);
    printerTemplate.set_shadowColor((*textInfo.at(windowId)).shadowColor);
    if printerTemplate.x == 0xFF {
        let width: u32 = GetBattleWindowTemplatePixelWidth(
            crate::gl!(gBattleScripting.windowsType) as u32,
            windowId as u32,
        );
        let alignX: i32 = GetStringCenterAlignXOffsetWithLetterSpacing(
            printerTemplate.fontId as i32,
            printerTemplate.currentChar,
            width as i32,
            printerTemplate.letterSpacing as i32,
        );
        printerTemplate.x = {
            printerTemplate.currentX = alignX as u8;
            printerTemplate.currentX
        };
    }
    if windowId == ARENA_WIN_JUDGMENT_TEXT {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_useAlternateDownArrow(FALSE);
    } else {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_useAlternateDownArrow(TRUE);
    }
    if gBattleTypeFlags.get() & 0x1000002 != 0 {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_autoScroll(TRUE);
    } else {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_autoScroll(FALSE);
    }
    if windowId == B_WIN_MSG || windowId == ARENA_WIN_JUDGMENT_TEXT {
        if gBattleTypeFlags.get() & 0x2000002 != 0 {
            speed = 1;
        } else if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            speed = sRecordedBattleTextSpeeds[GetTextSpeedInRecordedBattle()];
        } else {
            speed = GetPlayerTextSpeedDelay();
        }
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_canABSpeedUpPrint(1);
    } else {
        speed = (*textInfo.at(windowId)).speed;
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_canABSpeedUpPrint(0);
    }
    AddTextPrinter(&printerTemplate, speed, None);
    if copyToVram != 0 {
        PutWindowTilemap(windowId);
        CopyWindowToVram(windowId, COPYWIN_FULL);
    }
}
pub fn SetPPNumbersPaletteInMoveSelection() {
    let chooseMoveStruct: &crate::global::Global<ChooseMoveStruct> = crate::global::cell(
        ({
            let gl_i25 = gActiveBattler.get();
            crate::gl!(&raw gBattleBufferA[gl_i25][4])
        }) as *mut ChooseMoveStruct,
    );
    let palPtr: crate::global::Loan<'_, u16> =
        { crate::global::Link::<u16>::table(&crate::data::graphics::gPPTextPalette) };
    let var: u8 = GetCurrentPPToMaxPPState(
        crate::gl!(
            chooseMoveStruct.currentPP[{
                let gl_i26 = gActiveBattler.get();
                crate::gl!(gMoveSelectionCursor[gl_i26])
            }]
        ),
        crate::gl!(
            chooseMoveStruct.maxPP[{
                let gl_i27 = gActiveBattler.get();
                crate::gl!(gMoveSelectionCursor[gl_i27])
            }]
        ),
    );
    crate::gl!(gPlttBufferUnfaded[92] = *palPtr.at(var as i32 * 2));
    crate::gl!(gPlttBufferUnfaded[91] = *palPtr.at(var as i32 * 2 + 1));
    CpuSet(
        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[92])).cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[92])).cast(),
        1,
    );
    CpuSet(
        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[91])).cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[91])).cast(),
        1,
    );
}
pub fn GetCurrentPPToMaxPPState(currentPP: u8, maxPP: u8) -> u8 {
    if maxPP == currentPP {
        return 3;
    } else if maxPP <= 2 {
        if currentPP > 1 {
            return 3;
        } else {
            return 2 - currentPP;
        }
    } else if maxPP <= 7 {
        if currentPP > 2 {
            return 3;
        } else {
            return 2 - currentPP;
        }
    } else {
        if currentPP == 0 {
            return 2;
        }
        if currentPP as i32 <= maxPP as i32 / 4 {
            return 1;
        }
        if currentPP as i32 > maxPP as i32 / 2 {
            return 3;
        }
    }
    0
}
