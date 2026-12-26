//! Translated from `src/battle_tower.c` by tools/rustport/c2rs.py.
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
    clippy::explicit_counter_loop,
    clippy::if_same_then_else,
    clippy::manual_is_multiple_of,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gGameLanguage;
use crate::agb_main::gMain;
use crate::apprentice::{
    BufferApprenticeChallengeText, GetApprenticeNameInLanguage, ResetApprenticeStruct,
};
use crate::battle_factory::{FillFactoryBrainParty, GetFactoryMonFixedIV, SetMonMoveAvoidReturn};
use crate::battle_main::gBattlerPartyIndexes;
use crate::battle_main::{
    CB2_InitBattle, gBattleMons, gBattleOutcome, gBattleScripting, gBattleTypeFlags,
};
use crate::battle_setup::{
    BattleSetup_ConfigureTrainerBattle, GetSpecialBattleTransition, gPartnerTrainerId,
    gTrainerBattleOpponent_A, gTrainerBattleOpponent_B,
};
use crate::battle_transition::{BattleTransition_StartOnField, IsBattleTransitionDone};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::easy_chat::ConvertEasyChatWordsToString;
use crate::event_data::{FlagClear, FlagGet, VarGet, VarSet};
use crate::ffi::{
    gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_LastTalked,
    gSpecialVar_Result,
};
use crate::field_message_box::ShowFieldMessage;
use crate::frontier_util::{
    CopyFrontierBrainTrainerName, CreateFrontierBrainPokemon, GetCurrentFacilityWinStreak,
    GetFrontierBrainTrainerClass, GetFrontierBrainTrainerPicIndex, IsFrontierBrainFemale,
    ResetFrontierTrainerIds, SaveGameFrontier, SetFrontierBrainObjEventGfx_2,
};
use crate::gym_leader_rematch::UpdateGymLeaderRematch;
use crate::international_string_util::TVShowConvertInternationalString;
use crate::link::gBlockRecvBuffer;
use crate::link::{
    BitmaskAllOtherLinkPlayers, GetBlockReceivedStatus, GetMultiplayerId, IsLinkTaskFinished,
    ResetBlockReceivedFlags, SendBlock, SetCloseLinkCallback, gReceivedRemoteLinkPlayers,
    gWirelessCommType,
};
use crate::new_game::CopyTrainerId;
use crate::overworld::{
    CB2_ReturnToFieldContinueScriptPlayMapMusic, IncrementGameStat, SetDynamicWarp,
};
use crate::pokemon::{
    CalculateMonStats, ConvertPokemonToBattleTowerPokemon, CreateApprenticeMon,
    CreateBattleTowerMon, CreateBattleTowerMon_HandleLevel, CreateMon, CreateMonWithEVSpread,
    CreateMonWithEVSpreadNatureOTID, CreateTask_PlayMapChosenOrBattleBGM, GetMonData2, GetMonData3,
    GetNatureFromPersonality, IsShinyOtIdPersonality, PlayMapChosenOrBattleBGM, SetMonData,
    SetMonMoveSlot, ZeroEnemyPartyMons, gEnemyParty, gPlayerParty,
};
use crate::random::Random;
use crate::recorded_battle::{
    GetRecordedBattleApprenticeId, GetRecordedBattleApprenticeLanguage,
    GetRecordedBattleRecordMixFriendClass, GetRecordedBattleRecordMixFriendLanguage,
    GetRecordedBattleRecordMixFriendName, RecordedBattle_SaveBattleOutcome,
};
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringCopy_PlayerName};
use crate::string_util::{ConvertInternationalString, StripExtCtrlCodes};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::DestroyTask;
use crate::text::GetStringWidth;
use crate::trainer_see::gApproachingTrainerId;
use crate::tv::{GetRibbonCount, HideBattleTowerReporter, TryPutSpotTheCutiesOnAir};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
// Data tables (translate with cdata.py): gBattleFrontierHeldItems gBattleFrontierTrainerMons_Brady gBattleFrontierTrainerMons_Conner gBattleFrontierTrainerMons_Bradley gBattleFrontierTrainerMons_Cybil gBattleFrontierTrainerMons_Rodette gBattleFrontierTrainerMons_Peggy gBattleFrontierTrainerMons_Keith gBattleFrontierTrainerMons_Grayson gBattleFrontierTrainerMons_Glenn gBattleFrontierTrainerMons_Liliana gBattleFrontierTrainerMons_Elise gBattleFrontierTrainerMons_Zoey gBattleFrontierTrainerMons_Manuel gBattleFrontierTrainerMons_Russ gBattleFrontierTrainerMons_Dustin gBattleFrontierTrainerMons_Tina gBattleFrontierTrainerMons_Gillian gBattleFrontierTrainerMons_Zoe gBattleFrontierTrainerMons_Chen gBattleFrontierTrainerMons_Al gBattleFrontierTrainerMons_Mitch gBattleFrontierTrainerMons_Anne gBattleFrontierTrainerMons_Alize gBattleFrontierTrainerMons_Lauren gBattleFrontierTrainerMons_Kipp gBattleFrontierTrainerMons_Jason gBattleFrontierTrainerMons_John gBattleFrontierTrainerMons_Ann gBattleFrontierTrainerMons_Eileen gBattleFrontierTrainerMons_Carlie gBattleFrontierTrainerMons_Gordon gBattleFrontierTrainerMons_Ayden gBattleFrontierTrainerMons_Marco gBattleFrontierTrainerMons_Cierra gBattleFrontierTrainerMons_Marcy gBattleFrontierTrainerMons_Kathy gBattleFrontierTrainerMons_Peyton gBattleFrontierTrainerMons_Julian gBattleFrontierTrainerMons_Quinn gBattleFrontierTrainerMons_Haylee gBattleFrontierTrainerMons_Amanda gBattleFrontierTrainerMons_Stacy gBattleFrontierTrainerMons_Rafael gBattleFrontierTrainerMons_Oliver gBattleFrontierTrainerMons_Payton gBattleFrontierTrainerMons_Pamela gBattleFrontierTrainerMons_Eliza gBattleFrontierTrainerMons_Marisa gBattleFrontierTrainerMons_Lewis gBattleFrontierTrainerMons_Yoshi gBattleFrontierTrainerMons_Destin gBattleFrontierTrainerMons_Keon gBattleFrontierTrainerMons_Stuart gBattleFrontierTrainerMons_Nestor gBattleFrontierTrainerMons_Derrick gBattleFrontierTrainerMons_Bryson gBattleFrontierTrainerMons_Clayton gBattleFrontierTrainerMons_Trenton gBattleFrontierTrainerMons_Jenson gBattleFrontierTrainerMons_Wesley gBattleFrontierTrainerMons_Anton gBattleFrontierTrainerMons_Lawson gBattleFrontierTrainerMons_Sammy gBattleFrontierTrainerMons_Arnie gBattleFrontierTrainerMons_Adrian gBattleFrontierTrainerMons_Tristan gBattleFrontierTrainerMons_Juliana gBattleFrontierTrainerMons_Rylee gBattleFrontierTrainerMons_Chelsea gBattleFrontierTrainerMons_Danela gBattleFrontierTrainerMons_Lizbeth gBattleFrontierTrainerMons_Amelia gBattleFrontierTrainerMons_Jillian gBattleFrontierTrainerMons_Abbie gBattleFrontierTrainerMons_Briana gBattleFrontierTrainerMons_Antonio gBattleFrontierTrainerMons_Jaden gBattleFrontierTrainerMons_Dakota gBattleFrontierTrainerMons_Brayden gBattleFrontierTrainerMons_Corson gBattleFrontierTrainerMons_Trevin gBattleFrontierTrainerMons_Patrick gBattleFrontierTrainerMons_Kaden gBattleFrontierTrainerMons_Maxwell gBattleFrontierTrainerMons_Daryl gBattleFrontierTrainerMons_Kenneth gBattleFrontierTrainerMons_Rich gBattleFrontierTrainerMons_Caden gBattleFrontierTrainerMons_Marlon gBattleFrontierTrainerMons_Nash gBattleFrontierTrainerMons_Robby gBattleFrontierTrainerMons_Reece gBattleFrontierTrainerMons_Kathryn gBattleFrontierTrainerMons_Ellen gBattleFrontierTrainerMons_Ramon gBattleFrontierTrainerMons_Arthur gBattleFrontierTrainerMons_Alondra gBattleFrontierTrainerMons_Adriana gBattleFrontierTrainerMons_Malik gBattleFrontierTrainerMons_Jill gBattleFrontierTrainerMons_Erik gBattleFrontierTrainerMons_Yazmin gBattleFrontierTrainerMons_Jamal gBattleFrontierTrainerMons_Leslie gBattleFrontierTrainerMons_Dave gBattleFrontierTrainerMons_Carlo gBattleFrontierTrainerMons_Emilia gBattleFrontierTrainerMons_Dalia gBattleFrontierTrainerMons_Hitomi gBattleFrontierTrainerMons_Ricardo gBattleFrontierTrainerMons_Shizuka gBattleFrontierTrainerMons_Joana gBattleFrontierTrainerMons_Kelly gBattleFrontierTrainerMons_Rayna gBattleFrontierTrainerMons_Evan gBattleFrontierTrainerMons_Jordan gBattleFrontierTrainerMons_Joel gBattleFrontierTrainerMons_Kristen gBattleFrontierTrainerMons_Selphy gBattleFrontierTrainerMons_Chloe gBattleFrontierTrainerMons_Norton gBattleFrontierTrainerMons_Lukas gBattleFrontierTrainerMons_Zach gBattleFrontierTrainerMons_Kaitlyn gBattleFrontierTrainerMons_Breanna gBattleFrontierTrainerMons_Kendra gBattleFrontierTrainerMons_Molly gBattleFrontierTrainerMons_Jazmin gBattleFrontierTrainerMons_Kelsey gBattleFrontierTrainerMons_Jalen gBattleFrontierTrainerMons_Griffen gBattleFrontierTrainerMons_Xander gBattleFrontierTrainerMons_Marvin gBattleFrontierTrainerMons_Brennan gBattleFrontierTrainerMons_Baley gBattleFrontierTrainerMons_Zackary gBattleFrontierTrainerMons_Gabriel gBattleFrontierTrainerMons_Emily gBattleFrontierTrainerMons_Jordyn gBattleFrontierTrainerMons_Sofia gBattleFrontierTrainerMons_Braden gBattleFrontierTrainerMons_Kayden gBattleFrontierTrainerMons_Cooper gBattleFrontierTrainerMons_Julia gBattleFrontierTrainerMons_Amara gBattleFrontierTrainerMons_Lynn gBattleFrontierTrainerMons_Jovan gBattleFrontierTrainerMons_Dominic gBattleFrontierTrainerMons_Nikolas gBattleFrontierTrainerMons_Valeria gBattleFrontierTrainerMons_Delaney gBattleFrontierTrainerMons_Meghan gBattleFrontierTrainerMons_Roberto gBattleFrontierTrainerMons_Damian gBattleFrontierTrainerMons_Brody gBattleFrontierTrainerMons_Graham gBattleFrontierTrainerMons_Tylor gBattleFrontierTrainerMons_Jaren gBattleFrontierTrainerMons_Cordell gBattleFrontierTrainerMons_Jazlyn gBattleFrontierTrainerMons_Zachery gBattleFrontierTrainerMons_Johan gBattleFrontierTrainerMons_Shea gBattleFrontierTrainerMons_Kaila gBattleFrontierTrainerMons_Isiah gBattleFrontierTrainerMons_Garrett gBattleFrontierTrainerMons_Haylie gBattleFrontierTrainerMons_Megan gBattleFrontierTrainerMons_Issac gBattleFrontierTrainerMons_Quinton gBattleFrontierTrainerMons_Salma gBattleFrontierTrainerMons_Ansley gBattleFrontierTrainerMons_Holden gBattleFrontierTrainerMons_Luca gBattleFrontierTrainerMons_Jamison gBattleFrontierTrainerMons_Gunnar gBattleFrontierTrainerMons_Craig gBattleFrontierTrainerMons_Pierce gBattleFrontierTrainerMons_Regina gBattleFrontierTrainerMons_Alison gBattleFrontierTrainerMons_Hank gBattleFrontierTrainerMons_Earl gBattleFrontierTrainerMons_Ramiro gBattleFrontierTrainerMons_Hunter gBattleFrontierTrainerMons_Aiden gBattleFrontierTrainerMons_Xavier gBattleFrontierTrainerMons_Clinton gBattleFrontierTrainerMons_Jesse gBattleFrontierTrainerMons_Eduardo gBattleFrontierTrainerMons_Hal gBattleFrontierTrainerMons_Gage gBattleFrontierTrainerMons_Arnold gBattleFrontierTrainerMons_Jarrett gBattleFrontierTrainerMons_Garett gBattleFrontierTrainerMons_Emanuel gBattleFrontierTrainerMons_Gustavo gBattleFrontierTrainerMons_Kameron gBattleFrontierTrainerMons_Alfredo gBattleFrontierTrainerMons_Ruben gBattleFrontierTrainerMons_Lamar gBattleFrontierTrainerMons_Jaxon gBattleFrontierTrainerMons_Logan gBattleFrontierTrainerMons_Emilee gBattleFrontierTrainerMons_Josie gBattleFrontierTrainerMons_Armando gBattleFrontierTrainerMons_Skyler gBattleFrontierTrainerMons_Ruth gBattleFrontierTrainerMons_Melody gBattleFrontierTrainerMons_Pedro gBattleFrontierTrainerMons_Erick gBattleFrontierTrainerMons_Elaine gBattleFrontierTrainerMons_Joyce gBattleFrontierTrainerMons_Todd gBattleFrontierTrainerMons_Gavin gBattleFrontierTrainerMons_Malory gBattleFrontierTrainerMons_Esther gBattleFrontierTrainerMons_Oscar gBattleFrontierTrainerMons_Wilson gBattleFrontierTrainerMons_Clare gBattleFrontierTrainerMons_Tess gBattleFrontierTrainerMons_Leon gBattleFrontierTrainerMons_Alonzo gBattleFrontierTrainerMons_Vince gBattleFrontierTrainerMons_Bryon gBattleFrontierTrainerMons_Ava gBattleFrontierTrainerMons_Miriam gBattleFrontierTrainerMons_Carrie gBattleFrontierTrainerMons_Gillian2 gBattleFrontierTrainerMons_Tyler gBattleFrontierTrainerMons_Chaz gBattleFrontierTrainerMons_Nelson gBattleFrontierTrainerMons_Shania gBattleFrontierTrainerMons_Stella gBattleFrontierTrainerMons_Dorine gBattleFrontierTrainerMons_Maddox gBattleFrontierTrainerMons_Davin gBattleFrontierTrainerMons_Trevon gBattleFrontierTrainerMons_Mateo gBattleFrontierTrainerMons_Bret gBattleFrontierTrainerMons_Raul gBattleFrontierTrainerMons_Kay gBattleFrontierTrainerMons_Elena gBattleFrontierTrainerMons_Alana gBattleFrontierTrainerMons_Alexas gBattleFrontierTrainerMons_Weston gBattleFrontierTrainerMons_Jasper gBattleFrontierTrainerMons_Nadia gBattleFrontierTrainerMons_Miranda gBattleFrontierTrainerMons_Emma gBattleFrontierTrainerMons_Rolando gBattleFrontierTrainerMons_Stanly gBattleFrontierTrainerMons_Dario gBattleFrontierTrainerMons_Karlee gBattleFrontierTrainerMons_Jaylin gBattleFrontierTrainerMons_Ingrid gBattleFrontierTrainerMons_Delilah gBattleFrontierTrainerMons_Carly gBattleFrontierTrainerMons_Lexie gBattleFrontierTrainerMons_Miller gBattleFrontierTrainerMons_Marv gBattleFrontierTrainerMons_Layton gBattleFrontierTrainerMons_Brooks gBattleFrontierTrainerMons_Gregory gBattleFrontierTrainerMons_Reese gBattleFrontierTrainerMons_Mason gBattleFrontierTrainerMons_Toby gBattleFrontierTrainerMons_Dorothy gBattleFrontierTrainerMons_Piper gBattleFrontierTrainerMons_Finn gBattleFrontierTrainerMons_Samir gBattleFrontierTrainerMons_Fiona gBattleFrontierTrainerMons_Gloria gBattleFrontierTrainerMons_Nico gBattleFrontierTrainerMons_Jeremy gBattleFrontierTrainerMons_Caitlin gBattleFrontierTrainerMons_Reena gBattleFrontierTrainerMons_Avery gBattleFrontierTrainerMons_Liam gBattleFrontierTrainerMons_Theo gBattleFrontierTrainerMons_Bailey gBattleFrontierTrainerMons_Hugo gBattleFrontierTrainerMons_Bryce gBattleFrontierTrainerMons_Gideon gBattleFrontierTrainerMons_Triston gBattleFrontierTrainerMons_Charles gBattleFrontierTrainerMons_Raymond gBattleFrontierTrainerMons_Dirk gBattleFrontierTrainerMons_Harold gBattleFrontierTrainerMons_Omar gBattleFrontierTrainerMons_Peter gBattleFrontierTrainerMons_Dev gBattleFrontierTrainerMons_Corey gBattleFrontierTrainerMons_Andre gBattleFrontierTrainerMons_Ferris gBattleFrontierTrainerMons_Alivia gBattleFrontierTrainerMons_Paige gBattleFrontierTrainerMons_Anya gBattleFrontierTrainerMons_Dawn gBattleFrontierTrainerMons_Abby gBattleFrontierTrainerMons_Gretel gBattleFrontierTrainers gBattleFrontierMons gTowerMaleFacilityClasses gTowerFemaleFacilityClasses gTowerMaleTrainerGfxIds gTowerFemaleTrainerGfxIds sRubyFacilityClassToEmerald sPartnerApprenticeTexts1 sPartnerApprenticeTexts2 sPartnerApprenticeTexts3 sPartnerApprenticeTexts4 sPartnerApprenticeTexts5 sPartnerApprenticeTexts6 sPartnerApprenticeTexts7 sPartnerApprenticeTexts8 sPartnerApprenticeTexts9 sPartnerApprenticeTexts10 sPartnerApprenticeTexts11 sPartnerApprenticeTexts12 sPartnerApprenticeTexts13 sPartnerApprenticeTexts14 sPartnerApprenticeTexts15 sPartnerApprenticeTexts16 sPartnerTextsLass sPartnerTextsYoungster sPartnerTextsHiker sPartnerTextsBeauty sPartnerTextsFisherman sPartnerTextsLady sPartnerTextsCyclingTriathleteF sPartnerTextsBugCatcher sPartnerTextsSchoolKidM sPartnerTextsRichBoy sPartnerTextsBlackBelt sPartnerTextsTuberF sPartnerTextsHexManiac sPartnerTextsPkmnBreederM sPartnerTextsRunningTriathleteF sPartnerTextsRunningTriathleteM sPartnerTextsBattleGirl sPartnerTextsCyclingTriathleteM sPartnerTextsTuberM sPartnerTextsGuitarist sPartnerTextsGentleman sPartnerTextsPokefanM sPartnerTextsExpertM sPartnerTextsExpertF sPartnerTextsDragonTamer sPartnerTextsBirdKeeper sPartnerTextsNinjaBoy sPartnerTextsParasolLady sPartnerTextsBugManiac sPartnerTextsSailor sPartnerTextsCollector sPartnerTextsPkmnRangerM sPartnerTextsPkmnRangerF sPartnerTextsAromaLady sPartnerTextsRuinManiac sPartnerTextsCoolTrainerM sPartnerTextsCoolTrainerF sPartnerTextsPokemaniac sPartnerTextsKindler sPartnerTextsCamper sPartnerTextsPicnicker sPartnerTextsPsychicM sPartnerTextsPsychicF sPartnerTextsSchoolKidF sPartnerTextsPkmnBreederF sPartnerTextsPokefanF sPartnerTextsSwimmerF sPartnerTextsSwimmingTriathleteM sPartnerTextsSwimmingTriathleteF sPartnerTextsSwimmerM sPartnerTrainerTextTables sPartnerApprenticeTextTables sStevenMons gSlateportBattleTentTrainerMons_Jolie gSlateportBattleTentTrainerMons_Malachi gSlateportBattleTentTrainerMons_Kelsie gSlateportBattleTentTrainerMons_Davon gSlateportBattleTentTrainerMons_Glenda gSlateportBattleTentTrainerMons_Helena gSlateportBattleTentTrainerMons_Rodolfo gSlateportBattleTentTrainerMons_Davion gSlateportBattleTentTrainerMons_Kendall gSlateportBattleTentTrainerMons_Colten gSlateportBattleTentTrainerMons_Irvin gSlateportBattleTentTrainerMons_Shaun gSlateportBattleTentTrainerMons_Kyler gSlateportBattleTentTrainerMons_Maggie gSlateportBattleTentTrainerMons_Stephon gSlateportBattleTentTrainerMons_Rebecca gSlateportBattleTentTrainerMons_Reggie gSlateportBattleTentTrainerMons_Janae gSlateportBattleTentTrainerMons_Caiden gSlateportBattleTentTrainerMons_Kirsten gSlateportBattleTentTrainerMons_Kurtis gSlateportBattleTentTrainerMons_Stefan gSlateportBattleTentTrainerMons_Avery gSlateportBattleTentTrainerMons_Dwane gSlateportBattleTentTrainerMons_Mckenna gSlateportBattleTentTrainerMons_Camryn gSlateportBattleTentTrainerMons_Natasha gSlateportBattleTentTrainerMons_Austyn gSlateportBattleTentTrainerMons_Donovan gSlateportBattleTentTrainerMons_Tamia gSlateportBattleTentTrainers gSlateportBattleTentMons gVerdanturfBattleTentTrainerMons_Brenna gVerdanturfBattleTentTrainerMons_Dilan gVerdanturfBattleTentTrainerMons_Eliana gVerdanturfBattleTentTrainerMons_Markus gVerdanturfBattleTentTrainerMons_Caitlyn gVerdanturfBattleTentTrainerMons_Desiree gVerdanturfBattleTentTrainerMons_Ronald gVerdanturfBattleTentTrainerMons_Ashten gVerdanturfBattleTentTrainerMons_Gerard gVerdanturfBattleTentTrainerMons_Bradly gVerdanturfBattleTentTrainerMons_Dennis gVerdanturfBattleTentTrainerMons_Prestin gVerdanturfBattleTentTrainerMons_Ernesto gVerdanturfBattleTentTrainerMons_Nala gVerdanturfBattleTentTrainerMons_Darnell gVerdanturfBattleTentTrainerMons_Ashlyn gVerdanturfBattleTentTrainerMons_Addison gVerdanturfBattleTentTrainerMons_Justine gVerdanturfBattleTentTrainerMons_Tyson gVerdanturfBattleTentTrainerMons_Laila gVerdanturfBattleTentTrainerMons_Waren gVerdanturfBattleTentTrainerMons_Tobias gVerdanturfBattleTentTrainerMons_Josiah gVerdanturfBattleTentTrainerMons_Dion gVerdanturfBattleTentTrainerMons_Kenzie gVerdanturfBattleTentTrainerMons_Lillian gVerdanturfBattleTentTrainerMons_Lesley gVerdanturfBattleTentTrainerMons_Marquis gVerdanturfBattleTentTrainerMons_Freddy gVerdanturfBattleTentTrainerMons_Cecilia gVerdanturfBattleTentTrainers gVerdanturfBattleTentMons gFallarborBattleTentTrainerMons_Amber gFallarborBattleTentTrainerMons_Javier gFallarborBattleTentTrainerMons_Natalie gFallarborBattleTentTrainerMons_Treve gFallarborBattleTentTrainerMons_Arianna gFallarborBattleTentTrainerMons_Jadyn gFallarborBattleTentTrainerMons_Gerardo gFallarborBattleTentTrainerMons_Jonn gFallarborBattleTentTrainerMons_Esteban gFallarborBattleTentTrainerMons_Jameson gFallarborBattleTentTrainerMons_Alanzo gFallarborBattleTentTrainerMons_Howard gFallarborBattleTentTrainerMons_Conrad gFallarborBattleTentTrainerMons_Makenna gFallarborBattleTentTrainerMons_Brayan gFallarborBattleTentTrainerMons_Mariana gFallarborBattleTentTrainerMons_Sheldon gFallarborBattleTentTrainerMons_Gianna gFallarborBattleTentTrainerMons_Yahir gFallarborBattleTentTrainerMons_Britney gFallarborBattleTentTrainerMons_Hecter gFallarborBattleTentTrainerMons_Tannor gFallarborBattleTentTrainerMons_Benji gFallarborBattleTentTrainerMons_Rory gFallarborBattleTentTrainerMons_Eleanor gFallarborBattleTentTrainerMons_Evelyn gFallarborBattleTentTrainerMons_Arielle gFallarborBattleTentTrainerMons_Connar gFallarborBattleTentTrainerMons_Maurice gFallarborBattleTentTrainerMons_Kianna gFallarborBattleTentTrainers gFallarborBattleTentMons sBattleTowerFuncs sWinStreakFlags sWinStreakMasks sApprenticeChallengeThreshold sBattleTowerPartySizes2 sFrontierTrainerIdRanges sFrontierTrainerIdRangesHard sUnused sBattleTowerPartySizes sRecordTrainerSpeechWon sRecordTrainerSpeechLost

/// `struct RibbonCounter`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RibbonCounter {
    pub partyIndex: u8,
    pub count: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RibbonCounter {}

unsafe impl Sync for RibbonCounter {}

/// `__typeof__(sPartnerTrainerTextTables[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sPartnerTrainerTextTables_0_t {
    pub facilityClass: u32,
    pub strings: crate::global::Link<crate::global::Link<u8>>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPartnerTrainerTextTables_0_t {}

unsafe impl Sync for sPartnerTrainerTextTables_0_t {}

/// `__typeof__(sStevenMons[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sStevenMons_0_t {
    pub species: u16,
    pub fixedIV: u8,
    pub level: u8,
    pub nature: u8,
    pub evs: CArray<u8, 6>,
    pub moves: CArray<u16, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sStevenMons_0_t {}

unsafe impl Sync for sStevenMons_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<RibbonCounter>() == 4);
    assert!(offset_of!(RibbonCounter, partyIndex) == 0);
    assert!(offset_of!(RibbonCounter, count) == 1);
    assert!(size_of::<sPartnerTrainerTextTables_0_t>() == 8);
    assert!(offset_of!(sPartnerTrainerTextTables_0_t, facilityClass) == 0);
    assert!(offset_of!(sPartnerTrainerTextTables_0_t, strings) == 4);
    assert!(size_of::<sStevenMons_0_t>() == 20);
    assert!(offset_of!(sStevenMons_0_t, species) == 0);
    assert!(offset_of!(sStevenMons_0_t, fixedIV) == 2);
    assert!(offset_of!(sStevenMons_0_t, level) == 3);
    assert!(offset_of!(sStevenMons_0_t, nature) == 4);
    assert!(offset_of!(sStevenMons_0_t, evs) == 5);
    assert!(offset_of!(sStevenMons_0_t, moves) == 12);
};

const STEVEN_OTID: u32 = 61226;

static gBattleFrontierHeldItems: Table<CArray<u16, 63>> =
    Table((&raw const crate::data::battle_tower::gBattleFrontierHeldItems).cast());
static gBattleFrontierMons: Table<CArray<FacilityMon, 882>> =
    Table((&raw const crate::data::battle_tower::gBattleFrontierMons).cast());
static gBattleFrontierTrainers: Table<CArray<BattleFrontierTrainer, 300>> =
    Table((&raw const crate::data::battle_tower::gBattleFrontierTrainers).cast());
static gFallarborBattleTentMons: Table<CArray<FacilityMon, 45>> =
    Table((&raw const crate::data::battle_tower::gFallarborBattleTentMons).cast());
static gFallarborBattleTentTrainers: Table<CArray<BattleFrontierTrainer, 30>> =
    Table((&raw const crate::data::battle_tower::gFallarborBattleTentTrainers).cast());
static gSlateportBattleTentMons: Table<CArray<FacilityMon, 70>> =
    Table((&raw const crate::data::battle_tower::gSlateportBattleTentMons).cast());
static gSlateportBattleTentTrainers: Table<CArray<BattleFrontierTrainer, 30>> =
    Table((&raw const crate::data::battle_tower::gSlateportBattleTentTrainers).cast());
static gTowerFemaleFacilityClasses: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_tower::gTowerFemaleFacilityClasses).cast());
static gTowerFemaleTrainerGfxIds: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_tower::gTowerFemaleTrainerGfxIds).cast());
static gTowerMaleFacilityClasses: Table<CArray<u8, 30>> =
    Table((&raw const crate::data::battle_tower::gTowerMaleFacilityClasses).cast());
static gTowerMaleTrainerGfxIds: Table<CArray<u8, 30>> =
    Table((&raw const crate::data::battle_tower::gTowerMaleTrainerGfxIds).cast());
static gVerdanturfBattleTentMons: Table<CArray<FacilityMon, 45>> =
    Table((&raw const crate::data::battle_tower::gVerdanturfBattleTentMons).cast());
static gVerdanturfBattleTentTrainers: Table<CArray<BattleFrontierTrainer, 30>> =
    Table((&raw const crate::data::battle_tower::gVerdanturfBattleTentTrainers).cast());
static sApprenticeChallengeThreshold: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::battle_tower::sApprenticeChallengeThreshold).cast());
static sBattleTowerFuncs: Table<CArray<Option<fn()>, 16>> =
    Table((&raw const crate::data::battle_tower::sBattleTowerFuncs).cast());
static sBattleTowerPartySizes: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_tower::sBattleTowerPartySizes).cast());
static sBattleTowerPartySizes2: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_tower::sBattleTowerPartySizes2).cast());
static sFrontierTrainerIdRanges: Table<CArray<CArray<u16, 2>, 8>> =
    Table((&raw const crate::data::battle_tower::sFrontierTrainerIdRanges).cast());
static sFrontierTrainerIdRangesHard: Table<CArray<CArray<u16, 2>, 8>> =
    Table((&raw const crate::data::battle_tower::sFrontierTrainerIdRangesHard).cast());
static sPartnerApprenticeTextTables: Table<
    CArray<crate::global::Link<crate::global::Link<u8>>, 16>,
> = Table((&raw const crate::data::battle_tower::sPartnerApprenticeTextTables).cast());
static sPartnerTrainerTextTables: Table<CArray<sPartnerTrainerTextTables_0_t, 50>> =
    Table((&raw const crate::data::battle_tower::sPartnerTrainerTextTables).cast());
static sRecordTrainerSpeechLost: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::battle_tower::sRecordTrainerSpeechLost).cast());
static sRecordTrainerSpeechWon: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::battle_tower::sRecordTrainerSpeechWon).cast());
static sRubyFacilityClassToEmerald: Table<CArray<CArray<u8, 2>, 75>> =
    Table((&raw const crate::data::battle_tower::sRubyFacilityClassToEmerald).cast());
static sStevenMons: Table<CArray<sStevenMons_0_t, 3>> =
    Table((&raw const crate::data::battle_tower::sStevenMons).cast());
static sWinStreakFlags: Table<CArray<CArray<u32, 2>, 4>> =
    Table((&raw const crate::data::battle_tower::sWinStreakFlags).cast());
static sWinStreakMasks: Table<CArray<CArray<u32, 2>, 4>> =
    Table((&raw const crate::data::battle_tower::sWinStreakMasks).cast());

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gFacilityTrainers: crate::global::Slot<BattleFrontierTrainer> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gFacilityTrainerMons: crate::global::Slot<FacilityMon> = crate::global::Slot::new();
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gFrontierTempParty: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn CallBattleTowerFunc() {
    sBattleTowerFuncs[crate::ffi::gSpecialVar_0x8004.get()].unwrap_or_else(|| crate::c::missing())(
    );
}
pub(crate) fn InitTowerChallenge() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = CHALLENGE_STATUS_SAVING);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_disableRecordBattle(FALSE)
    );
    ResetFrontierTrainerIds();
    if crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
        & sWinStreakFlags[battleMode][lvlMode]
        == 0
    {
        crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode] = 0);
    }
    ValidateBattleTowerRecordChecksums();
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
    gTrainerBattleOpponent_A.set(0);
}
pub(crate) fn GetTowerData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        0 => {}
        TOWER_DATA_WIN_STREAK => {
            gSpecialVar_Result.set(GetCurrentBattleTowerWinStreak(
                lvlMode as u8,
                battleMode as u8,
            ));
        }
        TOWER_DATA_WIN_STREAK_ACTIVE => {
            gSpecialVar_Result.set(
                (crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
                    & sWinStreakFlags[battleMode][lvlMode]
                    != 0) as u16,
            );
        }
        TOWER_DATA_LVL_MODE => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.towerLvlMode =
                    crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())
            );
        }
        _ => {}
    }
}
pub(crate) fn SetTowerData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        0 => {}
        TOWER_DATA_WIN_STREAK => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode] =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        TOWER_DATA_WIN_STREAK_ACTIVE => {
            if gSpecialVar_0x8006.get() != 0 {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.winStreakActiveFlags |=
                        sWinStreakFlags[battleMode][lvlMode]
                );
            } else {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.winStreakActiveFlags &=
                        sWinStreakMasks[battleMode][lvlMode]
                );
            }
        }
        TOWER_DATA_LVL_MODE => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.towerLvlMode =
                    crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())
            );
        }
        _ => {}
    }
}
pub(crate) fn SetTowerBattleWon() {
    if gTrainerBattleOpponent_A.get() == TRAINER_EREADER {
        ClearEReaderTrainer(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.ereaderTrainer
        )));
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.towerNumWins) < MAX_STREAK {
        crate::gl!((crate::save_blocks::save2()).frontier.towerNumWins += 1);
    }
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum += 1);
    SaveCurrentWinStreak();
    gSpecialVar_Result.set(crate::gl!(
        (crate::save_blocks::save2()).frontier.curChallengeBattleNum
    ));
}
fn ChooseSpecialBattleTowerTrainer() -> u8 {
    let mut j: i32 = 0;
    let mut validMons: i32 = 0;
    let mut trainerIds: CArray<i32, 9> = zeroed();
    let mut idsCount: i32 = 0;
    let lvlMode: u8 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    let battleMode: u8 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u8;
    if VarGet(VAR_FRONTIER_FACILITY) != FRONTIER_FACILITY_TOWER {
        return FALSE;
    }
    let winStreak: i32 = GetCurrentBattleTowerWinStreak(lvlMode, battleMode) as i32;
    let mut i: i32 = 0;
    while i < BATTLE_TOWER_RECORD_COUNT {
        let record: crate::global::Loan<'_, u32> = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.towerRecords[i]
        ))
        .cast();
        let mut recordHasData: u32 = 0;
        let mut checksum: u32 = 0;
        for j in 0..58i32 {
            recordHasData |= *record.at(j);
            checksum += *record.at(j);
        }
        validMons = 0;
        j = 0;
        while j
            < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
                3
            } else {
                if 4 >= 2 { 4 } else { 2 }
            })
        {
            if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].party[j].species)
                != SPECIES_NONE
                && crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].party[j].level)
                    <= GetFrontierEnemyMonLevel(lvlMode)
            {
                validMons += 1;
            }
            j += 1;
        }
        if validMons >= sBattleTowerPartySizes2[battleMode] as i32
            && crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak) as i32
                == winStreak
            && crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].lvlMode) == lvlMode
            && recordHasData != 0
            && crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].checksum)
                == checksum
        {
            trainerIds[idsCount] = i + TRAINER_RECORD_MIXING_FRIEND;
            idsCount += 1;
        }
        i += 1;
    }
    if battleMode == FRONTIER_MODE_SINGLES as u8 {
        ValidateApprenticesChecksums();
        for i in 0..APPRENTICE_COUNT {
            if crate::gl!((crate::save_blocks::save2()).apprentices[i].lvlMode()) != 0
                && sApprenticeChallengeThreshold
                    [crate::gl!((crate::save_blocks::save2()).apprentices[i].numQuestions)]
                    as i32
                    == winStreak
                && crate::gl!((crate::save_blocks::save2()).apprentices[i].lvlMode()) as i32 - 1
                    == lvlMode as i32
            {
                trainerIds[idsCount] = i + TRAINER_RECORD_MIXING_APPRENTICE;
                idsCount += 1;
            }
        }
    }
    if idsCount != 0 {
        gTrainerBattleOpponent_A.set(trainerIds[rem_i32(Random() as i32, idsCount)] as u16);
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn SetNextFacilityOpponent() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    if lvlMode == FRONTIER_LVL_TENT as u32 {
        SetNextBattleTentOpponent();
    } else {
        let mut id: u16 = 0;
        let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
        let winStreak: u16 = GetCurrentFacilityWinStreak() as u16;
        let challengeNum: u32 = (winStreak as i32 / 7) as u32;
        SetFacilityPtrsGetLevel();
        if battleMode == FRONTIER_MODE_MULTIS as u32
            || battleMode == FRONTIER_MODE_LINK_MULTIS as u32
        {
            id = crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum);
            gTrainerBattleOpponent_A.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.trainerIds[id as i32 * 2]
            ));
            gTrainerBattleOpponent_B.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.trainerIds[id as i32 * 2 + 1]
            ));
            SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
            SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_B.get(), 1);
        } else if ChooseSpecialBattleTowerTrainer() != 0 {
            SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
            crate::gl!(
                (crate::save_blocks::save2()).frontier.trainerIds
                    [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)] =
                    gTrainerBattleOpponent_A.get()
            );
        } else {
            let mut i: i32 = 0;
            loop {
                id = GetRandomScaledFrontierTrainerId(
                    challengeNum as u8,
                    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as u8,
                );
                i = 0;
                while i < crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                    as i32
                {
                    if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == id {
                        break;
                    }
                    i += 1;
                }
                if i == crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                    as i32
                {
                    break;
                }
            }
            gTrainerBattleOpponent_A.set(id);
            SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
            if crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32 + 1
                < FRONTIER_STAGES_PER_CHALLENGE as i32
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[crate::gl!(
                        (crate::save_blocks::save2()).frontier.curChallengeBattleNum
                    )] = gTrainerBattleOpponent_A.get()
                );
            }
        }
    }
}
pub fn GetRandomScaledFrontierTrainerId(challengeNum: u8, battleNum: u8) -> u16 {
    let mut trainerId: u16 = 0;
    if challengeNum <= 7 {
        if battleNum == 6 {
            trainerId = sFrontierTrainerIdRangesHard[challengeNum][1]
                - sFrontierTrainerIdRangesHard[challengeNum][0]
                + 1;
            trainerId = sFrontierTrainerIdRangesHard[challengeNum][0]
                + rem_i32(Random() as i32, trainerId as i32) as u16;
        } else {
            trainerId = sFrontierTrainerIdRanges[challengeNum][1]
                - sFrontierTrainerIdRanges[challengeNum][0]
                + 1;
            trainerId = sFrontierTrainerIdRanges[challengeNum][0]
                + rem_i32(Random() as i32, trainerId as i32) as u16;
        }
    } else {
        trainerId = sFrontierTrainerIdRanges[7][1] - sFrontierTrainerIdRanges[7][0] + 1;
        trainerId =
            sFrontierTrainerIdRanges[7][0] + rem_i32(Random() as i32, trainerId as i32) as u16;
    }
    trainerId
}
fn GetRandomScaledFrontierTrainerIdRange(
    challengeNum: u8,
    battleNum: u8,
    mut trainerIdPtr: crate::global::Loan<'_, u16>,
    mut rangePtr: crate::global::Loan<'_, u8>,
) {
    let mut trainerId: u16 = 0;
    let mut range: u16 = 0;
    if challengeNum <= 7 {
        if battleNum == 6 {
            range = sFrontierTrainerIdRangesHard[challengeNum][1]
                - sFrontierTrainerIdRangesHard[challengeNum][0]
                + 1;
            trainerId = sFrontierTrainerIdRangesHard[challengeNum][0];
        } else {
            range = sFrontierTrainerIdRanges[challengeNum][1]
                - sFrontierTrainerIdRanges[challengeNum][0]
                + 1;
            trainerId = sFrontierTrainerIdRanges[challengeNum][0];
        }
    } else {
        range = sFrontierTrainerIdRanges[7][1] - sFrontierTrainerIdRanges[7][0] + 1;
        trainerId = sFrontierTrainerIdRanges[7][0];
    }
    *trainerIdPtr = trainerId;
    *rangePtr = range as u8;
}
#[unsafe(no_mangle)]
pub fn SetBattleFacilityTrainerGfxId(trainerId: u16, tempVarId: u8) {
    let mut facilityClass: u8 = 0;
    let mut trainerObjectGfxId: u8 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .facilityClass
        );
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        SetFrontierBrainObjEventGfx_2();
        return;
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        facilityClass = (*gFacilityTrainers.link().at(trainerId)).facilityClass;
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .facilityClass
        );
    } else {
        facilityClass = (*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
            &crate::data::apprentice::gApprentices,
        ))[crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        )]
        .facilityClass;
    }
    let mut i: u32 = 0;
    while i < 30 {
        if gTowerMaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 30 {
        trainerObjectGfxId = gTowerMaleTrainerGfxIds[i];
        match tempVarId {
            1 => {
                VarSet(VAR_OBJ_GFX_ID_1, trainerObjectGfxId as u16);
                return;
            }
            15 => {
                VarSet(VAR_OBJ_GFX_ID_E, trainerObjectGfxId as u16);
                return;
            }
            _ => {
                VarSet(VAR_OBJ_GFX_ID_0, trainerObjectGfxId as u16);
                return;
            }
        }
    }
    i = 0;
    while i < 20 {
        if gTowerFemaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 20 {
        trainerObjectGfxId = gTowerFemaleTrainerGfxIds[i];
        match tempVarId {
            1 => {
                VarSet(VAR_OBJ_GFX_ID_1, trainerObjectGfxId as u16);
                return;
            }
            15 => {
                VarSet(VAR_OBJ_GFX_ID_E, trainerObjectGfxId as u16);
                return;
            }
            _ => {
                VarSet(VAR_OBJ_GFX_ID_0, trainerObjectGfxId as u16);
                return;
            }
        }
    }
    match tempVarId {
        1 => {
            VarSet(VAR_OBJ_GFX_ID_1, OBJ_EVENT_GFX_BOY_1);
        }
        15 => {
            VarSet(VAR_OBJ_GFX_ID_E, OBJ_EVENT_GFX_BOY_1);
        }
        _ => {
            VarSet(VAR_OBJ_GFX_ID_0, OBJ_EVENT_GFX_BOY_1);
        }
    }
}
#[unsafe(no_mangle)]
pub fn SetEReaderTrainerGfxId() {
    SetBattleFacilityTrainerGfxId(TRAINER_EREADER, 0);
}
pub fn GetBattleFacilityTrainerGfxId(trainerId: u16) -> u8 {
    let mut facilityClass: u8 = 0;
    let mut trainerObjectGfxId: u8 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .facilityClass
        );
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        facilityClass = (*gFacilityTrainers.link().at(trainerId)).facilityClass;
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .facilityClass
        );
    } else {
        facilityClass = (*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
            &crate::data::apprentice::gApprentices,
        ))[crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        )]
        .facilityClass;
    }
    let mut i: u32 = 0;
    while i < 30 {
        if gTowerMaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 30 {
        trainerObjectGfxId = gTowerMaleTrainerGfxIds[i];
        return trainerObjectGfxId;
    }
    i = 0;
    while i < 20 {
        if gTowerFemaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 20 {
        trainerObjectGfxId = gTowerFemaleTrainerGfxIds[i];
        return trainerObjectGfxId;
    } else {
        return OBJ_EVENT_GFX_BOY_1 as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn PutNewBattleTowerRecord(newRecordEm: &crate::global::Global<EmeraldBattleTowerRecord>) {
    let mut slotValues: CArray<u16, 6> = zeroed();
    let mut slotIds: CArray<u16, 6> = zeroed();
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    let mut slotsCount: i32 = 0;
    let newRecord: &crate::global::Global<EmeraldBattleTowerRecord> = newRecordEm;
    let mut i: i32 = 0;
    while i < BATTLE_TOWER_RECORD_COUNT {
        k = 0;
        j = 0;
        while j < TRAINER_ID_LENGTH as i32 {
            if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].trainerId[j])
                != crate::gl!(newRecord.trainerId[j])
            {
                break;
            }
            j += 1;
        }
        if j == TRAINER_ID_LENGTH as i32 {
            k = 0;
            while k < PLAYER_NAME_LENGTH {
                if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].name[j])
                    != crate::gl!(newRecord.name[j])
                {
                    break;
                }
                if crate::gl!(newRecord.name[j]) == EOS {
                    k = PLAYER_NAME_LENGTH;
                    break;
                }
                k += 1;
            }
        }
        if k == PLAYER_NAME_LENGTH {
            break;
        }
        i += 1;
    }
    if i < BATTLE_TOWER_RECORD_COUNT {
        crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i] = newRecord.get());
        return;
    }
    i = 0;
    while i < BATTLE_TOWER_RECORD_COUNT {
        if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak) == 0 {
            break;
        }
        i += 1;
    }
    if i < BATTLE_TOWER_RECORD_COUNT {
        crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i] = newRecord.get());
        return;
    }
    slotValues[0] = crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[0].winStreak);
    slotIds[0] = 0;
    slotsCount += 1;
    for i in 1..BATTLE_TOWER_RECORD_COUNT {
        j = 0;
        while j < slotsCount {
            if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak)
                < slotValues[j]
            {
                j = 0;
                slotsCount = 1;
                slotValues[0] =
                    crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak);
                slotIds[0] = i as u16;
                break;
            } else if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak)
                > slotValues[j]
            {
                break;
            }
            j += 1;
        }
        if j == slotsCount {
            slotValues[slotsCount] =
                crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak);
            slotIds[slotsCount] = i as u16;
            slotsCount += 1;
        }
    }
    i = rem_i32(Random() as i32, slotsCount);
    crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[slotIds[i]] = newRecord.get());
}
pub fn GetFrontierTrainerFrontSpriteId(trainerId: u16) -> u8 {
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        return (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::pokemon::gFacilityClassToPicIndex,
        ))[crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .facilityClass
        )];
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        return GetFrontierBrainTrainerPicIndex();
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        return (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::pokemon::gFacilityClassToPicIndex,
        ))[(*gFacilityTrainers.link().at(trainerId)).facilityClass];
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            return (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToPicIndex,
            ))[GetRecordedBattleRecordMixFriendClass()];
        } else {
            return (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToPicIndex,
            ))[crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .facilityClass
            )];
        }
    } else {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            return (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToPicIndex,
            ))[(*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                &crate::data::apprentice::gApprentices,
            ))[GetRecordedBattleApprenticeId()]
            .facilityClass];
        } else {
            return (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToPicIndex,
            ))[(*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                &crate::data::apprentice::gApprentices,
            ))[crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .id()
            )]
            .facilityClass];
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetFrontierOpponentClass(trainerId: u16) -> u8 {
    let mut trainerClass: u8 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        trainerClass = (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::pokemon::gFacilityClassToTrainerClass,
        ))[crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .facilityClass
        )];
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        return GetFrontierBrainTrainerClass();
    } else if trainerId == TRAINER_STEVEN_PARTNER {
        trainerClass =
            (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))[804]
                .trainerClass;
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        trainerClass = (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::pokemon::gFacilityClassToTrainerClass,
        ))[(*gFacilityTrainers.link().at(trainerId)).facilityClass];
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            trainerClass = (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToTrainerClass,
            ))[GetRecordedBattleRecordMixFriendClass()];
        } else {
            trainerClass = (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToTrainerClass,
            ))[crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .facilityClass
            )];
        }
    } else {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            trainerClass = (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToTrainerClass,
            ))[(*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                &crate::data::apprentice::gApprentices,
            ))[GetRecordedBattleApprenticeId()]
            .facilityClass];
        } else {
            trainerClass = (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::pokemon::gFacilityClassToTrainerClass,
            ))[(*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                &crate::data::apprentice::gApprentices,
            ))[crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .id()
            )]
            .facilityClass];
        }
    }
    trainerClass
}
fn GetFrontierTrainerFacilityClass(trainerId: u16) -> u8 {
    let mut facilityClass: u8 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .facilityClass
        );
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        facilityClass = (*gFacilityTrainers.link().at(trainerId)).facilityClass;
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            facilityClass = GetRecordedBattleRecordMixFriendClass();
        } else {
            facilityClass = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .facilityClass
            );
        }
    } else {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            facilityClass = (*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                &crate::data::apprentice::gApprentices,
            ))[GetRecordedBattleApprenticeId()]
            .facilityClass;
        } else {
            facilityClass = (*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
                &crate::data::apprentice::gApprentices,
            ))[crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .id()
            )]
            .facilityClass;
        }
    }
    facilityClass
}
pub fn GetFrontierTrainerName(dst: crate::global::Loan<'_, u8>, trainerId: u16) {
    let mut i: i32 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        i = 0;
        while i < PLAYER_NAME_LENGTH {
            *dst.at(i) = crate::gl!((crate::save_blocks::save2()).frontier.ereaderTrainer.name[i]);
            i += 1;
        }
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        CopyFrontierBrainTrainerName(dst);
        return;
    } else if trainerId == TRAINER_STEVEN_PARTNER {
        i = 0;
        while i < PLAYER_NAME_LENGTH {
            *dst.at(i) =
                (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
                    [804]
                    .trainerName[i];
            i += 1;
        }
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        i = 0;
        while i < PLAYER_NAME_LENGTH {
            *dst.at(i) = (*gFacilityTrainers.link().at(trainerId)).trainerName[i];
            i += 1;
        }
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            GetRecordedBattleRecordMixFriendName(dst);
            return;
        } else {
            let record: &crate::global::Global<EmeraldBattleTowerRecord> = crate::gl!(
                &(crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
            );
            TVShowConvertInternationalString(
                dst,
                crate::global::View::of_cell(crate::gl!(&record.name[0])),
                crate::gl!(record.language) as i32,
            );
            return;
        }
    } else {
        let mut id: u8 = 0;
        let mut language: u8 = 0;
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            id = GetRecordedBattleApprenticeId();
            language = GetRecordedBattleApprenticeLanguage();
        } else {
            let apprentice: &crate::global::Global<Apprentice> = crate::gl!(
                &(crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
            );
            id = crate::gl!(apprentice.id());
            language = crate::gl!(apprentice.language);
        }
        TVShowConvertInternationalString(
            dst,
            GetApprenticeNameInLanguage(id as u32, language as i32).rom(),
            language as i32,
        );
        return;
    }
    *dst.at(i) = EOS;
}
fn IsFrontierTrainerFemale(trainerId: u16) -> u8 {
    let mut facilityClass: u8 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_EREADER {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .facilityClass
        );
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        return IsFrontierBrainFemale();
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        facilityClass = (*gFacilityTrainers.link().at(trainerId)).facilityClass;
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        facilityClass = crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .facilityClass
        );
    } else {
        facilityClass = (*crate::c::view::<CArray<ApprenticeTrainer, 0>, _>(
            &crate::data::apprentice::gApprentices,
        ))[crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        )]
        .facilityClass;
    }
    let mut i: u32 = 0;
    while i < 20 {
        if gTowerFemaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 20 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn FillFrontierTrainerParty(monsCount: u8) {
    ZeroEnemyPartyMons();
    FillTrainerParty(gTrainerBattleOpponent_A.get(), 0, monsCount);
}
pub fn FillFrontierTrainersParties(monsCount: u8) {
    ZeroEnemyPartyMons();
    FillTrainerParty(gTrainerBattleOpponent_A.get(), 0, monsCount);
    FillTrainerParty(gTrainerBattleOpponent_B.get(), 3, monsCount);
}
fn FillTentTrainerParty(monsCount: u8) {
    ZeroEnemyPartyMons();
    FillTentTrainerParty_(gTrainerBattleOpponent_A.get(), 0, monsCount);
}
fn FillTrainerParty(trainerId: u16, firstMonId: u8, monCount: u8) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut chosenMonIndices: CArray<u16, 4> = zeroed();
    let mut friendship: u8 = MAX_FRIENDSHIP;
    let level: u8 = SetFacilityPtrsGetLevel();
    let mut fixedIV: u8 = 0;
    let mut monSet: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if trainerId < FRONTIER_TRAINERS_COUNT {
        fixedIV = GetFrontierTrainerFixedIvs(trainerId);
        monSet = (*gFacilityTrainers.link().at(gTrainerBattleOpponent_A.get())).monSet;
    } else if trainerId == TRAINER_EREADER {
        for i in (firstMonId as i32)..(firstMonId as i32 + FRONTIER_PARTY_SIZE) {
            CreateBattleTowerMon(
                crate::gl!(&gEnemyParty[i]),
                crate::gl!(
                    &(crate::save_blocks::save2()).frontier.ereaderTrainer.party
                        [i - firstMonId as i32]
                ),
            );
        }
        return;
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        CreateFrontierBrainPokemon();
        return;
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        j = 0;
        for i in (firstMonId as i32)..(firstMonId as i32 + monCount as i32) {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .party[j]
                    .species
            ) != SPECIES_NONE
                && crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerRecords
                        [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                        .party[j]
                        .level
                ) <= level
            {
                CreateBattleTowerMon_HandleLevel(
                    crate::gl!(&gEnemyParty[i]),
                    crate::gl!(
                        &(crate::save_blocks::save2()).frontier.towerRecords
                            [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                            .party[j]
                    ),
                    FALSE,
                );
            }
            j += 1;
        }
        return;
    } else {
        for i in (firstMonId as i32)..(firstMonId as i32 + FRONTIER_PARTY_SIZE) {
            CreateApprenticeMon(
                crate::gl!(&gEnemyParty[i]),
                crate::gl!(
                    &(crate::save_blocks::save2()).apprentices
                        [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                ),
                i as u8 - firstMonId,
            );
        }
        return;
    }
    let mut bfMonCount: u8 = 0;
    while *monSet.at(bfMonCount) != 0xFFFF {
        bfMonCount += 1;
    }
    i = 0;
    let otID: u32 = Random() as u32 | (Random() as u32) << 16;
    while i != monCount as i32 {
        let monId: u16 = *monSet.at(rem_i32(Random() as i32, bfMonCount as i32));
        if (level == FRONTIER_MAX_LEVEL_50 || level == 20) && monId > FRONTIER_MONS_HIGH_TIER {
            continue;
        }
        j = 0;
        while j < i + firstMonId as i32 {
            if GetMonData3(
                crate::gl!(&gEnemyParty[j]),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) == (*gFacilityTrainerMons.link().at(monId)).species as u32
            {
                break;
            }
            j += 1;
        }
        if j != i + firstMonId as i32 {
            continue;
        }
        j = 0;
        while j < i + firstMonId as i32 {
            if GetMonData3(
                crate::gl!(&gEnemyParty[j]),
                MON_DATA_HELD_ITEM,
                crate::global::Link::NULL,
            ) != ITEM_NONE as u32
                && GetMonData3(
                    crate::gl!(&gEnemyParty[j]),
                    MON_DATA_HELD_ITEM,
                    crate::global::Link::NULL,
                ) == gBattleFrontierHeldItems
                    [(*gFacilityTrainerMons.link().at(monId)).itemTableId]
                    as u32
            {
                break;
            }
            j += 1;
        }
        if j != i + firstMonId as i32 {
            continue;
        }
        j = 0;
        while j < i {
            if chosenMonIndices[j] == monId {
                break;
            }
            j += 1;
        }
        if j != i {
            continue;
        }
        chosenMonIndices[i] = monId;
        CreateMonWithEVSpreadNatureOTID(
            {
                let gl_i0 = i + firstMonId as i32;
                crate::gl!(&gEnemyParty[gl_i0])
            },
            (*gFacilityTrainerMons.link().at(monId)).species,
            level,
            (*gFacilityTrainerMons.link().at(monId)).nature,
            fixedIV,
            (*gFacilityTrainerMons.link().at(monId)).evSpread,
            otID,
        );
        friendship = MAX_FRIENDSHIP;
        for j in 0..MAX_MON_MOVES {
            SetMonMoveSlot(
                {
                    let gl_i1 = i + firstMonId as i32;
                    crate::gl!(&gEnemyParty[gl_i1])
                },
                (*gFacilityTrainerMons.link().at(monId)).moves[j],
                j as u8,
            );
            if (*gFacilityTrainerMons.link().at(monId)).moves[j] == MOVE_FRUSTRATION {
                friendship = 0;
            }
        }
        SetMonData(
            {
                let gl_i2 = i + firstMonId as i32;
                crate::gl!(&gEnemyParty[gl_i2])
            },
            MON_DATA_FRIENDSHIP,
            crate::global::Loan::of(&mut friendship).cast(),
        );
        SetMonData(
            {
                let gl_i3 = i + firstMonId as i32;
                crate::gl!(&gEnemyParty[gl_i3])
            },
            MON_DATA_HELD_ITEM,
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((&raw const gBattleFrontierHeldItems
                            [(*gFacilityTrainerMons.link().at(monId)).itemTableId])
                            .cast_mut() as *mut c_void)
                            .cast(),
                    )
                }
            },
        );
        i += 1;
    }
}
fn Unused_CreateApprenticeMons(trainerId: u16, firstMonId: u8) {
    let mut friendship: u8 = MAX_FRIENDSHIP;
    let mut level: u8 = 0;
    let mut fixedIV: u8 = 0;
    let apprentice: &crate::global::Global<Apprentice> =
        crate::gl!(&(crate::save_blocks::save2()).apprentices[0]);
    if crate::gl!(apprentice.numQuestions) < 5 {
        fixedIV = 6;
    } else {
        fixedIV = 9;
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) != FRONTIER_LVL_50 {
        level = FRONTIER_MAX_LEVEL_OPEN;
    } else {
        level = FRONTIER_MAX_LEVEL_50;
    }
    let mut i: i32 = 0;
    while i != FRONTIER_PARTY_SIZE {
        CreateMonWithEVSpread(
            {
                let gl_i4 = firstMonId as i32 + i;
                crate::gl!(&gEnemyParty[gl_i4])
            },
            crate::gl!(apprentice.party[i].species),
            level,
            fixedIV,
            8,
        );
        friendship = MAX_FRIENDSHIP;
        for j in 0..MAX_MON_MOVES {
            if crate::gl!(apprentice.party[i].moves[j]) == MOVE_FRUSTRATION {
                friendship = 0;
            }
        }
        SetMonData(
            {
                let gl_i5 = firstMonId as i32 + i;
                crate::gl!(&gEnemyParty[gl_i5])
            },
            MON_DATA_FRIENDSHIP,
            crate::global::Loan::of(&mut friendship).cast(),
        );
        SetMonData(
            {
                let gl_i6 = firstMonId as i32 + i;
                crate::gl!(&gEnemyParty[gl_i6])
            },
            MON_DATA_HELD_ITEM,
            crate::global::Loan::to(crate::gl!(&apprentice.party[i].item)).cast(),
        );
        i += 1;
    }
}
pub fn GetRandomFrontierMonFromSet(trainerId: u16) -> u16 {
    let level: u8 = SetFacilityPtrsGetLevel();
    let monSet: crate::global::Loan<'_, u16> = (*gFacilityTrainers.link().at(trainerId)).monSet;
    let mut numMons: u8 = 0;
    let mut monId: u32 = *monSet.at(numMons) as u32;
    while monId != 0xFFFF {
        numMons += 1;
        monId = *monSet.at(numMons) as u32;
        if monId == 0xFFFF {
            break;
        }
    }
    loop {
        monId = *monSet.at(rem_i32(Random() as i32, numMons as i32)) as u32;
        if !((level == FRONTIER_MAX_LEVEL_50 || level == 20)
            && monId > FRONTIER_MONS_HIGH_TIER as u32)
        {
            break;
        }
    }
    monId as u16
}
fn FillFactoryTrainerParty() {
    ZeroEnemyPartyMons();
    if crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) != FRONTIER_LVL_TENT {
        FillFactoryFrontierTrainerParty(gTrainerBattleOpponent_A.get(), 0);
    } else {
        FillFactoryTentTrainerParty(gTrainerBattleOpponent_A.get(), 0);
    }
}
fn FillFactoryFrontierTrainerParty(trainerId: u16, firstMonId: u8) {
    let mut i: u8 = 0;
    let mut friendship: u8 = 0;
    let mut fixedIV: u8 = 0;
    if trainerId < FRONTIER_TRAINERS_COUNT {
        let lvlMode: u8 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
        let battleMode: u8 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u8;
        let challengeNum: u8 =
            (crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][0])
                as i32
                / 7) as u8;
        if crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) < 6 {
            fixedIV = GetFactoryMonFixedIV(challengeNum, FALSE);
        } else {
            fixedIV = GetFactoryMonFixedIV(challengeNum, TRUE);
        }
    } else if trainerId == TRAINER_EREADER {
        i = firstMonId;
        while (i as i32) < firstMonId as i32 + FRONTIER_PARTY_SIZE {
            CreateBattleTowerMon(
                crate::gl!(&gEnemyParty[i]),
                crate::gl!(
                    &(crate::save_blocks::save2()).frontier.ereaderTrainer.party
                        [i as i32 - firstMonId as i32]
                ),
            );
            i += 1;
        }
        return;
    } else if trainerId == TRAINER_FRONTIER_BRAIN {
        FillFactoryBrainParty();
        return;
    } else {
        fixedIV = MAX_PER_STAT_IVS;
    }
    let level: u8 = SetFacilityPtrsGetLevel();
    let otID: u32 = crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u32
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32) << 8
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32) << 16
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32) << 24;
    for i in 0..(FRONTIER_PARTY_SIZE as u8) {
        let monId: u16 = crate::gl!(gFrontierTempParty[i]);
        CreateMonWithEVSpreadNatureOTID(
            {
                let gl_i7 = firstMonId as i32 + i as i32;
                crate::gl!(&gEnemyParty[gl_i7])
            },
            (*gFacilityTrainerMons.link().at(monId)).species,
            level,
            (*gFacilityTrainerMons.link().at(monId)).nature,
            fixedIV,
            (*gFacilityTrainerMons.link().at(monId)).evSpread,
            otID,
        );
        friendship = 0;
        for j in 0..(MAX_MON_MOVES as u8) {
            SetMonMoveAvoidReturn(
                {
                    let gl_i8 = firstMonId as i32 + i as i32;
                    crate::gl!(&gEnemyParty[gl_i8])
                },
                (*gFacilityTrainerMons.link().at(monId)).moves[j],
                j,
            );
        }
        SetMonData(
            {
                let gl_i9 = firstMonId as i32 + i as i32;
                crate::gl!(&gEnemyParty[gl_i9])
            },
            MON_DATA_FRIENDSHIP,
            crate::global::Loan::of(&mut friendship).cast(),
        );
        SetMonData(
            {
                let gl_i10 = firstMonId as i32 + i as i32;
                crate::gl!(&gEnemyParty[gl_i10])
            },
            MON_DATA_HELD_ITEM,
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((&raw const gBattleFrontierHeldItems
                            [(*gFacilityTrainerMons.link().at(monId)).itemTableId])
                            .cast_mut() as *mut c_void)
                            .cast(),
                    )
                }
            },
        );
    }
}
fn FillFactoryTentTrainerParty(trainerId: u16, firstMonId: u8) {
    let mut friendship: u8 = 0;
    let level: u8 = TENT_MIN_LEVEL;
    let fixedIV: u8 = 0;
    let otID: u32 = crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u32
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32) << 8
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32) << 16
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32) << 24;
    for i in 0..(FRONTIER_PARTY_SIZE as u8) {
        let monId: u16 = crate::gl!(gFrontierTempParty[i]);
        CreateMonWithEVSpreadNatureOTID(
            {
                let gl_i11 = firstMonId as i32 + i as i32;
                crate::gl!(&gEnemyParty[gl_i11])
            },
            (*gFacilityTrainerMons.link().at(monId)).species,
            level,
            (*gFacilityTrainerMons.link().at(monId)).nature,
            fixedIV,
            (*gFacilityTrainerMons.link().at(monId)).evSpread,
            otID,
        );
        friendship = 0;
        for j in 0..(MAX_MON_MOVES as u8) {
            SetMonMoveAvoidReturn(
                {
                    let gl_i12 = firstMonId as i32 + i as i32;
                    crate::gl!(&gEnemyParty[gl_i12])
                },
                (*gFacilityTrainerMons.link().at(monId)).moves[j],
                j,
            );
            if (*gFacilityTrainerMons.link().at(monId)).moves[j] == MOVE_FRUSTRATION {
                friendship = 0;
            }
        }
        SetMonData(
            {
                let gl_i13 = firstMonId as i32 + i as i32;
                crate::gl!(&gEnemyParty[gl_i13])
            },
            MON_DATA_FRIENDSHIP,
            crate::global::Loan::of(&mut friendship).cast(),
        );
        SetMonData(
            {
                let gl_i14 = firstMonId as i32 + i as i32;
                crate::gl!(&gEnemyParty[gl_i14])
            },
            MON_DATA_HELD_ITEM,
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((&raw const gBattleFrontierHeldItems
                            [(*gFacilityTrainerMons.link().at(monId)).itemTableId])
                            .cast_mut() as *mut c_void)
                            .cast(),
                    )
                }
            },
        );
    }
}
#[unsafe(no_mangle)]
pub fn FrontierSpeechToString(words: crate::global::Loan<'_, u16>) {
    ConvertEasyChatWordsToString(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        words,
        3,
        2,
    );
    if GetStringWidth(
        FONT_NORMAL,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        -1,
    ) > 204
    {
        let mut i: i32 = 0;
        ConvertEasyChatWordsToString(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            words,
            2,
            3,
        );
        while crate::gl!(
            gStringVar4[{
                let t1 = i;
                i += 1;
                t1
            }]
        ) != CHAR_NEWLINE
        {}
        while crate::gl!(gStringVar4[i]) != CHAR_NEWLINE {
            i += 1;
        }
        crate::gl!(gStringVar4[i] = CHAR_PROMPT_SCROLL);
    }
}
pub(crate) fn GetOpponentIntroSpeech() {
    let mut trainerId: u16 = 0;
    SetFacilityPtrsGetLevel();
    if gSpecialVar_0x8005.get() != 0 {
        trainerId = gTrainerBattleOpponent_B.get();
    } else {
        trainerId = gTrainerBattleOpponent_A.get();
    }
    if trainerId == TRAINER_EREADER {
        FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .greeting[0]
        )));
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
            &(gFacilityTrainers.link().at(trainerId).r()).speechBefore[0]
        )));
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.towerRecords
                [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .greeting[0]
        )));
    } else {
        BufferApprenticeChallengeText(trainerId as u8 - TRAINER_RECORD_MIXING_APPRENTICE as u8);
    }
}
pub(crate) fn HandleSpecialTrainerBattleEnd() {
    RecordedBattle_SaveBattleOutcome();
    match crate::gl!(gBattleScripting.specialTrainerBattleType) {
        SPECIAL_BATTLE_TOWER
        | SPECIAL_BATTLE_DOME
        | SPECIAL_BATTLE_PALACE
        | SPECIAL_BATTLE_ARENA
        | SPECIAL_BATTLE_FACTORY
        | SPECIAL_BATTLE_PIKE_SINGLE
        | SPECIAL_BATTLE_PIKE_DOUBLE
        | SPECIAL_BATTLE_PYRAMID => {
            if crate::gl!((crate::save_blocks::save2()).frontier.battlesCount) < 0xFFFFFF {
                crate::gl!((crate::save_blocks::save2()).frontier.battlesCount += 1);
                if crate::gl!((crate::save_blocks::save2()).frontier.battlesCount) % 20 == 0 {
                    UpdateGymLeaderRematch();
                }
            } else {
                crate::gl!((crate::save_blocks::save2()).frontier.battlesCount = 0xFFFFFF);
            }
        }
        SPECIAL_BATTLE_SECRET_BASE => {
            for i in 0..PARTY_SIZE {
                let mut itemBefore: u16 = GetMonData2(
                    crate::gl!(&(crate::save_blocks::save1()).playerParty[i]),
                    MON_DATA_HELD_ITEM,
                ) as u16;
                SetMonData(
                    crate::gl!(&gPlayerParty[i]),
                    MON_DATA_HELD_ITEM,
                    crate::global::Loan::of(&mut itemBefore).cast(),
                );
            }
        }
        SPECIAL_BATTLE_EREADER => {
            CopyEReaderTrainerFarewellMessage();
        }
        _ => {}
    }
    SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
}
pub(crate) fn Task_StartBattleAfterTransition(taskId: u8) {
    if IsBattleTransitionDone() == TRUE {
        crate::gl!(gMain.savedCallback = Some(HandleSpecialTrainerBattleEnd));
        SetMainCallback2(Some(CB2_InitBattle));
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn DoSpecialTrainerBattle() {
    crate::gl!(gBattleScripting.specialTrainerBattleType = gSpecialVar_0x8004.get() as u8);
    match crate::ffi::gSpecialVar_0x8004.get() {
        0 => {
            gBattleTypeFlags.set(264);
            match VarGet(VAR_FRONTIER_BATTLE_MODE) {
                0 => {
                    FillFrontierTrainerParty(FRONTIER_PARTY_SIZE as u8);
                }
                FRONTIER_MODE_DOUBLES => {
                    FillFrontierTrainerParty(FRONTIER_DOUBLES_PARTY_SIZE);
                    gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_DOUBLE));
                }
                FRONTIER_MODE_MULTIS => {
                    FillFrontierTrainersParties(FRONTIER_MULTI_PARTY_SIZE as u8);
                    gPartnerTrainerId.set(crate::gl!(
                        (crate::save_blocks::save2()).frontier.trainerIds[17]
                    ));
                    FillPartnerParty(gPartnerTrainerId.get());
                    gBattleTypeFlags.set(gBattleTypeFlags.get() | (0x408041));
                }
                FRONTIER_MODE_LINK_MULTIS => {
                    gBattleTypeFlags.set(gBattleTypeFlags.get() | (0x800043));
                    FillFrontierTrainersParties(FRONTIER_MULTI_PARTY_SIZE as u8);
                }
                _ => {}
            }
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_TOWER));
        }
        1 => {
            for i in 0..PARTY_SIZE {
                let mut itemBefore: u16 =
                    GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HELD_ITEM) as u16;
                SetMonData(
                    crate::gl!(&(crate::save_blocks::save1()).playerParty[i]),
                    MON_DATA_HELD_ITEM,
                    crate::global::Loan::of(&mut itemBefore).cast(),
                );
            }
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(
                B_TRANSITION_GROUP_SECRET_BASE,
            ));
        }
        2 => {
            ZeroEnemyPartyMons();
            for i in 0..3i32 {
                CreateBattleTowerMon(
                    crate::gl!(&gEnemyParty[i]),
                    crate::gl!(&(crate::save_blocks::save2()).frontier.ereaderTrainer.party[i]),
                );
            }
            gBattleTypeFlags.set(2056);
            gTrainerBattleOpponent_A.set(0);
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_E_READER));
        }
        3 => {
            gBattleTypeFlags.set(0x10008);
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_DOUBLE));
            }
            if gTrainerBattleOpponent_A.get() == TRAINER_FRONTIER_BRAIN {
                FillFrontierTrainerParty(DOME_BATTLE_PARTY_SIZE as u8);
            }
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            CreateTask_PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_DOME));
        }
        4 => {
            gBattleTypeFlags.set(0x20008);
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_DOUBLE));
            }
            if crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) != FRONTIER_LVL_TENT {
                FillFrontierTrainerParty(FRONTIER_PARTY_SIZE as u8);
            } else {
                FillTentTrainerParty(FRONTIER_PARTY_SIZE as u8);
            }
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_PALACE));
        }
        5 => {
            gBattleTypeFlags.set(0x40008);
            if crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) != FRONTIER_LVL_TENT {
                FillFrontierTrainerParty(FRONTIER_PARTY_SIZE as u8);
            } else {
                FillTentTrainerParty(FRONTIER_PARTY_SIZE as u8);
            }
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_ARENA));
        }
        6 => {
            gBattleTypeFlags.set(0x80008);
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_DOUBLE));
            }
            FillFactoryTrainerParty();
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_FACTORY));
        }
        7 => {
            gBattleTypeFlags.set(264);
            FillFrontierTrainerParty(FRONTIER_PARTY_SIZE as u8);
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_PIKE));
        }
        10 => {
            gBattleTypeFlags.set(0x200008);
            FillFrontierTrainerParty(FRONTIER_PARTY_SIZE as u8);
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_PYRAMID));
        }
        9 => {
            gBattleTypeFlags.set(33033);
            FillFrontierTrainersParties(1);
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_PIKE));
        }
        SPECIAL_BATTLE_STEVEN => {
            gBattleTypeFlags.set(0x408049);
            FillPartnerParty(TRAINER_STEVEN_PARTNER);
            gApproachingTrainerId.set(0);
            BattleSetup_ConfigureTrainerBattle(
                crate::label!(MossdeepCity_SpaceCenter_2F_EventScript_MaxieTrainer)
                    .cast::<u8>()
                    .link()
                    .at(1),
            );
            gApproachingTrainerId.set(1);
            BattleSetup_ConfigureTrainerBattle(
                crate::label!(MossdeepCity_SpaceCenter_2F_EventScript_TabithaTrainer)
                    .cast::<u8>()
                    .link()
                    .at(1),
            );
            gPartnerTrainerId.set(TRAINER_STEVEN_PARTNER);
            CreateTask(Some(Task_StartBattleAfterTransition), 1);
            PlayMapChosenOrBattleBGM(0);
            BattleTransition_StartOnField(B_TRANSITION_MAGMA);
        }
        _ => {}
    }
}
fn SaveCurrentWinStreak() {
    let lvlMode: u8 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    let battleMode: u8 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u8;
    let winStreak: u16 = GetCurrentBattleTowerWinStreak(lvlMode, battleMode);
    if crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode])
        < winStreak
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode] = winStreak
        );
    }
}
fn SaveBattleTowerRecord() {
    let mut lvlMode: u8 = 0;
    let mut class: u8 = 0;
    let playerRecord: &crate::global::Global<EmeraldBattleTowerRecord> =
        crate::gl!(&(crate::save_blocks::save2()).frontier.towerPlayer);
    ClearBattleTowerRecord(crate::global::Loan::to(playerRecord));
    lvlMode = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    let battleMode: u8 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u8;
    if crate::gl!((crate::save_blocks::save2()).playerGender) != MALE {
        class = gTowerFemaleFacilityClasses[(crate::gl!(
            (crate::save_blocks::save2()).playerTrainerId[0]
        ) as u32
            + crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32
            + crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32
            + crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32)
            % 20];
    } else {
        class =
            gTowerMaleFacilityClasses[(crate::gl!((crate::save_blocks::save2()).playerTrainerId[0])
                as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32)
                % 30];
    }
    crate::gl!(playerRecord.lvlMode = lvlMode);
    crate::gl!(playerRecord.facilityClass = class);
    CopyTrainerId(
        crate::global::Loan::to(crate::gl!(&playerRecord.trainerId[0])),
        crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).playerTrainerId[0]
        )),
    );
    StringCopy_PlayerName(
        crate::global::Loan::to(crate::gl!(&playerRecord.name[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    crate::gl!(playerRecord.winStreak = GetCurrentBattleTowerWinStreak(lvlMode, battleMode));
    for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
        crate::gl!(
            playerRecord.greeting[i] =
                crate::gl!((crate::save_blocks::save1()).easyChatBattleStart[i])
        );
        crate::gl!(
            playerRecord.speechWon[i] =
                crate::gl!((crate::save_blocks::save1()).easyChatBattleWon[i])
        );
        crate::gl!(
            playerRecord.speechLost[i] =
                crate::gl!((crate::save_blocks::save1()).easyChatBattleLost[i])
        );
    }
    let mut i: i32 = 0;
    while i
        < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
            3
        } else {
            if 4 >= 2 { 4 } else { 2 }
        })
    {
        if crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) != 0 {
            ConvertPokemonToBattleTowerPokemon(
                crate::gl!(
                    &gPlayerParty[crate::gl!(
                        (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                    ) as i32
                        - 1]
                ),
                crate::gl!(&playerRecord.party[i]),
            );
        }
        i += 1;
    }
    crate::gl!(playerRecord.language = gGameLanguage);
    CalcEmeraldBattleTowerChecksum(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.towerPlayer
    )));
    SaveCurrentWinStreak();
}
pub(crate) fn SaveTowerChallenge() {
    let lvlMode: u16 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u16;
    let battleMode: u16 = VarGet(VAR_FRONTIER_BATTLE_MODE);
    let challengeNum: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode])
            as i32
            / 7;
    if gSpecialVar_0x8005.get() == 0
        && (challengeNum > 1
            || crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) != 0)
    {
        SaveBattleTowerRecord();
    }
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveGameFrontier();
}
pub(crate) fn BattleTowerNop1() {}
pub(crate) fn BattleTowerNop2() {}
fn GetApprenticeMultiPartnerParty(trainerId: u16) {
    let mut validSpecies: CArray<u32, 3> = zeroed();
    let species1: u16 = GetMonData3(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) as u16;
    let species2: u16 = GetMonData3(
        crate::gl!(&gPlayerParty[1]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) as u16;
    let mut count: i32 = 0;
    for i in 0..MULTI_PARTY_SIZE {
        let apprenticeSpecies: u16 = crate::gl!(
            (crate::save_blocks::save2()).apprentices
                [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                .party[i]
                .species
        );
        if apprenticeSpecies != species1 && apprenticeSpecies != species2 {
            validSpecies[count] = i as u32;
            count += 1;
        }
    }
    crate::gl!(gFrontierTempParty[0] = validSpecies[rem_i32(Random() as i32, count)] as u16);
    loop {
        crate::gl!(gFrontierTempParty[1] = validSpecies[rem_i32(Random() as i32, count)] as u16);
        if crate::gl!(gFrontierTempParty[0]) != crate::gl!(gFrontierTempParty[1]) {
            break;
        }
    }
}
fn GetRecordMixFriendMultiPartnerParty(trainerId: u16) {
    let mut validSpecies: CArray<u32, 3> = zeroed();
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let species1: u16 = GetMonData3(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) as u16;
    let species2: u16 = GetMonData3(
        crate::gl!(&gPlayerParty[1]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) as u16;
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    while i
        < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
            3
        } else {
            if 4 >= 2 { 4 } else { 2 }
        })
    {
        if crate::gl!(
            (crate::save_blocks::save2()).frontier.towerRecords
                [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                .party[i]
                .species
        ) != species1
            && crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .party[i]
                    .species
            ) != species2
            && crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .party[i]
                    .level
            ) <= GetFrontierEnemyMonLevel(lvlMode as u8)
            && crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .party[i]
                    .species
            ) != SPECIES_NONE
        {
            validSpecies[count] = i as u32;
            count += 1;
        }
        i += 1;
    }
    crate::gl!(gFrontierTempParty[2] = validSpecies[rem_i32(Random() as i32, count)] as u16);
    loop {
        crate::gl!(gFrontierTempParty[3] = validSpecies[rem_i32(Random() as i32, count)] as u16);
        if crate::gl!(gFrontierTempParty[2]) != crate::gl!(gFrontierTempParty[3]) {
            break;
        }
    }
}
pub(crate) fn LoadMultiPartnerCandidatesData() {
    let mut i: i32 = 0;
    let mut k: i32 = 0;
    let mut spArray: CArray<u32, 5> = zeroed();
    let mut trainerId: u16 = 0;
    let mut monId: u16 = 0;
    let mut lvlMode: u32 = 0;
    let objEventTemplates: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).objectEventTemplates[0]),
    );
    lvlMode = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    let challengeNum: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode])
            as i32
            / 7;
    let species1: u32 = GetMonData3(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    );
    let species2: u32 = GetMonData3(
        crate::gl!(&gPlayerParty[1]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    );
    let level: u32 = SetFacilityPtrsGetLevel() as u32;
    let mut j: i32 = 0;
    loop {
        loop {
            trainerId = GetRandomScaledFrontierTrainerId(challengeNum as u8, 0);
            i = 0;
            while i < j {
                if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == trainerId {
                    break;
                }
                if (*gFacilityTrainers.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[i]
                )))
                .facilityClass
                    == (*gFacilityTrainers.link().at(trainerId)).facilityClass
                {
                    break;
                }
                i += 1;
            }
            if i == j {
                break;
            }
        }
        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[j] = trainerId);
        j += 1;
        if j >= 6 {
            break;
        }
    }
    let mut r10: i32 = 8;
    for i in 0..6i32 {
        trainerId = crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]);
        (*objEventTemplates.at(i + 1)).graphicsId = GetBattleFacilityTrainerGfxId(trainerId);
        for j in 0..2i32 {
            loop {
                monId = GetRandomFrontierMonFromSet(trainerId);
                if j % 2 != 0
                    && (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.trainerIds[r10 - 1]
                    )))
                    .itemTableId
                        == (*gFacilityTrainerMons.link().at(monId)).itemTableId
                {
                    continue;
                }
                k = 8;
                while k < r10 {
                    if (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.trainerIds[k]
                    )))
                    .species
                        == (*gFacilityTrainerMons.link().at(monId)).species
                    {
                        break;
                    }
                    if species1 == (*gFacilityTrainerMons.link().at(monId)).species as u32 {
                        break;
                    }
                    if species2 == (*gFacilityTrainerMons.link().at(monId)).species as u32 {
                        break;
                    }
                    k += 1;
                }
                if k == r10 {
                    break;
                }
            }
            crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[r10] = monId);
            r10 += 1;
        }
    }
    r10 = 0;
    ValidateApprenticesChecksums();
    i = 0;
    while i < APPRENTICE_COUNT {
        if crate::gl!((crate::save_blocks::save2()).apprentices[i].lvlMode()) != 0
            && sApprenticeChallengeThreshold
                [crate::gl!((crate::save_blocks::save2()).apprentices[i].numQuestions)]
                as i32
                / 7
                <= challengeNum
            && crate::gl!((crate::save_blocks::save2()).apprentices[i].lvlMode()) as u32 - 1
                == lvlMode
        {
            k = 0;
            for j in 0..MULTI_PARTY_SIZE {
                if species1
                    != crate::gl!((crate::save_blocks::save2()).apprentices[i].party[j].species)
                        as u32
                    && species2
                        != crate::gl!((crate::save_blocks::save2()).apprentices[i].party[j].species)
                            as u32
                {
                    k += 1;
                }
            }
            if k > 2 {
                spArray[r10] = i as u32 + TRAINER_RECORD_MIXING_APPRENTICE as u32;
                r10 += 1;
            }
        }
        i += 1;
    }
    if r10 != 0 {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds[6] =
                spArray[rem_i32(Random() as i32, r10)] as u16
        );
        (*objEventTemplates.at(7)).graphicsId = GetBattleFacilityTrainerGfxId(crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds[6]
        ));
        FlagClear(FLAG_HIDE_BATTLE_TOWER_MULTI_BATTLE_PARTNER_ALT_1);
        GetApprenticeMultiPartnerParty(crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds[6]
        ));
    }
    r10 = 0;
    for i in 0..BATTLE_TOWER_RECORD_COUNT {
        let record: crate::global::Loan<'_, u32> = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.towerRecords[i]
        ))
        .cast();
        let mut recordHasData: u32 = 0;
        let mut checksum: u32 = 0;
        j = 0;
        while j < 58 {
            recordHasData |= *record.at(j);
            checksum += *record.at(j);
            j += 1;
        }
        if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].winStreak) as i32 / 7
            <= challengeNum
            && crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].lvlMode) as u32
                == lvlMode
            && recordHasData != 0
            && crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].checksum)
                == checksum
        {
            k = 0;
            j = 0;
            while j
                < (if 3 >= (if 4 >= 2 { 4 } else { 2 }) {
                    3
                } else {
                    if 4 >= 2 { 4 } else { 2 }
                })
            {
                if species1
                    != crate::gl!(
                        (crate::save_blocks::save2()).frontier.towerRecords[i].party[j].species
                    ) as u32
                    && species2
                        != crate::gl!(
                            (crate::save_blocks::save2()).frontier.towerRecords[i].party[j].species
                        ) as u32
                    && crate::gl!(
                        (crate::save_blocks::save2()).frontier.towerRecords[i].party[j].level
                    ) <= GetFrontierEnemyMonLevel(lvlMode as u8)
                    && crate::gl!(
                        (crate::save_blocks::save2()).frontier.towerRecords[i].party[j].species
                    ) != SPECIES_NONE
                {
                    k += 1;
                }
                j += 1;
            }
            if k > 1 {
                spArray[r10] = i as u32 + TRAINER_RECORD_MIXING_FRIEND as u32;
                r10 += 1;
            }
        }
    }
    if r10 != 0 {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds[7] =
                spArray[rem_i32(Random() as i32, r10)] as u16
        );
        (*objEventTemplates.at(8)).graphicsId = GetBattleFacilityTrainerGfxId(crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds[7]
        ));
        FlagClear(FLAG_HIDE_BATTLE_TOWER_MULTI_BATTLE_PARTNER_ALT_2);
        GetRecordMixFriendMultiPartnerParty(crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds[7]
        ));
    }
}
fn GetPotentialPartnerMoveAndSpecies(trainerId: u16, monId: u16) {
    let mut r#move: u16 = MOVE_NONE;
    let mut species: u16 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId != TRAINER_EREADER {
        if trainerId < FRONTIER_TRAINERS_COUNT {
            r#move = (*gFacilityTrainerMons.link().at(monId)).moves[0];
            species = (*gFacilityTrainerMons.link().at(monId)).species;
        } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
            r#move = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .party[{
                    let gl_i0 = gSpecialVar_0x8005.get() as i32 + 1;
                    crate::gl!(gFrontierTempParty[gl_i0])
                }]
                .moves[0]
            );
            species = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .party[{
                    let gl_i1 = gSpecialVar_0x8005.get() as i32 + 1;
                    crate::gl!(gFrontierTempParty[gl_i1])
                }]
                .species
            );
        } else {
            r#move = crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .party[{
                    let gl_i2 = gSpecialVar_0x8005.get() as i32 - 1;
                    crate::gl!(gFrontierTempParty[gl_i2])
                }]
                .moves[0]
            );
            species = crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .party[{
                    let gl_i3 = gSpecialVar_0x8005.get() as i32 - 1;
                    crate::gl!(gFrontierTempParty[gl_i3])
                }]
                .species
            );
            let mut i: i32 = 0;
            while i < PLAYER_NAME_LENGTH {
                crate::gl!(
                    gStringVar3[i] = crate::gl!(
                        (crate::save_blocks::save2()).apprentices
                            [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                            .playerName[i]
                    )
                );
                i += 1;
            }
            crate::gl!(gStringVar3[i] = EOS);
            ConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::gl!(
                    (crate::save_blocks::save2()).apprentices
                        [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                        .language
                ),
            );
        }
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[r#move],
        ),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species],
        ),
    );
}
pub(crate) fn ShowPartnerCandidateMessage() {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut monId: i32 = 0;
    let level: i32 = SetFacilityPtrsGetLevel() as i32;
    let winStreak: u16 = GetCurrentFacilityWinStreak() as u16;
    let challengeNum: i32 = winStreak as i32 / 7;
    let k: i32 = gSpecialVar_LastTalked.get() as i32 - 2;
    let trainerId: i32 = crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[k]) as i32;
    let mut partnerId: i32 = 0;
    while partnerId < 50 {
        if sPartnerTrainerTextTables[partnerId].facilityClass
            == GetFrontierTrainerFacilityClass(trainerId as u16) as u32
        {
            break;
        }
        partnerId += 1;
    }
    match crate::ffi::gSpecialVar_0x8005.get() {
        PARTNER_MSGID_INTRO => {
            if trainerId == TRAINER_EREADER as i32 {
                return;
            }
            if trainerId < FRONTIER_TRAINERS_COUNT as i32 {
                GetFrontierTrainerName(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    trainerId as u16,
                );
            } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE {
                GetFrontierTrainerName(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    trainerId as u16,
                );
            } else {
                let mut i: i32 = 0;
                while i < PLAYER_NAME_LENGTH {
                    crate::gl!(
                        gStringVar1[i] = crate::gl!(
                            (crate::save_blocks::save2()).apprentices
                                [trainerId - TRAINER_RECORD_MIXING_APPRENTICE]
                                .playerName[i]
                        )
                    );
                    i += 1;
                }
                crate::gl!(gStringVar1[i] = EOS);
                ConvertInternationalString(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!(
                        (crate::save_blocks::save2()).apprentices
                            [trainerId - TRAINER_RECORD_MIXING_APPRENTICE]
                            .language
                    ),
                );
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::gl!(
                        (crate::save_blocks::save2()).apprentices
                            [trainerId - TRAINER_RECORD_MIXING_APPRENTICE]
                            .number
                    ) as i32,
                    STR_CONV_MODE_LEFT_ALIGN,
                    3,
                );
                GetFrontierTrainerName(
                    crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                    trainerId as u16,
                );
            }
        }
        PARTNER_MSGID_MON1 => {
            monId = crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[8 + k * 2]) as i32;
            GetPotentialPartnerMoveAndSpecies(trainerId as u16, monId as u16);
        }
        PARTNER_MSGID_MON2_ASK => {
            monId = crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[9 + k * 2]) as i32;
            GetPotentialPartnerMoveAndSpecies(trainerId as u16, monId as u16);
        }
        PARTNER_MSGID_ACCEPT => {
            gPartnerTrainerId.set(trainerId as u16);
            if trainerId < FRONTIER_TRAINERS_COUNT as i32 {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[18] =
                        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[8 + k * 2])
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[19] =
                        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[9 + k * 2])
                );
            } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[18] =
                        crate::gl!(gFrontierTempParty[2])
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[19] =
                        crate::gl!(gFrontierTempParty[3])
                );
            } else {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[18] =
                        crate::gl!(gFrontierTempParty[0])
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[19] =
                        crate::gl!(gFrontierTempParty[1])
                );
            }
            for k in 0..14i32 {
                loop {
                    i = GetRandomScaledFrontierTrainerId(challengeNum as u8, (k / 2) as u8) as i32;
                    if gPartnerTrainerId.get() as i32 == i {
                        continue;
                    }
                    j = 0;
                    while j < k {
                        if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[j]) as i32
                            == i
                        {
                            break;
                        }
                        j += 1;
                    }
                    if j == k {
                        break;
                    }
                }
                crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[k] = i as u16);
            }
            crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[17] = trainerId as u16);
        }
        PARTNER_MSGID_REJECT => {}
        _ => {}
    }
    if trainerId == TRAINER_EREADER as i32 {
        return;
    }
    if trainerId < FRONTIER_TRAINERS_COUNT as i32 {
        ShowFieldMessage(
            (*sPartnerTrainerTextTables[partnerId]
                .strings
                .at(crate::ffi::gSpecialVar_0x8005.get()))
            .rom(),
        );
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE {
        ShowFieldMessage(
            (*sPartnerTrainerTextTables[partnerId]
                .strings
                .at(crate::ffi::gSpecialVar_0x8005.get()))
            .rom(),
        );
    } else {
        let apprenticeId: u8 = crate::gl!(
            (crate::save_blocks::save2()).apprentices[trainerId - TRAINER_RECORD_MIXING_APPRENTICE]
                .id()
        );
        ShowFieldMessage(
            (*sPartnerApprenticeTextTables[apprenticeId].at(crate::ffi::gSpecialVar_0x8005.get()))
                .rom(),
        );
    }
}
pub(crate) fn LoadLinkMultiOpponentsData() {
    let mut challengeNum: i32 = 0;
    let mut j: i32 = 0;
    let mut trainerId: i32 = 0;
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    let battleNum: u32 =
        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as u32;
    GetMultiplayerId();
    match crate::ffi::gSpecialVar_Result.get() {
        0 => {
            if battleMode == FRONTIER_MODE_LINK_MULTIS as u32 {
                challengeNum = crate::gl!(
                    (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
                ) as i32
                    / 7;
                if IsLinkTaskFinished() != 0 {
                    SendBlock(
                        BitmaskAllOtherLinkPlayers(),
                        {
                            unsafe {
                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                crate::global::Link::new(
                                    (&raw mut challengeNum as *mut c_void).cast(),
                                )
                            }
                        },
                        4,
                    );
                    gSpecialVar_Result.set(1);
                }
            } else {
                gSpecialVar_Result.set(6);
            }
        }
        1 => {
            if GetBlockReceivedStatus() as i32 & 3 == 3 {
                ResetBlockReceivedFlags();
                if crate::gl!(gBlockRecvBuffer[0][0]) > crate::gl!(gBlockRecvBuffer[1][0]) {
                    challengeNum = crate::gl!(gBlockRecvBuffer[0][0]) as i32;
                } else {
                    challengeNum = crate::gl!(gBlockRecvBuffer[1][0]) as i32;
                }
                for i in 0..14i32 {
                    loop {
                        trainerId =
                            GetRandomScaledFrontierTrainerId(challengeNum as u8, (i / 2) as u8)
                                as i32;
                        j = 0;
                        while j < i {
                            if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[j])
                                as i32
                                == trainerId
                            {
                                break;
                            }
                            j += 1;
                        }
                        if i == j {
                            break;
                        }
                    }
                    if i == j {
                        crate::gl!(
                            (crate::save_blocks::save2()).frontier.trainerIds[i] = trainerId as u16
                        );
                    }
                }
                gSpecialVar_Result.set(2);
            }
        }
        2 => {
            if IsLinkTaskFinished() != 0 {
                SendBlock(
                    BitmaskAllOtherLinkPlayers(),
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).frontier.trainerIds
                    ))
                    .cast(),
                    40,
                );
                gSpecialVar_Result.set(3);
            }
        }
        3 => {
            if GetBlockReceivedStatus() as i32 & 3 == 3 {
                ResetBlockReceivedFlags();
                crate::c::copy(
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).frontier.trainerIds
                    ))
                    .cast::<u8>(),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[0])).cast::<u8>(),
                    40,
                );
                gTrainerBattleOpponent_A.set(crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[battleNum * 2]
                ));
                gTrainerBattleOpponent_B.set(crate::gl!(
                    (crate::save_blocks::save2()).frontier.trainerIds[battleNum * 2 + 1]
                ));
                SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
                SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_B.get(), 1);
                if gReceivedRemoteLinkPlayers.get() != 0 && gWirelessCommType.get() == 0 {
                    gSpecialVar_Result.set(4);
                } else {
                    gSpecialVar_Result.set(6);
                }
            }
        }
        4 => {
            SetCloseLinkCallback();
            gSpecialVar_Result.set(5);
        }
        5 => {
            if gReceivedRemoteLinkPlayers.get() == 0 {
                gSpecialVar_Result.set(6);
            }
        }
        6 => {}
        _ => {}
    }
}
pub(crate) fn TowerTryCloseLink() {
    if gWirelessCommType.get() != 0 {
        SetCloseLinkCallback();
    }
}
pub(crate) fn SetMultiPartnerGfx() {
    SetBattleFacilityTrainerGfxId(
        crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[17]),
        0xF,
    );
}
pub(crate) fn SetTowerInterviewData() {
    let mut text: CArray<u8, 32> = zeroed();
    if VarGet(VAR_FRONTIER_BATTLE_MODE) != FRONTIER_MODE_SINGLES as u16 {
        return;
    }
    GetFrontierTrainerName(
        crate::global::Loan::items(&mut text),
        gTrainerBattleOpponent_A.get(),
    );
    StripExtCtrlCodes(crate::global::Loan::items(&mut text));
    StringCopy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2())
                .frontier
                .towerInterview
                .opponentName[0]
        )),
        crate::global::Loan::items(&mut text).rom(),
    );
    GetBattleTowerTrainerLanguage(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2())
                .frontier
                .towerInterview
                .opponentLanguage
        )),
        gTrainerBattleOpponent_A.get(),
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .towerInterview
            .opponentSpecies = GetMonData3(
            crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[1])]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .towerInterview
            .playerSpecies = GetMonData3(
            crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[0])]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16
    );
    for i in 0..11i32 {
        crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .towerInterview
                .opponentMonNickname[i] = crate::gl!(gBattleMons[0].nickname[i])
        );
    }
    crate::gl!((crate::save_blocks::save2()).frontier.towerBattleOutcome = gBattleOutcome.get());
}
fn ValidateBattleTowerRecordChecksums() {
    let mut record: crate::global::Loan<'_, u32> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.towerPlayer
    ))
    .cast();
    let mut checksum: u32 = 0;
    let mut j: i32 = 0;
    while j < 58 {
        checksum += *record.at(j);
        j += 1;
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.towerPlayer.checksum) != checksum {
        ClearBattleTowerRecord(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.towerPlayer
        )));
    }
    for i in 0..BATTLE_TOWER_RECORD_COUNT {
        record = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.towerRecords[i]
        ))
        .cast();
        checksum = 0;
        for j in 0..58i32 {
            checksum += *record.at(j);
        }
        if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[i].checksum) != checksum {
            ClearBattleTowerRecord(crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save2()).frontier.towerRecords[i]
            )));
        }
    }
}
pub fn CalcEmeraldBattleTowerChecksum(
    mut record: crate::global::Loan<'_, EmeraldBattleTowerRecord>,
) {
    (*record).checksum = 0;
    for i in 0..58u32 {
        (*record).checksum += *record.cast::<u32>().at(i);
    }
}
pub fn CalcRubyBattleTowerChecksum(mut record: crate::global::Loan<'_, RSBattleTowerRecord>) {
    (*record).checksum = 0;
    for i in 0..40u32 {
        (*record).checksum += *record.cast::<u32>().at(i);
    }
}
fn ClearBattleTowerRecord(record: crate::global::Loan<'_, EmeraldBattleTowerRecord>) {
    for i in 0..59u32 {
        *record.cast::<u32>().at(i) = 0;
    }
}
pub fn GetCurrentBattleTowerWinStreak(lvlMode: u8, battleMode: u8) -> u16 {
    let winStreak: u16 =
        crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]);
    if winStreak > MAX_STREAK {
        return MAX_STREAK;
    } else {
        return winStreak;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetMonCountForBattleMode(battleMode: u8) -> u8 {
    let mut partySizes: CArray<u8, 4> = zeroed();
    crate::c::copy(&mut partySizes, &sBattleTowerPartySizes, 4);
    if battleMode < 4 {
        return partySizes[battleMode];
    } else {
        return FRONTIER_PARTY_SIZE as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn AwardBattleTowerRibbons() {
    let mut partyIndex: u32 = 0;
    let mut ribbons: CArray<RibbonCounter, 3> = zeroed();
    let mut ribbonType: u8 = 0;
    let lvlMode: u8 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    let battleMode: u8 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u8;
    let monCount: u8 = GetMonCountForBattleMode(battleMode);
    if lvlMode != FRONTIER_LVL_50 {
        ribbonType = MON_DATA_VICTORY_RIBBON as u8;
    } else {
        ribbonType = MON_DATA_WINNING_RIBBON as u8;
    }
    gSpecialVar_Result.set(FALSE as u16);
    if GetCurrentBattleTowerWinStreak(lvlMode, battleMode) > 55 {
        for i in 0..(monCount as i32) {
            partyIndex =
                crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) as u32 - 1;
            ribbons[i].partyIndex = partyIndex as u8;
            ribbons[i].count = 0;
            if GetMonData2(
                crate::gl!(&(crate::save_blocks::save1()).playerParty[partyIndex]),
                ribbonType as i32,
            ) == 0
            {
                gSpecialVar_Result.set(TRUE as u16);
                SetMonData(
                    crate::gl!(&(crate::save_blocks::save1()).playerParty[partyIndex]),
                    ribbonType as i32,
                    crate::global::Loan::to(&gSpecialVar_Result).cast(),
                );
                ribbons[i].count = GetRibbonCount(crate::gl!(
                    &(crate::save_blocks::save1()).playerParty[partyIndex]
                ));
            }
        }
    }
    if gSpecialVar_Result.get() != 0 {
        IncrementGameStat(GAME_STAT_RECEIVED_RIBBONS);
        for i in 1..(monCount as i32) {
            if ribbons[i].count > ribbons[0].count {
                let prevBest: RibbonCounter = ribbons[0];
                ribbons[0] = ribbons[i];
                ribbons[i] = prevBest;
            }
        }
        if ribbons[0].count > NUM_CUTIES_RIBBONS {
            TryPutSpotTheCutiesOnAir(
                crate::gl!(&(crate::save_blocks::save1()).playerParty[ribbons[0].partyIndex]),
                ribbonType,
            );
        }
    }
}
fn FillEReaderTrainerWithPlayerData() {
    let ereaderTrainer: &crate::global::Global<BattleTowerEReaderTrainer> =
        crate::gl!(&(crate::save_blocks::save2()).frontier.ereaderTrainer);
    if crate::gl!((crate::save_blocks::save2()).playerGender) != MALE {
        crate::gl!(
            ereaderTrainer.facilityClass = gTowerFemaleFacilityClasses[(crate::gl!(
                (crate::save_blocks::save2()).playerTrainerId[0]
            ) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32)
                % 20]
        );
    } else {
        crate::gl!(
            ereaderTrainer.facilityClass = gTowerMaleFacilityClasses[(crate::gl!(
                (crate::save_blocks::save2()).playerTrainerId[0]
            ) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32
                + crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32)
                % 30]
        );
    }
    CopyTrainerId(
        crate::global::Loan::to(crate::gl!(&ereaderTrainer.trainerId[0])),
        crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).playerTrainerId[0]
        )),
    );
    StringCopy_PlayerName(
        crate::global::Loan::to(crate::gl!(&ereaderTrainer.name[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    crate::gl!(ereaderTrainer.winStreak = 1);
    let mut j: i32 = 7;
    for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
        crate::gl!(
            ereaderTrainer.greeting[i] =
                crate::gl!((crate::save_blocks::save1()).easyChatBattleStart[i])
        );
        crate::gl!(ereaderTrainer.farewellPlayerLost[i] = j as u16);
        crate::gl!(ereaderTrainer.farewellPlayerWon[i] = j as u16 + 6);
        j += 1;
    }
    for i in 0..3i32 {
        ConvertPokemonToBattleTowerPokemon(
            crate::gl!(&gPlayerParty[i]),
            crate::gl!(&ereaderTrainer.party[i]),
        );
    }
    SetEReaderTrainerChecksum(crate::global::Loan::to(ereaderTrainer));
}
pub fn GetEreaderTrainerFrontSpriteId() -> u8 {
    (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gFacilityClassToPicIndex))[crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .ereaderTrainer
            .facilityClass
    )]
}
pub fn GetEreaderTrainerClassId() -> u8 {
    (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon::gFacilityClassToTrainerClass))[crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .ereaderTrainer
            .facilityClass
    )]
}
pub fn GetEreaderTrainerName(dst: crate::global::Loan<'_, u8>) {
    let mut i: i32 = 0;
    while i < 5 {
        *dst.at(i) = crate::gl!((crate::save_blocks::save2()).frontier.ereaderTrainer.name[i]);
        i += 1;
    }
    *dst.at(i) = EOS;
}
#[unsafe(no_mangle)]
pub fn ValidateEReaderTrainer() {
    let mut ereaderTrainer: crate::global::Loan<'_, BattleTowerEReaderTrainer> =
        crate::global::Link::NULL;
    gSpecialVar_Result.set(FALSE as u16);
    ereaderTrainer = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.ereaderTrainer
    ));
    let mut checksum: u32 = 0;
    for i in 0..46u32 {
        checksum |= *ereaderTrainer.cast::<u32>().at(i);
    }
    if checksum == 0 {
        gSpecialVar_Result.set(TRUE as u16);
        return;
    }
    checksum = 0;
    for i in 0..46u32 {
        checksum += *ereaderTrainer.cast::<u32>().at(i);
    }
    if crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .ereaderTrainer
            .checksum
    ) != checksum
    {
        ClearEReaderTrainer(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.ereaderTrainer
        )));
        gSpecialVar_Result.set(TRUE as u16);
    }
}
fn SetEReaderTrainerChecksum(
    mut ereaderTrainer: crate::global::Loan<'_, BattleTowerEReaderTrainer>,
) {
    (*ereaderTrainer).checksum = 0;
    for i in 0..46i32 {
        (*ereaderTrainer).checksum += *ereaderTrainer.cast::<u32>().at(i);
    }
}
pub fn ClearEReaderTrainer(ereaderTrainer: crate::global::Loan<'_, BattleTowerEReaderTrainer>) {
    for i in 0..47u32 {
        *ereaderTrainer.cast::<u32>().at(i) = 0;
    }
}
#[unsafe(no_mangle)]
pub fn CopyEReaderTrainerGreeting() {
    FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2())
            .frontier
            .ereaderTrainer
            .greeting[0]
    )));
}
fn CopyEReaderTrainerFarewellMessage() {
    if gBattleOutcome.get() == B_OUTCOME_DREW {
        crate::gl!(gStringVar4[0] = EOS);
    } else if gBattleOutcome.get() == B_OUTCOME_WON {
        FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .farewellPlayerWon[0]
        )));
    } else {
        FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2())
                .frontier
                .ereaderTrainer
                .farewellPlayerLost[0]
        )));
    }
}
#[unsafe(no_mangle)]
pub fn TryHideBattleTowerReporter() {
    if crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus) == CHALLENGE_STATUS_SAVING
    {
        HideBattleTowerReporter();
    }
    if FlagGet(FLAG_CANCEL_BATTLE_ROOM_CHALLENGE) == TRUE {
        HideBattleTowerReporter();
        FlagClear(FLAG_CANCEL_BATTLE_ROOM_CHALLENGE);
    }
}
fn FillPartnerParty(mut trainerId: u16) {
    let mut j: i32 = 0;
    let mut ivs: u32 = 0;
    let mut level: u32 = 0;
    let mut friendship: u32 = 0;
    let mut monId: u16 = 0;
    let mut otID: u32 = 0;
    let mut trainerName: CArray<u8, 8> = zeroed();
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_STEVEN_PARTNER {
        for i in 0..MULTI_PARTY_SIZE {
            loop {
                j = Random() as i32 | (Random() as i32) << 16;
                if !(IsShinyOtIdPersonality(STEVEN_OTID, j as u32) != 0
                    || sStevenMons[i].nature != GetNatureFromPersonality(j as u32))
                {
                    break;
                }
            }
            CreateMon(
                {
                    let gl_i15 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i15])
                },
                sStevenMons[i].species,
                sStevenMons[i].level,
                sStevenMons[i].fixedIV,
                TRUE,
                i as u32,
                OT_ID_PRESET,
                STEVEN_OTID,
            );
            j = 0;
            while j < PARTY_SIZE {
                SetMonData(
                    {
                        let gl_i16 = MULTI_PARTY_SIZE + i;
                        crate::gl!(&gPlayerParty[gl_i16])
                    },
                    MON_DATA_HP_EV + j,
                    crate::global::Rom::of(&sStevenMons[i].evs[j]).link().cast(),
                );
                j += 1;
            }
            j = 0;
            while j < MAX_MON_MOVES {
                SetMonMoveSlot(
                    {
                        let gl_i17 = MULTI_PARTY_SIZE + i;
                        crate::gl!(&gPlayerParty[gl_i17])
                    },
                    sStevenMons[i].moves[j],
                    j as u8,
                );
                j += 1;
            }
            SetMonData(
                {
                    let gl_i18 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i18])
                },
                MON_DATA_OT_NAME,
                {
                    crate::global::Link::first(
                        &(*crate::c::view::<CArray<Trainer, 0>, _>(
                            &crate::data::data_tables::gTrainers,
                        ))[804]
                            .trainerName,
                    )
                    .cast()
                },
            );
            j = MALE as i32;
            SetMonData(
                {
                    let gl_i19 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i19])
                },
                MON_DATA_OT_GENDER,
                crate::global::Loan::of(&mut j).cast(),
            );
            CalculateMonStats({
                let gl_i20 = MULTI_PARTY_SIZE + i;
                crate::gl!(&gPlayerParty[gl_i20])
            });
        }
    } else if trainerId == TRAINER_EREADER {
        trainerName[0] = gGameLanguage;
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        level = SetFacilityPtrsGetLevel() as u32;
        ivs = GetFrontierTrainerFixedIvs(trainerId) as u32;
        otID = Random() as u32 | (Random() as u32) << 16;
        for i in 0..FRONTIER_MULTI_PARTY_SIZE {
            monId = crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i + 18]);
            CreateMonWithEVSpreadNatureOTID(
                {
                    let gl_i21 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i21])
                },
                (*gFacilityTrainerMons.link().at(monId)).species,
                level as u8,
                (*gFacilityTrainerMons.link().at(monId)).nature,
                ivs as u8,
                (*gFacilityTrainerMons.link().at(monId)).evSpread,
                otID,
            );
            friendship = MAX_FRIENDSHIP as u32;
            j = 0;
            while j < MAX_MON_MOVES {
                SetMonMoveSlot(
                    {
                        let gl_i22 = MULTI_PARTY_SIZE + i;
                        crate::gl!(&gPlayerParty[gl_i22])
                    },
                    (*gFacilityTrainerMons.link().at(monId)).moves[j],
                    j as u8,
                );
                if (*gFacilityTrainerMons.link().at(monId)).moves[j] == MOVE_FRUSTRATION {
                    friendship = 0;
                }
                j += 1;
            }
            SetMonData(
                {
                    let gl_i23 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i23])
                },
                MON_DATA_FRIENDSHIP,
                crate::global::Loan::of(&mut friendship).cast(),
            );
            SetMonData(
                {
                    let gl_i24 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i24])
                },
                MON_DATA_HELD_ITEM,
                {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            ((&raw const gBattleFrontierHeldItems
                                [(*gFacilityTrainerMons.link().at(monId)).itemTableId])
                                .cast_mut() as *mut c_void)
                                .cast(),
                        )
                    }
                },
            );
            j = 0;
            while j < 8 {
                trainerName[j] = (*gFacilityTrainers.link().at(trainerId)).trainerName[j];
                j += 1;
            }
            SetMonData(
                {
                    let gl_i25 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i25])
                },
                MON_DATA_OT_NAME,
                crate::global::Loan::of(&mut trainerName).cast(),
            );
            j = IsFrontierTrainerFemale(trainerId) as i32;
            SetMonData(
                {
                    let gl_i26 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i26])
                },
                MON_DATA_OT_GENDER,
                crate::global::Loan::of(&mut j).cast(),
            );
        }
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        trainerId -= TRAINER_RECORD_MIXING_FRIEND as u16;
        for i in 0..FRONTIER_MULTI_PARTY_SIZE {
            let record: &crate::global::Global<EmeraldBattleTowerRecord> =
                crate::gl!(&(crate::save_blocks::save2()).frontier.towerRecords[trainerId]);
            let mut monData: BattleTowerPokemon = crate::gl!(
                record.party[crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[18 + i])]
            );
            StringCopy(
                crate::global::Loan::items(&mut trainerName),
                crate::global::View::of_cell(crate::gl!(&record.name[0])),
            );
            if crate::gl!(record.language) == LANGUAGE_JAPANESE {
                if monData.nickname[0] != EXT_CTRL_CODE_BEGIN
                    || monData.nickname[1] != EXT_CTRL_CODE_JPN
                {
                    monData.nickname[5] = EOS;
                    ConvertInternationalString(
                        crate::global::Loan::items(&mut monData.nickname),
                        LANGUAGE_JAPANESE,
                    );
                }
            } else {
                if monData.nickname[0] == EXT_CTRL_CODE_BEGIN
                    && monData.nickname[1] == EXT_CTRL_CODE_JPN
                {
                    trainerName[5] = EOS;
                }
            }
            CreateBattleTowerMon_HandleLevel(
                {
                    let gl_i27 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i27])
                },
                crate::global::lend(&mut monData),
                TRUE,
            );
            SetMonData(
                {
                    let gl_i28 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i28])
                },
                MON_DATA_OT_NAME,
                crate::global::Loan::items(&mut trainerName).cast(),
            );
            j = IsFrontierTrainerFemale(trainerId + TRAINER_RECORD_MIXING_FRIEND as u16) as i32;
            SetMonData(
                {
                    let gl_i29 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i29])
                },
                MON_DATA_OT_GENDER,
                crate::global::Loan::of(&mut j).cast(),
            );
        }
    } else {
        trainerId -= TRAINER_RECORD_MIXING_APPRENTICE as u16;
        for i in 0..FRONTIER_MULTI_PARTY_SIZE {
            CreateApprenticeMon(
                {
                    let gl_i30 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i30])
                },
                crate::gl!(&(crate::save_blocks::save2()).apprentices[trainerId]),
                crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[18 + i]) as u8,
            );
            j = IsFrontierTrainerFemale(trainerId + TRAINER_RECORD_MIXING_APPRENTICE as u16) as i32;
            SetMonData(
                {
                    let gl_i31 = MULTI_PARTY_SIZE + i;
                    crate::gl!(&gPlayerParty[gl_i31])
                },
                MON_DATA_OT_GENDER,
                crate::global::Loan::of(&mut j).cast(),
            );
        }
    }
}
pub fn RubyBattleTowerRecordToEmerald(
    src: &crate::global::Global<RSBattleTowerRecord>,
    mut dst: crate::global::Loan<'_, EmeraldBattleTowerRecord>,
) -> u32 {
    let mut validMons: i32 = 0;
    let mut i: i32 = 0;
    while i < FRONTIER_PARTY_SIZE {
        if crate::gl!(src.party[i].species) != 0 {
            validMons += 1;
        }
        i += 1;
    }
    if validMons != FRONTIER_PARTY_SIZE {
        crate::c::fill(dst.cast::<u8>(), 0, 236);
        return FALSE as u32;
    } else {
        (*dst).lvlMode = crate::gl!(src.lvlMode);
        (*dst).winStreak = crate::gl!(src.winStreak);
        i = 0;
        while i < 75 {
            if sRubyFacilityClassToEmerald[i][0] == crate::gl!(src.facilityClass) {
                break;
            }
            i += 1;
        }
        if i != FACILITY_CLASSES_COUNT {
            (*dst).facilityClass = sRubyFacilityClassToEmerald[i][1];
        } else {
            (*dst).facilityClass = FACILITY_CLASS_YOUNGSTER;
        }
        for i in 0..8i32 {
            (*dst).name[i] = crate::gl!(src.name[i]);
        }
        for i in 0..(TRAINER_ID_LENGTH as i32) {
            (*dst).trainerId[i] = crate::gl!(src.trainerId[i]);
        }
        for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
            (*dst).greeting[i] = crate::gl!(src.greeting[i]);
        }
        for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
            (*dst).speechWon[i] = sRecordTrainerSpeechWon[i];
        }
        i = 0;
        while i < EASY_CHAT_BATTLE_WORDS_COUNT {
            (*dst).speechLost[i] = sRecordTrainerSpeechLost[i];
            i += 1;
        }
        for i in 0..FRONTIER_PARTY_SIZE {
            (*dst).party[i] = crate::gl!(src.party[i]);
        }
        {
            {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    {
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                (&raw mut (*dst).party[3] as *mut c_void).cast(),
                            )
                        }
                    },
                    0x500000b,
                );
            }
        }
        CalcEmeraldBattleTowerChecksum(dst);
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn EmeraldBattleTowerRecordToRuby(
    src: &crate::global::Global<EmeraldBattleTowerRecord>,
    mut dst: crate::global::Loan<'_, RSBattleTowerRecord>,
) -> u32 {
    let mut validMons: i32 = 0;
    let mut i: i32 = 0;
    while i < FRONTIER_PARTY_SIZE {
        if crate::gl!(src.party[i].species) != 0 {
            validMons += 1;
        }
        i += 1;
    }
    if validMons != FRONTIER_PARTY_SIZE {
        crate::c::fill(dst.cast::<u8>(), 0, 164);
        return FALSE as u32;
    } else {
        (*dst).lvlMode = crate::gl!(src.lvlMode);
        (*dst).winStreak = crate::gl!(src.winStreak);
        i = 0;
        while i < 75 {
            if sRubyFacilityClassToEmerald[i][1] == crate::gl!(src.facilityClass) {
                break;
            }
            i += 1;
        }
        if i != FACILITY_CLASSES_COUNT {
            (*dst).facilityClass = sRubyFacilityClassToEmerald[i][0];
        } else {
            (*dst).facilityClass = RS_FACILITY_CLASS_YOUNGSTER;
        }
        for i in 0..8i32 {
            (*dst).name[i] = crate::gl!(src.name[i]);
        }
        for i in 0..(TRAINER_ID_LENGTH as i32) {
            (*dst).trainerId[i] = crate::gl!(src.trainerId[i]);
        }
        i = 0;
        while i < EASY_CHAT_BATTLE_WORDS_COUNT {
            (*dst).greeting[i] = crate::gl!(src.greeting[i]);
            i += 1;
        }
        for i in 0..FRONTIER_PARTY_SIZE {
            (*dst).party[i] = crate::gl!(src.party[i]);
        }
        CalcRubyBattleTowerChecksum(dst);
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn CalcApprenticeChecksum(mut apprentice: crate::global::Loan<'_, Apprentice>) {
    (*apprentice).checksum = 0;
    for i in 0..16i32 {
        (*apprentice).checksum += *apprentice.cast::<u32>().at(i);
    }
}
fn ClearApprentice(apprentice: crate::global::Loan<'_, Apprentice>) {
    for i in 0..17i32 {
        *apprentice.cast::<u32>().at(i) = 0;
    }
    ResetApprenticeStruct(apprentice.r());
}
fn ValidateApprenticesChecksums() {
    for i in 0..APPRENTICE_COUNT {
        let data: crate::global::Loan<'_, u32> =
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).apprentices[i]))
                .cast();
        let mut checksum: u32 = 0;
        for j in 0..16i32 {
            checksum += *data.at(j);
        }
        if crate::gl!((crate::save_blocks::save2()).apprentices[i].checksum) != checksum {
            ClearApprentice(crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save2()).apprentices[i]
            )));
        }
    }
}
pub fn GetBattleTowerTrainerLanguage(mut dst: crate::global::Loan<'_, u8>, trainerId: u16) {
    if trainerId == TRAINER_EREADER {
        *dst = gGameLanguage;
    } else if trainerId < FRONTIER_TRAINERS_COUNT {
        *dst = gGameLanguage;
    } else if trainerId < TRAINER_RECORD_MIXING_APPRENTICE as u16 {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            *dst = GetRecordedBattleRecordMixFriendLanguage();
        } else {
            *dst = crate::gl!(
                (crate::save_blocks::save2()).frontier.towerRecords
                    [trainerId as i32 - TRAINER_RECORD_MIXING_FRIEND]
                    .language
            );
        }
    } else {
        if gBattleTypeFlags.get() & BATTLE_TYPE_RECORDED != 0 {
            *dst = GetRecordedBattleApprenticeLanguage();
        } else {
            *dst = crate::gl!(
                (crate::save_blocks::save2()).apprentices
                    [trainerId as i32 - TRAINER_RECORD_MIXING_APPRENTICE]
                    .language
            );
        }
    }
}
pub fn SetFacilityPtrsGetLevel() -> u8 {
    if crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) == FRONTIER_LVL_TENT {
        return SetTentPtrsGetLevel();
    } else {
        gFacilityTrainers.follow(crate::global::Link::first(&gBattleFrontierTrainers));
        gFacilityTrainerMons.follow(crate::global::Link::first(&gBattleFrontierMons));
        return GetFrontierEnemyMonLevel(crate::gl!(
            (crate::save_blocks::save2()).frontier.lvlMode()
        ));
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetFrontierEnemyMonLevel(lvlMode: u8) -> u8 {
    let mut level: u8 = 0;
    match lvlMode {
        FRONTIER_LVL_OPEN => {
            level = GetHighestLevelInPlayerParty() as u8;
            if level < FRONTIER_MIN_LEVEL_OPEN as u8 {
                level = FRONTIER_MIN_LEVEL_OPEN as u8;
            }
        }
        _ => {
            level = FRONTIER_MAX_LEVEL_50;
        }
    }
    level
}
pub fn GetHighestLevelInPlayerParty() -> i32 {
    let mut highestLevel: i32 = 0;
    for i in 0..PARTY_SIZE {
        if GetMonData3(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) != 0
            && GetMonData3(
                crate::gl!(&gPlayerParty[i]),
                MON_DATA_SPECIES_OR_EGG,
                crate::global::Link::NULL,
            ) != SPECIES_EGG
        {
            let level: i32 = GetMonData3(
                crate::gl!(&gPlayerParty[i]),
                MON_DATA_LEVEL,
                crate::global::Link::NULL,
            ) as i32;
            if level > highestLevel {
                highestLevel = level;
            }
        }
    }
    highestLevel
}
fn GetFrontierTrainerFixedIvs(trainerId: u16) -> u8 {
    let mut fixedIv: u8 = 0;
    if trainerId <= 99 {
        fixedIv = 3;
    } else if trainerId <= 119 {
        fixedIv = 6;
    } else if trainerId <= 139 {
        fixedIv = 9;
    } else if trainerId <= 159 {
        fixedIv = 12;
    } else if trainerId <= 179 {
        fixedIv = 15;
    } else if trainerId <= 199 {
        fixedIv = 18;
    } else if trainerId <= 219 {
        fixedIv = 21;
    } else {
        fixedIv = MAX_PER_STAT_IVS;
    }
    fixedIv
}
fn GetBattleTentTrainerId() -> u16 {
    let facility: u32 = VarGet(VAR_FRONTIER_FACILITY) as u32;
    if facility == FRONTIER_FACILITY_PALACE as u32 {
        return (Random() as i32 % 30) as u16;
    } else if facility == FRONTIER_FACILITY_ARENA as u32 {
        return (Random() as i32 % 30) as u16;
    } else if facility == FRONTIER_FACILITY_FACTORY as u32 {
        return (Random() as i32 % 30) as u16;
    } else if facility == FRONTIER_FACILITY_TOWER as u32 {
        return 0;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetTentPtrsGetLevel() -> u8 {
    let facility: u32 = VarGet(VAR_FRONTIER_FACILITY) as u32;
    if facility == FRONTIER_FACILITY_FACTORY as u32 {
        gFacilityTrainers.follow(crate::global::Link::first(&gSlateportBattleTentTrainers));
        gFacilityTrainerMons.follow(crate::global::Link::first(&gSlateportBattleTentMons));
    } else if facility == FRONTIER_FACILITY_PALACE as u32 {
        gFacilityTrainers.follow(crate::global::Link::first(&gVerdanturfBattleTentTrainers));
        gFacilityTrainerMons.follow(crate::global::Link::first(&gVerdanturfBattleTentMons));
    } else if facility == FRONTIER_FACILITY_ARENA as u32 {
        gFacilityTrainers.follow(crate::global::Link::first(&gFallarborBattleTentTrainers));
        gFacilityTrainerMons.follow(crate::global::Link::first(&gFallarborBattleTentMons));
    } else {
        gFacilityTrainers.follow(crate::global::Link::first(&gBattleFrontierTrainers));
        gFacilityTrainerMons.follow(crate::global::Link::first(&gBattleFrontierMons));
    }
    let mut level: u8 = GetHighestLevelInPlayerParty() as u8;
    if level < TENT_MIN_LEVEL {
        level = TENT_MIN_LEVEL;
    }
    level
}
fn SetNextBattleTentOpponent() {
    let mut i: i32 = 0;
    let mut trainerId: u16 = 0;
    loop {
        trainerId = GetBattleTentTrainerId();
        i = 0;
        while i < crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32 {
            if crate::gl!((crate::save_blocks::save2()).frontier.trainerIds[i]) == trainerId {
                break;
            }
            i += 1;
        }
        if i == crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32 {
            break;
        }
    }
    gTrainerBattleOpponent_A.set(trainerId);
    SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
    if crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32 + 1
        < TENT_STAGES_PER_CHALLENGE
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.trainerIds
                [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)] =
                gTrainerBattleOpponent_A.get()
        );
    }
}
fn FillTentTrainerParty_(trainerId: u16, firstMonId: u8, monCount: u8) {
    let mut j: i32 = 0;
    let mut chosenMonIndices: CArray<u16, 4> = zeroed();
    let mut friendship: u8 = 0;
    let level: u8 = SetTentPtrsGetLevel();
    let fixedIV: u8 = 0;
    let mut monSet: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    monSet = (*gFacilityTrainers.link().at(gTrainerBattleOpponent_A.get())).monSet;
    let mut bfMonCount: u8 = 0;
    let mut monId: u16 = *monSet.at(bfMonCount);
    while monId != 0xFFFF {
        bfMonCount += 1;
        monId = *monSet.at(bfMonCount);
        if monId == 0xFFFF {
            break;
        }
    }
    let mut i: i32 = 0;
    let otID: u32 = Random() as u32 | (Random() as u32) << 16;
    while i != monCount as i32 {
        let monId: u16 = *monSet.at(rem_i32(Random() as i32, bfMonCount as i32));
        j = 0;
        while j < i + firstMonId as i32 {
            if GetMonData3(
                crate::gl!(&gEnemyParty[j]),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) == (*gFacilityTrainerMons.link().at(monId)).species as u32
            {
                break;
            }
            j += 1;
        }
        if j != i + firstMonId as i32 {
            continue;
        }
        j = 0;
        while j < i + firstMonId as i32 {
            if GetMonData3(
                crate::gl!(&gEnemyParty[j]),
                MON_DATA_HELD_ITEM,
                crate::global::Link::NULL,
            ) != ITEM_NONE as u32
                && GetMonData3(
                    crate::gl!(&gEnemyParty[j]),
                    MON_DATA_HELD_ITEM,
                    crate::global::Link::NULL,
                ) == gBattleFrontierHeldItems
                    [(*gFacilityTrainerMons.link().at(monId)).itemTableId]
                    as u32
            {
                break;
            }
            j += 1;
        }
        if j != i + firstMonId as i32 {
            continue;
        }
        j = 0;
        while j < i {
            if chosenMonIndices[j] == monId {
                break;
            }
            j += 1;
        }
        if j != i {
            continue;
        }
        chosenMonIndices[i] = monId;
        CreateMonWithEVSpreadNatureOTID(
            {
                let gl_i32 = i + firstMonId as i32;
                crate::gl!(&gEnemyParty[gl_i32])
            },
            (*gFacilityTrainerMons.link().at(monId)).species,
            level,
            (*gFacilityTrainerMons.link().at(monId)).nature,
            fixedIV,
            (*gFacilityTrainerMons.link().at(monId)).evSpread,
            otID,
        );
        friendship = MAX_FRIENDSHIP;
        for j in 0..MAX_MON_MOVES {
            SetMonMoveSlot(
                {
                    let gl_i33 = i + firstMonId as i32;
                    crate::gl!(&gEnemyParty[gl_i33])
                },
                (*gFacilityTrainerMons.link().at(monId)).moves[j],
                j as u8,
            );
            if (*gFacilityTrainerMons.link().at(monId)).moves[j] == MOVE_FRUSTRATION {
                friendship = 0;
            }
        }
        SetMonData(
            {
                let gl_i34 = i + firstMonId as i32;
                crate::gl!(&gEnemyParty[gl_i34])
            },
            MON_DATA_FRIENDSHIP,
            crate::global::Loan::of(&mut friendship).cast(),
        );
        SetMonData(
            {
                let gl_i35 = i + firstMonId as i32;
                crate::gl!(&gEnemyParty[gl_i35])
            },
            MON_DATA_HELD_ITEM,
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((&raw const gBattleFrontierHeldItems
                            [(*gFacilityTrainerMons.link().at(monId)).itemTableId])
                            .cast_mut() as *mut c_void)
                            .cast(),
                    )
                }
            },
        );
        i += 1;
    }
}
pub fn FacilityClassToGraphicsId(facilityClass: u8) -> u8 {
    let mut trainerObjectGfxId: u8 = 0;
    let mut i: u8 = 0;
    while i < 30 {
        if gTowerMaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 30 {
        trainerObjectGfxId = gTowerMaleTrainerGfxIds[i];
        return trainerObjectGfxId;
    }
    i = 0;
    while i < 20 {
        if gTowerFemaleFacilityClasses[i] == facilityClass {
            break;
        }
        i += 1;
    }
    if i != 20 {
        trainerObjectGfxId = gTowerFemaleTrainerGfxIds[i];
        return trainerObjectGfxId;
    } else {
        return OBJ_EVENT_GFX_BOY_1 as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ValidateBattleTowerRecord(recordId: u8) -> u32 {
    let record: crate::global::Loan<'_, u32> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.towerRecords[recordId]
    ))
    .cast();
    let mut checksum: u32 = 0;
    let mut hasData: u32 = 0;
    for i in 0..58i32 {
        checksum += *record.at(i);
        hasData |= *record.at(i);
    }
    if checksum == 0 && hasData == 0 {
        return FALSE as u32;
    } else if crate::gl!((crate::save_blocks::save2()).frontier.towerRecords[recordId].checksum)
        != checksum
    {
        ClearBattleTowerRecord(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.towerRecords[recordId]
        )));
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn TrySetLinkBattleTowerEnemyPartyLevel() {
    if gBattleTypeFlags.get() & 0x2000002 != 0 {
        let enemyLevel: u8 = SetFacilityPtrsGetLevel();
        for i in 0..PARTY_SIZE {
            let species: u32 = GetMonData3(
                crate::gl!(&gEnemyParty[i]),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            );
            if species != 0 {
                SetMonData(crate::gl!(&gEnemyParty[i]), MON_DATA_EXP, {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            ((&raw const (*crate::c::view::<CArray<CArray<u32, 101>, 0>, _>(
                                &crate::data::pokemon::gExperienceTables,
                            ))[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                                &crate::data::pokemon::gSpeciesInfo,
                            ))[species]
                                .growthRate][enemyLevel])
                                .cast_mut() as *mut c_void)
                                .cast(),
                        )
                    }
                });
                CalculateMonStats(crate::gl!(&gEnemyParty[i]));
            }
        }
    }
}
