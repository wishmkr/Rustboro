//! Translated from `src/tv.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gGameLanguage;
use crate::battle_main::{gBattleOutcome, gBattleResults, gBattleTypeFlags, gLastUsedItem};
use crate::battle_tower::GetCurrentBattleTowerWinStreak;
use crate::box_mon::GetBoxMonData3;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::{
    gContestMonPartyIndex, gContestMons, gNumLinkContestPlayers, gSpecialVar_ContestCategory,
    gSpecialVar_ContestRank,
};
use crate::easy_chat::{
    ConvertEasyChatWordsToString, CopyEasyChatWord, InitializeEasyChatWordArray,
};
use crate::event_data::{FlagClear, FlagGet, FlagSet, IsNationalPokedexEnabled, VarGet, VarSet};
use crate::event_object_movement::RemoveObjectEventByLocalIdAndMap;
use crate::ffi::{
    gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_0x8007,
    gSpecialVar_LastTalked, gSpecialVar_MonBoxId, gSpecialVar_MonBoxPos, gSpecialVar_Result,
};
use crate::field_camera::DrawWholeMapView;
use crate::field_message_box::ShowFieldMessage;
use crate::field_specials::GetLeadMonIndex;
use crate::fieldmap::{
    MapGridGetMetatileBehaviorAt, MapGridSetMetatileIdAt, gBackupMapLayout, gMapHeader,
};
use crate::international_string_util::{GetNicknameLanguage, TVShowConvertInternationalString};
use crate::item::GetItemPrice;
use crate::lilycove_lady::{
    BufferContestLadyLanguage, BufferContestLadyMonName, BufferContestLadyPlayerName,
    BufferContestName, GetContestLadyPokeblockState,
};
use crate::link::{GetLinkPlayerCount, GetLinkPlayerTrainerId, gLinkPlayers};
use crate::load_save::gSaveBlock1Ptr;
use crate::naming_screen::DoNamingScreen;
use crate::overworld::{
    CB2_ReturnToFieldContinueScriptPlayMapMusic, GetGameStat, IncrementGameStat,
};
use crate::pokedex::{GetHoennPokedexCount, GetNationalPokedexCount, GetSetPokedexFlag};
use crate::pokemon::{
    GetBoxMonGender, GetMonData2, GetMonData3, GetMonGender, SetMonData,
    SpeciesToNationalPokedexNum, gPlayerParty,
};
use crate::pokemon_storage_system::{GetBoxedMonPtr, SetBoxMonNickAt};
use crate::random::Random;
use crate::region_map::GetMapName;
use crate::rtc::gLocalTime;
use crate::secret_base::CopyCurSecretBaseOwnerName_StrVar1;
use crate::shop::gMartPurchaseHistory;
use crate::string_util::{ConvertIntToDecimalStringN, StringCompare, StringCopy, StringLength};
use crate::string_util::{
    ConvertInternationalString, IsStringJapanese, StringGet_Nickname, StripExtCtrlCodes,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
// Data tables (translate with cdata.py): sPokeOutbreakSpeciesList sGoldSymbolFlags sSilverSymbolFlags sNumberOneVarsAndThresholds sPokeNewsTextGroup_Upcoming sPokeNewsTextGroup_Ongoing sPokeNewsTextGroup_Ending gTVStringVarPtrs sTVFanClubTextGroup sTVRecentHappeninssTextGroup sTVFanClubOpinionsTextGroup sTVMassOutbreakTextGroup sTVPokemonTodaySuccessfulTextGroup sTVTodaysSmartShopperTextGroup sTVBravoTrainerTextGroup sTV3CheersForPokeblocksTextGroup sTVBravoTrainerBattleTowerTextGroup sTVContestLiveUpdatesTextGroup sTVPokemonBattleUpdateTextGroup sTVTrainerFanClubSpecialTextGroup sTVNameRaterTextGroup sTVLilycoveContestLadyTextGroup sTVPokemonTodayFailedTextGroup sTVPokemonAnglerTextGroup sTVWorldOfMastersTextGroup sTVTodaysRivalTrainerTextGroup sTVDewfordTrendWatcherNetworkTextGroup sTVHoennTreasureInvestisatorsTextGroup sTVFindThatGamerTextGroup sTVBreakingNewsTextGroup sTVSecretBaseVisitTextGroup sTVPokemonLotteryWinnerFlashReportTextGroup sTVThePokemonBattleSeminarTextGroup sTVTrainerFanClubTextGroup sTVCutiesTextGroup sTVPokemonNewsBattleFrontierTextGroup sTVWhatsNo1InHoennTodayTextGroup sTVSecretBaseSecretsTextGroup sTVSafariFanClubTextGroup sTVInSearchOfTrainersTextGroup sTVSecretBaseSecretsActions

/// `__typeof__(sTV_SecretBaseVisitMonsTemp[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sTV_SecretBaseVisitMonsTemp_0_t {
    pub level: u8,
    pub species: u16,
    pub r#move: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sTV_SecretBaseVisitMonsTemp_0_t {}

unsafe impl Sync for sTV_SecretBaseVisitMonsTemp_0_t {}

/// `__typeof__(sPokeOutbreakSpeciesList[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sPokeOutbreakSpeciesList_0_t {
    pub species: u16,
    pub moves: CArray<u16, 4>,
    pub level: u8,
    pub location: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPokeOutbreakSpeciesList_0_t {}

unsafe impl Sync for sPokeOutbreakSpeciesList_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sTV_SecretBaseVisitMonsTemp_0_t>() == 8);
    assert!(offset_of!(sTV_SecretBaseVisitMonsTemp_0_t, level) == 0);
    assert!(offset_of!(sTV_SecretBaseVisitMonsTemp_0_t, species) == 2);
    assert!(offset_of!(sTV_SecretBaseVisitMonsTemp_0_t, r#move) == 4);
    assert!(size_of::<sPokeOutbreakSpeciesList_0_t>() == 12);
    assert!(offset_of!(sPokeOutbreakSpeciesList_0_t, species) == 0);
    assert!(offset_of!(sPokeOutbreakSpeciesList_0_t, moves) == 2);
    assert!(offset_of!(sPokeOutbreakSpeciesList_0_t, level) == 10);
    assert!(offset_of!(sPokeOutbreakSpeciesList_0_t, location) == 11);
};

const LAST_TVSHOW_IDX: u8 = 24;
const ROULETTE: u8 = 1;
const SLOT_MACHINE: u8 = 0;
const TVGROUP_NONE: u8 = 0;
const TVGROUP_NORMAL: u8 = 2;
const TVGROUP_OUTBREAK: u8 = 4;
const TVGROUP_RECORD_MIX: u8 = 3;

pub(crate) static gTVStringVarPtrs: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::tv::gTVStringVarPtrs).cast());
static sGoldSymbolFlags: Table<CArray<u16, 7>> =
    Table((&raw const crate::data::tv::sGoldSymbolFlags).cast());
static sNumberOneVarsAndThresholds: Table<CArray<CArray<u16, 2>, 7>> =
    Table((&raw const crate::data::tv::sNumberOneVarsAndThresholds).cast());
static sPokeNewsTextGroup_Ending: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::tv::sPokeNewsTextGroup_Ending).cast());
static sPokeNewsTextGroup_Ongoing: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::tv::sPokeNewsTextGroup_Ongoing).cast());
static sPokeNewsTextGroup_Upcoming: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::tv::sPokeNewsTextGroup_Upcoming).cast());
static sPokeOutbreakSpeciesList: Table<CArray<sPokeOutbreakSpeciesList_0_t, 5>> =
    Table((&raw const crate::data::tv::sPokeOutbreakSpeciesList).cast());
static sSilverSymbolFlags: Table<CArray<u16, 7>> =
    Table((&raw const crate::data::tv::sSilverSymbolFlags).cast());
static sTV3CheersForPokeblocksTextGroup: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::tv::sTV3CheersForPokeblocksTextGroup).cast());
static sTVBravoTrainerBattleTowerTextGroup: Table<CArray<crate::global::Link<u8>, 15>> =
    Table((&raw const crate::data::tv::sTVBravoTrainerBattleTowerTextGroup).cast());
static sTVBravoTrainerTextGroup: Table<CArray<crate::global::Link<u8>, 9>> =
    Table((&raw const crate::data::tv::sTVBravoTrainerTextGroup).cast());
static sTVBreakingNewsTextGroup: Table<CArray<crate::global::Link<u8>, 13>> =
    Table((&raw const crate::data::tv::sTVBreakingNewsTextGroup).cast());
static sTVContestLiveUpdatesTextGroup: Table<CArray<crate::global::Link<u8>, 33>> =
    Table((&raw const crate::data::tv::sTVContestLiveUpdatesTextGroup).cast());
static sTVCutiesTextGroup: Table<CArray<crate::global::Link<u8>, 16>> =
    Table((&raw const crate::data::tv::sTVCutiesTextGroup).cast());
static sTVDewfordTrendWatcherNetworkTextGroup: Table<CArray<crate::global::Link<u8>, 7>> =
    Table((&raw const crate::data::tv::sTVDewfordTrendWatcherNetworkTextGroup).cast());
static sTVFanClubOpinionsTextGroup: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::tv::sTVFanClubOpinionsTextGroup).cast());
static sTVFanClubTextGroup: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::tv::sTVFanClubTextGroup).cast());
static sTVFindThatGamerTextGroup: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::tv::sTVFindThatGamerTextGroup).cast());
static sTVHoennTreasureInvestisatorsTextGroup: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::tv::sTVHoennTreasureInvestisatorsTextGroup).cast());
static sTVInSearchOfTrainersTextGroup: Table<CArray<crate::global::Link<u8>, 9>> =
    Table((&raw const crate::data::tv::sTVInSearchOfTrainersTextGroup).cast());
static sTVLilycoveContestLadyTextGroup: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::tv::sTVLilycoveContestLadyTextGroup).cast());
static sTVMassOutbreakTextGroup: Table<CArray<crate::global::Link<u8>, 1>> =
    Table((&raw const crate::data::tv::sTVMassOutbreakTextGroup).cast());
static sTVNameRaterTextGroup: Table<CArray<crate::global::Link<u8>, 19>> =
    Table((&raw const crate::data::tv::sTVNameRaterTextGroup).cast());
static sTVPokemonAnglerTextGroup: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::tv::sTVPokemonAnglerTextGroup).cast());
static sTVPokemonBattleUpdateTextGroup: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::tv::sTVPokemonBattleUpdateTextGroup).cast());
static sTVPokemonLotteryWinnerFlashReportTextGroup: Table<CArray<crate::global::Link<u8>, 1>> =
    Table((&raw const crate::data::tv::sTVPokemonLotteryWinnerFlashReportTextGroup).cast());
static sTVPokemonNewsBattleFrontierTextGroup: Table<CArray<crate::global::Link<u8>, 19>> =
    Table((&raw const crate::data::tv::sTVPokemonNewsBattleFrontierTextGroup).cast());
static sTVPokemonTodayFailedTextGroup: Table<CArray<crate::global::Link<u8>, 7>> =
    Table((&raw const crate::data::tv::sTVPokemonTodayFailedTextGroup).cast());
static sTVPokemonTodaySuccessfulTextGroup: Table<CArray<crate::global::Link<u8>, 12>> =
    Table((&raw const crate::data::tv::sTVPokemonTodaySuccessfulTextGroup).cast());
static sTVRecentHappeninssTextGroup: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::tv::sTVRecentHappeninssTextGroup).cast());
static sTVSafariFanClubTextGroup: Table<CArray<crate::global::Link<u8>, 11>> =
    Table((&raw const crate::data::tv::sTVSafariFanClubTextGroup).cast());
static sTVSecretBaseSecretsActions: Table<CArray<u8, 32>> =
    Table((&raw const crate::data::tv::sTVSecretBaseSecretsActions).cast());
static sTVSecretBaseSecretsTextGroup: Table<CArray<crate::global::Link<u8>, 43>> =
    Table((&raw const crate::data::tv::sTVSecretBaseSecretsTextGroup).cast());
static sTVSecretBaseVisitTextGroup: Table<CArray<crate::global::Link<u8>, 14>> =
    Table((&raw const crate::data::tv::sTVSecretBaseVisitTextGroup).cast());
static sTVThePokemonBattleSeminarTextGroup: Table<CArray<crate::global::Link<u8>, 7>> =
    Table((&raw const crate::data::tv::sTVThePokemonBattleSeminarTextGroup).cast());
static sTVTodaysRivalTrainerTextGroup: Table<CArray<crate::global::Link<u8>, 11>> =
    Table((&raw const crate::data::tv::sTVTodaysRivalTrainerTextGroup).cast());
static sTVTodaysSmartShopperTextGroup: Table<CArray<crate::global::Link<u8>, 13>> =
    Table((&raw const crate::data::tv::sTVTodaysSmartShopperTextGroup).cast());
static sTVTrainerFanClubSpecialTextGroup: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::tv::sTVTrainerFanClubSpecialTextGroup).cast());
static sTVTrainerFanClubTextGroup: Table<CArray<crate::global::Link<u8>, 12>> =
    Table((&raw const crate::data::tv::sTVTrainerFanClubTextGroup).cast());
static sTVWhatsNo1InHoennTodayTextGroup: Table<CArray<crate::global::Link<u8>, 9>> =
    Table((&raw const crate::data::tv::sTVWhatsNo1InHoennTodayTextGroup).cast());
static sTVWorldOfMastersTextGroup: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::tv::sTVWorldOfMastersTextGroup).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static sCurTVShowSlot: crate::global::Global<i8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static sTV_SecretBaseVisitMovesTemp: crate::global::Global<Aligned<CArray<u16, 8>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static sTV_DecorationsBuffer: crate::global::Global<Aligned<CArray<u8, 16>>> =
    crate::global::Global::new(Aligned(zeroed()));
// In EWRAM to leave IWRAM to the stack.
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static sTV_SecretBaseVisitMonsTemp: crate::global::Global<
    CArray<sTV_SecretBaseVisitMonsTemp_0_t, 10>,
> = crate::global::Global::new(zeroed());
pub(crate) static sTVShowMixingNumPlayers: crate::global::Global<u8> =
    crate::global::Global::new(0);
pub(crate) static sTVShowNewsMixingNumPlayers: crate::global::Global<u8> =
    crate::global::Global::new(0);
pub(crate) static sTVShowMixingCurSlot: crate::global::Global<i8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokemonAnglerSpecies: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokemonAnglerAttemptCounters: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFindThatGamerCoinsSpent: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFindThatGamerWhichGame: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sRecordMixingPartnersWithoutShowsToShare: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTVShowState: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTVSecretBaseSecretsRandomValues: crate::global::Global<Aligned<CArray<u8, 3>>> =
    crate::global::Global::new(Aligned(zeroed()));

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
/// `GetItemName` with this module's view of its types.
#[inline]
fn GetItemName(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemName(a0).link().cast()
}

#[unsafe(no_mangle)]
pub fn ClearTVShowData() {
    for i in 0..25u8 {
        crate::gl!((crate::save_blocks::save1()).tvShows[i].commonInit.kind = 0);
        crate::gl!((crate::save_blocks::save1()).tvShows[i].commonInit.active = 0);
        for j in 0..34u8 {
            crate::gl!((crate::save_blocks::save1()).tvShows[i].commonInit.data[j] = 0);
        }
    }
    ClearPokeNews();
}
#[unsafe(no_mangle)]
pub fn GetRandomActiveShowIdx() -> u8 {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut i: u8 = NUM_NORMAL_TVSHOW_SLOTS;
    while i < LAST_TVSHOW_IDX {
        if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind) == TVSHOW_OFF_AIR {
            break;
        }
        i += 1;
    }
    let mut j: u8 = rem_i32(Random() as i32, i as i32) as u8;
    let selIdx: u8 = j;
    loop {
        if GetTVGroupByShowId(crate::gl!(
            (crate::save_blocks::save1()).tvShows[j].common.kind
        )) != TVGROUP_OUTBREAK
        {
            if crate::gl!((crate::save_blocks::save1()).tvShows[j].common.active) == TRUE {
                return j;
            }
        } else {
            show = crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[j]));
            if (*show.massOutbreak()).daysBeforeOutbreak == 0
                && (*show.massOutbreak()).active == TRUE
            {
                return j;
            }
        }
        if j == 0 {
            j = 23;
        } else {
            j -= 1;
        }
        if j == selIdx {
            break;
        }
    }
    0xFF
}
pub fn FindAnyTVShowOnTheAir() -> u8 {
    let slot: u8 = GetRandomActiveShowIdx();
    if slot == 0xFF {
        return 0xFF;
    }
    if crate::gl!((crate::save_blocks::save1()).outbreakPokemonSpecies) != SPECIES_NONE
        && crate::gl!((crate::save_blocks::save1()).tvShows[slot].common.kind)
            == TVSHOW_MASS_OUTBREAK
    {
        return FindFirstActiveTVShowThatIsNotAMassOutbreak();
    }
    slot
}
pub fn UpdateTVScreensOnMap(width: i32, height: i32) {
    FlagSet(FLAG_SYS_TV_WATCH);
    match CheckForPlayersHouseNews() {
        PLAYERS_HOUSE_TV_LATI => {
            SetTVMetatilesOnMap(width, height, METATILE_Building_TV_On);
        }
        PLAYERS_HOUSE_TV_MOVIE => {}
        _ => {
            if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 13
                && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 0
            {
                SetTVMetatilesOnMap(width, height, METATILE_Building_TV_On);
            } else if FlagGet(FLAG_SYS_TV_START) != 0
                && (FindAnyTVShowOnTheAir() != 0xFF
                    || FindAnyPokeNewsOnTheAir() != 0xFF
                    || IsGabbyAndTyShowOnTheAir() != 0)
            {
                FlagClear(FLAG_SYS_TV_WATCH);
                SetTVMetatilesOnMap(width, height, METATILE_Building_TV_On);
            }
        }
    }
}
fn SetTVMetatilesOnMap(width: i32, height: i32, metatileId: u16) {
    for y in 0..height {
        for x in 0..width {
            if MapGridGetMetatileBehaviorAt(x, y) == MB_TELEVISION as i32 {
                MapGridSetMetatileIdAt(x, y, metatileId | MAPGRID_COLLISION_MASK);
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn TurnOffTVScreen() {
    SetTVMetatilesOnMap(
        crate::gl!(gBackupMapLayout.width),
        crate::gl!(gBackupMapLayout.height),
        METATILE_Building_TV_Off,
    );
    DrawWholeMapView();
}
#[unsafe(no_mangle)]
pub fn TurnOnTVScreen() {
    SetTVMetatilesOnMap(
        crate::gl!(gBackupMapLayout.width),
        crate::gl!(gBackupMapLayout.height),
        METATILE_Building_TV_On,
    );
    DrawWholeMapView();
}
#[unsafe(no_mangle)]
pub fn GetSelectedTVShow() -> u8 {
    crate::gl!(
        (crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
            .common
            .kind
    )
}
fn FindFirstActiveTVShowThatIsNotAMassOutbreak() -> u8 {
    for i in 0..24u8 {
        if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind) != TVSHOW_OFF_AIR
            && crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind)
                != TVSHOW_MASS_OUTBREAK
            && crate::gl!((crate::save_blocks::save1()).tvShows[i].common.active) == TRUE
        {
            return i;
        }
    }
    0xFF
}
#[unsafe(no_mangle)]
pub fn GetNextActiveShowIfMassOutbreak() -> u8 {
    let tvShow: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    if (*tvShow.common()).kind == TVSHOW_MASS_OUTBREAK
        && crate::gl!((crate::save_blocks::save1()).outbreakPokemonSpecies) != SPECIES_NONE
    {
        return FindFirstActiveTVShowThatIsNotAMassOutbreak();
    }
    gSpecialVar_0x8004.get() as u8
}
#[unsafe(no_mangle)]
pub fn ResetGabbyAndTy() {
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mon1 = SPECIES_NONE);
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mon2 = SPECIES_NONE);
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.lastMove = MOVE_NONE);
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.quote[0] = 65535);
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_battleTookMoreThanOneTurn(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerLostAMon(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerUsedHealingItem(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerThrewABall(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_onAir(FALSE)
    );
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.set_valA_5(0));
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_battleTookMoreThanOneTurn2(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerLostAMon2(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerUsedHealingItem2(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerThrewABall2(FALSE)
    );
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.set_valB_4(0));
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mapnum = 0);
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.battleNum = 0);
}
#[unsafe(no_mangle)]
pub fn GabbyAndTyBeforeInterview() {
    crate::gl!(
        (crate::save_blocks::save1()).gabbyAndTyData.mon1 =
            crate::gl!(gBattleResults.playerMon1Species)
    );
    crate::gl!(
        (crate::save_blocks::save1()).gabbyAndTyData.mon2 =
            crate::gl!(gBattleResults.playerMon2Species)
    );
    crate::gl!(
        (crate::save_blocks::save1()).gabbyAndTyData.lastMove =
            crate::gl!(gBattleResults.lastUsedMovePlayer)
    );
    crate::gl!(
        (crate::save_blocks::save1()).gabbyAndTyData.battleNum =
            crate::gl!((gSaveBlock1Ptr.r()).gabbyAndTyData.battleNum).saturating_add(1)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_battleTookMoreThanOneTurn(crate::gl!(gBattleResults.playerMonWasDamaged()))
    );
    if crate::gl!(gBattleResults.playerFaintCounter) != 0 {
        crate::gl!(
            (crate::save_blocks::save1())
                .gabbyAndTyData
                .set_playerLostAMon(TRUE)
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save1())
                .gabbyAndTyData
                .set_playerLostAMon(FALSE)
        );
    }
    if crate::gl!(gBattleResults.numHealingItemsUsed) != 0 {
        crate::gl!(
            (crate::save_blocks::save1())
                .gabbyAndTyData
                .set_playerUsedHealingItem(TRUE)
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save1())
                .gabbyAndTyData
                .set_playerUsedHealingItem(FALSE)
        );
    }
    if crate::gl!(gBattleResults.usedMasterBall()) == 0 {
        for i in 0..11u8 {
            if crate::gl!(gBattleResults.catchAttempts[i]) != 0 {
                crate::gl!(
                    (crate::save_blocks::save1())
                        .gabbyAndTyData
                        .set_playerThrewABall(TRUE)
                );
                break;
            }
        }
    } else {
        crate::gl!(
            (crate::save_blocks::save1())
                .gabbyAndTyData
                .set_playerThrewABall(TRUE)
        );
    }
    TakeGabbyAndTyOffTheAir();
    if crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.lastMove) == MOVE_NONE {
        FlagSet(FLAG_TEMP_SKIP_GABBY_INTERVIEW);
    }
}
#[unsafe(no_mangle)]
pub fn GabbyAndTyAfterInterview() {
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_battleTookMoreThanOneTurn2(crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .battleTookMoreThanOneTurn()
            ),)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerLostAMon2(crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .playerLostAMon()
            ),)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerUsedHealingItem2(crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .playerUsedHealingItem()
            ),)
    );
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_playerThrewABall2(crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .playerThrewABall()
            ),)
    );
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.set_onAir(TRUE));
    crate::gl!(
        (crate::save_blocks::save1()).gabbyAndTyData.mapnum =
            crate::gl!(gMapHeader.regionMapSectionId)
    );
    IncrementGameStat(GAME_STAT_GOT_INTERVIEWED);
}
fn TakeGabbyAndTyOffTheAir() {
    crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .set_onAir(FALSE)
    );
}
#[unsafe(no_mangle)]
pub fn GabbyAndTyGetBattleNum() -> u8 {
    if crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.battleNum) > 5 {
        return (crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.battleNum) as i32 % 3)
            as u8
            + 6;
    }
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.battleNum)
}
#[unsafe(no_mangle)]
pub fn IsGabbyAndTyShowOnTheAir() -> u8 {
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.onAir())
}
#[unsafe(no_mangle)]
pub fn GabbyAndTyGetLastQuote() -> u8 {
    if crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.quote[0]) == EC_EMPTY_WORD {
        return FALSE;
    }
    CopyEasyChatWord(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.quote[0]),
    );
    crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.quote[0] = 65535);
    TRUE
}
#[unsafe(no_mangle)]
pub fn GabbyAndTyGetLastBattleTrivia() -> u8 {
    if crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .battleTookMoreThanOneTurn2()
    ) == 0
    {
        return 1;
    }
    if crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .playerThrewABall2()
    ) != 0
    {
        return 2;
    }
    if crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .playerUsedHealingItem2()
    ) != 0
    {
        return 3;
    }
    if crate::gl!(
        (crate::save_blocks::save1())
            .gabbyAndTyData
            .playerLostAMon2()
    ) != 0
    {
        return 4;
    }
    0
}
#[unsafe(no_mangle)]
pub fn GetGabbyAndTyLocalIds() {
    match GabbyAndTyGetBattleNum() {
        1 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE111_GABBY_1);
            gSpecialVar_0x8005.set(LOCALID_ROUTE111_TY_1);
        }
        2 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE118_GABBY_1);
            gSpecialVar_0x8005.set(LOCALID_ROUTE118_TY_1);
        }
        3 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE120_GABBY_1);
            gSpecialVar_0x8005.set(LOCALID_ROUTE120_TY_1);
        }
        4 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE111_GABBY_2);
            gSpecialVar_0x8005.set(LOCALID_ROUTE111_TY_2);
        }
        5 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE118_GABBY_2);
            gSpecialVar_0x8005.set(LOCALID_ROUTE118_TY_2);
        }
        6 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE120_GABBY_2);
            gSpecialVar_0x8005.set(LOCALID_ROUTE120_TY_2);
        }
        7 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE111_GABBY_3);
            gSpecialVar_0x8005.set(LOCALID_ROUTE111_TY_3);
        }
        8 => {
            gSpecialVar_0x8004.set(LOCALID_ROUTE118_GABBY_3);
            gSpecialVar_0x8005.set(LOCALID_ROUTE118_TY_3);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn InterviewAfter() {
    match crate::ffi::gSpecialVar_0x8005.get() {
        1 => {
            InterviewAfter_FanClubLetter();
        }
        2 => {
            InterviewAfter_RecentHappenings();
        }
        3 => {
            InterviewAfter_PkmnFanClubOpinions();
        }
        4 => {
            InterviewAfter_Dummy();
        }
        6 => {
            InterviewAfter_BravoTrainerPokemonProfile();
        }
        7 => {
            InterviewAfter_BravoTrainerBattleTowerProfile();
        }
        8 => {
            InterviewAfter_ContestLiveUpdates();
        }
        _ => {}
    }
}
pub fn TryPutPokemonTodayOnAir() {
    let mut i: u8 = 0;
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut language2: u32 = 0;
    let mut itemLastUsed: u16 = 0;
    let mut ballsUsed: u16 = 0;
    TryPutRandomPokeNewsOnAir();
    TryStartRandomMassOutbreak();
    if crate::gl!(gBattleResults.caughtMonSpecies) == SPECIES_NONE {
        TryPutPokemonTodayFailedOnTheAir();
    } else {
        InitWorldOfMastersShowAttempt();
        if BernoulliTrial(65535) == 0
            && StringCompare(
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!(gBattleResults.caughtMonSpecies)],
                ),
                crate::global::View::of_cell(crate::gl!(&gBattleResults.caughtMonNick[0])),
            ) != 0
        {
            sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
                crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
            )));
            if sCurTVShowSlot.get() != -1
                && IsRecordMixShowAlreadySpawned(TVSHOW_POKEMON_TODAY_CAUGHT, FALSE) != 1
            {
                i = 0;
                while i < 11 {
                    ballsUsed += crate::gl!(gBattleResults.catchAttempts[i]) as u16;
                    i += 1;
                }
                if ballsUsed != 0 || crate::gl!(gBattleResults.usedMasterBall()) != 0 {
                    ballsUsed = 0;
                    show = crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    ));
                    (*show.pokemonToday()).kind = TVSHOW_POKEMON_TODAY_CAUGHT;
                    (*show.pokemonToday()).active = FALSE;
                    if crate::gl!(gBattleResults.usedMasterBall()) != 0 {
                        ballsUsed = 1;
                        itemLastUsed = ITEM_MASTER_BALL;
                    } else {
                        for i in 0..11u8 {
                            ballsUsed += crate::gl!(gBattleResults.catchAttempts[i]) as u16;
                        }
                        if ballsUsed > 255 {
                            ballsUsed = 255;
                        }
                        itemLastUsed = gLastUsedItem.get();
                    }
                    (*show.pokemonToday()).nBallsUsed = ballsUsed as u8;
                    (*show.pokemonToday()).ball = itemLastUsed as u8;
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(
                            &(show.pokemonToday().r()).playerName[0]
                        )),
                        crate::global::View::of_cell(crate::gl!(
                            &(crate::save_blocks::save2()).playerName[0]
                        )),
                    );
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).nickname[0])),
                        crate::global::View::of_cell(crate::gl!(&gBattleResults.caughtMonNick[0])),
                    );
                    language2 = GetNicknameLanguage(crate::global::Loan::to(crate::gl!(
                        &(show.pokemonToday().r()).nickname[0]
                    ))) as u32;
                    StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
                        &(show.pokemonToday().r()).nickname[0]
                    )));
                    (*show.pokemonToday()).species = crate::gl!(gBattleResults.caughtMonSpecies);
                    StorePlayerIdInRecordMixShow(show);
                    (*show.pokemonToday()).language = gGameLanguage;
                    (*show.pokemonToday()).language2 = language2 as u8;
                }
            }
        }
    }
}
fn InitWorldOfMastersShowAttempt() {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    if (*show.common()).kind != TVSHOW_WORLD_OF_MASTERS {
        DeleteTVShowInArrayByIdx(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
            LAST_TVSHOW_IDX,
        );
        (*show.worldOfMasters()).steps = GetGameStat(GAME_STAT_STEPS) as u16;
        (*show.worldOfMasters()).kind = TVSHOW_WORLD_OF_MASTERS;
    }
    (*show.worldOfMasters()).numPokeCaught += 1;
    (*show.worldOfMasters()).caughtPoke = crate::gl!(gBattleResults.caughtMonSpecies);
    (*show.worldOfMasters()).species = crate::gl!(gBattleResults.playerMon1Species);
    (*show.worldOfMasters()).location = crate::gl!(gMapHeader.regionMapSectionId);
}
fn TryPutPokemonTodayFailedOnTheAir() {
    let mut ballsUsed: u16 = 0;
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    if BernoulliTrial(65535) == 0 {
        ballsUsed = 0;
        for i in 0..11u8 {
            ballsUsed += crate::gl!(gBattleResults.catchAttempts[i]) as u16;
        }
        if ballsUsed > 255 {
            ballsUsed = 255;
        }
        if ballsUsed > 2
            && (gBattleOutcome.get() == B_OUTCOME_MON_FLED || gBattleOutcome.get() == B_OUTCOME_WON)
        {
            sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
                crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
            )));
            if sCurTVShowSlot.get() != -1
                && IsRecordMixShowAlreadySpawned(TVSHOW_POKEMON_TODAY_FAILED, FALSE) != 1
            {
                show = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                ));
                (*show.pokemonTodayFailed()).kind = TVSHOW_POKEMON_TODAY_FAILED;
                (*show.pokemonTodayFailed()).active = FALSE;
                (*show.pokemonTodayFailed()).species = crate::gl!(gBattleResults.playerMon1Species);
                (*show.pokemonTodayFailed()).species2 =
                    crate::gl!(gBattleResults.lastOpponentSpecies);
                (*show.pokemonTodayFailed()).nBallsUsed = ballsUsed as u8;
                (*show.pokemonTodayFailed()).outcome = gBattleOutcome.get();
                (*show.pokemonTodayFailed()).location = crate::gl!(gMapHeader.regionMapSectionId);
                StringCopy(
                    crate::global::Loan::to(crate::gl!(
                        &(show.pokemonTodayFailed().r()).playerName[0]
                    )),
                    crate::global::View::of_cell(crate::gl!(
                        &(crate::save_blocks::save2()).playerName[0]
                    )),
                );
                StorePlayerIdInRecordMixShow(show);
                (*show.pokemonTodayFailed()).language = gGameLanguage;
            }
        }
    }
}
fn StorePlayerIdInRecordMixShow(show: crate::global::Link<TVShow>) {
    let id: u32 = GetPlayerIDAsU32();
    (*show.common()).srcTrainerId2Lo = id as u8;
    (*show.common()).srcTrainerId2Hi = (id >> 8) as u8;
    (*show.common()).srcTrainerIdLo = id as u8;
    (*show.common()).srcTrainerIdHi = (id >> 8) as u8;
    (*show.common()).trainerIdLo = id as u8;
    (*show.common()).trainerIdHi = (id >> 8) as u8;
}
fn StorePlayerIdInNormalShow(show: crate::global::Link<TVShow>) {
    let id: u32 = GetPlayerIDAsU32();
    (*show.common()).srcTrainerIdLo = id as u8;
    (*show.common()).srcTrainerIdHi = (id >> 8) as u8;
    (*show.common()).trainerIdLo = id as u8;
    (*show.common()).trainerIdHi = (id >> 8) as u8;
}
fn InterviewAfter_ContestLiveUpdates() {
    let mut show2: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    if (*show.contestLiveUpdates()).kind == TVSHOW_CONTEST_LIVE_UPDATES {
        show2 = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show2.contestLiveUpdates()).kind = TVSHOW_CONTEST_LIVE_UPDATES;
        (*show2.contestLiveUpdates()).active = TRUE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(
                &(show2.contestLiveUpdates().r()).winningTrainerName[0]
            )),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show2.contestLiveUpdates()).category = gSpecialVar_ContestCategory.get() as u8;
        (*show2.contestLiveUpdates()).winningSpecies = GetMonData3(
            {
                let gl_i0 = gContestMonPartyIndex.get();
                crate::gl!(&gPlayerParty[gl_i0])
            },
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16;
        (*show2.contestLiveUpdates()).losingSpecies = (*show.contestLiveUpdates()).losingSpecies;
        (*show2.contestLiveUpdates()).loserAppealFlag =
            (*show.contestLiveUpdates()).loserAppealFlag;
        (*show2.contestLiveUpdates()).round1Placing = (*show.contestLiveUpdates()).round1Placing;
        (*show2.contestLiveUpdates()).round2Placing = (*show.contestLiveUpdates()).round2Placing;
        (*show2.contestLiveUpdates()).r#move = (*show.contestLiveUpdates()).r#move;
        (*show2.contestLiveUpdates()).winnerAppealFlag =
            (*show.contestLiveUpdates()).winnerAppealFlag;
        StringCopy(
            crate::global::Loan::to(crate::gl!(
                &(show2.contestLiveUpdates().r()).losingTrainerName[0]
            )),
            crate::global::Loan::to(crate::gl!(
                &(show.contestLiveUpdates().r()).losingTrainerName[0]
            ))
            .rom(),
        );
        StorePlayerIdInNormalShow(show2);
        (*show2.contestLiveUpdates()).winningTrainerLanguage = gGameLanguage;
        (*show2.contestLiveUpdates()).losingTrainerLanguage =
            (*show.contestLiveUpdates()).losingTrainerLanguage;
        DeleteTVShowInArrayByIdx(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
            LAST_TVSHOW_IDX,
        );
    }
}
pub fn PutBattleUpdateOnTheAir(
    opponentLinkPlayerId: u8,
    r#move: u16,
    speciesPlayer: u16,
    speciesOpponent: u16,
) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut name: CArray<u8, 32> = zeroed();
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        TryReplaceOldTVShowOfKind(TVSHOW_BATTLE_UPDATE);
        if gSpecialVar_Result.get() != TRUE as u16 {
            show = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
            ));
            (*show.battleUpdate()).kind = TVSHOW_BATTLE_UPDATE;
            (*show.battleUpdate()).active = TRUE;
            StringCopy(
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])),
                crate::global::View::of_cell(crate::gl!(
                    &(crate::save_blocks::save2()).playerName[0]
                )),
            );
            if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
                (*show.battleUpdate()).battleType = 2;
            } else if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0 {
                (*show.battleUpdate()).battleType = 1;
            } else {
                (*show.battleUpdate()).battleType = 0;
            }
            (*show.battleUpdate()).r#move = r#move;
            (*show.battleUpdate()).speciesPlayer = speciesPlayer;
            (*show.battleUpdate()).speciesOpponent = speciesOpponent;
            StringCopy(
                crate::global::Loan::items(&mut name),
                crate::global::View::of_cell(crate::gl!(
                    &gLinkPlayers[opponentLinkPlayerId].name[0]
                )),
            );
            StripExtCtrlCodes(crate::global::Loan::items(&mut name));
            StringCopy(
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).linkOpponentName[0])),
                crate::global::Loan::items(&mut name).rom(),
            );
            StorePlayerIdInNormalShow(show);
            (*show.battleUpdate()).language = gGameLanguage;
            if (*show.battleUpdate()).language == LANGUAGE_JAPANESE
                || crate::gl!(gLinkPlayers[opponentLinkPlayerId].language)
                    == LANGUAGE_JAPANESE as u16
            {
                (*show.battleUpdate()).linkOpponentLanguage = LANGUAGE_JAPANESE;
            } else {
                (*show.battleUpdate()).linkOpponentLanguage =
                    crate::gl!(gLinkPlayers[opponentLinkPlayerId].language) as u8;
            }
        }
    }
}
pub fn Put3CheersForPokeblocksOnTheAir(
    partnersName: crate::global::Loan<'_, u8>,
    flavor: u8,
    color: u8,
    sheen: u8,
    language: u8,
) -> u8 {
    let mut name: CArray<u8, 32> = zeroed();
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() == -1 {
        return FALSE;
    }
    TryReplaceOldTVShowOfKind(TVSHOW_3_CHEERS_FOR_POKEBLOCKS);
    if gSpecialVar_Result.get() == TRUE as u16 {
        return FALSE;
    }
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
    ));
    (*show.threeCheers()).kind = TVSHOW_3_CHEERS_FOR_POKEBLOCKS;
    (*show.threeCheers()).active = TRUE;
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    StringCopy(crate::global::Loan::items(&mut name), partnersName.rom());
    StripExtCtrlCodes(crate::global::Loan::items(&mut name));
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).worstBlenderName[0])),
        crate::global::Loan::items(&mut name).rom(),
    );
    (*show.threeCheers()).set_flavor(flavor);
    (*show.threeCheers()).set_color(color);
    (*show.threeCheers()).sheen = sheen;
    StorePlayerIdInNormalShow(show);
    (*show.threeCheers()).language = gGameLanguage;
    if (*show.threeCheers()).language == LANGUAGE_JAPANESE || language == LANGUAGE_JAPANESE {
        (*show.threeCheers()).worstBlenderLanguage = LANGUAGE_JAPANESE;
    } else {
        (*show.threeCheers()).worstBlenderLanguage = language;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn PutFanClubSpecialOnTheAir() {
    let mut name: CArray<u8, 32> = zeroed();
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8006.get()]
    ));
    (*show.fanClubSpecial()).score = gSpecialVar_0x8005.get() as u8 * 10;
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    (*show.fanClubSpecial()).kind = TVSHOW_FAN_CLUB_SPECIAL;
    (*show.fanClubSpecial()).active = TRUE;
    let id: u32 = GetPlayerIDAsU32();
    (*show.fanClubSpecial()).idLo = id as u8;
    (*show.fanClubSpecial()).idHi = (id >> 8) as u8;
    StringCopy(
        crate::global::Loan::items(&mut name),
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
    );
    StripExtCtrlCodes(crate::global::Loan::items(&mut name));
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])),
        crate::global::Loan::items(&mut name).rom(),
    );
    StorePlayerIdInNormalShow(show);
    (*show.fanClubSpecial()).language = gGameLanguage;
    if (*show.fanClubSpecial()).language == LANGUAGE_JAPANESE
        || crate::gl!((crate::save_blocks::save1()).linkBattleRecords.languages[0])
            == LANGUAGE_JAPANESE
    {
        (*show.fanClubSpecial()).idolNameLanguage = LANGUAGE_JAPANESE;
    } else {
        (*show.fanClubSpecial()).idolNameLanguage =
            crate::gl!((crate::save_blocks::save1()).linkBattleRecords.languages[0]);
    }
}
pub fn ContestLiveUpdates_Init(round1Placing: u8) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    DeleteTVShowInArrayByIdx(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
        LAST_TVSHOW_IDX,
    );
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        show = crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
        (*show.contestLiveUpdates()).round1Placing = round1Placing;
        (*show.contestLiveUpdates()).kind = TVSHOW_CONTEST_LIVE_UPDATES;
    }
}
pub fn ContestLiveUpdates_SetRound2Placing(round2Placing: u8) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        (*show.contestLiveUpdates()).round2Placing = round2Placing;
    }
}
pub fn ContestLiveUpdates_SetWinnerAppealFlag(flag: u8) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        (*show.contestLiveUpdates()).winnerAppealFlag = flag;
    }
}
pub fn ContestLiveUpdates_SetWinnerMoveUsed(r#move: u16) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        (*show.contestLiveUpdates()).r#move = r#move;
    }
}
pub fn ContestLiveUpdates_SetLoserData(flag: u8, loser: u8) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        (*show.contestLiveUpdates()).losingSpecies = crate::gl!(gContestMons[loser].species);
        StringCopy(
            crate::global::Loan::to(crate::gl!(
                &(show.contestLiveUpdates().r()).losingTrainerName[0]
            )),
            crate::global::View::of_cell(crate::gl!(&gContestMons[loser].trainerName[0])),
        );
        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
            &(show.contestLiveUpdates().r()).losingTrainerName[0]
        )));
        (*show.contestLiveUpdates()).loserAppealFlag = flag;
        if loser as i32 + 1 > gNumLinkContestPlayers.get() as i32 {
            (*show.contestLiveUpdates()).losingTrainerLanguage =
                crate::gl!(gLinkPlayers[0].language) as u8;
        } else if gGameLanguage == LANGUAGE_JAPANESE
            || crate::gl!(gLinkPlayers[loser].language) == LANGUAGE_JAPANESE as u16
        {
            (*show.contestLiveUpdates()).losingTrainerLanguage = LANGUAGE_JAPANESE;
        } else {
            (*show.contestLiveUpdates()).losingTrainerLanguage =
                crate::gl!(gLinkPlayers[loser].language) as u8;
        }
    }
}
fn InterviewAfter_BravoTrainerPokemonProfile() {
    let mut show2: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    if (*show.bravoTrainer()).kind == TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE {
        show2 = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show2.bravoTrainer()).kind = TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE;
        (*show2.bravoTrainer()).active = TRUE;
        (*show2.bravoTrainer()).species = (*show.bravoTrainer()).species;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show2.bravoTrainer().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show2.bravoTrainer().r()).pokemonNickname[0])),
            crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).pokemonNickname[0]))
                .rom(),
        );
        (*show2.bravoTrainer()).set_contestCategory((*show.bravoTrainer()).contestCategory());
        (*show2.bravoTrainer()).set_contestRank((*show.bravoTrainer()).contestRank());
        (*show2.bravoTrainer()).r#move = (*show.bravoTrainer()).r#move;
        (*show2.bravoTrainer()).set_contestResult((*show.bravoTrainer()).contestResult());
        (*show2.bravoTrainer()).set_contestCategory((*show.bravoTrainer()).contestCategory());
        StorePlayerIdInNormalShow(show2);
        (*show2.bravoTrainer()).language = gGameLanguage;
        if (*show2.bravoTrainer()).language == LANGUAGE_JAPANESE
            || (*show.bravoTrainer()).pokemonNameLanguage == LANGUAGE_JAPANESE
        {
            (*show2.bravoTrainer()).pokemonNameLanguage = LANGUAGE_JAPANESE;
        } else {
            (*show2.bravoTrainer()).pokemonNameLanguage =
                (*show.bravoTrainer()).pokemonNameLanguage;
        }
        DeleteTVShowInArrayByIdx(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
            LAST_TVSHOW_IDX,
        );
    }
}
pub fn BravoTrainerPokemonProfile_BeforeInterview1(r#move: u16) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    InterviewBefore_BravoTrainerPkmnProfile();
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        DeleteTVShowInArrayByIdx(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
            LAST_TVSHOW_IDX,
        );
        (*show.bravoTrainer()).r#move = r#move;
        (*show.bravoTrainer()).kind = TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE;
    }
}
pub fn BravoTrainerPokemonProfile_BeforeInterview2(contestStandingPlace: u8) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        (*show.bravoTrainer()).set_contestResult(contestStandingPlace);
        (*show.bravoTrainer()).set_contestCategory(gSpecialVar_ContestCategory.get() as u8);
        (*show.bravoTrainer()).set_contestRank(gSpecialVar_ContestRank.get() as u8);
        (*show.bravoTrainer()).species = GetMonData3(
            {
                let gl_i1 = gContestMonPartyIndex.get();
                crate::gl!(&gPlayerParty[gl_i1])
            },
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16;
        GetMonData3(
            {
                let gl_i2 = gContestMonPartyIndex.get();
                crate::gl!(&gPlayerParty[gl_i2])
            },
            MON_DATA_NICKNAME,
            crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).pokemonNickname[0])),
        );
        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
            &(show.bravoTrainer().r()).pokemonNickname[0]
        )));
        (*show.bravoTrainer()).pokemonNameLanguage = GetMonData2(
            {
                let gl_i3 = gContestMonPartyIndex.get();
                crate::gl!(&gPlayerParty[gl_i3])
            },
            MON_DATA_LANGUAGE,
        ) as u8;
    }
}
fn InterviewAfter_BravoTrainerBattleTowerProfile() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
    ));
    (*show.bravoTrainerTower()).kind = TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE;
    (*show.bravoTrainerTower()).active = TRUE;
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.bravoTrainerTower().r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.bravoTrainerTower().r()).opponentName[0])),
        crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2())
                .frontier
                .towerInterview
                .opponentName[0]
        )),
    );
    (*show.bravoTrainerTower()).species = crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .towerInterview
            .playerSpecies
    );
    (*show.bravoTrainerTower()).defeatedSpecies = crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .towerInterview
            .opponentSpecies
    );
    (*show.bravoTrainerTower()).numFights = GetCurrentBattleTowerWinStreak(
        crate::gl!((crate::save_blocks::save2()).frontier.towerLvlMode),
        0,
    );
    (*show.bravoTrainerTower()).wonTheChallenge =
        crate::gl!((crate::save_blocks::save2()).frontier.towerBattleOutcome);
    if crate::gl!((crate::save_blocks::save2()).frontier.towerLvlMode) == FRONTIER_LVL_50 {
        (*show.bravoTrainerTower()).btLevel = FRONTIER_MAX_LEVEL_50;
    } else {
        (*show.bravoTrainerTower()).btLevel = FRONTIER_MAX_LEVEL_OPEN;
    }
    (*show.bravoTrainerTower()).interviewResponse = gSpecialVar_0x8004.get() as u8;
    StorePlayerIdInNormalShow(show);
    (*show.bravoTrainerTower()).playerLanguage = gGameLanguage;
    if (*show.bravoTrainerTower()).playerLanguage == LANGUAGE_JAPANESE
        || crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .towerInterview
                .opponentLanguage
        ) == LANGUAGE_JAPANESE
    {
        (*show.bravoTrainerTower()).opponentLanguage = LANGUAGE_JAPANESE;
    } else {
        (*show.bravoTrainerTower()).opponentLanguage = crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .towerInterview
                .opponentLanguage
        );
    }
}
pub fn TryPutSmartShopperOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    if !(crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 60)
        && !(crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
            && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 55)
        && BernoulliTrial(21845) == 0
    {
        sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
            crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
        )));
        if sCurTVShowSlot.get() != -1
            && IsRecordMixShowAlreadySpawned(TVSHOW_SMART_SHOPPER, FALSE) != 1
        {
            SortPurchasesByQuantity();
            if crate::gl!(gMartPurchaseHistory[0].quantity) >= 20 {
                show = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                ));
                (*show.smartshopperShow()).kind = TVSHOW_SMART_SHOPPER;
                (*show.smartshopperShow()).active = FALSE;
                (*show.smartshopperShow()).shopLocation = crate::gl!(gMapHeader.regionMapSectionId);
                for i in 0..SMARTSHOPPER_NUM_ITEMS {
                    (*show.smartshopperShow()).itemIds[i] =
                        crate::gl!(gMartPurchaseHistory[i].itemId);
                    (*show.smartshopperShow()).itemAmounts[i] =
                        crate::gl!(gMartPurchaseHistory[i].quantity);
                }
                (*show.smartshopperShow()).priceReduced = IsPokeNewsActive(POKENEWS_SLATEPORT);
                StringCopy(
                    crate::global::Loan::to(crate::gl!(
                        &(show.smartshopperShow().r()).playerName[0]
                    )),
                    crate::global::View::of_cell(crate::gl!(
                        &(crate::save_blocks::save2()).playerName[0]
                    )),
                );
                StorePlayerIdInRecordMixShow(show);
                (*show.smartshopperShow()).language = gGameLanguage;
            }
        }
    }
}
pub fn PutNameRaterShowOnTheAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    InterviewBefore_NameRater();
    if gSpecialVar_Result.get() != 1 {
        GetMonData3(
            {
                let gl_i4 = crate::ffi::gSpecialVar_0x8004.get();
                crate::gl!(&gPlayerParty[gl_i4])
            },
            MON_DATA_NICKNAME,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        if StringLength(crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).playerName[0]
        ))) > 1
            && StringLength(crate::global::View::of_cell(crate::gl!(&gStringVar1[0]))) > 1
        {
            show = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
            ));
            (*show.nameRaterShow()).kind = TVSHOW_NAME_RATER_SHOW;
            (*show.nameRaterShow()).active = TRUE;
            (*show.nameRaterShow()).species = GetMonData3(
                {
                    let gl_i5 = crate::ffi::gSpecialVar_0x8004.get();
                    crate::gl!(&gPlayerParty[gl_i5])
                },
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) as u16;
            (*show.nameRaterShow()).random = (Random() as i32 % 3) as u8;
            (*show.nameRaterShow()).random2 = (Random() as i32 % 2) as u8;
            (*show.nameRaterShow()).randomSpecies =
                GetRandomDifferentSpeciesSeenByPlayer((*show.nameRaterShow()).species);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).trainerName[0])),
                crate::global::View::of_cell(crate::gl!(
                    &(crate::save_blocks::save2()).playerName[0]
                )),
            );
            GetMonData3(
                {
                    let gl_i6 = crate::ffi::gSpecialVar_0x8004.get();
                    crate::gl!(&gPlayerParty[gl_i6])
                },
                MON_DATA_NICKNAME,
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).pokemonName[0])),
            );
            StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
                &(show.nameRaterShow().r()).pokemonName[0]
            )));
            StorePlayerIdInNormalShow(show);
            (*show.nameRaterShow()).language = gGameLanguage;
            (*show.nameRaterShow()).pokemonNameLanguage = GetMonData2(
                {
                    let gl_i7 = crate::ffi::gSpecialVar_0x8004.get();
                    crate::gl!(&gPlayerParty[gl_i7])
                },
                MON_DATA_LANGUAGE,
            ) as u8;
        }
    }
}
pub fn StartMassOutbreak() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    crate::gl!(
        (crate::save_blocks::save1()).outbreakPokemonSpecies = (*show.massOutbreak()).species
    );
    crate::gl!(
        (crate::save_blocks::save1()).outbreakLocationMapNum =
            (*show.massOutbreak()).locationMapNum
    );
    crate::gl!(
        (crate::save_blocks::save1()).outbreakLocationMapGroup =
            (*show.massOutbreak()).locationMapGroup
    );
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonLevel = (*show.massOutbreak()).level);
    crate::gl!((crate::save_blocks::save1()).outbreakUnused1 = (*show.massOutbreak()).unused1);
    crate::gl!((crate::save_blocks::save1()).outbreakUnused2 = (*show.massOutbreak()).unused2);
    crate::gl!(
        (crate::save_blocks::save1()).outbreakPokemonMoves[0] = (*show.massOutbreak()).moves[0]
    );
    crate::gl!(
        (crate::save_blocks::save1()).outbreakPokemonMoves[1] = (*show.massOutbreak()).moves[1]
    );
    crate::gl!(
        (crate::save_blocks::save1()).outbreakPokemonMoves[2] = (*show.massOutbreak()).moves[2]
    );
    crate::gl!(
        (crate::save_blocks::save1()).outbreakPokemonMoves[3] = (*show.massOutbreak()).moves[3]
    );
    crate::gl!((crate::save_blocks::save1()).outbreakUnused3 = (*show.massOutbreak()).unused3);
    crate::gl!(
        (crate::save_blocks::save1()).outbreakPokemonProbability =
            (*show.massOutbreak()).probability
    );
    crate::gl!((crate::save_blocks::save1()).outbreakDaysLeft = 2);
}
#[unsafe(no_mangle)]
pub fn PutLilycoveContestLadyShowOnTheAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    Script_FindFirstEmptyNormalTVShowSlot();
    if gSpecialVar_Result.get() != TRUE as u16 {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        BufferContestLadyLanguage(crate::global::Loan::to(crate::gl!(
            &(show.contestLady().r()).language
        )));
        (*show.contestLady()).pokemonNameLanguage = GAME_LANGUAGE;
        (*show.contestLady()).kind = TVSHOW_LILYCOVE_CONTEST_LADY;
        (*show.contestLady()).active = TRUE;
        BufferContestLadyPlayerName(crate::global::Loan::to(crate::gl!(
            &(show.contestLady().r()).playerName[0]
        )));
        BufferContestLadyMonName(
            crate::global::Loan::to(crate::gl!(&(show.contestLady().r()).contestCategory)),
            crate::global::Loan::to(crate::gl!(&(show.contestLady().r()).nickname[0])),
        );
        (*show.contestLady()).pokeblockState = GetContestLadyPokeblockState();
        StorePlayerIdInNormalShow(show);
    }
}
fn InterviewAfter_FanClubLetter() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
    ));
    (*show.fanclubLetter()).kind = TVSHOW_FAN_CLUB_LETTER;
    (*show.fanclubLetter()).active = TRUE;
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.fanclubLetter().r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    (*show.fanclubLetter()).species = GetMonData3(
        {
            let gl_i8 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i8])
        },
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) as u16;
    StorePlayerIdInNormalShow(show);
    (*show.fanclubLetter()).language = gGameLanguage;
}
fn InterviewAfter_RecentHappenings() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
    ));
    (*show.recentHappenings()).kind = TVSHOW_RECENT_HAPPENINGS;
    (*show.recentHappenings()).active = TRUE;
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.recentHappenings().r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    (*show.recentHappenings()).species = SPECIES_NONE;
    StorePlayerIdInNormalShow(show);
    (*show.recentHappenings()).language = gGameLanguage;
}
fn InterviewAfter_PkmnFanClubOpinions() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
    ));
    (*show.fanclubOpinions()).kind = TVSHOW_PKMN_FAN_CLUB_OPINIONS;
    (*show.fanclubOpinions()).active = TRUE;
    (*show.fanclubOpinions()).set_friendshipHighNybble(
        (GetMonData3(
            {
                let gl_i9 = GetLeadMonIndex();
                crate::gl!(&gPlayerParty[gl_i9])
            },
            MON_DATA_FRIENDSHIP,
            crate::global::Link::NULL,
        ) >> 4) as u8,
    );
    (*show.fanclubOpinions()).set_questionAsked(gSpecialVar_0x8007.get() as u8);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(show.fanclubOpinions().r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    GetMonData3(
        {
            let gl_i10 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i10])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&(show.fanclubOpinions().r()).nickname[0])),
    );
    StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
        &(show.fanclubOpinions().r()).nickname[0]
    )));
    (*show.fanclubOpinions()).species = GetMonData3(
        {
            let gl_i11 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i11])
        },
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) as u16;
    StorePlayerIdInNormalShow(show);
    (*show.fanclubOpinions()).language = gGameLanguage;
    if gGameLanguage == LANGUAGE_JAPANESE
        || GetMonData2(
            {
                let gl_i12 = GetLeadMonIndex();
                crate::gl!(&gPlayerParty[gl_i12])
            },
            MON_DATA_LANGUAGE,
        ) == LANGUAGE_JAPANESE as u32
    {
        (*show.fanclubOpinions()).pokemonNameLanguage = LANGUAGE_JAPANESE;
    } else {
        (*show.fanclubOpinions()).pokemonNameLanguage = GetMonData2(
            {
                let gl_i13 = GetLeadMonIndex();
                crate::gl!(&gPlayerParty[gl_i13])
            },
            MON_DATA_LANGUAGE,
        ) as u8;
    }
}
fn InterviewAfter_Dummy() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
    ));
}
fn TryStartRandomMassOutbreak() {
    let mut outbreakIdx: u16 = 0;
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    if FlagGet(FLAG_SYS_GAME_CLEAR) != 0 {
        for i in 0..LAST_TVSHOW_IDX {
            if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind)
                == TVSHOW_MASS_OUTBREAK
            {
                return;
            }
        }
        if BernoulliTrial(327) == 0 {
            sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
                crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
            )));
            if sCurTVShowSlot.get() != -1 {
                outbreakIdx = Random() % 5;
                show = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                ));
                (*show.massOutbreak()).kind = TVSHOW_MASS_OUTBREAK;
                (*show.massOutbreak()).active = TRUE;
                (*show.massOutbreak()).level = sPokeOutbreakSpeciesList[outbreakIdx].level;
                (*show.massOutbreak()).unused1 = 0;
                (*show.massOutbreak()).unused3 = 0;
                (*show.massOutbreak()).species = sPokeOutbreakSpeciesList[outbreakIdx].species;
                (*show.massOutbreak()).unused2 = 0;
                (*show.massOutbreak()).moves[0] = sPokeOutbreakSpeciesList[outbreakIdx].moves[0];
                (*show.massOutbreak()).moves[1] = sPokeOutbreakSpeciesList[outbreakIdx].moves[1];
                (*show.massOutbreak()).moves[2] = sPokeOutbreakSpeciesList[outbreakIdx].moves[2];
                (*show.massOutbreak()).moves[3] = sPokeOutbreakSpeciesList[outbreakIdx].moves[3];
                (*show.massOutbreak()).locationMapNum =
                    sPokeOutbreakSpeciesList[outbreakIdx].location;
                (*show.massOutbreak()).locationMapGroup = 0;
                (*show.massOutbreak()).unused4 = 0;
                (*show.massOutbreak()).probability = 50;
                (*show.massOutbreak()).unused5 = 0;
                (*show.massOutbreak()).daysBeforeOutbreak = 1;
                StorePlayerIdInNormalShow(show);
                (*show.massOutbreak()).language = gGameLanguage;
            }
        }
    }
}
pub fn EndMassOutbreak() {
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonSpecies = SPECIES_NONE);
    crate::gl!((crate::save_blocks::save1()).outbreakLocationMapNum = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakLocationMapGroup = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonLevel = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakUnused1 = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakUnused2 = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonMoves[0] = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonMoves[1] = MOVE_NONE);
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonMoves[2] = MOVE_NONE);
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonMoves[3] = MOVE_NONE);
    crate::gl!((crate::save_blocks::save1()).outbreakUnused3 = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakPokemonProbability = 0);
    crate::gl!((crate::save_blocks::save1()).outbreakDaysLeft = 0);
}
#[unsafe(no_mangle)]
pub fn UpdateTVShowsPerDay(days: u16) {
    UpdateTimeBeforeMassOutbreak(days);
    TryEndMassOutbreak(days);
    UpdatePokeNewsCountdown(days);
    ResolveWorldOfMastersShow(days);
    ResolveNumberOneShow(days);
}
fn UpdateTimeBeforeMassOutbreak(days: u16) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    if crate::gl!((crate::save_blocks::save1()).outbreakPokemonSpecies) == SPECIES_NONE {
        for i in 0..LAST_TVSHOW_IDX {
            if crate::gl!((crate::save_blocks::save1()).tvShows[i].massOutbreak.kind)
                == TVSHOW_MASS_OUTBREAK
                && crate::gl!((crate::save_blocks::save1()).tvShows[i].massOutbreak.active) == TRUE
            {
                show =
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[i]));
                if (*show.massOutbreak()).daysBeforeOutbreak < days {
                    (*show.massOutbreak()).daysBeforeOutbreak = 0;
                } else {
                    (*show.massOutbreak()).daysBeforeOutbreak -= days;
                }
                break;
            }
        }
    }
}
fn TryEndMassOutbreak(days: u16) {
    if crate::gl!((crate::save_blocks::save1()).outbreakDaysLeft) <= days {
        EndMassOutbreak();
    } else {
        crate::gl!((crate::save_blocks::save1()).outbreakDaysLeft -= days);
    }
}
pub fn RecordFishingAttemptForTV(caughtFish: u8) {
    if caughtFish != 0 {
        if sPokemonAnglerAttemptCounters.get() >> 8 > 4 {
            TryPutFishingAdviceOnAir();
        }
        sPokemonAnglerAttemptCounters.set(sPokemonAnglerAttemptCounters.get() & 0xFF);
        if sPokemonAnglerAttemptCounters.get() != 0xFF {
            sPokemonAnglerAttemptCounters.set(sPokemonAnglerAttemptCounters.get() + 0x01);
        }
    } else {
        if sPokemonAnglerAttemptCounters.get() as u8 > 4 {
            TryPutFishingAdviceOnAir();
        }
        sPokemonAnglerAttemptCounters.set(sPokemonAnglerAttemptCounters.get() & 0xFF00);
        if sPokemonAnglerAttemptCounters.get() >> 8 != 0xFF {
            sPokemonAnglerAttemptCounters.set(sPokemonAnglerAttemptCounters.get() + 0x0100);
        }
    }
}
fn TryPutFishingAdviceOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1
        && IsRecordMixShowAlreadySpawned(TVSHOW_FISHING_ADVICE, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.pokemonAngler()).kind = TVSHOW_FISHING_ADVICE;
        (*show.pokemonAngler()).active = FALSE;
        (*show.pokemonAngler()).nBites = sPokemonAnglerAttemptCounters.get() as u8;
        (*show.pokemonAngler()).nFails = (sPokemonAnglerAttemptCounters.get() >> 8) as u8;
        (*show.pokemonAngler()).species = sPokemonAnglerSpecies.get();
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.pokemonAngler().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StorePlayerIdInRecordMixShow(show);
        (*show.pokemonAngler()).language = gGameLanguage;
    }
}
pub fn SetPokemonAnglerSpecies(species: u16) {
    sPokemonAnglerSpecies.set(species);
}
fn ResolveWorldOfMastersShow(days: u16) {
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    if (*show.worldOfMasters()).kind == TVSHOW_WORLD_OF_MASTERS {
        if (*show.worldOfMasters()).numPokeCaught >= 20 {
            TryPutWorldOfMastersOnAir();
        }
        DeleteTVShowInArrayByIdx(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
            LAST_TVSHOW_IDX,
        );
    }
}
fn TryPutWorldOfMastersOnAir() {
    let mut show2: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let show: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[24]));
    if BernoulliTrial(65535) == 0 {
        sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
            crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
        )));
        if sCurTVShowSlot.get() != -1
            && IsRecordMixShowAlreadySpawned(TVSHOW_WORLD_OF_MASTERS, FALSE) != 1
        {
            show2 = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
            ));
            (*show2.worldOfMasters()).kind = TVSHOW_WORLD_OF_MASTERS;
            (*show2.worldOfMasters()).active = FALSE;
            (*show2.worldOfMasters()).numPokeCaught = (*show.worldOfMasters()).numPokeCaught;
            (*show2.worldOfMasters()).steps =
                GetGameStat(GAME_STAT_STEPS) as u16 - (*show.worldOfMasters()).steps;
            (*show2.worldOfMasters()).caughtPoke = (*show.worldOfMasters()).caughtPoke;
            (*show2.worldOfMasters()).species = (*show.worldOfMasters()).species;
            (*show2.worldOfMasters()).location = (*show.worldOfMasters()).location;
            StringCopy(
                crate::global::Loan::to(crate::gl!(&(show2.worldOfMasters().r()).playerName[0])),
                crate::global::View::of_cell(crate::gl!(
                    &(crate::save_blocks::save2()).playerName[0]
                )),
            );
            StorePlayerIdInRecordMixShow(show2);
            (*show2.worldOfMasters()).language = gGameLanguage;
            DeleteTVShowInArrayByIdx(
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                LAST_TVSHOW_IDX,
            );
        }
    }
}
pub fn TryPutTodaysRivalTrainerOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut i: u32 = 0;
    let mut nBadges: u8 = 0;
    IsRecordMixShowAlreadySpawned(TVSHOW_TODAYS_RIVAL_TRAINER, TRUE);
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.rivalTrainer()).kind = TVSHOW_TODAYS_RIVAL_TRAINER;
        (*show.rivalTrainer()).active = FALSE;
        i = FLAG_BADGE01_GET;
        nBadges = 0;
        while i < 2159 {
            if FlagGet(i as u16) != 0 {
                nBadges += 1;
            }
            i += 1;
        }
        (*show.rivalTrainer()).badgeCount = nBadges;
        if IsNationalPokedexEnabled() != 0 {
            (*show.rivalTrainer()).dexCount = GetNationalPokedexCount(FLAG_GET_CAUGHT);
        } else {
            (*show.rivalTrainer()).dexCount = GetHoennPokedexCount(FLAG_GET_CAUGHT);
        }
        (*show.rivalTrainer()).location = crate::gl!(gMapHeader.regionMapSectionId);
        (*show.rivalTrainer()).mapLayoutId = crate::gl!(gMapHeader.mapLayoutId);
        (*show.rivalTrainer()).nSilverSymbols = 0;
        (*show.rivalTrainer()).nGoldSymbols = 0;
        for i in 0..(NUM_FRONTIER_FACILITIES as u32) {
            if FlagGet(sSilverSymbolFlags[i]) == TRUE {
                (*show.rivalTrainer()).nSilverSymbols += 1;
            }
            if FlagGet(sGoldSymbolFlags[i]) == TRUE {
                (*show.rivalTrainer()).nGoldSymbols += 1;
            }
        }
        (*show.rivalTrainer()).battlePoints =
            crate::gl!((crate::save_blocks::save2()).frontier.battlePoints);
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.rivalTrainer().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StorePlayerIdInRecordMixShow(show);
        (*show.rivalTrainer()).language = gGameLanguage;
    }
}
#[unsafe(no_mangle)]
pub fn TryPutTrendWatcherOnAir(words: crate::global::Loan<'_, u16>) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 && IsRecordMixShowAlreadySpawned(TVSHOW_TREND_WATCHER, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.trendWatcher()).kind = TVSHOW_TREND_WATCHER;
        (*show.trendWatcher()).active = FALSE;
        (*show.trendWatcher()).gender = crate::gl!((crate::save_blocks::save2()).playerGender);
        (*show.trendWatcher()).words[0] = *words;
        (*show.trendWatcher()).words[1] = *words.at(1);
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.trendWatcher().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StorePlayerIdInRecordMixShow(show);
        (*show.trendWatcher()).language = gGameLanguage;
    }
}
#[unsafe(no_mangle)]
pub fn TryPutTreasureInvestigatorsOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1
        && IsRecordMixShowAlreadySpawned(TVSHOW_TREASURE_INVESTIGATORS, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.treasureInvestigators()).kind = TVSHOW_TREASURE_INVESTIGATORS;
        (*show.treasureInvestigators()).active = FALSE;
        (*show.treasureInvestigators()).item = crate::ffi::gSpecialVar_0x8005.get();
        (*show.treasureInvestigators()).location = crate::gl!(gMapHeader.regionMapSectionId);
        (*show.treasureInvestigators()).mapLayoutId = crate::gl!(gMapHeader.mapLayoutId);
        StringCopy(
            crate::global::Loan::to(crate::gl!(
                &(show.treasureInvestigators().r()).playerName[0]
            )),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StorePlayerIdInRecordMixShow(show);
        (*show.treasureInvestigators()).language = gGameLanguage;
    }
}
pub fn TryPutFindThatGamerOnAir(nCoinsPaidOut: u16) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut flag: u8 = 0;
    let mut nCoinsWon: u16 = 0;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1
        && IsRecordMixShowAlreadySpawned(TVSHOW_FIND_THAT_GAMER, FALSE) != 1
    {
        flag = FALSE;
        'l1: {
            match sFindThatGamerWhichGame.get() {
                SLOT_MACHINE => {
                    if nCoinsPaidOut as i32 >= sFindThatGamerCoinsSpent.get() as i32 + 200 {
                        flag = TRUE;
                        nCoinsWon = nCoinsPaidOut - sFindThatGamerCoinsSpent.get();
                        break 'l1;
                    }
                    if sFindThatGamerCoinsSpent.get() >= 100
                        && nCoinsPaidOut as i32 <= sFindThatGamerCoinsSpent.get() as i32 - 100
                    {
                        nCoinsWon = sFindThatGamerCoinsSpent.get() - nCoinsPaidOut;
                        break 'l1;
                    }
                    return;
                }
                ROULETTE => {
                    if nCoinsPaidOut as i32 >= sFindThatGamerCoinsSpent.get() as i32 + 50 {
                        flag = TRUE;
                        nCoinsWon = nCoinsPaidOut - sFindThatGamerCoinsSpent.get();
                        break 'l1;
                    }
                    if sFindThatGamerCoinsSpent.get() >= 50
                        && nCoinsPaidOut as i32 <= sFindThatGamerCoinsSpent.get() as i32 - 50
                    {
                        nCoinsWon = sFindThatGamerCoinsSpent.get() - nCoinsPaidOut;
                        break 'l1;
                    }
                    return;
                }
                _ => {
                    return;
                }
            }
        }
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.findThatGamer()).kind = TVSHOW_FIND_THAT_GAMER;
        (*show.findThatGamer()).active = FALSE;
        (*show.findThatGamer()).nCoins = nCoinsWon;
        (*show.findThatGamer()).whichGame = sFindThatGamerWhichGame.get();
        (*show.findThatGamer()).won = flag;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.findThatGamer().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        StorePlayerIdInRecordMixShow(show);
        (*show.findThatGamer()).language = gGameLanguage;
    }
}
pub fn AlertTVThatPlayerPlayedSlotMachine(nCoinsSpent: u16) {
    sFindThatGamerWhichGame.set(SLOT_MACHINE);
    sFindThatGamerCoinsSpent.set(nCoinsSpent);
}
pub fn AlertTVThatPlayerPlayedRoulette(nCoinsSpent: u16) {
    sFindThatGamerWhichGame.set(ROULETTE);
    sFindThatGamerCoinsSpent.set(nCoinsSpent);
}
fn SecretBaseVisit_CalculateDecorationData(show: crate::global::Link<TVShow>) {
    let mut j: u8 = 0;
    let mut k: u16 = 0;
    let mut decoration: u8 = 0;
    for i in 0..DECOR_MAX_SECRET_BASE {
        crate::gl!(sTV_DecorationsBuffer[i] = DECOR_NONE);
    }
    let mut i: u8 = 0;
    let mut n: u8 = 0;
    while i < DECOR_MAX_SECRET_BASE {
        decoration = crate::gl!((crate::save_blocks::save1()).secretBases[0].decorations[i]);
        if decoration != DECOR_NONE {
            for j in 0..DECOR_MAX_SECRET_BASE {
                if crate::gl!(sTV_DecorationsBuffer[j]) == DECOR_NONE {
                    crate::gl!(sTV_DecorationsBuffer[j] = decoration);
                    n += 1;
                    break;
                }
                if crate::gl!(sTV_DecorationsBuffer[j]) == decoration {
                    break;
                }
            }
        }
        i += 1;
    }
    if n > 4 {
        (*show.secretBaseVisit()).numDecorations = 4;
    } else {
        (*show.secretBaseVisit()).numDecorations = n;
    }
    match (*show.secretBaseVisit()).numDecorations {
        0 => {}
        1 => {
            (*show.secretBaseVisit()).decorations[0] = crate::gl!(sTV_DecorationsBuffer[0]);
        }
        _ => {
            k = 0;
            while (k as i32) < n as i32 * n as i32 {
                decoration = rem_i32(Random() as i32, n as i32) as u8;
                j = rem_i32(Random() as i32, n as i32) as u8;
                i = crate::gl!(sTV_DecorationsBuffer[decoration]);
                crate::gl!(
                    sTV_DecorationsBuffer[decoration] = crate::gl!(sTV_DecorationsBuffer[j])
                );
                crate::gl!(sTV_DecorationsBuffer[j] = i);
                k += 1;
            }
            i = 0;
            while i < (*show.secretBaseVisit()).numDecorations {
                (*show.secretBaseVisit()).decorations[i] = crate::gl!(sTV_DecorationsBuffer[i]);
                i += 1;
            }
        }
    }
}
fn SecretBaseVisit_CalculatePartyData(show: crate::global::Link<TVShow>) {
    let mut r#move: u16 = 0;
    let mut numMoves: u8 = 0;
    let mut i: u8 = 0;
    let mut numPokemon: u8 = 0;
    while i < PARTY_SIZE as u8 {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) != SPECIES_NONE as u32
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0
        {
            crate::gl!(
                sTV_SecretBaseVisitMonsTemp[numPokemon].level =
                    GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_LEVEL) as u8
            );
            crate::gl!(
                sTV_SecretBaseVisitMonsTemp[numPokemon].species =
                    GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) as u16
            );
            numMoves = 0;
            r#move = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_MOVE1) as u16;
            if r#move != MOVE_NONE {
                crate::gl!(sTV_SecretBaseVisitMovesTemp[numMoves] = r#move);
                numMoves += 1;
            }
            r#move = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_MOVE2) as u16;
            if r#move != MOVE_NONE {
                crate::gl!(sTV_SecretBaseVisitMovesTemp[numMoves] = r#move);
                numMoves += 1;
            }
            r#move = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_MOVE3) as u16;
            if r#move != MOVE_NONE {
                crate::gl!(sTV_SecretBaseVisitMovesTemp[numMoves] = r#move);
                numMoves += 1;
            }
            r#move = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_MOVE4) as u16;
            if r#move != MOVE_NONE {
                crate::gl!(sTV_SecretBaseVisitMovesTemp[numMoves] = r#move);
                numMoves += 1;
            }
            crate::gl!(
                sTV_SecretBaseVisitMonsTemp[numPokemon].r#move = {
                    let gl_i0 = rem_i32(Random() as i32, numMoves as i32);
                    crate::gl!(sTV_SecretBaseVisitMovesTemp[gl_i0])
                }
            );
            numPokemon += 1;
        }
        i += 1;
    }
    let mut sum: u16 = 0;
    for i in 0..numPokemon {
        sum += crate::gl!(sTV_SecretBaseVisitMonsTemp[i].level) as u16;
    }
    (*show.secretBaseVisit()).avgLevel = div_i32(sum as i32, numPokemon as i32) as u8;
    let j: u16 = rem_i32(Random() as i32, numPokemon as i32) as u16;
    (*show.secretBaseVisit()).species = crate::gl!(sTV_SecretBaseVisitMonsTemp[j].species);
    (*show.secretBaseVisit()).r#move = crate::gl!(sTV_SecretBaseVisitMonsTemp[j].r#move);
}
pub fn TryPutSecretBaseVisitOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    IsRecordMixShowAlreadySpawned(TVSHOW_SECRET_BASE_VISIT, TRUE);
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.secretBaseVisit()).kind = TVSHOW_SECRET_BASE_VISIT;
        (*show.secretBaseVisit()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.secretBaseVisit().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        SecretBaseVisit_CalculateDecorationData(show);
        SecretBaseVisit_CalculatePartyData(show);
        StorePlayerIdInRecordMixShow(show);
        (*show.secretBaseVisit()).language = gGameLanguage;
    }
}
pub fn TryPutBreakingNewsOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut balls: u16 = 0;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 && IsRecordMixShowAlreadySpawned(TVSHOW_BREAKING_NEWS, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.breakingNews()).kind = TVSHOW_BREAKING_NEWS;
        (*show.breakingNews()).active = FALSE;
        balls = 0;
        for i in 0..11u8 {
            balls += crate::gl!(gBattleResults.catchAttempts[i]) as u16;
        }
        if crate::gl!(gBattleResults.usedMasterBall()) != 0 {
            balls += 1;
        }
        (*show.breakingNews()).location = crate::gl!(gMapHeader.regionMapSectionId);
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.breakingNews()).poke1Species = crate::gl!(gBattleResults.playerMon1Species);
        match gBattleOutcome.get() {
            B_OUTCOME_LOST | B_OUTCOME_DREW => {
                (*show.breakingNews()).kind = TVSHOW_OFF_AIR;
                return;
            }
            B_OUTCOME_CAUGHT => {
                (*show.breakingNews()).outcome = 0;
            }
            B_OUTCOME_WON => {
                (*show.breakingNews()).outcome = 1;
            }
            B_OUTCOME_RAN | B_OUTCOME_PLAYER_TELEPORTED | B_OUTCOME_NO_SAFARI_BALLS => {
                (*show.breakingNews()).outcome = 2;
            }
            B_OUTCOME_MON_FLED | B_OUTCOME_MON_TELEPORTED => {
                (*show.breakingNews()).outcome = 3;
            }
            _ => {}
        }
        (*show.breakingNews()).lastOpponentSpecies = crate::gl!(gBattleResults.lastOpponentSpecies);
        match (*show.breakingNews()).outcome {
            0 => {
                if crate::gl!(gBattleResults.usedMasterBall()) != 0 {
                    (*show.breakingNews()).caughtMonBall = ITEM_MASTER_BALL;
                } else {
                    (*show.breakingNews()).caughtMonBall =
                        crate::gl!(gBattleResults.caughtMonBall()) as u16;
                }
                (*show.breakingNews()).balls = balls;
            }
            1 => {
                (*show.breakingNews()).lastUsedMove = crate::gl!(gBattleResults.lastUsedMovePlayer);
            }
            2 | 3 => {}
            _ => {}
        }
        StorePlayerIdInRecordMixShow(show);
        (*show.breakingNews()).language = gGameLanguage;
    }
}
#[unsafe(no_mangle)]
pub fn TryPutLotteryWinnerReportOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 && IsRecordMixShowAlreadySpawned(TVSHOW_LOTTO_WINNER, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.lottoWinner()).kind = TVSHOW_LOTTO_WINNER;
        (*show.lottoWinner()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.lottoWinner().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.lottoWinner()).whichPrize = 4 - gSpecialVar_0x8004.get() as u8;
        (*show.lottoWinner()).item = crate::ffi::gSpecialVar_0x8005.get();
        StorePlayerIdInRecordMixShow(show);
        (*show.lottoWinner()).language = gGameLanguage;
    }
}
pub fn TryPutBattleSeminarOnAir(
    foeSpecies: u16,
    species: u16,
    moveIndex: u8,
    movePtr: crate::global::Loan<'_, u16>,
    betterMove: u16,
) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut j: u8 = 0;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1
        && IsRecordMixShowAlreadySpawned(TVSHOW_BATTLE_SEMINAR, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.battleSeminar()).kind = TVSHOW_BATTLE_SEMINAR;
        (*show.battleSeminar()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.battleSeminar().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.battleSeminar()).foeSpecies = foeSpecies;
        (*show.battleSeminar()).species = species;
        (*show.battleSeminar()).r#move = *movePtr.at(moveIndex);
        j = 0;
        for i in 0..(MAX_MON_MOVES as u8) {
            if i != moveIndex && *movePtr.at(i) != 0 {
                (*show.battleSeminar()).otherMoves[j] = *movePtr.at(i);
                j += 1;
            }
        }
        (*show.battleSeminar()).nOtherMoves = j;
        (*show.battleSeminar()).betterMove = betterMove;
        StorePlayerIdInRecordMixShow(show);
        (*show.battleSeminar()).language = gGameLanguage;
    }
}
#[unsafe(no_mangle)]
pub fn TryPutSafariFanClubOnAir(monsCaught: u8, pokeblocksUsed: u8) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1
        && IsRecordMixShowAlreadySpawned(TVSHOW_SAFARI_FAN_CLUB, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.safariFanClub()).kind = TVSHOW_SAFARI_FAN_CLUB;
        (*show.safariFanClub()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.safariFanClub().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.safariFanClub()).monsCaught = monsCaught;
        (*show.safariFanClub()).pokeblocksUsed = pokeblocksUsed;
        StorePlayerIdInRecordMixShow(show);
        (*show.safariFanClub()).language = gGameLanguage;
    }
}
#[unsafe(no_mangle)]
pub fn TryPutSpotTheCutiesOnAir(pokemon: &crate::global::Global<Pokemon>, ribbonMonDataIdx: u8) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 && IsRecordMixShowAlreadySpawned(TVSHOW_CUTIES, FALSE) != 1 {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.cuties()).kind = TVSHOW_CUTIES;
        (*show.cuties()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.cuties().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        GetMonData3(
            pokemon,
            MON_DATA_NICKNAME,
            crate::global::Loan::to(crate::gl!(&(show.cuties().r()).nickname[0])),
        );
        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
            &(show.cuties().r()).nickname[0]
        )));
        (*show.cuties()).nRibbons = GetRibbonCount(pokemon);
        (*show.cuties()).selectedRibbon = MonDataIdxToRibbon(ribbonMonDataIdx);
        StorePlayerIdInRecordMixShow(show);
        (*show.cuties()).language = gGameLanguage;
        if (*show.cuties()).language == LANGUAGE_JAPANESE
            || GetMonData2(pokemon, MON_DATA_LANGUAGE) == LANGUAGE_JAPANESE as u32
        {
            (*show.cuties()).pokemonNameLanguage = LANGUAGE_JAPANESE;
        } else {
            (*show.cuties()).pokemonNameLanguage = GetMonData2(pokemon, MON_DATA_LANGUAGE) as u8;
        }
    }
}
#[unsafe(no_mangle)]
pub fn GetRibbonCount(pokemon: &crate::global::Global<Pokemon>) -> u8 {
    let mut nRibbons: u8 = 0;
    nRibbons += GetMonData2(pokemon, MON_DATA_COOL_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_BEAUTY_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_CUTE_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_SMART_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_TOUGH_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_CHAMPION_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_WINNING_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_VICTORY_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_ARTIST_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_EFFORT_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_MARINE_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_LAND_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_SKY_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_COUNTRY_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_NATIONAL_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_EARTH_RIBBON) as u8;
    nRibbons += GetMonData2(pokemon, MON_DATA_WORLD_RIBBON) as u8;
    nRibbons
}
fn MonDataIdxToRibbon(monDataIdx: u8) -> u8 {
    if monDataIdx == MON_DATA_CHAMPION_RIBBON as u8 {
        return CHAMPION_RIBBON;
    }
    if monDataIdx == MON_DATA_COOL_RIBBON as u8 {
        return COOL_RIBBON_NORMAL;
    }
    if monDataIdx == MON_DATA_BEAUTY_RIBBON as u8 {
        return BEAUTY_RIBBON_NORMAL;
    }
    if monDataIdx == MON_DATA_CUTE_RIBBON as u8 {
        return CUTE_RIBBON_NORMAL;
    }
    if monDataIdx == MON_DATA_SMART_RIBBON as u8 {
        return SMART_RIBBON_NORMAL;
    }
    if monDataIdx == MON_DATA_TOUGH_RIBBON as u8 {
        return TOUGH_RIBBON_NORMAL;
    }
    if monDataIdx == MON_DATA_WINNING_RIBBON as u8 {
        return WINNING_RIBBON;
    }
    if monDataIdx == MON_DATA_VICTORY_RIBBON as u8 {
        return VICTORY_RIBBON;
    }
    if monDataIdx == MON_DATA_ARTIST_RIBBON as u8 {
        return ARTIST_RIBBON;
    }
    if monDataIdx == MON_DATA_EFFORT_RIBBON as u8 {
        return EFFORT_RIBBON;
    }
    if monDataIdx == MON_DATA_MARINE_RIBBON as u8 {
        return MARINE_RIBBON;
    }
    if monDataIdx == MON_DATA_LAND_RIBBON as u8 {
        return LAND_RIBBON;
    }
    if monDataIdx == MON_DATA_SKY_RIBBON as u8 {
        return SKY_RIBBON;
    }
    if monDataIdx == MON_DATA_COUNTRY_RIBBON as u8 {
        return COUNTRY_RIBBON;
    }
    if monDataIdx == MON_DATA_NATIONAL_RIBBON as u8 {
        return NATIONAL_RIBBON;
    }
    if monDataIdx == MON_DATA_EARTH_RIBBON as u8 {
        return EARTH_RIBBON;
    }
    if monDataIdx == MON_DATA_WORLD_RIBBON as u8 {
        return WORLD_RIBBON;
    }
    CHAMPION_RIBBON
}
#[unsafe(no_mangle)]
pub fn TryPutTrainerFanClubOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1
        && IsRecordMixShowAlreadySpawned(TVSHOW_TRAINER_FAN_CLUB, FALSE) != 1
    {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.trainerFanClub()).kind = TVSHOW_TRAINER_FAN_CLUB;
        (*show.trainerFanClub()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.trainerFanClub().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.trainerFanClub()).words[0] =
            crate::gl!((crate::save_blocks::save1()).easyChatProfile[0]);
        (*show.trainerFanClub()).words[1] =
            crate::gl!((crate::save_blocks::save1()).easyChatProfile[1]);
        StorePlayerIdInRecordMixShow(show);
        (*show.trainerFanClub()).language = gGameLanguage;
    }
}
#[unsafe(no_mangle)]
pub fn ShouldHideFanClubInterviewer() -> u8 {
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() == -1 {
        return TRUE;
    }
    TryReplaceOldTVShowOfKind(TVSHOW_FAN_CLUB_SPECIAL);
    if gSpecialVar_Result.get() == TRUE as u16 {
        return TRUE;
    }
    if crate::gl!((crate::save_blocks::save1()).linkBattleRecords.entries[0].name[0]) == EOS {
        return TRUE;
    }
    FALSE
}
pub fn ShouldAirFrontierTVShow() -> u8 {
    let mut playerId: u32 = 0;
    let mut shows: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    if IsRecordMixShowAlreadySpawned(TVSHOW_FRONTIER, FALSE) == TRUE {
        shows = crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0]));
        playerId = GetPlayerIDAsU32();
        for showIdx in NUM_NORMAL_TVSHOW_SLOTS..LAST_TVSHOW_IDX {
            if (*shows.at(showIdx).common()).kind == TVSHOW_FRONTIER
                && playerId & 0xFF == (*shows.at(showIdx).common()).trainerIdLo as u32
                && playerId >> 8 & 0xFF == (*shows.at(showIdx).common()).trainerIdHi as u32
            {
                DeleteTVShowInArrayByIdx(
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                    showIdx,
                );
                CompactTVShowArray(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).tvShows[0]
                )));
                return TRUE;
            }
        }
    }
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() == -1 {
        return FALSE;
    }
    TRUE
}
pub fn TryPutFrontierTVShowOnAir(winStreak: u16, facilityAndMode: u8) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.frontier()).kind = TVSHOW_FRONTIER;
        (*show.frontier()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.frontier()).winStreak = winStreak;
        (*show.frontier()).facilityAndMode = facilityAndMode;
        match facilityAndMode {
            FRONTIER_SHOW_TOWER_SINGLES
            | FRONTIER_SHOW_DOME_SINGLES
            | FRONTIER_SHOW_DOME_DOUBLES
            | FRONTIER_SHOW_FACTORY_SINGLES
            | FRONTIER_SHOW_FACTORY_DOUBLES
            | FRONTIER_SHOW_PIKE
            | FRONTIER_SHOW_ARENA
            | FRONTIER_SHOW_PALACE_SINGLES
            | FRONTIER_SHOW_PALACE_DOUBLES
            | FRONTIER_SHOW_PYRAMID => {
                (*show.frontier()).species1 = GetMonData3(
                    crate::gl!(&gPlayerParty[0]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species2 = GetMonData3(
                    crate::gl!(&gPlayerParty[1]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species3 = GetMonData3(
                    crate::gl!(&gPlayerParty[2]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
            }
            FRONTIER_SHOW_TOWER_DOUBLES => {
                (*show.frontier()).species1 = GetMonData3(
                    crate::gl!(&gPlayerParty[0]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species2 = GetMonData3(
                    crate::gl!(&gPlayerParty[1]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species3 = GetMonData3(
                    crate::gl!(&gPlayerParty[2]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species4 = GetMonData3(
                    crate::gl!(&gPlayerParty[3]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
            }
            FRONTIER_SHOW_TOWER_MULTIS => {
                (*show.frontier()).species1 = GetMonData3(
                    crate::gl!(&gPlayerParty[0]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species2 = GetMonData3(
                    crate::gl!(&gPlayerParty[1]),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
            }
            FRONTIER_SHOW_TOWER_LINK_MULTIS => {
                (*show.frontier()).species1 = GetMonData3(
                    crate::gl!(
                        &(crate::save_blocks::save1()).playerParty[crate::gl!(
                            (crate::save_blocks::save2()).frontier.selectedPartyMons[0]
                        )
                            as i32
                            - 1]
                    ),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
                (*show.frontier()).species2 = GetMonData3(
                    crate::gl!(
                        &(crate::save_blocks::save1()).playerParty[crate::gl!(
                            (crate::save_blocks::save2()).frontier.selectedPartyMons[1]
                        )
                            as i32
                            - 1]
                    ),
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                ) as u16;
            }
            _ => {}
        }
        StorePlayerIdInRecordMixShow(show);
        (*show.frontier()).language = gGameLanguage;
    }
}
pub fn TryPutSecretBaseSecretsOnAir() {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    let mut strbuf: CArray<u8, 32> = zeroed();
    if IsRecordMixShowAlreadySpawned(TVSHOW_SECRET_BASE_SECRETS, FALSE) != TRUE {
        sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
            crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
        )));
        if sCurTVShowSlot.get() != -1 {
            show = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
            ));
            (*show.secretBaseSecrets()).kind = TVSHOW_SECRET_BASE_SECRETS;
            (*show.secretBaseSecrets()).active = FALSE;
            StringCopy(
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0])),
                crate::global::View::of_cell(crate::gl!(
                    &(crate::save_blocks::save2()).playerName[0]
                )),
            );
            (*show.secretBaseSecrets()).stepsInBase = VarGet(VAR_SECRET_BASE_STEP_COUNTER);
            CopyCurSecretBaseOwnerName_StrVar1();
            StringCopy(
                crate::global::Loan::items(&mut strbuf),
                crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
            );
            StripExtCtrlCodes(crate::global::Loan::items(&mut strbuf));
            StringCopy(
                crate::global::Loan::to(crate::gl!(
                    &(show.secretBaseSecrets().r()).baseOwnersName[0]
                )),
                crate::global::Loan::items(&mut strbuf).rom(),
            );
            (*show.secretBaseSecrets()).item = VarGet(VAR_SECRET_BASE_LAST_ITEM_USED);
            (*show.secretBaseSecrets()).flags = VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) as u32
                + ((VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) as u32) << 16);
            StorePlayerIdInRecordMixShow(show);
            (*show.secretBaseSecrets()).language = gGameLanguage;
            if (*show.secretBaseSecrets()).language == LANGUAGE_JAPANESE
                || crate::gl!(
                    (crate::save_blocks::save1()).secretBases[VarGet(VAR_CURRENT_SECRET_BASE)]
                        .language
                ) == LANGUAGE_JAPANESE
            {
                (*show.secretBaseSecrets()).baseOwnersNameLanguage = LANGUAGE_JAPANESE;
            } else {
                (*show.secretBaseSecrets()).baseOwnersNameLanguage = crate::gl!(
                    (crate::save_blocks::save1()).secretBases[VarGet(VAR_CURRENT_SECRET_BASE)]
                        .language
                );
            }
        }
    }
}
fn ResolveNumberOneShow(days: u16) {
    for i in 0..7u8 {
        if VarGet(sNumberOneVarsAndThresholds[i][0]) >= sNumberOneVarsAndThresholds[i][1] {
            TryPutNumberOneOnAir(i);
            break;
        }
    }
    for i in 0..7u8 {
        VarSet(sNumberOneVarsAndThresholds[i][0], 0);
    }
}
fn TryPutNumberOneOnAir(actionIdx: u8) {
    let mut show: crate::global::Loan<'_, TVShow> = crate::global::Link::NULL;
    IsRecordMixShowAlreadySpawned(TVSHOW_NUMBER_ONE, TRUE);
    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    if sCurTVShowSlot.get() != -1 {
        show = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
        ));
        (*show.numberOne()).kind = TVSHOW_NUMBER_ONE;
        (*show.numberOne()).active = FALSE;
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])),
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        (*show.numberOne()).actionIdx = actionIdx;
        (*show.numberOne()).count = VarGet(sNumberOneVarsAndThresholds[actionIdx][0]);
        StorePlayerIdInRecordMixShow(show);
        (*show.numberOne()).language = gGameLanguage;
    }
}
pub fn IncrementDailySlotsUses() {
    VarSet(VAR_DAILY_SLOTS, VarGet(VAR_DAILY_SLOTS) + 1);
}
pub fn IncrementDailyRouletteUses() {
    VarSet(VAR_DAILY_ROULETTE, VarGet(VAR_DAILY_ROULETTE) + 1);
}
pub fn IncrementDailyWildBattles() {
    VarSet(VAR_DAILY_WILDS, VarGet(VAR_DAILY_WILDS) + 1);
}
pub fn IncrementDailyBerryBlender() {
    VarSet(VAR_DAILY_BLENDER, VarGet(VAR_DAILY_BLENDER) + 1);
}
#[unsafe(no_mangle)]
pub fn IncrementDailyPlantedBerries() {
    VarSet(
        VAR_DAILY_PLANTED_BERRIES,
        VarGet(VAR_DAILY_PLANTED_BERRIES) + 1,
    );
}
#[unsafe(no_mangle)]
pub fn IncrementDailyPickedBerries() {
    VarSet(
        VAR_DAILY_PICKED_BERRIES,
        VarGet(VAR_DAILY_PICKED_BERRIES) + gSpecialVar_0x8006.get(),
    );
}
pub fn IncrementDailyBattlePoints(delta: u16) {
    VarSet(VAR_DAILY_BP, VarGet(VAR_DAILY_BP) + delta);
}
fn TryPutRandomPokeNewsOnAir() {
    if FlagGet(FLAG_SYS_GAME_CLEAR) != 0 {
        sCurTVShowSlot.set(GetFirstEmptyPokeNewsSlot(crate::global::Loan::to(
            crate::gl!(&(crate::save_blocks::save1()).pokeNews[0]),
        )));
        if sCurTVShowSlot.get() != -1 && BernoulliTrial(655) != 1 {
            let newsKind: u8 = (Random() as i32 % 4) as u8 + 1;
            if IsAddingPokeNewsDisallowed(newsKind) != TRUE {
                crate::gl!(
                    (crate::save_blocks::save1()).pokeNews[sCurTVShowSlot.get()].kind = newsKind
                );
                crate::gl!(
                    (crate::save_blocks::save1()).pokeNews[sCurTVShowSlot.get()].dayCountdown =
                        POKENEWS_COUNTDOWN
                );
                crate::gl!(
                    (crate::save_blocks::save1()).pokeNews[sCurTVShowSlot.get()].state =
                        POKENEWS_STATE_UPCOMING
                );
            }
        }
    }
}
fn GetFirstEmptyPokeNewsSlot(pokeNews: crate::global::Loan<'_, PokeNews>) -> i8 {
    for i in 0..(POKE_NEWS_COUNT as i8) {
        if (*pokeNews.at(i)).kind == POKENEWS_NONE {
            return i;
        }
    }
    -1
}
fn ClearPokeNews() {
    for i in 0..POKE_NEWS_COUNT {
        ClearPokeNewsBySlot(i);
    }
}
fn ClearPokeNewsBySlot(i: u8) {
    crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind = POKENEWS_NONE);
    crate::gl!((crate::save_blocks::save1()).pokeNews[i].state = POKENEWS_STATE_INACTIVE);
    crate::gl!((crate::save_blocks::save1()).pokeNews[i].dayCountdown = 0);
}
fn CompactPokeNews() {
    for i in 0..15u8 {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind) == POKENEWS_NONE {
            for j in (i + 1)..POKE_NEWS_COUNT {
                if crate::gl!((crate::save_blocks::save1()).pokeNews[j].kind) != POKENEWS_NONE {
                    crate::gl!(
                        (crate::save_blocks::save1()).pokeNews[i] =
                            crate::gl!((crate::save_blocks::save1()).pokeNews[j])
                    );
                    ClearPokeNewsBySlot(j);
                    break;
                }
            }
        }
    }
}
fn FindAnyPokeNewsOnTheAir() -> u8 {
    for i in 0..POKE_NEWS_COUNT {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind) != POKENEWS_NONE
            && crate::gl!((crate::save_blocks::save1()).pokeNews[i].state)
                == POKENEWS_STATE_UPCOMING
            && crate::gl!((crate::save_blocks::save1()).pokeNews[i].dayCountdown) < 3
        {
            return i;
        }
    }
    0xFF
}
#[unsafe(no_mangle)]
pub fn DoPokeNews() {
    let i: u8 = FindAnyPokeNewsOnTheAir();
    if i == 0xFF {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].dayCountdown) == 0 {
            crate::gl!((crate::save_blocks::save1()).pokeNews[i].state = POKENEWS_STATE_ACTIVE);
            if crate::gl!(gLocalTime.hours) < 20 {
                ShowFieldMessage(
                    sPokeNewsTextGroup_Ongoing
                        [crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind)]
                    .rom(),
                );
            } else {
                ShowFieldMessage(
                    sPokeNewsTextGroup_Ending
                        [crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind)]
                    .rom(),
                );
            }
        } else {
            let dayCountdown: u16 =
                crate::gl!((crate::save_blocks::save1()).pokeNews[i].dayCountdown);
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                dayCountdown as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                1,
            );
            crate::gl!((crate::save_blocks::save1()).pokeNews[i].state = POKENEWS_STATE_INACTIVE);
            ShowFieldMessage(
                sPokeNewsTextGroup_Upcoming
                    [crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind)]
                .rom(),
            );
        }
        gSpecialVar_Result.set(TRUE as u16);
    }
}
pub fn IsPokeNewsActive(newsKind: u8) -> u8 {
    if newsKind == POKENEWS_NONE {
        return FALSE;
    }
    for i in 0..POKE_NEWS_COUNT {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind) == newsKind {
            if crate::gl!((crate::save_blocks::save1()).pokeNews[i].state) == POKENEWS_STATE_ACTIVE
                && ShouldApplyPokeNewsEffect(newsKind) != 0
            {
                return TRUE;
            }
            return FALSE;
        }
    }
    FALSE
}
fn ShouldApplyPokeNewsEffect(newsKind: u8) -> u8 {
    match newsKind {
        POKENEWS_SLATEPORT => {
            if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
                && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 1
                && gSpecialVar_LastTalked.get() == LOCALID_SLATEPORT_ENERGY_GURU
            {
                return TRUE;
            }
            return FALSE;
        }
        POKENEWS_LILYCOVE => {
            if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 13
                && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 21
            {
                return TRUE;
            }
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn IsAddingPokeNewsDisallowed(newsKind: u8) -> u8 {
    if newsKind == POKENEWS_NONE {
        return TRUE;
    }
    for i in 0..POKE_NEWS_COUNT {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind) == newsKind {
            return TRUE;
        }
    }
    FALSE
}
fn UpdatePokeNewsCountdown(days: u16) {
    for i in 0..POKE_NEWS_COUNT {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind) != POKENEWS_NONE {
            if crate::gl!((crate::save_blocks::save1()).pokeNews[i].dayCountdown) < days {
                ClearPokeNewsBySlot(i);
            } else {
                if crate::gl!((crate::save_blocks::save1()).pokeNews[i].state)
                    == POKENEWS_STATE_INACTIVE
                    && FlagGet(FLAG_SYS_GAME_CLEAR) == TRUE
                {
                    crate::gl!(
                        (crate::save_blocks::save1()).pokeNews[i].state = POKENEWS_STATE_UPCOMING
                    );
                }
                crate::gl!((crate::save_blocks::save1()).pokeNews[i].dayCountdown -= days);
            }
        }
    }
    CompactPokeNews();
}
pub fn CopyContestRankToStringVar(varIdx: u8, rank: u8) {
    match rank {
        CONTEST_RANK_NORMAL => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[5].rom(),
            );
        }
        CONTEST_RANK_SUPER => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[6].rom(),
            );
        }
        CONTEST_RANK_HYPER => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[7].rom(),
            );
        }
        CONTEST_RANK_MASTER => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[8].rom(),
            );
        }
        _ => {}
    }
}
pub fn CopyContestCategoryToStringVar(varIdx: u8, category: u8) {
    match category {
        CONTEST_CATEGORY_COOL => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[0].rom(),
            );
        }
        CONTEST_CATEGORY_BEAUTY => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[1].rom(),
            );
        }
        CONTEST_CATEGORY_CUTE => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[2].rom(),
            );
        }
        CONTEST_CATEGORY_SMART => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[3].rom(),
            );
        }
        CONTEST_CATEGORY_TOUGH => {
            StringCopy(
                gTVStringVarPtrs[varIdx],
                crate::scrcmd::gStdStrings[4].rom(),
            );
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn SetContestCategoryStringVarForInterview() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    CopyContestCategoryToStringVar(1, (*show.bravoTrainer()).contestCategory());
}
pub fn ConvertIntToDecimalString(varIdx: u8, value: i32) {
    let nDigits: i32 = CountDigits(value) as i32;
    ConvertIntToDecimalStringN(
        gTVStringVarPtrs[varIdx],
        value,
        STR_CONV_MODE_LEFT_ALIGN,
        nDigits as u8,
    );
}
pub fn CountDigits(value: i32) -> u32 {
    if value / 10 == 0 {
        return 1;
    }
    if value / 100 == 0 {
        return 2;
    }
    if value / 1000 == 0 {
        return 3;
    }
    if value / 10000 == 0 {
        return 4;
    }
    if value / 100000 == 0 {
        return 5;
    }
    if value / 1000000 == 0 {
        return 6;
    }
    if value / 10000000 == 0 {
        return 7;
    }
    if value / 0x5f5e100 == 0 {
        return 8;
    }
    1
}
fn SmartShopper_BufferPurchaseTotal(varIdx: u8, show: crate::global::Link<TVShow>) {
    let mut price: i32 = 0;
    for i in 0..SMARTSHOPPER_NUM_ITEMS {
        if (*show.smartshopperShow()).itemIds[i] != ITEM_NONE {
            price += GetItemPrice((*show.smartshopperShow()).itemIds[i]) as i32
                * (*show.smartshopperShow()).itemAmounts[i] as i32;
        }
    }
    if (*show.smartshopperShow()).priceReduced == TRUE {
        ConvertIntToDecimalString(varIdx, price >> 1);
    } else {
        ConvertIntToDecimalString(varIdx, price);
    }
}
fn IsRecordMixShowAlreadySpawned(kind: u8, delete: u8) -> u8 {
    let shows: crate::global::Loan<'_, TVShow> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0]));
    let playerId: u32 = GetPlayerIDAsU32();
    for i in NUM_NORMAL_TVSHOW_SLOTS..LAST_TVSHOW_IDX {
        if (*shows.at(i).common()).kind == kind
            && playerId & 0xFF == (*shows.at(i).common()).trainerIdLo as u32
            && playerId >> 8 & 0xFF == (*shows.at(i).common()).trainerIdHi as u32
        {
            if delete == TRUE {
                DeleteTVShowInArrayByIdx(
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                    i,
                );
                CompactTVShowArray(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).tvShows[0]
                )));
            }
            return TRUE;
        }
    }
    FALSE
}
fn SortPurchasesByQuantity() {
    for i in 0..2u8 {
        for j in (i + 1)..SMARTSHOPPER_NUM_ITEMS {
            if crate::gl!(gMartPurchaseHistory[i].quantity)
                < crate::gl!(gMartPurchaseHistory[j].quantity)
            {
                let tempItemId: u16 = crate::gl!(gMartPurchaseHistory[i].itemId);
                let tempQuantity: u16 = crate::gl!(gMartPurchaseHistory[i].quantity);
                crate::gl!(
                    gMartPurchaseHistory[i].itemId = crate::gl!(gMartPurchaseHistory[j].itemId)
                );
                crate::gl!(
                    gMartPurchaseHistory[i].quantity = crate::gl!(gMartPurchaseHistory[j].quantity)
                );
                crate::gl!(gMartPurchaseHistory[j].itemId = tempItemId);
                crate::gl!(gMartPurchaseHistory[j].quantity = tempQuantity);
            }
        }
    }
}
fn TryReplaceOldTVShowOfKind(kind: u8) {
    for i in 0..NUM_NORMAL_TVSHOW_SLOTS {
        if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind) == kind {
            if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.active) == TRUE {
                gSpecialVar_Result.set(TRUE as u16);
            } else {
                DeleteTVShowInArrayByIdx(
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                    i,
                );
                CompactTVShowArray(crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).tvShows[0]
                )));
                Script_FindFirstEmptyNormalTVShowSlot();
            }
            return;
        }
    }
    Script_FindFirstEmptyNormalTVShowSlot();
}
#[unsafe(no_mangle)]
pub fn InterviewBefore() {
    gSpecialVar_Result.set(FALSE as u16);
    match crate::ffi::gSpecialVar_0x8005.get() {
        1 => {
            InterviewBefore_FanClubLetter();
        }
        2 => {
            InterviewBefore_RecentHappenings();
        }
        3 => {
            InterviewBefore_PkmnFanClubOpinions();
        }
        4 => {
            InterviewBefore_Dummy();
        }
        5 => {
            InterviewBefore_NameRater();
        }
        6 => {
            InterviewBefore_BravoTrainerPkmnProfile();
        }
        7 => {
            InterviewBefore_BravoTrainerBTProfile();
        }
        8 => {
            InterviewBefore_ContestLiveUpdates();
        }
        9 => {
            InterviewBefore_3CheersForPokeblocks();
        }
        11 => {
            InterviewBefore_FanClubSpecial();
        }
        _ => {}
    }
}
fn InterviewBefore_FanClubLetter() {
    TryReplaceOldTVShowOfKind(TVSHOW_FAN_CLUB_LETTER);
    if gSpecialVar_Result.get() == 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[GetMonData3(
                    {
                        let gl_i14 = GetLeadMonIndex();
                        crate::gl!(&gPlayerParty[gl_i14])
                    },
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                )],
            ),
        );
        InitializeEasyChatWordArray(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    .fanclubLetter
                    .words[0]
            )),
            6,
        );
    }
}
fn InterviewBefore_RecentHappenings() {
    TryReplaceOldTVShowOfKind(TVSHOW_RECENT_HAPPENINGS);
    if gSpecialVar_Result.get() == 0 {
        InitializeEasyChatWordArray(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    .recentHappenings
                    .words[0]
            )),
            6,
        );
    }
}
fn InterviewBefore_PkmnFanClubOpinions() {
    TryReplaceOldTVShowOfKind(TVSHOW_PKMN_FAN_CLUB_OPINIONS);
    if gSpecialVar_Result.get() == 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[GetMonData3(
                    {
                        let gl_i15 = GetLeadMonIndex();
                        crate::gl!(&gPlayerParty[gl_i15])
                    },
                    MON_DATA_SPECIES,
                    crate::global::Link::NULL,
                )],
            ),
        );
        GetMonData3(
            {
                let gl_i16 = GetLeadMonIndex();
                crate::gl!(&gPlayerParty[gl_i16])
            },
            MON_DATA_NICKNAME,
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
        StringGet_Nickname(crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
        InitializeEasyChatWordArray(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    .fanclubOpinions
                    .words[0]
            )),
            2,
        );
    }
}
fn InterviewBefore_Dummy() {
    gSpecialVar_Result.set(TRUE as u16);
}
fn InterviewBefore_NameRater() {
    TryReplaceOldTVShowOfKind(TVSHOW_NAME_RATER_SHOW);
}
fn InterviewBefore_BravoTrainerPkmnProfile() {
    TryReplaceOldTVShowOfKind(TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE);
    if gSpecialVar_Result.get() == 0 {
        InitializeEasyChatWordArray(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    .bravoTrainer
                    .words[0]
            )),
            2,
        );
    }
}
fn InterviewBefore_ContestLiveUpdates() {
    TryReplaceOldTVShowOfKind(TVSHOW_CONTEST_LIVE_UPDATES);
}
fn InterviewBefore_3CheersForPokeblocks() {
    TryReplaceOldTVShowOfKind(TVSHOW_3_CHEERS_FOR_POKEBLOCKS);
}
fn InterviewBefore_BravoTrainerBTProfile() {
    TryReplaceOldTVShowOfKind(TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE);
    if gSpecialVar_Result.get() == 0 {
        InitializeEasyChatWordArray(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    .bravoTrainerTower
                    .words[0]
            )),
            1,
        );
    }
}
fn InterviewBefore_FanClubSpecial() {
    TryReplaceOldTVShowOfKind(TVSHOW_FAN_CLUB_SPECIAL);
    if gSpecialVar_Result.get() == 0 {
        InitializeEasyChatWordArray(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[sCurTVShowSlot.get()]
                    .fanClubSpecial
                    .words[0]
            )),
            1,
        );
    }
}
fn IsPartyMonNicknamedOrNotEnglish(monIdx: u8) -> u8 {
    let mut language: u8 = 0;
    let pokemon: &crate::global::Global<Pokemon> = crate::gl!(&gPlayerParty[monIdx]);
    GetMonData3(
        pokemon,
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    language = GetMonData3(
        pokemon,
        MON_DATA_LANGUAGE,
        crate::global::Loan::of(&mut language),
    ) as u8;
    if language == GAME_LANGUAGE
        && StringCompare(
            crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[GetMonData3(pokemon, MON_DATA_SPECIES, crate::global::Link::NULL)],
            ),
            crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
        ) == 0
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn IsLeadMonNicknamedOrNotEnglish() -> u8 {
    IsPartyMonNicknamedOrNotEnglish(GetLeadMonIndex())
}
fn DeleteTVShowInArrayByIdx(shows: crate::global::Link<TVShow>, idx: u8) {
    (*shows.at(idx).commonInit()).kind = TVSHOW_OFF_AIR;
    (*shows.at(idx).commonInit()).active = FALSE;
    for i in 0..34u8 {
        (*shows.at(idx).commonInit()).data[i] = 0;
    }
}
fn CompactTVShowArray(shows: crate::global::Link<TVShow>) {
    let mut i: u8 = 0;
    while i < 4 {
        if (*shows.at(i).common()).kind == TVSHOW_OFF_AIR {
            for j in (i + 1)..NUM_NORMAL_TVSHOW_SLOTS {
                if (*shows.at(j).common()).kind != TVSHOW_OFF_AIR {
                    *shows.at(i) = *shows.at(j);
                    DeleteTVShowInArrayByIdx(shows, j);
                    break;
                }
            }
        }
        i += 1;
    }
    for i in NUM_NORMAL_TVSHOW_SLOTS..LAST_TVSHOW_IDX {
        if (*shows.at(i).common()).kind == TVSHOW_OFF_AIR {
            for j in (i + 1)..LAST_TVSHOW_IDX {
                if (*shows.at(j).common()).kind != TVSHOW_OFF_AIR {
                    *shows.at(i) = *shows.at(j);
                    DeleteTVShowInArrayByIdx(shows, j);
                    break;
                }
            }
        }
    }
}
fn GetRandomDifferentSpeciesAndNameSeenByPlayer(varIdx: u8, excludedSpecies: u16) -> u16 {
    let species: u16 = GetRandomDifferentSpeciesSeenByPlayer(excludedSpecies);
    StringCopy(
        gTVStringVarPtrs[varIdx],
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species],
        ),
    );
    species
}
fn GetRandomDifferentSpeciesSeenByPlayer(excludedSpecies: u16) -> u16 {
    let mut species: u16 = (Random() as i32 % 411) as u16 + 1;
    let initSpecies: u16 = species;
    while GetSetPokedexFlag(SpeciesToNationalPokedexNum(species), FLAG_GET_SEEN) != TRUE as i8
        || species == excludedSpecies
    {
        if species == 1 {
            species = 411;
        } else {
            species -= 1;
        }
        if species == initSpecies {
            species = excludedSpecies;
            return species;
        }
    }
    species
}
fn Script_FindFirstEmptyNormalTVShowSlot() {
    sCurTVShowSlot.set(FindFirstEmptyNormalTVShowSlot(crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).tvShows[0]),
    )));
    gSpecialVar_0x8006.set(sCurTVShowSlot.get() as u16);
    if sCurTVShowSlot.get() == -1 {
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
fn FindFirstEmptyNormalTVShowSlot(shows: crate::global::Link<TVShow>) -> i8 {
    for i in 0..NUM_NORMAL_TVSHOW_SLOTS {
        if (*shows.at(i).common()).kind == TVSHOW_OFF_AIR {
            return i as i8;
        }
    }
    -1
}
fn FindFirstEmptyRecordMixTVShowSlot(shows: crate::global::Link<TVShow>) -> i8 {
    for i in (NUM_NORMAL_TVSHOW_SLOTS as i8)..(LAST_TVSHOW_IDX as i8) {
        if (*shows.at(i).common()).kind == TVSHOW_OFF_AIR {
            return i;
        }
    }
    -1
}
fn BernoulliTrial(ratio: u16) -> u8 {
    if Random() <= ratio {
        return FALSE;
    }
    TRUE
}
fn GetRandomWordFromShow(show: crate::global::Link<TVShow>) {
    let mut i: u8 = (Random() % 6) as u8;
    loop {
        if i == 6 {
            i = 0;
        }
        if (*show.fanclubLetter()).words[i] != EC_EMPTY_WORD {
            break;
        }
        i += 1;
    }
    CopyEasyChatWord(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        (*show.fanclubLetter()).words[i],
    );
}
fn GetRandomNameRaterStateFromName(show: crate::global::Link<TVShow>) -> u8 {
    let mut nameSum: u16 = 0;
    for i in 0..11u8 {
        if (*show.nameRaterShow()).pokemonName[i] == EOS {
            break;
        }
        nameSum += (*show.nameRaterShow()).pokemonName[i] as u16;
    }
    nameSum as u8 & 7
}
fn GetNicknameSubstring(
    varIdx: u8,
    whichPosition: u8,
    charParam: u8,
    whichString: u16,
    species: u16,
    show: crate::global::Link<TVShow>,
) {
    let mut buff: CArray<u8, 16> = zeroed();
    let mut strlen: u16 = 0;
    for i in 0..3u8 {
        buff[i] = EOS;
    }
    if whichString == 0 {
        strlen = StringLength(
            crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).trainerName[0])).rom(),
        );
        if charParam == 0 {
            buff[0] = (*show.nameRaterShow()).trainerName[whichPosition];
        } else if charParam == 1 {
            buff[0] = (*show.nameRaterShow()).trainerName[strlen as i32 - whichPosition as i32];
        } else if charParam == 2 {
            buff[0] = (*show.nameRaterShow()).trainerName[whichPosition];
            buff[1] = (*show.nameRaterShow()).trainerName[whichPosition as i32 + 1];
        } else {
            buff[0] =
                (*show.nameRaterShow()).trainerName[strlen as i32 - (whichPosition as i32 + 2)];
            buff[1] =
                (*show.nameRaterShow()).trainerName[strlen as i32 - (whichPosition as i32 + 1)];
        }
        ConvertInternationalString(
            crate::global::Loan::items(&mut buff),
            (*show.nameRaterShow()).language,
        );
    } else if whichString == 1 {
        strlen = StringLength(
            crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).pokemonName[0])).rom(),
        );
        if charParam == 0 {
            buff[0] = (*show.nameRaterShow()).pokemonName[whichPosition];
        } else if charParam == 1 {
            buff[0] = (*show.nameRaterShow()).pokemonName[strlen as i32 - whichPosition as i32];
        } else if charParam == 2 {
            buff[0] = (*show.nameRaterShow()).pokemonName[whichPosition];
            buff[1] = (*show.nameRaterShow()).pokemonName[whichPosition as i32 + 1];
        } else {
            buff[0] =
                (*show.nameRaterShow()).pokemonName[strlen as i32 - (whichPosition as i32 + 2)];
            buff[1] =
                (*show.nameRaterShow()).pokemonName[strlen as i32 - (whichPosition as i32 + 1)];
        }
        ConvertInternationalString(
            crate::global::Loan::items(&mut buff),
            (*show.nameRaterShow()).pokemonNameLanguage,
        );
    } else {
        strlen = StringLength(crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species],
        ));
        if charParam == 0 {
            buff[0] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][whichPosition];
        } else if charParam == 1 {
            buff[0] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][strlen as i32 - whichPosition as i32];
        } else if charParam == 2 {
            buff[0] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][whichPosition];
            buff[1] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][whichPosition as i32 + 1];
        } else {
            buff[0] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][strlen as i32 - (whichPosition as i32 + 2)];
            buff[1] = (*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species][strlen as i32 - (whichPosition as i32 + 1)];
        }
    }
    StringCopy(
        gTVStringVarPtrs[varIdx],
        crate::global::Loan::items(&mut buff).rom(),
    );
}
#[unsafe(no_mangle)]
pub fn IsTVShowAlreadyInQueue() -> u8 {
    for i in 0..NUM_NORMAL_TVSHOW_SLOTS {
        if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind) as u16
            == gSpecialVar_0x8004.get()
        {
            return TRUE;
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn TryPutNameRaterShowOnTheAir() -> u8 {
    GetMonData3(
        {
            let gl_i17 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i17])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    if StringCompare(
        crate::global::View::of_cell(crate::gl!(&gStringVar3[0])),
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
    ) == 0
    {
        return FALSE;
    }
    PutNameRaterShowOnTheAir();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ChangePokemonNickname() {
    GetMonData3(
        {
            let gl_i18 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i18])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
    );
    GetMonData3(
        {
            let gl_i19 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i19])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    DoNamingScreen(
        NAMING_SCREEN_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        GetMonData3(
            {
                let gl_i20 = crate::ffi::gSpecialVar_0x8004.get();
                crate::gl!(&gPlayerParty[gl_i20])
            },
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16,
        GetMonGender({
            let gl_i21 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i21])
        }) as u16,
        GetMonData3(
            {
                let gl_i22 = crate::ffi::gSpecialVar_0x8004.get();
                crate::gl!(&gPlayerParty[gl_i22])
            },
            MON_DATA_PERSONALITY,
            crate::global::Link::NULL,
        ),
        Some(ChangePokemonNickname_CB),
    );
}
pub fn ChangePokemonNickname_CB() {
    SetMonData(
        {
            let gl_i23 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i23])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])).cast(),
    );
    CB2_ReturnToFieldContinueScriptPlayMapMusic();
}
#[unsafe(no_mangle)]
pub fn ChangeBoxPokemonNickname() {
    let boxMon: &crate::global::Global<BoxPokemon> = (GetBoxedMonPtr(
        gSpecialVar_MonBoxId.get() as u8,
        gSpecialVar_MonBoxPos.get() as u8,
    ))
    .r();
    GetBoxMonData3(
        boxMon,
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
    );
    GetBoxMonData3(
        boxMon,
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    DoNamingScreen(
        NAMING_SCREEN_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        GetBoxMonData3(boxMon, MON_DATA_SPECIES, crate::global::Link::NULL) as u16,
        GetBoxMonGender(boxMon) as u16,
        GetBoxMonData3(boxMon, MON_DATA_PERSONALITY, crate::global::Link::NULL),
        Some(ChangeBoxPokemonNickname_CB),
    );
}
pub(crate) fn ChangeBoxPokemonNickname_CB() {
    SetBoxMonNickAt(
        gSpecialVar_MonBoxId.get() as u8,
        gSpecialVar_MonBoxPos.get() as u8,
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    CB2_ReturnToFieldContinueScriptPlayMapMusic();
}
#[unsafe(no_mangle)]
pub fn BufferMonNickname() {
    GetMonData3(
        {
            let gl_i24 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i24])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringGet_Nickname(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
}
#[unsafe(no_mangle)]
pub fn IsMonOTIDNotPlayers() {
    if GetPlayerIDAsU32()
        == GetMonData3(
            {
                let gl_i25 = crate::ffi::gSpecialVar_0x8004.get();
                crate::gl!(&gPlayerParty[gl_i25])
            },
            MON_DATA_OT_ID,
            crate::global::Link::NULL,
        )
    {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
}
fn GetTVGroupByShowId(kind: u8) -> u8 {
    if kind == TVSHOW_OFF_AIR {
        return TVGROUP_NONE;
    }
    if (TVGROUP_NORMAL_START..=TVGROUP_NORMAL_END).contains(&kind) {
        return TVGROUP_NORMAL;
    }
    if (TVGROUP_RECORD_MIX_START..=TVGROUP_RECORD_MIX_END).contains(&kind) {
        return TVGROUP_RECORD_MIX;
    }
    if (TVGROUP_OUTBREAK_START..=TVGROUP_OUTBREAK_END).contains(&kind) {
        return TVGROUP_OUTBREAK;
    }
    TVGROUP_NONE
}
pub fn GetPlayerIDAsU32() -> u32 {
    (crate::gl!((crate::save_blocks::save2()).playerTrainerId[3]) as u32) << 24
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[2]) as u32) << 16
        | (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u32) << 8
        | crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u32
}
#[unsafe(no_mangle)]
pub fn CheckForPlayersHouseNews() -> u8 {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) != 1 {
        return PLAYERS_HOUSE_TV_NONE;
    }
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        if crate::gl!((crate::save_blocks::save1()).location.mapNum) != 0 {
            return PLAYERS_HOUSE_TV_NONE;
        }
    } else {
        if crate::gl!((crate::save_blocks::save1()).location.mapNum) != 2 {
            return PLAYERS_HOUSE_TV_NONE;
        }
    }
    if FlagGet(FLAG_SYS_TV_LATIAS_LATIOS) == TRUE {
        return PLAYERS_HOUSE_TV_LATI;
    }
    if FlagGet(FLAG_SYS_TV_HOME) == TRUE {
        return PLAYERS_HOUSE_TV_MOVIE;
    }
    PLAYERS_HOUSE_TV_LATI
}
#[unsafe(no_mangle)]
pub fn GetMomOrDadStringForTVMessage() {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 1 {
        if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
            if crate::gl!((crate::save_blocks::save1()).location.mapNum) == 0 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Mom),
                );
                VarSet(VAR_TEMP_3, 1);
            }
        } else {
            if crate::gl!((crate::save_blocks::save1()).location.mapNum) == 2 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Mom),
                );
                VarSet(VAR_TEMP_3, 1);
            }
        }
    }
    if VarGet(VAR_TEMP_3) == 1 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Mom),
        );
    } else if VarGet(VAR_TEMP_3) == 2 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Dad),
        );
    } else if VarGet(VAR_TEMP_3) > 2 {
        if VarGet(VAR_TEMP_3) as i32 % 2 == 0 {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::strings::gText_Mom),
            );
        } else {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::strings::gText_Dad),
            );
        }
    } else {
        if Random() as i32 % 2 != 0 {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::strings::gText_Mom),
            );
            VarSet(VAR_TEMP_3, 1);
        } else {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::table(&crate::data::strings::gText_Dad),
            );
            VarSet(VAR_TEMP_3, 2);
        }
    }
}
pub fn HideBattleTowerReporter() {
    VarSet(VAR_BRAVO_TRAINER_BATTLE_TOWER_ON, 0);
    RemoveObjectEventByLocalIdAndMap(
        LOCALID_TOWER_LOBBY_REPORTER,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
    );
    FlagSet(FLAG_HIDE_BATTLE_TOWER_REPORTER);
}
pub fn ReceiveTvShowsData(src: crate::global::Loan<'_, u8>, size: u32, playersLinkId: u8) {
    let mut i: u8 = 0;
    let mut version: u16 = 0;
    let mut rmBuffer: crate::global::Loan<'_, CArray<CArray<TVShow, 25>, 4>> =
        crate::global::Link::NULL;
    let rmBuffer2: crate::global::Loan<'_, CArray<CArray<TVShow, 25>, 4>> = Alloc(3600).cast();
    if !rmBuffer2.is_null() {
        for i in 0..(MAX_LINK_PLAYERS as u8) {
            memcpy(
                crate::global::Loan::to(crate::gl!(&(rmBuffer2.r())[i][0])).cast::<u8>(),
                src.cast::<u8>().at(i as u32 * size).cast(),
                900,
            );
        }
        rmBuffer = rmBuffer2;
        i = 0;
        while i < GetLinkPlayerCount() {
            version = crate::gl!(gLinkPlayers[i].version) as u8 as u16;
            if version == VERSION_RUBY as u16 || version == VERSION_SAPPHIRE as u16 {
                TranslateRubyShows(crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[i][0])));
            } else if version == VERSION_EMERALD as u16
                && crate::gl!(gLinkPlayers[i].language) == LANGUAGE_JAPANESE as u16
            {
                TranslateJapaneseEmeraldShows(crate::global::Loan::to(crate::gl!(
                    &(rmBuffer.r())[i][0]
                )));
            }
            i += 1;
        }
        match playersLinkId {
            0 => {
                SetMixedTVShows(
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[1][0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[2][0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[3][0])),
                );
            }
            1 => {
                SetMixedTVShows(
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[0][0])),
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[2][0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[3][0])),
                );
            }
            2 => {
                SetMixedTVShows(
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[0][0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[1][0])),
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[3][0])),
                );
            }
            3 => {
                SetMixedTVShows(
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[0][0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[1][0])),
                    crate::global::Loan::to(crate::gl!(&(rmBuffer.r())[2][0])),
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
                );
            }
            _ => {}
        }
        CompactTVShowArray(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[0]
        )));
        DeleteExcessMixedShows();
        CompactTVShowArray(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).tvShows[0]
        )));
        DeactivateShowsWithUnseenSpecies();
        DeactivateGameCompleteShowsIfNotUnlocked();
        Free(rmBuffer2.cast());
    }
}
fn SetMixedTVShows(
    mut player1: crate::global::Link<TVShow>,
    mut player2: crate::global::Link<TVShow>,
    mut player3: crate::global::Link<TVShow>,
    mut player4: crate::global::Link<TVShow>,
) {
    let mut i: u8 = 0;
    let mut j: u8 = 0;
    let mut tvShows: CArray<crate::global::Link<crate::global::Link<TVShow>>, 4> = zeroed();
    tvShows[0] = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(&raw mut player1)
    };
    tvShows[1] = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(&raw mut player2)
    };
    tvShows[2] = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(&raw mut player3)
    };
    tvShows[3] = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(&raw mut player4)
    };
    sTVShowMixingNumPlayers.set(GetLinkPlayerCount());
    loop {
        i = 0;
        while i < sTVShowMixingNumPlayers.get() {
            if i == 0 {
                sRecordMixingPartnersWithoutShowsToShare.set(0);
            }
            sTVShowMixingCurSlot.set(FindInactiveShowInArray(*tvShows[i]));
            if sTVShowMixingCurSlot.get() == -1 {
                sRecordMixingPartnersWithoutShowsToShare
                    .set(sRecordMixingPartnersWithoutShowsToShare.get() + 1);
                if sRecordMixingPartnersWithoutShowsToShare.get() == sTVShowMixingNumPlayers.get() {
                    return;
                }
            } else {
                j = 0;
                while (j as i32) < sTVShowMixingNumPlayers.get() as i32 - 1 {
                    sCurTVShowSlot.set(FindFirstEmptyRecordMixTVShowSlot(
                        *tvShows[rem_i32(
                            i as i32 + j as i32 + 1,
                            sTVShowMixingNumPlayers.get() as i32,
                        )],
                    ));
                    if sCurTVShowSlot.get() != -1
                        && TryMixTVShow(
                            tvShows[rem_i32(
                                i as i32 + j as i32 + 1,
                                sTVShowMixingNumPlayers.get() as i32,
                            )],
                            tvShows[i],
                            rem_i32(
                                i as i32 + j as i32 + 1,
                                sTVShowMixingNumPlayers.get() as i32,
                            ) as u8,
                        ) == 1
                    {
                        break;
                    }
                    j += 1;
                }
                if j as i32 == sTVShowMixingNumPlayers.get() as i32 - 1 {
                    DeleteTVShowInArrayByIdx(*tvShows[i], sTVShowMixingCurSlot.get() as u8);
                }
            }
            i += 1;
        }
    }
}
fn TryMixTVShow(
    dest: crate::global::Loan<'_, crate::global::Link<TVShow>>,
    src: crate::global::Loan<'_, crate::global::Link<TVShow>>,
    idx: u8,
) -> u8 {
    let tv1: crate::global::Loan<'_, TVShow> = *dest;
    let tv2: crate::global::Loan<'_, TVShow> = *src;
    let mut success: u8 = FALSE;
    let r#type: u8 = GetTVGroupByShowId(unsafe {
        /* SAFETY: the game is the only user, as in C. */
        (*tv2.at(sTVShowMixingCurSlot.get())).common.kind
    });
    match r#type {
        TVGROUP_NORMAL => {
            success = TryMixNormalTVShow(
                tv1.at(sCurTVShowSlot.get()),
                tv2.at(sTVShowMixingCurSlot.get()),
                idx,
            );
        }
        TVGROUP_RECORD_MIX => {
            success = TryMixRecordMixTVShow(
                tv1.at(sCurTVShowSlot.get()),
                tv2.at(sTVShowMixingCurSlot.get()),
                idx,
            );
        }
        TVGROUP_OUTBREAK => {
            success = TryMixOutbreakTVShow(
                tv1.at(sCurTVShowSlot.get()),
                tv2.at(sTVShowMixingCurSlot.get()),
                idx,
            );
        }
        _ => {}
    }
    if success == TRUE {
        DeleteTVShowInArrayByIdx(tv2, sTVShowMixingCurSlot.get() as u8);
        return TRUE;
    }
    FALSE
}
fn TryMixNormalTVShow(
    mut dest: crate::global::Link<TVShow>,
    src: crate::global::Link<TVShow>,
    idx: u8,
) -> u8 {
    let linkTrainerId: u32 = GetLinkPlayerTrainerId(idx);
    if linkTrainerId & 0xFF == (*src.common()).trainerIdLo as u32
        && linkTrainerId >> 8 & 0xFF == (*src.common()).trainerIdHi as u32
    {
        return FALSE;
    }
    (*src.common()).trainerIdLo = (*src.common()).srcTrainerIdLo;
    (*src.common()).trainerIdHi = (*src.common()).srcTrainerIdHi;
    (*src.common()).srcTrainerIdLo = linkTrainerId as u8;
    (*src.common()).srcTrainerIdHi = (linkTrainerId >> 8) as u8;
    *dest = *src;
    (*dest.common()).active = TRUE;
    TRUE
}
fn TryMixRecordMixTVShow(
    mut dest: crate::global::Link<TVShow>,
    src: crate::global::Link<TVShow>,
    idx: u8,
) -> u8 {
    let linkTrainerId: u32 = GetLinkPlayerTrainerId(idx);
    if linkTrainerId & 0xFF == (*src.common()).srcTrainerIdLo as u32
        && linkTrainerId >> 8 & 0xFF == (*src.common()).srcTrainerIdHi as u32
    {
        return FALSE;
    }
    if linkTrainerId & 0xFF == (*src.common()).trainerIdLo as u32
        && linkTrainerId >> 8 & 0xFF == (*src.common()).trainerIdHi as u32
    {
        return FALSE;
    }
    (*src.common()).srcTrainerIdLo = (*src.common()).srcTrainerId2Lo;
    (*src.common()).srcTrainerIdHi = (*src.common()).srcTrainerId2Hi;
    (*src.common()).srcTrainerId2Lo = linkTrainerId as u8;
    (*src.common()).srcTrainerId2Hi = (linkTrainerId >> 8) as u8;
    *dest = *src;
    (*dest.common()).active = TRUE;
    TRUE
}
fn TryMixOutbreakTVShow(
    mut dest: crate::global::Link<TVShow>,
    src: crate::global::Link<TVShow>,
    idx: u8,
) -> u8 {
    let linkTrainerId: u32 = GetLinkPlayerTrainerId(idx);
    if linkTrainerId & 0xFF == (*src.common()).trainerIdLo as u32
        && linkTrainerId >> 8 & 0xFF == (*src.common()).trainerIdHi as u32
    {
        return FALSE;
    }
    (*src.common()).trainerIdLo = (*src.common()).srcTrainerIdLo;
    (*src.common()).trainerIdHi = (*src.common()).srcTrainerIdHi;
    (*src.common()).srcTrainerIdLo = linkTrainerId as u8;
    (*src.common()).srcTrainerIdHi = (linkTrainerId >> 8) as u8;
    *dest = *src;
    (*dest.common()).active = TRUE;
    (*dest.massOutbreak()).daysBeforeOutbreak = 1;
    TRUE
}
fn FindInactiveShowInArray(tvShows: crate::global::Link<TVShow>) -> i8 {
    for i in 0..LAST_TVSHOW_IDX {
        if (*tvShows.at(i).common()).active == FALSE
            && (*tvShows.at(i).common()).kind as i32 - 1 < TVGROUP_OUTBREAK_END as i32
        {
            return i as i8;
        }
    }
    -1
}
fn DeactivateShowsWithUnseenSpecies() {
    let mut species: u16 = 0;
    for i in 0..(LAST_TVSHOW_IDX as u16) {
        match crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind) {
            TVSHOW_CONTEST_LIVE_UPDATES => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .contestLiveUpdates
                        .winningSpecies
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .contestLiveUpdates
                        .losingSpecies
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_BATTLE_UPDATE => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .battleUpdate
                        .speciesPlayer
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .battleUpdate
                        .speciesOpponent
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_FAN_CLUB_LETTER => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .fanclubLetter
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_PKMN_FAN_CLUB_OPINIONS => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .fanclubOpinions
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_DUMMY => {
                species = crate::gl!((crate::save_blocks::save1()).tvShows[i].dummy.species);
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_NAME_RATER_SHOW => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .nameRaterShow
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .nameRaterShow
                        .randomSpecies
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .bravoTrainer
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .bravoTrainerTower
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .bravoTrainerTower
                        .defeatedSpecies
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_POKEMON_TODAY_CAUGHT => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .pokemonToday
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_POKEMON_TODAY_FAILED => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .pokemonTodayFailed
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .pokemonTodayFailed
                        .species2
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_FISHING_ADVICE => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .pokemonAngler
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_WORLD_OF_MASTERS => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .worldOfMasters
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .worldOfMasters
                        .caughtPoke
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_BREAKING_NEWS => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .breakingNews
                        .lastOpponentSpecies
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .breakingNews
                        .poke1Species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_SECRET_BASE_VISIT => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .secretBaseVisit
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_BATTLE_SEMINAR => {
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .battleSeminar
                        .species
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .battleSeminar
                        .foeSpecies
                );
                DeactivateShowIfNotSeenSpecies(species, i as u8);
            }
            TVSHOW_FRONTIER => {
                species = crate::gl!((crate::save_blocks::save1()).tvShows[i].frontier.species1);
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!((crate::save_blocks::save1()).tvShows[i].frontier.species2);
                DeactivateShowIfNotSeenSpecies(species, i as u8);
                species = crate::gl!(
                    (crate::save_blocks::save1()).tvShows[i]
                        .frontier
                        .facilityAndMode
                ) as u16;
                match species {
                    3 | 4 => {}
                    1 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 => {
                        species =
                            crate::gl!((crate::save_blocks::save1()).tvShows[i].frontier.species3);
                        DeactivateShowIfNotSeenSpecies(species, i as u8);
                    }
                    2 => {
                        species =
                            crate::gl!((crate::save_blocks::save1()).tvShows[i].frontier.species3);
                        DeactivateShowIfNotSeenSpecies(species, i as u8);
                        species =
                            crate::gl!((crate::save_blocks::save1()).tvShows[i].frontier.species4);
                        DeactivateShowIfNotSeenSpecies(species, i as u8);
                    }
                    _ => {}
                }
            }
            TVSHOW_OFF_AIR
            | TVSHOW_RECENT_HAPPENINGS
            | TVSHOW_3_CHEERS_FOR_POKEBLOCKS
            | TVSHOW_TODAYS_RIVAL_TRAINER
            | TVSHOW_TREND_WATCHER
            | TVSHOW_TREASURE_INVESTIGATORS
            | TVSHOW_FIND_THAT_GAMER
            | TVSHOW_TRAINER_FAN_CLUB
            | TVSHOW_CUTIES
            | TVSHOW_SMART_SHOPPER
            | TVSHOW_FAN_CLUB_SPECIAL
            | TVSHOW_LILYCOVE_CONTEST_LADY
            | TVSHOW_LOTTO_WINNER
            | TVSHOW_NUMBER_ONE
            | TVSHOW_SECRET_BASE_SECRETS
            | TVSHOW_SAFARI_FAN_CLUB
            | TVSHOW_MASS_OUTBREAK => {}
            _ => {
                DeactivateShow(i as u8);
            }
        }
    }
}
fn DeactivateShow(showIdx: u8) {
    crate::gl!((crate::save_blocks::save1()).tvShows[showIdx].common.active = FALSE);
}
fn DeactivateShowIfNotSeenSpecies(species: u16, showIdx: u8) {
    if GetSetPokedexFlag(SpeciesToNationalPokedexNum(species), FLAG_GET_SEEN) == 0 {
        crate::gl!((crate::save_blocks::save1()).tvShows[showIdx].common.active = FALSE);
    }
}
fn DeactivateGameCompleteShowsIfNotUnlocked() {
    if FlagGet(FLAG_SYS_GAME_CLEAR) != TRUE {
        for i in 0..(LAST_TVSHOW_IDX as u16) {
            if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind)
                == TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE
            {
                crate::gl!((crate::save_blocks::save1()).tvShows[i].common.active = FALSE);
            } else if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind)
                == TVSHOW_MASS_OUTBREAK
            {
                crate::gl!((crate::save_blocks::save1()).tvShows[i].common.active = FALSE);
            }
        }
    }
}
pub fn DeactivateAllNormalTVShows() {
    for i in 0..NUM_NORMAL_TVSHOW_SLOTS {
        if GetTVGroupByShowId(crate::gl!(
            (crate::save_blocks::save1()).tvShows[i].common.kind
        )) == TVGROUP_NORMAL
        {
            crate::gl!((crate::save_blocks::save1()).tvShows[i].common.active = FALSE);
        }
    }
}
fn DeleteExcessMixedShows() {
    let mut numEmptyMixSlots: i8 = 0;
    for i in (NUM_NORMAL_TVSHOW_SLOTS as i8)..(LAST_TVSHOW_IDX as i8) {
        if crate::gl!((crate::save_blocks::save1()).tvShows[i].common.kind) == TVSHOW_OFF_AIR {
            numEmptyMixSlots += 1;
        }
    }
    let mut i: i8 = 0;
    while (i as i32) < NUM_NORMAL_TVSHOW_SLOTS as i32 - numEmptyMixSlots as i32 {
        DeleteTVShowInArrayByIdx(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).tvShows[0])),
            i as u8 + NUM_NORMAL_TVSHOW_SLOTS,
        );
        i += 1;
    }
}
pub fn ReceivePokeNewsData(src: crate::global::Loan<'_, u8>, size: u32, playersLinkId: u8) {
    let mut rmBuffer: crate::global::Loan<'_, CArray<CArray<PokeNews, 16>, 4>> =
        crate::global::Link::NULL;
    let rmBuffer2: crate::global::Loan<'_, CArray<CArray<PokeNews, 16>, 4>> = Alloc(256).cast();
    if !rmBuffer2.is_null() {
        for i in 0..(MAX_LINK_PLAYERS as u8) {
            memcpy(
                crate::global::Loan::to(crate::gl!(&(rmBuffer2.r())[i][0])).cast::<u8>(),
                src.cast::<u8>().at(i as u32 * size).cast(),
                64,
            );
        }
        rmBuffer = rmBuffer2;
        match playersLinkId {
            0 => {
                SetMixedPokeNews(
                    crate::gl!(&(crate::save_blocks::save1()).pokeNews[0]),
                    crate::global::cell((*rmBuffer)[1].as_mut_ptr()),
                    crate::global::cell((*rmBuffer)[2].as_mut_ptr()),
                    crate::global::cell((*rmBuffer)[3].as_mut_ptr()),
                );
            }
            1 => {
                SetMixedPokeNews(
                    crate::global::cell((*rmBuffer)[0].as_mut_ptr()),
                    crate::gl!(&(crate::save_blocks::save1()).pokeNews[0]),
                    crate::global::cell((*rmBuffer)[2].as_mut_ptr()),
                    crate::global::cell((*rmBuffer)[3].as_mut_ptr()),
                );
            }
            2 => {
                SetMixedPokeNews(
                    crate::global::cell((*rmBuffer)[0].as_mut_ptr()),
                    crate::global::cell((*rmBuffer)[1].as_mut_ptr()),
                    crate::gl!(&(crate::save_blocks::save1()).pokeNews[0]),
                    crate::global::cell((*rmBuffer)[3].as_mut_ptr()),
                );
            }
            3 => {
                SetMixedPokeNews(
                    crate::global::cell((*rmBuffer)[0].as_mut_ptr()),
                    crate::global::cell((*rmBuffer)[1].as_mut_ptr()),
                    crate::global::cell((*rmBuffer)[2].as_mut_ptr()),
                    crate::gl!(&(crate::save_blocks::save1()).pokeNews[0]),
                );
            }
            _ => {}
        }
        ClearInvalidPokeNews();
        ClearPokeNewsIfGameNotComplete();
        Free(rmBuffer2.cast());
    }
}
fn SetMixedPokeNews(
    mut player1: crate::global::Ref<PokeNews>,
    mut player2: crate::global::Ref<PokeNews>,
    mut player3: crate::global::Ref<PokeNews>,
    mut player4: crate::global::Ref<PokeNews>,
) {
    let mut j: u8 = 0;
    let mut k: u8 = 0;
    let mut pokeNews: CArray<*mut crate::global::Ref<PokeNews>, 4> = zeroed();
    pokeNews[0] = &raw mut player1;
    pokeNews[1] = &raw mut player2;
    pokeNews[2] = &raw mut player3;
    pokeNews[3] = &raw mut player4;
    sTVShowNewsMixingNumPlayers.set(GetLinkPlayerCount());
    for i in 0..POKE_NEWS_COUNT {
        j = 0;
        while j < sTVShowNewsMixingNumPlayers.get() {
            sTVShowMixingCurSlot.set(GetPokeNewsSlotIfActive(
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((*pokeNews[j]).as_ptr())
                },
                i,
            ));
            if sTVShowMixingCurSlot.get() != -1 {
                k = 0;
                while (k as i32) < sTVShowNewsMixingNumPlayers.get() as i32 - 1 {
                    sCurTVShowSlot.set(GetFirstEmptyPokeNewsSlot(unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            (*pokeNews[rem_i32(
                                j as i32 + k as i32 + 1,
                                sTVShowNewsMixingNumPlayers.get() as i32,
                            )])
                            .as_ptr(),
                        )
                    }));
                    if sCurTVShowSlot.get() != -1 {
                        InitTryMixPokeNewsShow(
                            {
                                unsafe {
                                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                    crate::global::Link::new(
                                        pokeNews[rem_i32(
                                            j as i32 + k as i32 + 1,
                                            sTVShowNewsMixingNumPlayers.get() as i32,
                                        )],
                                    )
                                }
                            },
                            {
                                unsafe {
                                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                    crate::global::Link::new(pokeNews[j])
                                }
                            },
                        );
                    }
                    k += 1;
                }
            }
            j += 1;
        }
    }
}
fn InitTryMixPokeNewsShow(
    dest: crate::global::Loan<'_, crate::global::Ref<PokeNews>>,
    src: crate::global::Loan<'_, crate::global::Ref<PokeNews>>,
) {
    let ptr1: crate::global::Loan<'_, PokeNews> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((*dest).as_ptr())
    };
    let ptr2: crate::global::Loan<'_, PokeNews> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((*src).as_ptr().at(sTVShowMixingCurSlot.get()))
    };
    TryMixPokeNewsShow(ptr1, ptr2.r(), sCurTVShowSlot.get());
}
fn TryMixPokeNewsShow(
    dest: crate::global::Loan<'_, PokeNews>,
    src: &crate::global::Global<PokeNews>,
    slot: i8,
) -> u8 {
    if crate::gl!(src.kind) == POKENEWS_NONE {
        return FALSE;
    }
    for i in 0..POKE_NEWS_COUNT {
        if (*dest.at(i)).kind == crate::gl!(src.kind) {
            return FALSE;
        }
    }
    (*dest.at(slot)).kind = crate::gl!(src.kind);
    (*dest.at(slot)).state = POKENEWS_STATE_UPCOMING;
    (*dest.at(slot)).dayCountdown = crate::gl!(src.dayCountdown);
    TRUE
}
fn GetPokeNewsSlotIfActive(pokeNews: crate::global::Loan<'_, PokeNews>, idx: u8) -> i8 {
    if (*pokeNews.at(idx)).kind == POKENEWS_NONE {
        return -1;
    }
    idx as i8
}
fn ClearInvalidPokeNews() {
    for i in 0..POKE_NEWS_COUNT {
        if crate::gl!((crate::save_blocks::save1()).pokeNews[i].kind) > POKENEWS_BLENDMASTER {
            ClearPokeNewsBySlot(i);
        }
    }
    CompactPokeNews();
}
fn ClearPokeNewsIfGameNotComplete() {
    if FlagGet(FLAG_SYS_GAME_CLEAR) != TRUE {
        for i in 0..POKE_NEWS_COUNT {
            crate::gl!((crate::save_blocks::save1()).pokeNews[i].state = POKENEWS_STATE_INACTIVE);
        }
    }
}
fn TranslateShowNames(show: crate::global::Link<TVShow>, language: u32) {
    let mut shows: crate::global::Link<crate::global::Link<TVShow>> = AllocZeroed(44).cast();
    for i in 0..(LAST_TVSHOW_IDX as i32) {
        match (*show.at(i).common()).kind {
            TVSHOW_FAN_CLUB_LETTER | TVSHOW_RECENT_HAPPENINGS => {
                /* SAFETY: a pointer the game made itself, as in C. */
                *shows = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((*(*shows).fanclubLetter()).playerName.as_mut_ptr())
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows).fanclubLetter()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows).fanclubLetter()).language = language as u8;
                }
            }
            TVSHOW_PKMN_FAN_CLUB_OPINIONS => {
                *shows.at(1) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(1)).fanclubOpinions()).playerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(1)).fanclubOpinions()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(1)).fanclubOpinions()).language = language as u8;
                }
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(1)).fanclubOpinions()).nickname.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(1)).fanclubOpinions()).pokemonNameLanguage = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(1)).fanclubOpinions()).pokemonNameLanguage = language as u8;
                }
            }
            TVSHOW_POKEMON_TODAY_CAUGHT => {
                *shows.at(6) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(6)).pokemonToday()).playerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(6)).pokemonToday()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(6)).pokemonToday()).language = language as u8;
                }
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((*(*shows.at(6)).pokemonToday()).nickname.as_mut_ptr())
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(6)).pokemonToday()).language2 = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(6)).pokemonToday()).language2 = language as u8;
                }
            }
            TVSHOW_SMART_SHOPPER => {
                *shows.at(7) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(7)).smartshopperShow()).playerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(7)).smartshopperShow()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(7)).smartshopperShow()).language = language as u8;
                }
            }
            TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE => {
                *shows.at(5) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(5)).bravoTrainerTower())
                            .playerName
                            .as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(5)).bravoTrainerTower()).playerLanguage = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(5)).bravoTrainerTower()).playerLanguage = language as u8;
                }
                if IsStringJapanese(crate::global::Loan::items(
                    &mut (*(*shows.at(5)).bravoTrainerTower()).opponentName,
                )) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(5)).bravoTrainerTower()).opponentLanguage = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(5)).bravoTrainerTower()).opponentLanguage = language as u8;
                }
            }
            TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE => {
                *shows.at(4) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(4)).bravoTrainer()).playerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(4)).bravoTrainer()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(4)).bravoTrainer()).language = language as u8;
                }
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(4)).bravoTrainer())
                            .pokemonNickname
                            .as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(4)).bravoTrainer()).pokemonNameLanguage = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(4)).bravoTrainer()).pokemonNameLanguage = language as u8;
                }
            }
            TVSHOW_NAME_RATER_SHOW => {
                *shows.at(3) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(3)).nameRaterShow()).trainerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(3)).nameRaterShow()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(3)).nameRaterShow()).language = language as u8;
                }
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(3)).nameRaterShow()).pokemonName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(3)).nameRaterShow()).pokemonNameLanguage = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(3)).nameRaterShow()).pokemonNameLanguage = language as u8;
                }
            }
            TVSHOW_POKEMON_TODAY_FAILED => {
                *shows.at(2) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(2)).pokemonTodayFailed())
                            .playerName
                            .as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(2)).pokemonTodayFailed()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(2)).pokemonTodayFailed()).language = language as u8;
                }
            }
            TVSHOW_FISHING_ADVICE => {
                *shows.at(8) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(8)).pokemonAngler()).playerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(8)).pokemonAngler()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(8)).pokemonAngler()).language = language as u8;
                }
            }
            TVSHOW_WORLD_OF_MASTERS => {
                *shows.at(9) = show.at(i);
                if IsStringJapanese(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (*(*shows.at(9)).worldOfMasters()).playerName.as_mut_ptr(),
                    )
                }) != 0
                {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(9)).worldOfMasters()).language = 1;
                } else {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(*shows.at(9)).worldOfMasters()).language = language as u8;
                }
            }
            TVSHOW_MASS_OUTBREAK => {
                *shows.at(10) = show.at(i);
                /* SAFETY: a pointer the game made itself, as in C. */
                (*(*shows.at(10)).massOutbreak()).language = language as u8;
            }
            _ => {}
        }
    }
    Free({
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        shows.cast()
    });
}
pub fn SanitizeTVShowsForRuby(shows: crate::global::Link<TVShow>) {
    SanitizeTVShowLocationsForRuby(shows);
    let mut curShow: crate::global::Loan<'_, TVShow> = shows;
    while curShow < shows.at(24) {
        if (*curShow.bravoTrainerTower()).kind == TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE
            && ((*curShow.bravoTrainerTower()).playerLanguage == LANGUAGE_JAPANESE
                && (*curShow.bravoTrainerTower()).opponentLanguage != LANGUAGE_JAPANESE
                || (*curShow.bravoTrainerTower()).playerLanguage != LANGUAGE_JAPANESE
                    && (*curShow.bravoTrainerTower()).opponentLanguage == LANGUAGE_JAPANESE)
        {
            crate::c::fill(curShow.cast::<u8>(), 0, 36);
        }
        curShow = curShow.at(1);
    }
}
fn TranslateRubyShows(shows: crate::global::Link<TVShow>) {
    let mut curShow: crate::global::Loan<'_, TVShow> = shows;
    while curShow < shows.at(24) {
        if (*curShow.bravoTrainerTower()).kind == TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE {
            if IsStringJapanese(crate::global::Loan::to(crate::gl!(
                &(curShow.bravoTrainerTower().r()).opponentName[0]
            ))) != 0
            {
                (*curShow.bravoTrainerTower()).opponentLanguage = LANGUAGE_JAPANESE;
            } else {
                (*curShow.bravoTrainerTower()).opponentLanguage = GAME_LANGUAGE;
            }
        }
        curShow = curShow.at(1);
    }
}
fn GetStringLanguage(str: crate::global::Loan<'_, u8>) -> u8 {
    (if IsStringJapanese(str) != 0 {
        LANGUAGE_JAPANESE as i32
    } else {
        GAME_LANGUAGE as i32
    }) as u8
}
fn TranslateJapaneseEmeraldShows(shows: crate::global::Link<TVShow>) {
    let mut curShow: crate::global::Loan<'_, TVShow> = shows;
    while curShow < shows.at(24) {
        match (*curShow.common()).kind {
            TVSHOW_FAN_CLUB_LETTER => {
                (*curShow.fanclubLetter()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.fanclubLetter().r()).playerName[0]),
                ));
            }
            TVSHOW_RECENT_HAPPENINGS => {
                (*curShow.recentHappenings()).language =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.recentHappenings().r()).playerName[0]
                    )));
            }
            TVSHOW_PKMN_FAN_CLUB_OPINIONS => {
                (*curShow.fanclubOpinions()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.fanclubOpinions().r()).playerName[0]),
                ));
                (*curShow.fanclubOpinions()).pokemonNameLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.fanclubOpinions().r()).nickname[0]
                    )));
            }
            TVSHOW_DUMMY => {
                (*curShow.dummy()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.dummy().r()).name[0]),
                ));
            }
            TVSHOW_NAME_RATER_SHOW => {
                (*curShow.nameRaterShow()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.nameRaterShow().r()).trainerName[0]),
                ));
                (*curShow.nameRaterShow()).pokemonNameLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.nameRaterShow().r()).pokemonName[0]
                    )));
            }
            TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE => {
                (*curShow.bravoTrainer()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.bravoTrainer().r()).playerName[0]),
                ));
                (*curShow.bravoTrainer()).pokemonNameLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.bravoTrainer().r()).pokemonNickname[0]
                    )));
            }
            TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE => {
                (*curShow.bravoTrainerTower()).playerLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.bravoTrainerTower().r()).playerName[0]
                    )));
                (*curShow.bravoTrainerTower()).opponentLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.bravoTrainerTower().r()).opponentName[0]
                    )));
            }
            TVSHOW_CONTEST_LIVE_UPDATES => {
                (*curShow.contestLiveUpdates()).winningTrainerLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.contestLiveUpdates().r()).winningTrainerName[0]
                    )));
                (*curShow.contestLiveUpdates()).losingTrainerLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.contestLiveUpdates().r()).losingTrainerName[0]
                    )));
            }
            TVSHOW_3_CHEERS_FOR_POKEBLOCKS => {
                (*curShow.threeCheers()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.threeCheers().r()).playerName[0]),
                ));
                (*curShow.threeCheers()).worstBlenderLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.threeCheers().r()).worstBlenderName[0]
                    )));
            }
            TVSHOW_BATTLE_UPDATE => {
                (*curShow.battleUpdate()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.battleUpdate().r()).playerName[0]),
                ));
                (*curShow.battleUpdate()).linkOpponentLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.battleUpdate().r()).linkOpponentName[0]
                    )));
            }
            TVSHOW_FAN_CLUB_SPECIAL => {
                (*curShow.fanClubSpecial()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.fanClubSpecial().r()).playerName[0]),
                ));
                (*curShow.fanClubSpecial()).idolNameLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.fanClubSpecial().r()).idolName[0]
                    )));
            }
            TVSHOW_LILYCOVE_CONTEST_LADY => {
                (*curShow.contestLady()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.contestLady().r()).playerName[0]),
                ));
                (*curShow.contestLady()).pokemonNameLanguage = GetStringLanguage(
                    crate::global::Loan::to(crate::gl!(&(curShow.contestLady().r()).nickname[0])),
                );
            }
            TVSHOW_POKEMON_TODAY_CAUGHT => {
                (*curShow.pokemonToday()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.pokemonToday().r()).playerName[0]),
                ));
                (*curShow.pokemonToday()).language2 = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.pokemonToday().r()).nickname[0]),
                ));
            }
            TVSHOW_SMART_SHOPPER => {
                (*curShow.smartshopperShow()).language =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.smartshopperShow().r()).playerName[0]
                    )));
            }
            TVSHOW_POKEMON_TODAY_FAILED => {
                (*curShow.pokemonTodayFailed()).language =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.pokemonTodayFailed().r()).playerName[0]
                    )));
            }
            TVSHOW_FISHING_ADVICE => {
                (*curShow.pokemonAngler()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.pokemonAngler().r()).playerName[0]),
                ));
            }
            TVSHOW_WORLD_OF_MASTERS => {
                (*curShow.worldOfMasters()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.worldOfMasters().r()).playerName[0]),
                ));
            }
            TVSHOW_TREND_WATCHER => {
                (*curShow.trendWatcher()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.trendWatcher().r()).playerName[0]),
                ));
            }
            TVSHOW_BREAKING_NEWS => {
                (*curShow.breakingNews()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.breakingNews().r()).playerName[0]),
                ));
            }
            TVSHOW_BATTLE_SEMINAR => {
                (*curShow.battleSeminar()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.battleSeminar().r()).playerName[0]),
                ));
            }
            TVSHOW_FIND_THAT_GAMER | TVSHOW_TRAINER_FAN_CLUB => {
                (*curShow.trainerFanClub()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.trainerFanClub().r()).playerName[0]),
                ));
            }
            TVSHOW_CUTIES => {
                (*curShow.cuties()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.cuties().r()).playerName[0]),
                ));
                (*curShow.cuties()).pokemonNameLanguage = GetStringLanguage(
                    crate::global::Loan::to(crate::gl!(&(curShow.cuties().r()).nickname[0])),
                );
            }
            TVSHOW_TODAYS_RIVAL_TRAINER | TVSHOW_SECRET_BASE_VISIT | TVSHOW_FRONTIER => {
                (*curShow.rivalTrainer()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.rivalTrainer().r()).playerName[0]),
                ));
            }
            TVSHOW_TREASURE_INVESTIGATORS | TVSHOW_LOTTO_WINNER | TVSHOW_NUMBER_ONE => {
                (*curShow.treasureInvestigators()).language =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.treasureInvestigators().r()).playerName[0]
                    )));
            }
            TVSHOW_SECRET_BASE_SECRETS => {
                (*curShow.secretBaseSecrets()).language =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.secretBaseSecrets().r()).playerName[0]
                    )));
                (*curShow.secretBaseSecrets()).baseOwnersNameLanguage =
                    GetStringLanguage(crate::global::Loan::to(crate::gl!(
                        &(curShow.secretBaseSecrets().r()).baseOwnersName[0]
                    )));
            }
            TVSHOW_SAFARI_FAN_CLUB => {
                (*curShow.safariFanClub()).language = GetStringLanguage(crate::global::Loan::to(
                    crate::gl!(&(curShow.safariFanClub().r()).playerName[0]),
                ));
            }
            TVSHOW_MASS_OUTBREAK => {}
            _ => {}
        }
        curShow = curShow.at(1);
    }
}
pub fn SanitizeTVShowLocationsForRuby(shows: crate::global::Link<TVShow>) {
    for i in 0..(LAST_TVSHOW_IDX as i32) {
        match (*shows.at(i).common()).kind {
            TVSHOW_WORLD_OF_MASTERS => {
                if (*shows.at(i).worldOfMasters()).location > MAPSEC_PALLET_TOWN {
                    memset((shows.at(i)).cast(), 0, 36);
                }
            }
            TVSHOW_POKEMON_TODAY_FAILED
                if (*shows.at(i).pokemonTodayFailed()).location > MAPSEC_PALLET_TOWN =>
            {
                memset((shows.at(i)).cast(), 0, 36);
            }
            _ => {}
        }
    }
}
#[unsafe(no_mangle)]
pub fn DoTVShow() {
    if crate::gl!(
        (crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
            .common
            .active
    ) != 0
    {
        match crate::gl!(
            (crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
                .common
                .kind
        ) {
            TVSHOW_FAN_CLUB_LETTER => {
                DoTVShowPokemonFanClubLetter();
            }
            TVSHOW_RECENT_HAPPENINGS => {
                DoTVShowRecentHappenings();
            }
            TVSHOW_PKMN_FAN_CLUB_OPINIONS => {
                DoTVShowPokemonFanClubOpinions();
            }
            TVSHOW_DUMMY => {
                DoTVShowDummiedOut();
            }
            TVSHOW_MASS_OUTBREAK => {
                DoTVShowPokemonNewsMassOutbreak();
            }
            TVSHOW_BRAVO_TRAINER_POKEMON_PROFILE => {
                DoTVShowBravoTrainerPokemonProfile();
            }
            TVSHOW_BRAVO_TRAINER_BATTLE_TOWER_PROFILE => {
                DoTVShowBravoTrainerBattleTower();
            }
            TVSHOW_POKEMON_TODAY_CAUGHT => {
                DoTVShowPokemonTodaySuccessfulCapture();
            }
            TVSHOW_SMART_SHOPPER => {
                DoTVShowTodaysSmartShopper();
            }
            TVSHOW_NAME_RATER_SHOW => {
                DoTVShowTheNameRaterShow();
            }
            TVSHOW_CONTEST_LIVE_UPDATES => {
                DoTVShowPokemonContestLiveUpdates();
            }
            TVSHOW_BATTLE_UPDATE => {
                DoTVShowPokemonBattleUpdate();
            }
            TVSHOW_3_CHEERS_FOR_POKEBLOCKS => {
                DoTVShow3CheersForPokeblocks();
            }
            TVSHOW_POKEMON_TODAY_FAILED => {
                DoTVShowPokemonTodayFailedCapture();
            }
            TVSHOW_FISHING_ADVICE => {
                DoTVShowPokemonAngler();
            }
            TVSHOW_WORLD_OF_MASTERS => {
                DoTVShowTheWorldOfMasters();
            }
            TVSHOW_TODAYS_RIVAL_TRAINER => {
                DoTVShowTodaysRivalTrainer();
            }
            TVSHOW_TREND_WATCHER => {
                DoTVShowDewfordTrendWatcherNetwork();
            }
            TVSHOW_TREASURE_INVESTIGATORS => {
                DoTVShowHoennTreasureInvestigators();
            }
            TVSHOW_FIND_THAT_GAMER => {
                DoTVShowFindThatGamer();
            }
            TVSHOW_BREAKING_NEWS => {
                DoTVShowBreakingNewsTV();
            }
            TVSHOW_SECRET_BASE_VISIT => {
                DoTVShowSecretBaseVisit();
            }
            TVSHOW_LOTTO_WINNER => {
                DoTVShowPokemonLotteryWinnerFlashReport();
            }
            TVSHOW_BATTLE_SEMINAR => {
                DoTVShowThePokemonBattleSeminar();
            }
            TVSHOW_FAN_CLUB_SPECIAL => {
                DoTVShowTrainerFanClubSpecial();
            }
            TVSHOW_TRAINER_FAN_CLUB => {
                DoTVShowTrainerFanClub();
            }
            TVSHOW_CUTIES => {
                DoTVShowSpotTheCuties();
            }
            TVSHOW_FRONTIER => {
                DoTVShowPokemonNewsBattleFrontier();
            }
            TVSHOW_NUMBER_ONE => {
                DoTVShowWhatsNo1InHoennToday();
            }
            TVSHOW_SECRET_BASE_SECRETS => {
                DoTVShowSecretBaseSecrets();
            }
            TVSHOW_SAFARI_FAN_CLUB => {
                DoTVShowSafariFanClub();
            }
            TVSHOW_LILYCOVE_CONTEST_LADY => {
                DoTVShowLilycoveContestLady();
            }
            _ => {}
        }
    }
}
fn DoTVShowBravoTrainerPokemonProfile() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).playerName[0])).rom(),
                (*show.bravoTrainer()).language as i32,
            );
            CopyContestCategoryToStringVar(1, (*show.bravoTrainer()).contestCategory());
            CopyContestRankToStringVar(2, (*show.bravoTrainer()).contestRank());
            if StringCompare(
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainer()).species],
                ),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).pokemonNickname[0]))
                    .rom(),
            ) == 0
            {
                sTVShowState.set(8);
            } else {
                sTVShowState.set(1);
            }
        }
        1 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainer()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).pokemonNickname[0]))
                    .rom(),
                (*show.bravoTrainer()).pokemonNameLanguage as i32,
            );
            CopyContestCategoryToStringVar(2, (*show.bravoTrainer()).contestCategory());
            sTVShowState.set(2);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).playerName[0])).rom(),
                (*show.bravoTrainer()).language as i32,
            );
            if (*show.bravoTrainer()).contestResult() == 0 {
                sTVShowState.set(3);
            } else {
                sTVShowState.set(4);
            }
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).playerName[0])).rom(),
                (*show.bravoTrainer()).language as i32,
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.bravoTrainer()).words[0],
            );
            ConvertIntToDecimalString(2, (*show.bravoTrainer()).contestResult() as i32 + 1);
            sTVShowState.set(5);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).playerName[0])).rom(),
                (*show.bravoTrainer()).language as i32,
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.bravoTrainer()).words[0],
            );
            ConvertIntToDecimalString(2, (*show.bravoTrainer()).contestResult() as i32 + 1);
            sTVShowState.set(5);
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).playerName[0])).rom(),
                (*show.bravoTrainer()).language as i32,
            );
            CopyContestCategoryToStringVar(1, (*show.bravoTrainer()).contestCategory());
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.bravoTrainer()).words[1],
            );
            if (*show.bravoTrainer()).r#move != 0 {
                sTVShowState.set(6);
            } else {
                sTVShowState.set(7);
            }
        }
        6 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainer()).species],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.bravoTrainer()).r#move],
                ),
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.bravoTrainer()).words[1],
            );
            sTVShowState.set(7);
        }
        7 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainer().r()).playerName[0])).rom(),
                (*show.bravoTrainer()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainer()).species],
                ),
            );
            TVShowDone();
        }
        8 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainer()).species],
                ),
            );
            sTVShowState.set(2);
        }
        _ => {}
    }
    ShowFieldMessage(sTVBravoTrainerTextGroup[state].rom());
}
fn DoTVShowBravoTrainerBattleTower() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        BRAVOTOWER_STATE_INTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainerTower().r()).playerName[0]))
                    .rom(),
                (*show.bravoTrainerTower()).playerLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainerTower()).species],
                ),
            );
            if (*show.bravoTrainerTower()).numFights >= FRONTIER_STAGES_PER_CHALLENGE {
                sTVShowState.set(BRAVOTOWER_STATE_NEW_RECORD);
            } else {
                sTVShowState.set(BRAVOTOWER_STATE_LOST);
            }
        }
        BRAVOTOWER_STATE_NEW_RECORD => {
            if (*show.bravoTrainerTower()).btLevel == FRONTIER_MAX_LEVEL_50 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Lv50),
                );
            } else {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_OpenLevel),
                );
            }
            ConvertIntToDecimalString(1, (*show.bravoTrainerTower()).numFights as i32);
            if (*show.bravoTrainerTower()).wonTheChallenge == TRUE {
                sTVShowState.set(BRAVOTOWER_STATE_WON);
            } else {
                sTVShowState.set(BRAVOTOWER_STATE_LOST_FINAL);
            }
        }
        BRAVOTOWER_STATE_LOST => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.bravoTrainerTower().r()).opponentName[0]
                ))
                .rom(),
                (*show.bravoTrainerTower()).opponentLanguage as i32,
            );
            ConvertIntToDecimalString(1, (*show.bravoTrainerTower()).numFights as i32 + 1);
            if (*show.bravoTrainerTower()).interviewResponse == 0 {
                sTVShowState.set(BRAVOTOWER_STATE_SATISFIED);
            } else {
                sTVShowState.set(BRAVOTOWER_STATE_UNSATISFIED);
            }
        }
        BRAVOTOWER_STATE_WON => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.bravoTrainerTower().r()).opponentName[0]
                ))
                .rom(),
                (*show.bravoTrainerTower()).opponentLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainerTower()).defeatedSpecies],
                ),
            );
            if (*show.bravoTrainerTower()).interviewResponse == 0 {
                sTVShowState.set(BRAVOTOWER_STATE_SATISFIED);
            } else {
                sTVShowState.set(BRAVOTOWER_STATE_UNSATISFIED);
            }
        }
        BRAVOTOWER_STATE_LOST_FINAL => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.bravoTrainerTower().r()).opponentName[0]
                ))
                .rom(),
                (*show.bravoTrainerTower()).opponentLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainerTower()).defeatedSpecies],
                ),
            );
            if (*show.bravoTrainerTower()).interviewResponse == 0 {
                sTVShowState.set(BRAVOTOWER_STATE_SATISFIED);
            } else {
                sTVShowState.set(BRAVOTOWER_STATE_UNSATISFIED);
            }
        }
        BRAVOTOWER_STATE_SATISFIED => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.bravoTrainerTower().r()).opponentName[0]
                ))
                .rom(),
                (*show.bravoTrainerTower()).opponentLanguage as i32,
            );
            sTVShowState.set(BRAVOTOWER_STATE_RESPONSE);
        }
        BRAVOTOWER_STATE_UNSATISFIED => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.bravoTrainerTower().r()).opponentName[0]
                ))
                .rom(),
                (*show.bravoTrainerTower()).opponentLanguage as i32,
            );
            sTVShowState.set(BRAVOTOWER_STATE_RESPONSE);
        }
        BRAVOTOWER_STATE_UNUSED_1 => {
            sTVShowState.set(BRAVOTOWER_STATE_RESPONSE);
        }
        BRAVOTOWER_STATE_UNUSED_2 | BRAVOTOWER_STATE_UNUSED_3 | BRAVOTOWER_STATE_UNUSED_4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainerTower().r()).playerName[0]))
                    .rom(),
                (*show.bravoTrainerTower()).playerLanguage as i32,
            );
            sTVShowState.set(BRAVOTOWER_STATE_RESPONSE);
        }
        BRAVOTOWER_STATE_RESPONSE => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.bravoTrainerTower()).words[0],
            );
            if (*show.bravoTrainerTower()).interviewResponse == 0 {
                sTVShowState.set(BRAVOTOWER_STATE_RESPONSE_SATISFIED);
            } else {
                sTVShowState.set(BRAVOTOWER_STATE_RESPONSE_UNSATISFIED);
            }
        }
        BRAVOTOWER_STATE_RESPONSE_SATISFIED | BRAVOTOWER_STATE_RESPONSE_UNSATISFIED => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.bravoTrainerTower()).words[0],
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainerTower().r()).playerName[0]))
                    .rom(),
                (*show.bravoTrainerTower()).playerLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.bravoTrainerTower().r()).opponentName[0]
                ))
                .rom(),
                (*show.bravoTrainerTower()).opponentLanguage as i32,
            );
            sTVShowState.set(BRAVOTOWER_STATE_OUTRO);
        }
        BRAVOTOWER_STATE_OUTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.bravoTrainerTower().r()).playerName[0]))
                    .rom(),
                (*show.bravoTrainerTower()).playerLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.bravoTrainerTower()).species],
                ),
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVBravoTrainerBattleTowerTextGroup[state].rom());
}
fn DoTVShowTodaysSmartShopper() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        SMARTSHOPPER_STATE_INTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.smartshopperShow().r()).playerName[0]))
                    .rom(),
                (*show.smartshopperShow()).language as i32,
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.smartshopperShow()).shopLocation as u16,
                0,
            );
            if (*show.smartshopperShow()).itemAmounts[0] >= 255 {
                sTVShowState.set(SMARTSHOPPER_STATE_CLERK_MAX);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_CLERK_NORMAL);
            }
        }
        SMARTSHOPPER_STATE_CLERK_NORMAL => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.smartshopperShow().r()).playerName[0]))
                    .rom(),
                (*show.smartshopperShow()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (GetItemName((*show.smartshopperShow()).itemIds[0])).rom(),
            );
            ConvertIntToDecimalString(2, (*show.smartshopperShow()).itemAmounts[0] as i32);
            {
                let rhs = 1 + (Random() as i32 % 4) as u8;
                sTVShowState.set(sTVShowState.get() + rhs)
            };
        }
        SMARTSHOPPER_STATE_RAND_COMMENT_1
        | SMARTSHOPPER_STATE_RAND_COMMENT_3
        | SMARTSHOPPER_STATE_RAND_COMMENT_4 => {
            if (*show.smartshopperShow()).itemIds[1] != ITEM_NONE {
                sTVShowState.set(SMARTSHOPPER_STATE_SECOND_ITEM);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_IS_VIP);
            }
        }
        SMARTSHOPPER_STATE_RAND_COMMENT_2 => {
            ConvertIntToDecimalString(2, (*show.smartshopperShow()).itemAmounts[0] as i32 + 1);
            if (*show.smartshopperShow()).itemIds[1] != ITEM_NONE {
                sTVShowState.set(SMARTSHOPPER_STATE_SECOND_ITEM);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_IS_VIP);
            }
        }
        SMARTSHOPPER_STATE_SECOND_ITEM => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (GetItemName((*show.smartshopperShow()).itemIds[1])).rom(),
            );
            ConvertIntToDecimalString(2, (*show.smartshopperShow()).itemAmounts[1] as i32);
            if (*show.smartshopperShow()).itemIds[2] != ITEM_NONE {
                sTVShowState.set(SMARTSHOPPER_STATE_THIRD_ITEM);
            } else if (*show.smartshopperShow()).priceReduced == TRUE {
                sTVShowState.set(SMARTSHOPPER_STATE_DURING_SALE);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_OUTRO_NORMAL);
            }
        }
        SMARTSHOPPER_STATE_THIRD_ITEM => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (GetItemName((*show.smartshopperShow()).itemIds[2])).rom(),
            );
            ConvertIntToDecimalString(2, (*show.smartshopperShow()).itemAmounts[2] as i32);
            if (*show.smartshopperShow()).priceReduced == TRUE {
                sTVShowState.set(SMARTSHOPPER_STATE_DURING_SALE);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_OUTRO_NORMAL);
            }
        }
        SMARTSHOPPER_STATE_DURING_SALE => {
            if (*show.smartshopperShow()).itemAmounts[0] >= 255 {
                sTVShowState.set(SMARTSHOPPER_STATE_OUTRO_MAX);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_OUTRO_NORMAL);
            }
        }
        SMARTSHOPPER_STATE_OUTRO_NORMAL => {
            SmartShopper_BufferPurchaseTotal(1, show);
            TVShowDone();
        }
        SMARTSHOPPER_STATE_IS_VIP => {
            if (*show.smartshopperShow()).priceReduced == TRUE {
                sTVShowState.set(SMARTSHOPPER_STATE_DURING_SALE);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_OUTRO_NORMAL);
            }
        }
        SMARTSHOPPER_STATE_CLERK_MAX => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.smartshopperShow().r()).playerName[0]))
                    .rom(),
                (*show.smartshopperShow()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (GetItemName((*show.smartshopperShow()).itemIds[0])).rom(),
            );
            if (*show.smartshopperShow()).priceReduced == TRUE {
                sTVShowState.set(SMARTSHOPPER_STATE_DURING_SALE);
            } else {
                sTVShowState.set(SMARTSHOPPER_STATE_OUTRO_MAX);
            }
        }
        SMARTSHOPPER_STATE_OUTRO_MAX => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.smartshopperShow().r()).playerName[0]))
                    .rom(),
                (*show.smartshopperShow()).language as i32,
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVTodaysSmartShopperTextGroup[state].rom());
}
fn DoTVShowTheNameRaterShow() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let mut state: u8 = sTVShowState.get();
    'l1: {
        let sw1: u8 = state;
        let mut fall = false;
        if sw1 == 0 {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).trainerName[0]))
                    .rom(),
                (*show.nameRaterShow()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.nameRaterShow()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).pokemonName[0]))
                    .rom(),
                (*show.nameRaterShow()).pokemonNameLanguage as i32,
            );
            sTVShowState.set(GetRandomNameRaterStateFromName(show) + 1);
            break 'l1;
        }
        if sw1 == 1 || sw1 == 3 || sw1 == 4 || sw1 == 5 || sw1 == 6 || sw1 == 7 || sw1 == 8 {
            if (*show.nameRaterShow()).random == 0 {
                sTVShowState.set(9);
            } else if (*show.nameRaterShow()).random == 1 {
                sTVShowState.set(10);
            } else if (*show.nameRaterShow()).random == 2 {
                sTVShowState.set(11);
            }
            break 'l1;
        }
        if sw1 == 2 {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).trainerName[0]))
                    .rom(),
                (*show.nameRaterShow()).language as i32,
            );
            if (*show.nameRaterShow()).random == 0 {
                sTVShowState.set(9);
            } else if (*show.nameRaterShow()).random == 1 {
                sTVShowState.set(10);
            } else if (*show.nameRaterShow()).random == 2 {
                sTVShowState.set(11);
            }
            break 'l1;
        }
        if sw1 == 9 || sw1 == 10 || sw1 == 11 {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).pokemonName[0]))
                    .rom(),
                (*show.nameRaterShow()).pokemonNameLanguage as i32,
            );
            GetNicknameSubstring(1, 0, 0, 1, 0, show);
            GetNicknameSubstring(2, 1, 0, 1, 0, show);
            sTVShowState.set(12);
            break 'l1;
        }
        if sw1 == 13 {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).trainerName[0]))
                    .rom(),
                (*show.nameRaterShow()).language as i32,
            );
            GetNicknameSubstring(1, 0, 2, 0, 0, show);
            GetNicknameSubstring(2, 0, 3, 1, 0, show);
            sTVShowState.set(14);
            break 'l1;
        }
        if sw1 == 14 {
            GetNicknameSubstring(1, 0, 2, 1, 0, show);
            GetNicknameSubstring(2, 0, 3, 0, 0, show);
            sTVShowState.set(18);
            break 'l1;
        }
        if sw1 == 15 {
            GetNicknameSubstring(0, 0, 2, 1, 0, show);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.nameRaterShow()).species],
                ),
            );
            GetNicknameSubstring(2, 0, 3, 2, (*show.nameRaterShow()).species, show);
            sTVShowState.set(16);
            break 'l1;
        }
        if sw1 == 16 {
            GetNicknameSubstring(0, 0, 2, 2, (*show.nameRaterShow()).species, show);
            GetNicknameSubstring(2, 0, 3, 1, 0, show);
            sTVShowState.set(17);
            break 'l1;
        }
        if sw1 == 17 {
            GetNicknameSubstring(0, 0, 2, 1, 0, show);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.nameRaterShow()).randomSpecies],
                ),
            );
            GetNicknameSubstring(2, 0, 3, 2, (*show.nameRaterShow()).randomSpecies, show);
            sTVShowState.set(18);
            break 'l1;
        }
        if sw1 == 12 {
            fall = true;
            state = 18;
            sTVShowState.set(18);
        }
        if fall || sw1 == 18 {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.nameRaterShow().r()).pokemonName[0]))
                    .rom(),
                (*show.nameRaterShow()).pokemonNameLanguage as i32,
            );
            TVShowDone();
            break 'l1;
        }
    }
    ShowFieldMessage(sTVNameRaterTextGroup[state].rom());
}
fn DoTVShowPokemonTodaySuccessfulCapture() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).playerName[0])).rom(),
                (*show.pokemonToday()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonToday()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).nickname[0])).rom(),
                (*show.pokemonToday()).language2 as i32,
            );
            if (*show.pokemonToday()).ball == ITEM_MASTER_BALL as u8 {
                sTVShowState.set(5);
            } else {
                sTVShowState.set(1);
            }
        }
        1 => {
            sTVShowState.set(2);
        }
        2 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                GetItemName((*show.pokemonToday()).ball as u16).rom(),
            );
            ConvertIntToDecimalString(2, (*show.pokemonToday()).nBallsUsed as i32);
            if (*show.pokemonToday()).nBallsUsed < 4 {
                sTVShowState.set(3);
            } else {
                sTVShowState.set(4);
            }
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).playerName[0])).rom(),
                (*show.pokemonToday()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonToday()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).nickname[0])).rom(),
                (*show.pokemonToday()).language2 as i32,
            );
            sTVShowState.set(6);
        }
        4 => {
            sTVShowState.set(6);
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).playerName[0])).rom(),
                (*show.pokemonToday()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonToday()).species],
                ),
            );
            sTVShowState.set(6);
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).playerName[0])).rom(),
                (*show.pokemonToday()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonToday()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).nickname[0])).rom(),
                (*show.pokemonToday()).language2 as i32,
            );
            {
                let rhs = 1 + (Random() as i32 % 4) as u8;
                sTVShowState.set(sTVShowState.get() + rhs)
            };
        }
        7 | 8 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonToday()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).nickname[0])).rom(),
                (*show.pokemonToday()).language2 as i32,
            );
            GetRandomDifferentSpeciesAndNameSeenByPlayer(2, (*show.pokemonToday()).species);
            sTVShowState.set(11);
        }
        9 | 10 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonToday()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonToday().r()).nickname[0])).rom(),
                (*show.pokemonToday()).language2 as i32,
            );
            sTVShowState.set(11);
        }
        11 => {
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVPokemonTodaySuccessfulTextGroup[state].rom());
}
fn DoTVShowPokemonTodayFailedCapture() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonTodayFailed().r()).playerName[0]))
                    .rom(),
                (*show.pokemonTodayFailed()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonTodayFailed()).species],
                ),
            );
            sTVShowState.set(1);
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonTodayFailed().r()).playerName[0]))
                    .rom(),
                (*show.pokemonTodayFailed()).language as i32,
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.pokemonTodayFailed()).location as u16,
                0,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonTodayFailed()).species2],
                ),
            );
            if (*show.pokemonTodayFailed()).outcome == 1 {
                sTVShowState.set(3);
            } else {
                sTVShowState.set(2);
            }
        }
        2 | 3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonTodayFailed().r()).playerName[0]))
                    .rom(),
                (*show.pokemonTodayFailed()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.pokemonTodayFailed()).nBallsUsed as i32);
            if Random() as i32 % 3 == 0 {
                sTVShowState.set(5);
            } else {
                sTVShowState.set(4);
            }
        }
        4 | 5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonTodayFailed().r()).playerName[0]))
                    .rom(),
                (*show.pokemonTodayFailed()).language as i32,
            );
            sTVShowState.set(6);
        }
        6 => {
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVPokemonTodayFailedTextGroup[state].rom());
}
fn DoTVShowPokemonFanClubLetter() {
    let mut rval: u16 = 0;
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubLetter().r()).playerName[0]))
                    .rom(),
                (*show.fanclubLetter()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.fanclubLetter()).species],
                ),
            );
            sTVShowState.set(50);
        }
        1 => {
            rval = (Random() as i32 % 4) as u16 + 1;
            if rval == 1 {
                sTVShowState.set(2);
            } else {
                sTVShowState.set(rval as u8 + 2);
            }
        }
        2 => {
            sTVShowState.set(51);
        }
        3 => {
            {
                let rhs = (Random() as i32 % 3) as u8 + 1;
                sTVShowState.set(sTVShowState.get() + rhs)
            };
        }
        4..=6 => {
            GetRandomWordFromShow(show);
            sTVShowState.set(7);
        }
        7 => {
            rval = (Random() as i32 % 31) as u16 + 0x46;
            ConvertIntToDecimalString(2, rval as i32);
            TVShowDone();
        }
        50 => {
            ConvertEasyChatWordsToString(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubLetter().r()).words[0])),
                2,
                2,
            );
            ShowFieldMessage(crate::global::View::of_cell(crate::gl!(&gStringVar4[0])));
            sTVShowState.set(1);
            return;
        }
        51 => {
            ConvertEasyChatWordsToString(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubLetter().r()).words[0])),
                2,
                2,
            );
            ShowFieldMessage(crate::global::View::of_cell(crate::gl!(&gStringVar4[0])));
            sTVShowState.set(3);
            return;
        }
        _ => {}
    }
    ShowFieldMessage(sTVFanClubTextGroup[state].rom());
}
fn DoTVShowRecentHappenings() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.recentHappenings().r()).playerName[0]))
                    .rom(),
                (*show.recentHappenings()).language as i32,
            );
            GetRandomWordFromShow(show);
            sTVShowState.set(50);
        }
        1 => {
            {
                let rhs = 1 + (Random() as i32 % 3) as u8;
                sTVShowState.set(sTVShowState.get() + rhs)
            };
        }
        2..=4 => {
            sTVShowState.set(5);
        }
        5 => {
            TVShowDone();
        }
        50 => {
            ConvertEasyChatWordsToString(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Loan::to(crate::gl!(&(show.recentHappenings().r()).words[0])),
                2,
                2,
            );
            ShowFieldMessage(crate::global::View::of_cell(crate::gl!(&gStringVar4[0])));
            sTVShowState.set(1);
            return;
        }
        _ => {}
    }
    ShowFieldMessage(sTVRecentHappeninssTextGroup[state].rom());
}
fn DoTVShowPokemonFanClubOpinions() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubOpinions().r()).playerName[0]))
                    .rom(),
                (*show.fanclubOpinions()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.fanclubOpinions()).species],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubOpinions().r()).nickname[0]))
                    .rom(),
                (*show.fanclubOpinions()).pokemonNameLanguage as i32,
            );
            sTVShowState.set((*show.fanclubOpinions()).questionAsked() + 1);
        }
        1..=3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubOpinions().r()).playerName[0]))
                    .rom(),
                (*show.fanclubOpinions()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.fanclubOpinions()).species],
                ),
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.fanclubOpinions()).words[0],
            );
            sTVShowState.set(4);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanclubOpinions().r()).playerName[0]))
                    .rom(),
                (*show.fanclubOpinions()).language as i32,
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.fanclubOpinions()).words[1],
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVFanClubOpinionsTextGroup[state].rom());
}
fn DoTVShowDummiedOut() {}
fn DoTVShowPokemonNewsMassOutbreak() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    GetMapName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        (*show.massOutbreak()).locationMapNum as u16,
        0,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[(*show.massOutbreak()).species],
        ),
    );
    TVShowDone();
    StartMassOutbreak();
    ShowFieldMessage((sTVMassOutbreakTextGroup[sTVShowState.get()]).rom());
}
fn DoTVShowPokemonContestLiveUpdates() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        CONTESTLIVE_STATE_INTRO => {
            BufferContestName(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.contestLiveUpdates()).category,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).winningTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).winningTrainerLanguage as i32,
            );
            if (*show.contestLiveUpdates()).round1Placing
                == (*show.contestLiveUpdates()).round2Placing
            {
                if (*show.contestLiveUpdates()).round1Placing == 0 {
                    sTVShowState.set(CONTESTLIVE_STATE_WON_BOTH_ROUNDS);
                } else {
                    sTVShowState.set(CONTESTLIVE_STATE_EQUAL_ROUNDS);
                }
            } else if (*show.contestLiveUpdates()).round1Placing
                > (*show.contestLiveUpdates()).round2Placing
            {
                sTVShowState.set(CONTESTLIVE_STATE_BETTER_ROUND2);
            } else {
                sTVShowState.set(CONTESTLIVE_STATE_BETTER_ROUND1);
            }
        }
        CONTESTLIVE_STATE_WON_BOTH_ROUNDS => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            match (*show.contestLiveUpdates()).winnerAppealFlag {
                CONTESTLIVE_FLAG_EXCITING_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_GOT_NERVOUS => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_NERVOUS);
                }
                CONTESTLIVE_FLAG_MAXED_EXCITEMENT => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_USED_COMBO => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_COMBO);
                }
                CONTESTLIVE_FLAG_STARTLED_OTHER => {
                    sTVShowState.set(CONTESTLIVE_STATE_STARTLED_OTHER);
                }
                CONTESTLIVE_FLAG_SKIPPED_TURN => {
                    sTVShowState.set(CONTESTLIVE_STATE_TOOK_BREAK);
                }
                CONTESTLIVE_FLAG_GOT_STARTLED => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_STARTLED);
                }
                CONTESTLIVE_FLAG_MADE_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_MOVE);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_BETTER_ROUND2 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            match (*show.contestLiveUpdates()).winnerAppealFlag {
                CONTESTLIVE_FLAG_EXCITING_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_GOT_NERVOUS => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_NERVOUS);
                }
                CONTESTLIVE_FLAG_MAXED_EXCITEMENT => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_USED_COMBO => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_COMBO);
                }
                CONTESTLIVE_FLAG_STARTLED_OTHER => {
                    sTVShowState.set(CONTESTLIVE_STATE_STARTLED_OTHER);
                }
                CONTESTLIVE_FLAG_SKIPPED_TURN => {
                    sTVShowState.set(CONTESTLIVE_STATE_TOOK_BREAK);
                }
                CONTESTLIVE_FLAG_GOT_STARTLED => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_STARTLED);
                }
                CONTESTLIVE_FLAG_MADE_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_MOVE);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_EQUAL_ROUNDS => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).winningTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).winningTrainerLanguage as i32,
            );
            match (*show.contestLiveUpdates()).winnerAppealFlag {
                CONTESTLIVE_FLAG_EXCITING_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_GOT_NERVOUS => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_NERVOUS);
                }
                CONTESTLIVE_FLAG_MAXED_EXCITEMENT => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_USED_COMBO => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_COMBO);
                }
                CONTESTLIVE_FLAG_STARTLED_OTHER => {
                    sTVShowState.set(CONTESTLIVE_STATE_STARTLED_OTHER);
                }
                CONTESTLIVE_FLAG_SKIPPED_TURN => {
                    sTVShowState.set(CONTESTLIVE_STATE_TOOK_BREAK);
                }
                CONTESTLIVE_FLAG_GOT_STARTLED => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_STARTLED);
                }
                CONTESTLIVE_FLAG_MADE_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_MOVE);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_BETTER_ROUND1 => {
            match (*show.contestLiveUpdates()).category {
                CONTEST_CATEGORY_COOL => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Cool),
                    );
                }
                CONTEST_CATEGORY_BEAUTY => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Beauty),
                    );
                }
                CONTEST_CATEGORY_CUTE => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Cute),
                    );
                }
                CONTEST_CATEGORY_SMART => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Smart),
                    );
                }
                CONTEST_CATEGORY_TOUGH => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Tough),
                    );
                }
                _ => {}
            }
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            match (*show.contestLiveUpdates()).winnerAppealFlag {
                CONTESTLIVE_FLAG_EXCITING_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_GOT_NERVOUS => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_NERVOUS);
                }
                CONTESTLIVE_FLAG_MAXED_EXCITEMENT => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_EXCITING_APPEAL);
                }
                CONTESTLIVE_FLAG_USED_COMBO => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_COMBO);
                }
                CONTESTLIVE_FLAG_STARTLED_OTHER => {
                    sTVShowState.set(CONTESTLIVE_STATE_STARTLED_OTHER);
                }
                CONTESTLIVE_FLAG_SKIPPED_TURN => {
                    sTVShowState.set(CONTESTLIVE_STATE_TOOK_BREAK);
                }
                CONTESTLIVE_FLAG_GOT_STARTLED => {
                    sTVShowState.set(CONTESTLIVE_STATE_GOT_STARTLED);
                }
                CONTESTLIVE_FLAG_MADE_APPEAL => {
                    sTVShowState.set(CONTESTLIVE_STATE_USED_MOVE);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_GOT_NERVOUS => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_STARTLED_OTHER => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_USED_COMBO => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_EXCITING_APPEAL => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            match (*show.contestLiveUpdates()).category {
                CONTEST_CATEGORY_COOL => {
                    sTVShowState.set(CONTESTLIVE_STATE_COOL);
                }
                CONTEST_CATEGORY_BEAUTY => {
                    sTVShowState.set(CONTESTLIVE_STATE_BEAUTIFUL);
                }
                CONTEST_CATEGORY_CUTE => {
                    sTVShowState.set(CONTESTLIVE_STATE_CUTE);
                }
                CONTEST_CATEGORY_SMART => {
                    sTVShowState.set(CONTESTLIVE_STATE_SMART);
                }
                CONTEST_CATEGORY_TOUGH => {
                    sTVShowState.set(CONTESTLIVE_STATE_TOUGH);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_COOL => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_BEAUTIFUL => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_CUTE => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_SMART => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_TOUGH => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_VERY_EXCITING_APPEAL => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            match (*show.contestLiveUpdates()).category {
                CONTEST_CATEGORY_COOL => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_COOL);
                }
                CONTEST_CATEGORY_BEAUTY => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_BEAUTIFUL);
                }
                CONTEST_CATEGORY_CUTE => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_CUTE);
                }
                CONTEST_CATEGORY_SMART => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_SMART);
                }
                CONTEST_CATEGORY_TOUGH => {
                    sTVShowState.set(CONTESTLIVE_STATE_VERY_TOUGH);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_VERY_COOL => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_VERY_BEAUTIFUL => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_VERY_CUTE => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_VERY_SMART => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_VERY_TOUGH => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_TOOK_BREAK => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_GOT_STARTLED => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_USED_MOVE => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.contestLiveUpdates()).r#move],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_TALK_ABOUT_LOSER);
        }
        CONTESTLIVE_STATE_TALK_ABOUT_LOSER => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).losingTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).losingTrainerLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).losingSpecies],
                ),
            );
            match (*show.contestLiveUpdates()).loserAppealFlag {
                CONTESTLIVE_FLAG_LOST => {
                    sTVShowState.set(CONTESTLIVE_STATE_LOST);
                }
                CONTESTLIVE_FLAG_REPEATED_MOVE => {
                    sTVShowState.set(CONTESTLIVE_STATE_REPEATED_APPEALS);
                }
                CONTESTLIVE_FLAG_LOST_SMALL_MARGIN => {
                    sTVShowState.set(CONTESTLIVE_STATE_LOST_SMALL_MARGIN);
                }
                CONTESTLIVE_FLAG_NO_EXCITEMENT => {
                    sTVShowState.set(CONTESTLIVE_STATE_NO_EXCITING_APPEALS);
                }
                CONTESTLIVE_FLAG_BLEW_LEAD => {
                    sTVShowState.set(CONTESTLIVE_STATE_LOST_AFTER_ROUND1_WIN);
                }
                CONTESTLIVE_FLAG_MISSED_EXCITEMENT => {
                    sTVShowState.set(CONTESTLIVE_STATE_NOT_EXCITING_ENOUGH);
                }
                CONTESTLIVE_FLAG_LAST_BOTH_ROUNDS => {
                    sTVShowState.set(CONTESTLIVE_STATE_LAST_BOTH);
                }
                CONTESTLIVE_FLAG_NO_APPEALS => {
                    sTVShowState.set(CONTESTLIVE_STATE_NO_APPEALS);
                }
                _ => {}
            }
        }
        CONTESTLIVE_STATE_NO_APPEALS => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).losingSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_OUTRO);
        }
        CONTESTLIVE_STATE_LAST_BOTH => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).losingTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).losingTrainerLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).losingSpecies],
                ),
            );
            sTVShowState.set(CONTESTLIVE_STATE_OUTRO);
        }
        CONTESTLIVE_STATE_NO_EXCITING_APPEALS => {
            sTVShowState.set(CONTESTLIVE_STATE_OUTRO);
        }
        CONTESTLIVE_STATE_LOST_SMALL_MARGIN => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).winningTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).winningTrainerLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).losingTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).losingTrainerLanguage as i32,
            );
            sTVShowState.set(CONTESTLIVE_STATE_OUTRO);
        }
        CONTESTLIVE_STATE_NOT_EXCITING_ENOUGH
        | CONTESTLIVE_STATE_LOST_AFTER_ROUND1_WIN
        | CONTESTLIVE_STATE_REPEATED_APPEALS
        | CONTESTLIVE_STATE_LOST => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).losingTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).losingTrainerLanguage as i32,
            );
            sTVShowState.set(CONTESTLIVE_STATE_OUTRO);
        }
        CONTESTLIVE_STATE_OUTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.contestLiveUpdates().r()).winningTrainerName[0]
                ))
                .rom(),
                (*show.contestLiveUpdates()).winningTrainerLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.contestLiveUpdates()).winningSpecies],
                ),
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVContestLiveUpdatesTextGroup[state].rom());
}
fn DoTVShowPokemonBattleUpdate() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => match (*show.battleUpdate()).battleType {
            0 | 1 => {
                sTVShowState.set(1);
            }
            2 => {
                sTVShowState.set(5);
            }
            _ => {}
        },
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])).rom(),
                (*show.battleUpdate()).language as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).linkOpponentName[0]))
                    .rom(),
                (*show.battleUpdate()).linkOpponentLanguage as i32,
            );
            if (*show.battleUpdate()).battleType == 0 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Single),
                );
            } else {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Double),
                );
            }
            sTVShowState.set(2);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])).rom(),
                (*show.battleUpdate()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleUpdate()).speciesPlayer],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleUpdate()).r#move],
                ),
            );
            sTVShowState.set(3);
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).linkOpponentName[0]))
                    .rom(),
                (*show.battleUpdate()).linkOpponentLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleUpdate()).speciesOpponent],
                ),
            );
            sTVShowState.set(4);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])).rom(),
                (*show.battleUpdate()).language as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).linkOpponentName[0]))
                    .rom(),
                (*show.battleUpdate()).linkOpponentLanguage as i32,
            );
            TVShowDone();
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])).rom(),
                (*show.battleUpdate()).language as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).linkOpponentName[0]))
                    .rom(),
                (*show.battleUpdate()).linkOpponentLanguage as i32,
            );
            sTVShowState.set(6);
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])).rom(),
                (*show.battleUpdate()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleUpdate()).speciesPlayer],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleUpdate()).r#move],
                ),
            );
            sTVShowState.set(7);
        }
        7 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).playerName[0])).rom(),
                (*show.battleUpdate()).language as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleUpdate().r()).linkOpponentName[0]))
                    .rom(),
                (*show.battleUpdate()).linkOpponentLanguage as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleUpdate()).speciesOpponent],
                ),
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVPokemonBattleUpdateTextGroup[state].rom());
}
fn DoTVShow3CheersForPokeblocks() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).playerName[0])).rom(),
                (*show.threeCheers()).language as i32,
            );
            if (*show.threeCheers()).sheen > 20 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(3);
            }
        }
        1 => {
            match (*show.threeCheers()).flavor() {
                0 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Spicy2),
                    );
                }
                1 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Dry2),
                    );
                }
                2 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Sweet2),
                    );
                }
                3 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Bitter2),
                    );
                }
                4 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Sour2),
                    );
                }
                _ => {}
            }
            if (*show.threeCheers()).sheen > 24 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Excellent),
                );
            } else if (*show.threeCheers()).sheen > 22 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_VeryGood),
                );
            } else {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Good),
                );
            }
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).playerName[0])).rom(),
                (*show.threeCheers()).language as i32,
            );
            sTVShowState.set(2);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).worstBlenderName[0]))
                    .rom(),
                (*show.threeCheers()).worstBlenderLanguage as i32,
            );
            sTVShowState.set(5);
        }
        3 => {
            match (*show.threeCheers()).flavor() {
                0 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Spicy2),
                    );
                }
                1 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Dry2),
                    );
                }
                2 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Sweet2),
                    );
                }
                3 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Bitter2),
                    );
                }
                4 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Sour2),
                    );
                }
                _ => {}
            }
            if (*show.threeCheers()).sheen > 16 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_SoSo),
                );
            } else if (*show.threeCheers()).sheen > 13 {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_Bad),
                );
            } else {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_TheWorst),
                );
            }
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).playerName[0])).rom(),
                (*show.threeCheers()).language as i32,
            );
            sTVShowState.set(4);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).worstBlenderName[0]))
                    .rom(),
                (*show.threeCheers()).worstBlenderLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.threeCheers().r()).playerName[0])).rom(),
                (*show.threeCheers()).language as i32,
            );
            sTVShowState.set(5);
        }
        5 => {
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTV3CheersForPokeblocksTextGroup[state].rom());
}
#[unsafe(no_mangle)]
pub fn DoTVShowInSearchOfTrainers() {
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mapnum) as u16,
                0,
            );
            if crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.battleNum) > 1 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(2);
            }
        }
        1 => {
            sTVShowState.set(2);
        }
        2 => {
            if crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .battleTookMoreThanOneTurn()
            ) == 0
            {
                sTVShowState.set(4);
            } else if crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .playerThrewABall()
            ) != 0
            {
                sTVShowState.set(5);
            } else if crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .playerUsedHealingItem()
            ) != 0
            {
                sTVShowState.set(6);
            } else if crate::gl!(
                (crate::save_blocks::save1())
                    .gabbyAndTyData
                    .playerLostAMon()
            ) != 0
            {
                sTVShowState.set(7);
            } else {
                sTVShowState.set(3);
            }
        }
        3 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mon1)],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.lastMove)],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mon2)],
                ),
            );
            sTVShowState.set(8);
        }
        4..=7 => {
            sTVShowState.set(8);
        }
        8 => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.quote[0]),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mon1)],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((crate::save_blocks::save1()).gabbyAndTyData.mon2)],
                ),
            );
            gSpecialVar_Result.set(TRUE as u16);
            sTVShowState.set(0);
            TakeGabbyAndTyOffTheAir();
        }
        _ => {}
    }
    ShowFieldMessage(sTVInSearchOfTrainersTextGroup[state].rom());
}
fn DoTVShowPokemonAngler() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    if (*show.pokemonAngler()).nBites < (*show.pokemonAngler()).nFails {
        sTVShowState.set(0);
    } else {
        sTVShowState.set(1);
    }
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonAngler().r()).playerName[0]))
                    .rom(),
                (*show.pokemonAngler()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonAngler()).species],
                ),
            );
            ConvertIntToDecimalString(2, (*show.pokemonAngler()).nFails as i32);
            TVShowDone();
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.pokemonAngler().r()).playerName[0]))
                    .rom(),
                (*show.pokemonAngler()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.pokemonAngler()).species],
                ),
            );
            ConvertIntToDecimalString(2, (*show.pokemonAngler()).nBites as i32);
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVPokemonAnglerTextGroup[state].rom());
}
fn DoTVShowTheWorldOfMasters() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.worldOfMasters().r()).playerName[0]))
                    .rom(),
                (*show.worldOfMasters()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.worldOfMasters()).steps as i32);
            ConvertIntToDecimalString(2, (*show.worldOfMasters()).numPokeCaught as i32);
            sTVShowState.set(1);
        }
        1 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.worldOfMasters()).species],
                ),
            );
            sTVShowState.set(2);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.worldOfMasters().r()).playerName[0]))
                    .rom(),
                (*show.worldOfMasters()).language as i32,
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.worldOfMasters()).location as u16,
                0,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.worldOfMasters()).caughtPoke],
                ),
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVWorldOfMastersTextGroup[state].rom());
}
fn DoTVShowTodaysRivalTrainer() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => match (*show.rivalTrainer()).location {
            MAPSEC_SECRET_BASE => {
                sTVShowState.set(8);
            }
            87 => match (*show.rivalTrainer()).mapLayoutId {
                LAYOUT_SS_TIDAL_CORRIDOR | LAYOUT_SS_TIDAL_LOWER_DECK | LAYOUT_SS_TIDAL_ROOMS => {
                    sTVShowState.set(10);
                }
                _ => {
                    sTVShowState.set(9);
                }
            },
            _ => {
                sTVShowState.set(7);
            }
        },
        7 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.rivalTrainer().r()).playerName[0])).rom(),
                (*show.rivalTrainer()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.rivalTrainer()).dexCount as i32);
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.rivalTrainer()).location as u16,
                0,
            );
            if (*show.rivalTrainer()).badgeCount != 0 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(2);
            }
        }
        8 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.rivalTrainer().r()).playerName[0])).rom(),
                (*show.rivalTrainer()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.rivalTrainer()).dexCount as i32);
            if (*show.rivalTrainer()).badgeCount != 0 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(2);
            }
        }
        9 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.rivalTrainer().r()).playerName[0])).rom(),
                (*show.rivalTrainer()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.rivalTrainer()).dexCount as i32);
            if (*show.rivalTrainer()).badgeCount != 0 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(2);
            }
        }
        10 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.rivalTrainer().r()).playerName[0])).rom(),
                (*show.rivalTrainer()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.rivalTrainer()).dexCount as i32);
            if (*show.rivalTrainer()).badgeCount != 0 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(2);
            }
        }
        1 => {
            ConvertIntToDecimalString(0, (*show.rivalTrainer()).badgeCount as i32);
            if FlagGet(FLAG_LANDMARK_BATTLE_FRONTIER) != 0 {
                if (*show.rivalTrainer()).nSilverSymbols != 0
                    || (*show.rivalTrainer()).nGoldSymbols != 0
                {
                    sTVShowState.set(4);
                } else {
                    sTVShowState.set(3);
                }
            } else {
                sTVShowState.set(6);
            }
        }
        2 => {
            if FlagGet(FLAG_LANDMARK_BATTLE_FRONTIER) != 0 {
                if (*show.rivalTrainer()).nSilverSymbols != 0
                    || (*show.rivalTrainer()).nGoldSymbols != 0
                {
                    sTVShowState.set(4);
                } else {
                    sTVShowState.set(3);
                }
            } else {
                sTVShowState.set(6);
            }
        }
        3 => {
            if (*show.rivalTrainer()).battlePoints == 0 {
                sTVShowState.set(6);
            } else {
                sTVShowState.set(5);
            }
        }
        4 => {
            ConvertIntToDecimalString(0, (*show.rivalTrainer()).nGoldSymbols as i32);
            ConvertIntToDecimalString(1, (*show.rivalTrainer()).nSilverSymbols as i32);
            if (*show.rivalTrainer()).battlePoints == 0 {
                sTVShowState.set(6);
            } else {
                sTVShowState.set(5);
            }
        }
        5 => {
            ConvertIntToDecimalString(0, (*show.rivalTrainer()).battlePoints as i32);
            sTVShowState.set(6);
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.rivalTrainer().r()).playerName[0])).rom(),
                (*show.rivalTrainer()).language as i32,
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVTodaysRivalTrainerTextGroup[state].rom());
}
fn DoTVShowDewfordTrendWatcherNetwork() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        TRENDWATCHER_STATE_INTRO => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.trendWatcher()).words[0],
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.trendWatcher()).words[1],
            );
            if (*show.trendWatcher()).gender == MALE {
                sTVShowState.set(TRENDWATCHER_STATE_TAUGHT_MALE);
            } else {
                sTVShowState.set(TRENDWATCHER_STATE_TAUGHT_FEMALE);
            }
        }
        TRENDWATCHER_STATE_TAUGHT_MALE | TRENDWATCHER_STATE_TAUGHT_FEMALE => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.trendWatcher()).words[0],
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.trendWatcher()).words[1],
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.trendWatcher().r()).playerName[0])).rom(),
                (*show.trendWatcher()).language as i32,
            );
            sTVShowState.set(TRENDWATCHER_STATE_PHRASE_HOPELESS);
        }
        TRENDWATCHER_STATE_PHRASE_HOPELESS => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.trendWatcher()).words[0],
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.trendWatcher()).words[1],
            );
            if (*show.trendWatcher()).gender == MALE {
                sTVShowState.set(TRENDWATCHER_STATE_BIGGER_MALE);
            } else {
                sTVShowState.set(TRENDWATCHER_STATE_BIGGER_FEMALE);
            }
        }
        TRENDWATCHER_STATE_BIGGER_MALE | TRENDWATCHER_STATE_BIGGER_FEMALE => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.trendWatcher()).words[0],
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.trendWatcher()).words[1],
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.trendWatcher().r()).playerName[0])).rom(),
                (*show.trendWatcher()).language as i32,
            );
            sTVShowState.set(TRENDWATCHER_STATE_OUTRO);
        }
        TRENDWATCHER_STATE_OUTRO => {
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.trendWatcher()).words[0],
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.trendWatcher()).words[1],
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVDewfordTrendWatcherNetworkTextGroup[state].rom());
}
fn DoTVShowHoennTreasureInvestigators() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (GetItemName((*show.treasureInvestigators()).item)).rom(),
            );
            if (*show.treasureInvestigators()).location == MAPSEC_DYNAMIC as u8 {
                match (*show.treasureInvestigators()).mapLayoutId {
                    LAYOUT_SS_TIDAL_CORRIDOR
                    | LAYOUT_SS_TIDAL_LOWER_DECK
                    | LAYOUT_SS_TIDAL_ROOMS => {
                        sTVShowState.set(2);
                    }
                    _ => {
                        sTVShowState.set(1);
                    }
                }
            } else {
                sTVShowState.set(1);
            }
        }
        1 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (GetItemName((*show.treasureInvestigators()).item)).rom(),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.treasureInvestigators().r()).playerName[0]
                ))
                .rom(),
                (*show.treasureInvestigators()).language as i32,
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.treasureInvestigators()).location as u16,
                0,
            );
            TVShowDone();
        }
        2 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (GetItemName((*show.treasureInvestigators()).item)).rom(),
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.treasureInvestigators().r()).playerName[0]
                ))
                .rom(),
                (*show.treasureInvestigators()).language as i32,
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVHoennTreasureInvestisatorsTextGroup[state].rom());
}
fn DoTVShowFindThatGamer() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.findThatGamer().r()).playerName[0]))
                    .rom(),
                (*show.findThatGamer()).language as i32,
            );
            match (*show.findThatGamer()).whichGame {
                0 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Slots),
                    );
                }
                1 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Roulette),
                    );
                }
                _ => {}
            }
            if (*show.findThatGamer()).won == TRUE {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(2);
            }
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.findThatGamer().r()).playerName[0]))
                    .rom(),
                (*show.findThatGamer()).language as i32,
            );
            match (*show.findThatGamer()).whichGame {
                0 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Slots),
                    );
                }
                1 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Roulette),
                    );
                }
                _ => {}
            }
            ConvertIntToDecimalString(2, (*show.findThatGamer()).nCoins as i32);
            TVShowDone();
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.findThatGamer().r()).playerName[0]))
                    .rom(),
                (*show.findThatGamer()).language as i32,
            );
            match (*show.findThatGamer()).whichGame {
                0 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Slots),
                    );
                }
                1 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Roulette),
                    );
                }
                _ => {}
            }
            ConvertIntToDecimalString(2, (*show.findThatGamer()).nCoins as i32);
            sTVShowState.set(3);
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.findThatGamer().r()).playerName[0]))
                    .rom(),
                (*show.findThatGamer()).language as i32,
            );
            match (*show.findThatGamer()).whichGame {
                0 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Roulette),
                    );
                }
                1 => {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Rom::table(&crate::data::strings::gText_Slots),
                    );
                }
                _ => {}
            }
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVFindThatGamerTextGroup[state].rom());
}
fn DoTVShowBreakingNewsTV() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            if (*show.breakingNews()).outcome == 0 {
                sTVShowState.set(1);
            } else {
                sTVShowState.set(5);
            }
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).lastOpponentSpecies],
                ),
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.breakingNews()).location as u16,
                0,
            );
            sTVShowState.set(2);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).lastOpponentSpecies],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).poke1Species],
                ),
            );
            sTVShowState.set(3);
        }
        3 => {
            ConvertIntToDecimalString(0, (*show.breakingNews()).balls as i32);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (GetItemName((*show.breakingNews()).caughtMonBall)).rom(),
            );
            sTVShowState.set(4);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.breakingNews()).location as u16,
                0,
            );
            TVShowDone();
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).lastOpponentSpecies],
                ),
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.breakingNews()).location as u16,
                0,
            );
            sTVShowState.set(6);
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).lastOpponentSpecies],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).poke1Species],
                ),
            );
            match (*show.breakingNews()).outcome {
                1 => {
                    if (*show.breakingNews()).lastUsedMove == MOVE_NONE {
                        sTVShowState.set(12);
                    } else {
                        sTVShowState.set(7);
                    }
                }
                2 => {
                    sTVShowState.set(9);
                }
                3 => {
                    sTVShowState.set(10);
                }
                _ => {}
            }
        }
        7 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.breakingNews()).lastUsedMove],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).poke1Species],
                ),
            );
            sTVShowState.set(8);
        }
        12 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).lastOpponentSpecies],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).poke1Species],
                ),
            );
            sTVShowState.set(8);
        }
        8 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.breakingNews()).location as u16,
                0,
            );
            sTVShowState.set(11);
        }
        9 | 10 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.breakingNews()).lastOpponentSpecies],
                ),
            );
            GetMapName(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.breakingNews()).location as u16,
                0,
            );
            sTVShowState.set(11);
        }
        11 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.breakingNews().r()).playerName[0])).rom(),
                (*show.breakingNews()).language as i32,
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVBreakingNewsTextGroup[state].rom());
}
fn DoTVShowSecretBaseVisit() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseVisit().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseVisit()).language as i32,
            );
            if (*show.secretBaseVisit()).numDecorations == 0 {
                sTVShowState.set(2);
            } else {
                sTVShowState.set(1);
            }
        }
        1 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<Decoration, 0>, _>(
                        &crate::data::decoration::gDecorations,
                    ))[(*show.secretBaseVisit()).decorations[0]]
                        .name,
                )
                .rom(),
            );
            if (*show.secretBaseVisit()).numDecorations == 1 {
                sTVShowState.set(4);
            } else {
                sTVShowState.set(3);
            }
        }
        3 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<Decoration, 0>, _>(
                        &crate::data::decoration::gDecorations,
                    ))[(*show.secretBaseVisit()).decorations[1]]
                        .name,
                )
                .rom(),
            );
            match (*show.secretBaseVisit()).numDecorations {
                2 => {
                    sTVShowState.set(7);
                }
                3 => {
                    sTVShowState.set(6);
                }
                4 => {
                    sTVShowState.set(5);
                }
                _ => {}
            }
        }
        5 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<Decoration, 0>, _>(
                        &crate::data::decoration::gDecorations,
                    ))[(*show.secretBaseVisit()).decorations[2]]
                        .name,
                )
                .rom(),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<Decoration, 0>, _>(
                        &crate::data::decoration::gDecorations,
                    ))[(*show.secretBaseVisit()).decorations[3]]
                        .name,
                )
                .rom(),
            );
            sTVShowState.set(8);
        }
        6 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<Decoration, 0>, _>(
                        &crate::data::decoration::gDecorations,
                    ))[(*show.secretBaseVisit()).decorations[2]]
                        .name,
                )
                .rom(),
            );
            sTVShowState.set(8);
        }
        2 | 4 | 7 => {
            sTVShowState.set(8);
        }
        8 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseVisit().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseVisit()).language as i32,
            );
            if (*show.secretBaseVisit()).avgLevel < 25 {
                sTVShowState.set(12);
            } else if (*show.secretBaseVisit()).avgLevel < 50 {
                sTVShowState.set(11);
            } else if (*show.secretBaseVisit()).avgLevel < 70 {
                sTVShowState.set(10);
            } else {
                sTVShowState.set(9);
            }
        }
        9..=12 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseVisit().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseVisit()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.secretBaseVisit()).species],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.secretBaseVisit()).r#move],
                ),
            );
            sTVShowState.set(13);
        }
        13 => {
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVSecretBaseVisitTextGroup[state].rom());
}
fn DoTVShowPokemonLotteryWinnerFlashReport() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    TVShowConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::to(crate::gl!(&(show.lottoWinner().r()).playerName[0])).rom(),
        (*show.lottoWinner()).language as i32,
    );
    if (*show.lottoWinner()).whichPrize == 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Jackpot),
        );
    } else if (*show.lottoWinner()).whichPrize == 1 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Rom::table(&crate::data::strings::gText_First),
        );
    } else if (*show.lottoWinner()).whichPrize == 2 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Second),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Third),
        );
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        (GetItemName((*show.lottoWinner()).item)).rom(),
    );
    TVShowDone();
    ShowFieldMessage(sTVPokemonLotteryWinnerFlashReportTextGroup[state].rom());
}
fn DoTVShowThePokemonBattleSeminar() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleSeminar().r()).playerName[0]))
                    .rom(),
                (*show.battleSeminar()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleSeminar()).species],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleSeminar()).foeSpecies],
                ),
            );
            sTVShowState.set(1);
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.battleSeminar().r()).playerName[0]))
                    .rom(),
                (*show.battleSeminar()).language as i32,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleSeminar()).foeSpecies],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).r#move],
                ),
            );
            sTVShowState.set(2);
        }
        2 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.battleSeminar()).species],
                ),
            );
            match (*show.battleSeminar()).nOtherMoves {
                1 => {
                    sTVShowState.set(5);
                }
                2 => {
                    sTVShowState.set(4);
                }
                3 => {
                    sTVShowState.set(3);
                }
                _ => {
                    sTVShowState.set(6);
                }
            }
        }
        3 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).otherMoves[0]],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).otherMoves[1]],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).otherMoves[2]],
                ),
            );
            sTVShowState.set(6);
        }
        4 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).otherMoves[0]],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).otherMoves[1]],
                ),
            );
            sTVShowState.set(6);
        }
        5 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).otherMoves[0]],
                ),
            );
            sTVShowState.set(6);
        }
        6 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).betterMove],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[(*show.battleSeminar()).r#move],
                ),
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVThePokemonBattleSeminarTextGroup[state].rom());
}
fn DoTVShowTrainerFanClubSpecial() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])).rom(),
                (*show.fanClubSpecial()).idolNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0]))
                    .rom(),
                (*show.fanClubSpecial()).language as i32,
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.fanClubSpecial()).words[0],
            );
            if (*show.fanClubSpecial()).score >= 90 {
                sTVShowState.set(1);
            } else if (*show.fanClubSpecial()).score >= 70 {
                sTVShowState.set(2);
            } else if (*show.fanClubSpecial()).score >= 30 {
                sTVShowState.set(3);
            } else {
                sTVShowState.set(4);
            }
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])).rom(),
                (*show.fanClubSpecial()).idolNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0]))
                    .rom(),
                (*show.fanClubSpecial()).language as i32,
            );
            ConvertIntToDecimalString(2, (*show.fanClubSpecial()).score as i32);
            sTVShowState.set(5);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])).rom(),
                (*show.fanClubSpecial()).idolNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0]))
                    .rom(),
                (*show.fanClubSpecial()).language as i32,
            );
            ConvertIntToDecimalString(2, (*show.fanClubSpecial()).score as i32);
            sTVShowState.set(5);
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])).rom(),
                (*show.fanClubSpecial()).idolNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0]))
                    .rom(),
                (*show.fanClubSpecial()).language as i32,
            );
            ConvertIntToDecimalString(2, (*show.fanClubSpecial()).score as i32);
            sTVShowState.set(5);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])).rom(),
                (*show.fanClubSpecial()).idolNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0]))
                    .rom(),
                (*show.fanClubSpecial()).language as i32,
            );
            ConvertIntToDecimalString(2, (*show.fanClubSpecial()).score as i32);
            sTVShowState.set(5);
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).idolName[0])).rom(),
                (*show.fanClubSpecial()).idolNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.fanClubSpecial().r()).playerName[0]))
                    .rom(),
                (*show.fanClubSpecial()).language as i32,
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.fanClubSpecial()).words[0],
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVTrainerFanClubSpecialTextGroup[state].rom());
}
fn DoTVShowTrainerFanClub() {
    let mut playerId: u32 = 0;
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.trainerFanClub().r()).playerName[0]))
                    .rom(),
                (*show.trainerFanClub()).language as i32,
            );
            playerId =
                (((*show.common()).trainerIdHi as u32) << 8) + (*show.common()).trainerIdLo as u32;
            match playerId % 10 {
                0 => {
                    sTVShowState.set(1);
                }
                1 => {
                    sTVShowState.set(2);
                }
                2 => {
                    sTVShowState.set(3);
                }
                3 => {
                    sTVShowState.set(4);
                }
                4 => {
                    sTVShowState.set(5);
                }
                5 => {
                    sTVShowState.set(6);
                }
                6 => {
                    sTVShowState.set(7);
                }
                7 => {
                    sTVShowState.set(8);
                }
                8 => {
                    sTVShowState.set(9);
                }
                9 => {
                    sTVShowState.set(10);
                }
                _ => {}
            }
        }
        1 => {
            sTVShowState.set(11);
        }
        2 => {
            sTVShowState.set(11);
        }
        3 => {
            sTVShowState.set(11);
        }
        4 => {
            sTVShowState.set(11);
        }
        5 => {
            sTVShowState.set(11);
        }
        6 => {
            sTVShowState.set(11);
        }
        7 => {
            sTVShowState.set(11);
        }
        8 => {
            sTVShowState.set(11);
        }
        9 => {
            sTVShowState.set(11);
        }
        10 => {
            sTVShowState.set(11);
        }
        11 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.trainerFanClub().r()).playerName[0]))
                    .rom(),
                (*show.trainerFanClub()).language as i32,
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (*show.trainerFanClub()).words[0],
            );
            CopyEasyChatWord(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                (*show.trainerFanClub()).words[1],
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVTrainerFanClubTextGroup[state].rom());
}
fn DoTVShowSpotTheCuties() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        SPOTCUTIES_STATE_INTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.cuties().r()).playerName[0])).rom(),
                (*show.cuties()).language as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.cuties().r()).nickname[0])).rom(),
                (*show.cuties()).pokemonNameLanguage as i32,
            );
            if (*show.cuties()).nRibbons < 10 {
                sTVShowState.set(SPOTCUTIES_STATE_RIBBONS_LOW);
            } else if (*show.cuties()).nRibbons < 20 {
                sTVShowState.set(SPOTCUTIES_STATE_RIBBONS_MID);
            } else {
                sTVShowState.set(SPOTCUTIES_STATE_RIBBONS_HIGH);
            }
        }
        SPOTCUTIES_STATE_RIBBONS_LOW
        | SPOTCUTIES_STATE_RIBBONS_MID
        | SPOTCUTIES_STATE_RIBBONS_HIGH => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.cuties().r()).playerName[0])).rom(),
                (*show.cuties()).language as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.cuties().r()).nickname[0])).rom(),
                (*show.cuties()).pokemonNameLanguage as i32,
            );
            ConvertIntToDecimalString(2, (*show.cuties()).nRibbons as i32);
            sTVShowState.set(SPOTCUTIES_STATE_RIBBON_INTRO);
        }
        SPOTCUTIES_STATE_RIBBON_INTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.cuties().r()).nickname[0])).rom(),
                (*show.cuties()).pokemonNameLanguage as i32,
            );
            match (*show.cuties()).selectedRibbon {
                CHAMPION_RIBBON => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_CHAMPION);
                }
                COOL_RIBBON_NORMAL | COOL_RIBBON_SUPER | COOL_RIBBON_HYPER | COOL_RIBBON_MASTER => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_COOL);
                }
                BEAUTY_RIBBON_NORMAL | BEAUTY_RIBBON_SUPER | BEAUTY_RIBBON_HYPER
                | BEAUTY_RIBBON_MASTER => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_BEAUTY);
                }
                CUTE_RIBBON_NORMAL | CUTE_RIBBON_SUPER | CUTE_RIBBON_HYPER | CUTE_RIBBON_MASTER => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_CUTE);
                }
                SMART_RIBBON_NORMAL | SMART_RIBBON_SUPER | SMART_RIBBON_HYPER
                | SMART_RIBBON_MASTER => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_SMART);
                }
                TOUGH_RIBBON_NORMAL | TOUGH_RIBBON_SUPER | TOUGH_RIBBON_HYPER
                | TOUGH_RIBBON_MASTER => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_TOUGH);
                }
                WINNING_RIBBON => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_WINNING);
                }
                VICTORY_RIBBON => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_VICTORY);
                }
                ARTIST_RIBBON => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_ARTIST);
                }
                EFFORT_RIBBON => {
                    sTVShowState.set(SPOTCUTIES_STATE_RIBBON_EFFORT);
                }
                _ => {}
            }
        }
        SPOTCUTIES_STATE_RIBBON_CHAMPION
        | SPOTCUTIES_STATE_RIBBON_COOL
        | SPOTCUTIES_STATE_RIBBON_BEAUTY
        | SPOTCUTIES_STATE_RIBBON_CUTE
        | SPOTCUTIES_STATE_RIBBON_SMART
        | SPOTCUTIES_STATE_RIBBON_TOUGH
        | SPOTCUTIES_STATE_RIBBON_WINNING
        | SPOTCUTIES_STATE_RIBBON_VICTORY
        | SPOTCUTIES_STATE_RIBBON_ARTIST
        | SPOTCUTIES_STATE_RIBBON_EFFORT => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.cuties().r()).nickname[0])).rom(),
                (*show.cuties()).pokemonNameLanguage as i32,
            );
            sTVShowState.set(SPOTCUTIES_STATE_OUTRO);
        }
        SPOTCUTIES_STATE_OUTRO => {
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVCutiesTextGroup[state].rom());
}
fn DoTVShowPokemonNewsBattleFrontier() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => match (*show.frontier()).facilityAndMode {
            1 => {
                sTVShowState.set(1);
            }
            2 => {
                sTVShowState.set(2);
            }
            3 => {
                sTVShowState.set(3);
            }
            4 => {
                sTVShowState.set(4);
            }
            5 => {
                sTVShowState.set(5);
            }
            6 => {
                sTVShowState.set(6);
            }
            7 => {
                sTVShowState.set(7);
            }
            8 => {
                sTVShowState.set(8);
            }
            9 => {
                sTVShowState.set(9);
            }
            10 => {
                sTVShowState.set(10);
            }
            11 => {
                sTVShowState.set(11);
            }
            12 => {
                sTVShowState.set(12);
            }
            13 => {
                sTVShowState.set(13);
            }
            _ => {}
        },
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(16);
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(15);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(15);
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        7 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        8 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        9 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        10 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        11 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        12 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        13 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.frontier()).winStreak as i32);
            sTVShowState.set(14);
        }
        14 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species1],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species2],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species3],
                ),
            );
            sTVShowState.set(18);
        }
        15 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species1],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species2],
                ),
            );
            sTVShowState.set(18);
        }
        16 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species1],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species2],
                ),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species3],
                ),
            );
            sTVShowState.set(17);
        }
        17 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*show.frontier()).species4],
                ),
            );
            sTVShowState.set(18);
        }
        18 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.frontier().r()).playerName[0])).rom(),
                (*show.frontier()).language as i32,
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVPokemonNewsBattleFrontierTextGroup[state].rom());
}
fn DoTVShowWhatsNo1InHoennToday() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            match (*show.numberOne()).actionIdx {
                0 => {
                    sTVShowState.set(1);
                }
                1 => {
                    sTVShowState.set(2);
                }
                2 => {
                    sTVShowState.set(3);
                }
                3 => {
                    sTVShowState.set(4);
                }
                4 => {
                    sTVShowState.set(5);
                }
                5 => {
                    sTVShowState.set(6);
                }
                6 => {
                    sTVShowState.set(7);
                }
                _ => {}
            }
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        3 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        7 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.numberOne()).count as i32);
            sTVShowState.set(8);
        }
        8 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.numberOne().r()).playerName[0])).rom(),
                (*show.numberOne()).language as i32,
            );
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVWhatsNo1InHoennTodayTextGroup[state].rom());
}
pub fn SecretBaseSecrets_GetNumActionsTaken(show: crate::global::Link<TVShow>) -> u8 {
    let mut flagsSet: u8 = 0;
    for i in 0..NUM_SECRET_BASE_FLAGS {
        if shr_u32((*show.secretBaseSecrets()).flags, i as u32) & 1 != 0 {
            flagsSet += 1;
        }
    }
    flagsSet
}
fn SecretBaseSecrets_GetStateByFlagNumber(show: crate::global::Link<TVShow>, flagId: u8) -> u8 {
    let mut flagsSet: u8 = 0;
    for i in 0..NUM_SECRET_BASE_FLAGS {
        if shr_u32((*show.secretBaseSecrets()).flags, i as u32) & 1 != 0 {
            if flagsSet == flagId {
                return sTVSecretBaseSecretsActions[i];
            }
            flagsSet += 1;
        }
    }
    0
}
fn DoTVShowSecretBaseSecrets() {
    let mut numActions: u8 = 0;
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        SBSECRETS_STATE_INTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.secretBaseSecrets().r()).baseOwnersName[0]
                ))
                .rom(),
                (*show.secretBaseSecrets()).baseOwnersNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseSecrets()).language as i32,
            );
            numActions = SecretBaseSecrets_GetNumActionsTaken(show);
            if numActions == 0 {
                sTVShowState.set(SBSECRETS_STATE_NOTHING_USED1);
            } else {
                (*show.secretBaseSecrets()).savedState = SBSECRETS_STATE_DO_NEXT1;
                crate::gl!(
                    sTVSecretBaseSecretsRandomValues[0] =
                        rem_i32(Random() as i32, numActions as i32) as u8
                );
                sTVShowState.set(SecretBaseSecrets_GetStateByFlagNumber(
                    show,
                    crate::gl!(sTVSecretBaseSecretsRandomValues[0]),
                ));
            }
        }
        SBSECRETS_STATE_DO_NEXT1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseSecrets()).language as i32,
            );
            numActions = SecretBaseSecrets_GetNumActionsTaken(show);
            match numActions {
                1 => {
                    sTVShowState.set(SBSECRETS_STATE_NOTHING_USED2);
                }
                2 => {
                    (*show.secretBaseSecrets()).savedState = SBSECRETS_STATE_DO_NEXT2;
                    if crate::gl!(sTVSecretBaseSecretsRandomValues[0]) == 0 {
                        sTVShowState.set(SecretBaseSecrets_GetStateByFlagNumber(show, 1));
                    } else {
                        sTVShowState.set(SecretBaseSecrets_GetStateByFlagNumber(show, 0));
                    }
                }
                _ => {
                    for i in 0..0xFFFF {
                        crate::gl!(
                            sTVSecretBaseSecretsRandomValues[1] =
                                rem_i32(Random() as i32, numActions as i32) as u8
                        );
                        if crate::gl!(sTVSecretBaseSecretsRandomValues[1])
                            != crate::gl!(sTVSecretBaseSecretsRandomValues[0])
                        {
                            break;
                        }
                    }
                    (*show.secretBaseSecrets()).savedState = SBSECRETS_STATE_DO_NEXT2;
                    sTVShowState.set(SecretBaseSecrets_GetStateByFlagNumber(
                        show,
                        crate::gl!(sTVSecretBaseSecretsRandomValues[1]),
                    ));
                }
            }
        }
        SBSECRETS_STATE_DO_NEXT2 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseSecrets()).language as i32,
            );
            numActions = SecretBaseSecrets_GetNumActionsTaken(show);
            if numActions == 2 {
                sTVShowState.set(SBSECRETS_STATE_NOTHING_USED2);
            } else {
                for i in 0..0xFFFF {
                    crate::gl!(
                        sTVSecretBaseSecretsRandomValues[2] =
                            rem_i32(Random() as i32, numActions as i32) as u8
                    );
                    if crate::gl!(sTVSecretBaseSecretsRandomValues[2])
                        != crate::gl!(sTVSecretBaseSecretsRandomValues[0])
                        && crate::gl!(sTVSecretBaseSecretsRandomValues[2])
                            != crate::gl!(sTVSecretBaseSecretsRandomValues[1])
                    {
                        break;
                    }
                }
                (*show.secretBaseSecrets()).savedState = SBSECRETS_STATE_TOOK_X_STEPS;
                sTVShowState.set(SecretBaseSecrets_GetStateByFlagNumber(
                    show,
                    crate::gl!(sTVSecretBaseSecretsRandomValues[2]),
                ));
            }
        }
        SBSECRETS_STATE_TOOK_X_STEPS => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.secretBaseSecrets().r()).baseOwnersName[0]
                ))
                .rom(),
                (*show.secretBaseSecrets()).baseOwnersNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseSecrets()).language as i32,
            );
            ConvertIntToDecimalString(2, (*show.secretBaseSecrets()).stepsInBase as i32);
            if (*show.secretBaseSecrets()).stepsInBase <= 30 {
                sTVShowState.set(SBSECRETS_STATE_BASE_INTEREST_LOW);
            } else if (*show.secretBaseSecrets()).stepsInBase <= 100 {
                sTVShowState.set(SBSECRETS_STATE_BASE_INTEREST_MED);
            } else {
                sTVShowState.set(SBSECRETS_STATE_BASE_INTEREST_HIGH);
            }
        }
        4..=6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.secretBaseSecrets().r()).baseOwnersName[0]
                ))
                .rom(),
                (*show.secretBaseSecrets()).baseOwnersNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseSecrets()).language as i32,
            );
            sTVShowState.set(SBSECRETS_STATE_OUTRO);
        }
        SBSECRETS_STATE_OUTRO => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(
                    &(show.secretBaseSecrets().r()).baseOwnersName[0]
                ))
                .rom(),
                (*show.secretBaseSecrets()).baseOwnersNameLanguage as i32,
            );
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.secretBaseSecrets().r()).playerName[0]))
                    .rom(),
                (*show.secretBaseSecrets()).language as i32,
            );
            TVShowDone();
        }
        SBSECRETS_STATE_NOTHING_USED1 => {
            sTVShowState.set(SBSECRETS_STATE_TOOK_X_STEPS);
        }
        SBSECRETS_STATE_NOTHING_USED2 => {
            sTVShowState.set(SBSECRETS_STATE_TOOK_X_STEPS);
        }
        10..=18 => {
            sTVShowState.set((*show.secretBaseSecrets()).savedState);
        }
        SBSECRETS_STATE_USED_BAG => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                (GetItemName((*show.secretBaseSecrets()).item)).rom(),
            );
            sTVShowState.set((*show.secretBaseSecrets()).savedState);
        }
        SBSECRETS_STATE_USED_CUSHION => {
            if (*show.common()).trainerIdLo as i32 & 1 != 0 {
                sTVShowState.set(SBSECRETS_STATE_HUGGED_CUSHION);
            } else {
                sTVShowState.set(SBSECRETS_STATE_HIT_CUSHION);
            }
        }
        21..=43 => {
            sTVShowState.set((*show.secretBaseSecrets()).savedState);
        }
        _ => {}
    }
    ShowFieldMessage(sTVSecretBaseSecretsTextGroup[state].rom());
}
fn DoTVShowSafariFanClub() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    match state {
        0 => {
            if (*show.safariFanClub()).monsCaught == 0 {
                sTVShowState.set(6);
            } else if (*show.safariFanClub()).monsCaught < 4 {
                sTVShowState.set(5);
            } else {
                sTVShowState.set(1);
            }
        }
        1 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.safariFanClub().r()).playerName[0]))
                    .rom(),
                (*show.safariFanClub()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.safariFanClub()).monsCaught as i32);
            if (*show.safariFanClub()).pokeblocksUsed == 0 {
                sTVShowState.set(3);
            } else {
                sTVShowState.set(2);
            }
        }
        2 => {
            ConvertIntToDecimalString(1, (*show.safariFanClub()).pokeblocksUsed as i32);
            sTVShowState.set(4);
        }
        3 => {
            sTVShowState.set(4);
        }
        4 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.safariFanClub().r()).playerName[0]))
                    .rom(),
                (*show.safariFanClub()).language as i32,
            );
            sTVShowState.set(10);
        }
        5 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.safariFanClub().r()).playerName[0]))
                    .rom(),
                (*show.safariFanClub()).language as i32,
            );
            ConvertIntToDecimalString(1, (*show.safariFanClub()).monsCaught as i32);
            if (*show.safariFanClub()).pokeblocksUsed == 0 {
                sTVShowState.set(8);
            } else {
                sTVShowState.set(7);
            }
        }
        6 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.safariFanClub().r()).playerName[0]))
                    .rom(),
                (*show.safariFanClub()).language as i32,
            );
            if (*show.safariFanClub()).pokeblocksUsed == 0 {
                sTVShowState.set(8);
            } else {
                sTVShowState.set(7);
            }
        }
        7 => {
            ConvertIntToDecimalString(1, (*show.safariFanClub()).pokeblocksUsed as i32);
            sTVShowState.set(9);
        }
        8 => {
            sTVShowState.set(9);
        }
        9 => {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&(show.safariFanClub().r()).playerName[0]))
                    .rom(),
                (*show.safariFanClub()).language as i32,
            );
            sTVShowState.set(10);
        }
        10 => {
            TVShowDone();
        }
        _ => {}
    }
    ShowFieldMessage(sTVSafariFanClubTextGroup[state].rom());
}
fn DoTVShowLilycoveContestLady() {
    let show: crate::global::Loan<'_, TVShow> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
    ));
    gSpecialVar_Result.set(FALSE as u16);
    let state: u8 = sTVShowState.get();
    'l1: {
        let sw1: u8 = state;
        let mut fall = false;
        if sw1 == CONTESTLADYLIVE_STATE_INTRO {
            BufferContestName(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*show.contestLady()).contestCategory,
            );
            if (*show.contestLady()).pokeblockState == CONTEST_LADY_GOOD {
                sTVShowState.set(CONTESTLADYLIVE_STATE_WON);
            } else if (*show.contestLady()).pokeblockState == CONTEST_LADY_NORMAL {
                sTVShowState.set(CONTESTLADYLIVE_STATE_LOST);
            } else {
                sTVShowState.set(CONTESTLADYLIVE_STATE_LOST_BADLY);
            }
            break 'l1;
        }
        if sw1 == CONTESTLADYLIVE_STATE_WON || sw1 == CONTESTLADYLIVE_STATE_LOST {
            fall = true;
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(&(show.contestLady().r()).playerName[0])).rom(),
                (*show.contestLady()).language as i32,
            );
        }
        if fall || sw1 == CONTESTLADYLIVE_STATE_LOST_BADLY {
            TVShowConvertInternationalString(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Loan::to(crate::gl!(&(show.contestLady().r()).nickname[0])).rom(),
                (*show.contestLady()).pokemonNameLanguage as i32,
            );
            TVShowDone();
            break 'l1;
        }
    }
    ShowFieldMessage(sTVLilycoveContestLadyTextGroup[state].rom());
}
fn TVShowDone() {
    gSpecialVar_Result.set(TRUE as u16);
    sTVShowState.set(0);
    crate::gl!(
        (crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8004.get()]
            .common
            .active = FALSE
    );
}
#[unsafe(no_mangle)]
pub fn ResetTVShowState() {
    sTVShowState.set(0);
}
