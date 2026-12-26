//! Setting up a fresh save file when the player picks NEW GAME, plus the
//! trainer id helpers shared with the rest of the game.

use crate::Random;
use crate::agb_main::GetGeneratedTrainerIdLower;
use crate::apprentice::ResetAllApprenticeData;
use crate::battle_records::ClearPlayerLinkBattleRecords;
use crate::berry::ClearBerryTrees;
use crate::berry_powder::SetBerryPowder;
use crate::coins::SetCoins;
use crate::contest::ClearContestWinnerPicsInContestHall;
use crate::contest::ResetContestLinkResults;
use crate::contest::ResetLinkContestBoolean;
use crate::decoration_inventory::ClearDecorationInventories;
use crate::dewford_trend::InitDewfordTrend;
use crate::easy_chat::InitEasyChatPhrases;
use crate::event_data::InitEventData;
use crate::field_specials::ResetFanClub;
use crate::frontier_util::ClearRankingHallRecords;
use crate::item::ClearBag;
use crate::item_menu::ResetBagScrollPositions;
use crate::lilycove_lady::InitLilycoveLady;
use crate::link_rfu_3::WipeTrainerNameRecords;
use crate::load_save::{ClearSav1, ClearSav2};
use crate::lottery_corner::ResetLotteryCorner;
use crate::mail_data::ClearAllMail;
use crate::match_call::InitMatchCallCounters;
use crate::mauville_old_man::SetMauvilleOldMan;
use crate::money::SetMoney;
use crate::mystery_gift::ClearMysteryGift;
use crate::overworld::ResetGameStats;
use crate::overworld::SetWarpDestination;
use crate::overworld::WarpIntoMap;
use crate::play_time::PlayTimeCounter_Reset;
use crate::player_pc::NewGameInitPCItems;
use crate::pokeblock::ClearPokeblocks;
use crate::pokeblock::ResetPokeblockScrollPositions;
use crate::pokedex::ResetPokedex;
use crate::pokedex::ResetPokedexScrollPositions;
use crate::pokemon::ZeroEnemyPartyMons;
use crate::pokemon::ZeroPlayerPartyMons;
use crate::pokemon::gPlayerPartyCount;
use crate::pokemon_jump::ResetPokemonJumpRecords;
use crate::pokemon_size_record::{InitLotadSizeRecord, InitSeedotSizeRecord};
use crate::pokemon_storage_system::ResetPokemonStorageSystem;
use crate::roamer::{ClearRoamerData, ClearRoamerLocationData};
use crate::rtc::RtcReset;
use crate::secret_base::ClearSecretBases;
use crate::trainer_hill::ResetTrainerHillResults;
use crate::tv::ClearTVShowData;
use crate::tv::ResetGabbyAndTy;
use crate::union_room_chat::InitUnionRoomChatRegisteredTexts;

const TRAINER_ID_LENGTH: usize = 4;

const SAVE_STATUS_EMPTY: u8 = 0;
const SAVE_STATUS_CORRUPT: u8 = 2;

const OPTIONS_TEXT_SPEED_MID: u16 = 1;
const ITEM_NONE: u16 = 0;
const EOS: u8 = 0xff;
const WARP_ID_NONE: i8 = -1;
const MAP_INSIDE_OF_TRUCK_GROUP: i8 = 0x19;
const MAP_INSIDE_OF_TRUCK_NUM: i8 = 0x28;

const MUSEUM_CONTEST_WINNERS_START: usize = 8;
const NUM_CONTEST_WINNERS: usize = 13;
const CONTEST_WINNER_SIZE: usize = 0x20;
const CONTEST_WINNER_MON_NAME: usize = 0x0b;
const CONTEST_WINNER_TRAINER_NAME: usize = 0x16;

// SaveBlock2
const SB2_PLAYER_TRAINER_ID: usize = 0x0a;
const SB2_OPTIONS: usize = 0x14;
const SB2_POKEDEX_OWNED: usize = 0x28;
const SB2_POKEDEX_SEEN: usize = 0x5c;
const POKEDEX_FLAGS_SIZE: usize = 0x34;
const SB2_SPECIAL_SAVE_WARP_FLAGS: usize = 0x09;
const SB2_GCN_LINK_FLAGS: usize = 0xa8;
const SB2_ENCRYPTION_KEY: usize = 0xac;
const SB2_BERRY_CRUSH: usize = 0x1ec;
const SB2_BERRY_POWDER: usize = 0x1f4;
const SB2_BERRY_PICK: usize = 0x20c;
const BERRY_RECORD_SIZE: usize = 0x10;
const SB2_FRONTIER: usize = 0x64c;
const FRONTIER_SIZE: usize = 0x8e0;
const SB2_FRONTIER_OPPONENT_NAMES: usize = 0xee1;
const OPPONENT_NAME_SIZE: usize = 8;

// SaveBlock1
const SB1_MONEY: usize = 0x490;
const SB1_REGISTERED_ITEM: usize = 0x496;
const SB1_CONTEST_WINNERS: usize = 0x2e90;

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gDifferentSaveFile: crate::global::Global<u8> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gEnableContestDebugging: crate::global::Global<u8> = crate::global::Global::new(0);

/// `RunScriptImmediately` with this module's view of its types.
#[inline]
fn RunScriptImmediately(a0: crate::global::Rom<u8>) {
    {
        crate::script::RunScriptImmediately(a0 as _);
    }
}

#[inline]
fn sb1() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::save_blocks::save1()).cast::<u8>()
}

#[inline]
fn sb2() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::save_blocks::save2()).cast::<u8>()
}

#[unsafe(no_mangle)]
pub fn SetTrainerId(trainer_id: u32, dst: crate::global::Loan<'_, u8>) {
    let bytes = trainer_id.to_le_bytes();
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.ptr(), TRAINER_ID_LENGTH)
        }
    };
}

#[unsafe(no_mangle)]
pub fn GetTrainerId(trainer_id: crate::global::View<'_, u8>) -> u32 {
    let mut bytes = [0u8; TRAINER_ID_LENGTH];
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(
                trainer_id.as_ptr(),
                bytes.as_mut_ptr(),
                TRAINER_ID_LENGTH,
            )
        }
    };
    u32::from_le_bytes(bytes)
}

#[unsafe(no_mangle)]
pub fn CopyTrainerId(dst: crate::global::Loan<'_, u8>, src: crate::global::View<'_, u8>) {
    for i in 0..TRAINER_ID_LENGTH {
        {
            *dst.at(i) = src.at(i).get()
        };
    }
}

fn init_player_trainer_id() {
    let high = u32::from(Random()) << 16;
    let trainer_id = high | u32::from(GetGeneratedTrainerIdLower());
    {
        SetTrainerId(trainer_id, sb2().add(SB2_PLAYER_TRAINER_ID))
    };
}

/// Text speed mid, frame 0, mono, shift, animations on, map zoomed out.
/// The button mode (L=A) is left alone, as in the original.
fn set_default_options() {
    let options = { sb2().add(SB2_OPTIONS).cast::<u16>() };
    let value = { options.read() };
    {
        options.write((value & !0x0fff) | OPTIONS_TEXT_SPEED_MID)
    };
}

fn clear_pokedex_flags() {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw mut (*crate::pokedex::gUnusedPokedexU8.as_ptr().cast::<u8>())).write(0)
        }
    };
    {
        sb2()
            .add(SB2_POKEDEX_OWNED)
            .write_bytes(0, POKEDEX_FLAGS_SIZE)
    };
    {
        sb2()
            .add(SB2_POKEDEX_SEEN)
            .write_bytes(0, POKEDEX_FLAGS_SIZE)
    };
}

#[unsafe(no_mangle)]
pub fn ClearAllContestWinnerPics() {
    {
        ClearContestWinnerPicsInContestHall()
    };

    // Museum paintings: an empty winner with blank names.
    for i in MUSEUM_CONTEST_WINNERS_START..NUM_CONTEST_WINNERS {
        let winner = { sb1().add(SB1_CONTEST_WINNERS + i * CONTEST_WINNER_SIZE) };
        {
            winner.write_bytes(0, CONTEST_WINNER_SIZE)
        };
        {
            winner.add(CONTEST_WINNER_MON_NAME).write(EOS)
        };
        {
            winner.add(CONTEST_WINNER_TRAINER_NAME).write(EOS)
        };
    }
}

fn clear_frontier_record() {
    {
        sb2().add(SB2_FRONTIER).write_bytes(0, FRONTIER_SIZE)
    };
    {
        sb2().add(SB2_FRONTIER_OPPONENT_NAMES).write(EOS)
    };
    {
        sb2()
            .add(SB2_FRONTIER_OPPONENT_NAMES + OPPONENT_NAME_SIZE)
            .write(EOS)
    };
}

fn warp_to_truck() {
    SetWarpDestination(
        MAP_INSIDE_OF_TRUCK_GROUP,
        MAP_INSIDE_OF_TRUCK_NUM,
        WARP_ID_NONE,
        -1,
        -1,
    );
    {
        WarpIntoMap()
    };
}

#[unsafe(no_mangle)]
pub fn Sav2_ClearSetDefault() {
    {
        ClearSav2()
    };
    {
        set_default_options()
    };
}

#[unsafe(no_mangle)]
pub fn ResetMenuAndMonGlobals() {
    {
        crate::global::Loan::to(&gDifferentSaveFile).write(0)
    };
    {
        ResetPokedexScrollPositions()
    };
    {
        ZeroPlayerPartyMons()
    };
    {
        ZeroEnemyPartyMons()
    };
    {
        ResetBagScrollPositions()
    };
    {
        ResetPokeblockScrollPositions()
    };
}

#[unsafe(no_mangle)]
pub fn NewGameInitData() {
    let status = {
        crate::global::Loan::to(&crate::save::gSaveFileStatus)
            .cast::<u8>()
            .read()
    };
    if status == SAVE_STATUS_EMPTY || status == SAVE_STATUS_CORRUPT {
        {
            RtcReset()
        };
    }

    {
        crate::global::Loan::to(&gDifferentSaveFile).write(1);
        sb2().add(SB2_ENCRYPTION_KEY).cast::<u32>().write(0);
        ZeroPlayerPartyMons();
        ZeroEnemyPartyMons();
        ResetPokedex();
        clear_frontier_record();
        ClearSav1();
        ClearAllMail();
        sb2().add(SB2_SPECIAL_SAVE_WARP_FLAGS).write(0);
        sb2().add(SB2_GCN_LINK_FLAGS).write(0);
        init_player_trainer_id();
        PlayTimeCounter_Reset();
        clear_pokedex_flags();
        InitEventData();
        ClearTVShowData();
        ResetGabbyAndTy();
        ClearSecretBases();
        ClearBerryTrees();
        SetMoney(sb1().add(SB1_MONEY).cast(), 3000);
        SetCoins(0);
        ResetLinkContestBoolean();
        ResetGameStats();
        ClearAllContestWinnerPics();
        ClearPlayerLinkBattleRecords();
        InitSeedotSizeRecord();
        InitLotadSizeRecord();
        crate::global::Loan::to(&gPlayerPartyCount).write(0);
        ZeroPlayerPartyMons();
        ResetPokemonStorageSystem();
        ClearRoamerData();
        ClearRoamerLocationData();
        sb1()
            .add(SB1_REGISTERED_ITEM)
            .cast::<u16>()
            .write(ITEM_NONE);
        ClearBag();
        NewGameInitPCItems();
        ClearPokeblocks();
        ClearDecorationInventories();
        InitEasyChatPhrases();
        SetMauvilleOldMan();
        InitDewfordTrend();
        ResetFanClub();
        ResetLotteryCorner();
        warp_to_truck();
        RunScriptImmediately(crate::label!(EventScript_ResetAllMapFlags));
        reset_mini_games_records();
        InitUnionRoomChatRegisteredTexts();
        InitLilycoveLady();
        ResetAllApprenticeData();
        ClearRankingHallRecords();
        InitMatchCallCounters();
        ClearMysteryGift();
        WipeTrainerNameRecords();
        ResetTrainerHillResults();
        ResetContestLinkResults();
    }
}

fn reset_mini_games_records() {
    {
        sb2().add(SB2_BERRY_CRUSH).write_bytes(0, BERRY_RECORD_SIZE)
    };
    {
        SetBerryPowder(sb2().add(SB2_BERRY_POWDER).cast(), 0)
    };
    {
        ResetPokemonJumpRecords()
    };
    {
        sb2().add(SB2_BERRY_PICK).write_bytes(0, BERRY_RECORD_SIZE)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trainer_ids_round_trip_little_endian() {
        let mut bytes = [0u8; 4];
        unsafe { SetTrainerId(0x1234_5678, crate::global::Link::new(bytes.as_mut_ptr())) };
        assert_eq!(bytes, [0x78, 0x56, 0x34, 0x12]);
        assert_eq!(
            unsafe { GetTrainerId(crate::global::Rom::new(bytes.as_ptr())) },
            0x1234_5678
        );

        let mut copy = [0u8; 4];
        CopyTrainerId(crate::global::Loan::items(&mut copy), {
            /* SAFETY: a local, which `CopyTrainerId` doesn't keep. */
            crate::global::Loan::items(&mut bytes).rom()
        });
        assert_eq!(copy, bytes);
    }
}
