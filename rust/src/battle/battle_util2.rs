//! Battle resource allocation, faint friendship, in-game multi party order and
//! the Battle Palace sleep/freeze escape check.

use crate::Random;
use crate::battle_anim_mons::GetBattlerAtPosition;
use crate::battle_anim_mons::GetBattlerSide;
use crate::battle_main::{
    gActiveBattler, gBattleAnimBgTileBuffer, gBattleAnimBgTilemapBuffer, gBattleTypeFlags,
    gLinkBattleRecvBuffer, gLinkBattleSendBuffer,
};
use crate::battle_script_commands::UproarWakeUpCheck;
use crate::battle_util::BattleScriptPushCursor;
use crate::battle_util::MarkBattlerForControllerExec;
use crate::event_data::VarGet;
use crate::ffi::POKEMON_SIZE;
use crate::malloc::{AllocZeroed, Free};
use crate::party_menu::GetPartyIdFromBattlePartyId;
use crate::party_menu::SwitchPartyMonSlots;
use crate::trainer_hill::FreeTrainerHillBattleStruct;
use crate::trainer_hill::InitTrainerHillBattleStruct;

const BATTLE_TYPE_DOUBLE: u32 = 1 << 0;
const BATTLE_TYPE_TRAINER_HILL: u32 = 1 << 26;
const BATTLE_TYPE_SECRET_BASE: u32 = 1 << 27;
const BATTLE_BUFFER_LINK_SIZE: u32 = 0x1000;
const BATTLE_STRUCT_SIZE: u32 = 0x2a4;
const BATTLE_STRUCT_PARTY_ORDERS: usize = 0x60;
const PARTY_ORDER_SIZE: usize = 3;

const VAR_CURRENT_SECRET_BASE: u16 = 0x4054;
const SB1_SECRET_BASES: usize = 0x1a9c;
const SECRET_BASE_SIZE: usize = 0xa0;

/// `struct BattleResources`: eight pointers, each to its own allocation.
const RESOURCES_SIZE: u32 = 0x20;
const RESOURCE_SIZES: [u32; 8] = [
    0xa0, // secretBase
    0x10, // flags
    0x24, // battleScriptsStack
    0x24, // battleCallbackStack
    0x0c, // beforeLvlUp
    0x1c, // ai
    0x54, // battleHistory
    0x24, // AI_ScriptsStack
];

/// `struct BattlePokemon`
const BATTLE_MON_SIZE: usize = 0x58;
const BM_ABILITY: usize = 0x20;
const BM_LEVEL: usize = 0x2a;
const BM_STATUS1: usize = 0x4c;
const BM_STATUS2: usize = 0x50;

const B_POSITION_OPPONENT_LEFT: u8 = 1;
const B_POSITION_OPPONENT_RIGHT: u8 = 3;
const B_SIDE_OPPONENT: u8 = 1;
const FRIENDSHIP_EVENT_FAINT_SMALL: u8 = 6;
const FRIENDSHIP_EVENT_FAINT_LARGE: u8 = 8;

const MULTIUSE_STATE: usize = 0;
const MULTISTRING_CHOOSER: usize = 5;
const STATUS1_SLEEP: u32 = 7;
const STATUS1_FREEZE: u32 = 1 << 5;
const STATUS2_NIGHTMARE: u32 = 1 << 27;
const B_MSG_WOKE_UP: u8 = 0;
const B_MSG_WOKE_UP_UPROAR: u8 = 1;
const B_MSG_DEFROSTED: u8 = 0;
const ABILITY_EARLY_BIRD: u8 = 0x30;
const B_COMM_TO_CONTROLLER: u8 = 0;
const REQUEST_STATUS_BATTLE: u8 = 0x28;

/// `CreateSecretBaseEnemyParty` with this module's view of its types.
#[inline]
fn CreateSecretBaseEnemyParty(a0: crate::global::Loan<'_, u8>) {
    {
        crate::pokemon::CreateSecretBaseEnemyParty(a0.seen());
    }
}
/// `AdjustFriendship` with this module's view of its types.
#[inline]
fn AdjustFriendship(a0: crate::global::Loan<'_, u8>, a1: u8) {
    {
        crate::pokemon::AdjustFriendship(a0.seen(), a1);
    }
}
/// `BtlController_EmitSetMonData` with this module's view of its types.
#[inline]
fn BtlController_EmitSetMonData(a0: u8, a1: u8, a2: u8, a3: u8, a4: crate::global::Loan<'_, u8>) {
    {
        crate::battle_controllers::BtlController_EmitSetMonData(a0, a1, a2, a3, a4.cast());
    }
}

#[inline]
fn battle_type_has(flag: u32) -> bool {
    let flags = { gBattleTypeFlags.get() };
    flags & flag != 0
}

#[inline]
fn battle_mon(battler: u8) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattleMons;))
        .cast::<u8>()
        .add(usize::from(battler) * BATTLE_MON_SIZE)
}

#[inline]
fn level(battler: u8) -> u8 {
    battle_mon(battler).add(BM_LEVEL).read()
}

#[inline]
fn status(battler: u8, offset: usize) -> crate::global::Link<u32> {
    battle_mon(battler).add(offset).cast()
}

#[inline]
fn communication(index: usize) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattleCommunication;))
        .cast::<[u8; 8]>()
        .cast::<u8>()
        .add(index)
}

#[unsafe(no_mangle)]
pub fn AllocateBattleResources() {
    if battle_type_has(BATTLE_TYPE_TRAINER_HILL) {
        {
            InitTrainerHillBattleStruct()
        };
    }

    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw mut (*(crate::battle_main::gBattleStruct.as_ptr().cast_const())
                .cast::<crate::global::Link<u8>>()
                .cast_mut()))
                .write(crate::global::Link::new(AllocZeroed(BATTLE_STRUCT_SIZE)))
        }
    };
    // SAFETY: from the heap.
    let resources: crate::global::Loan<'_, crate::global::Link<u8>> = {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(AllocZeroed(RESOURCES_SIZE).cast())
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw mut (*(crate::battle_main::gBattleResources.as_ptr().cast_const())
                .cast::<crate::global::Link<crate::global::Link<u8>>>()
                .cast_mut()))
                .write(resources)
        }
    };
    for (i, size) in RESOURCE_SIZES.into_iter().enumerate() {
        {
            resources.add(i).write({
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(AllocZeroed(size))
                }
            })
        };
    }

    {
        crate::global::Loan::to(crate::gl!(&gLinkBattleSendBuffer)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(AllocZeroed(BATTLE_BUFFER_LINK_SIZE))
        })
    };
    {
        crate::global::Loan::to(crate::gl!(&gLinkBattleRecvBuffer)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(AllocZeroed(BATTLE_BUFFER_LINK_SIZE))
        })
    };
    {
        crate::global::Loan::to(crate::gl!(&gBattleAnimBgTileBuffer)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(AllocZeroed(0x2000))
        })
    };
    {
        crate::global::Loan::to(crate::gl!(&gBattleAnimBgTilemapBuffer)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(AllocZeroed(0x1000))
        })
    };

    if battle_type_has(BATTLE_TYPE_SECRET_BASE) {
        let id = usize::from(VarGet(VAR_CURRENT_SECRET_BASE));
        let sb1 = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (&raw const (*(crate::load_save::gSaveBlock1Ptr.as_ptr().cast_const())
                    .cast::<crate::global::Link<u8>>()
                    .cast_mut()))
                    .read()
            }
        };
        {
            CreateSecretBaseEnemyParty(sb1.add(SB1_SECRET_BASES + id * SECRET_BASE_SIZE))
        };
    }
}

fn free_and_clear(mut slot: crate::global::Loan<'_, crate::global::Link<u8>>) {
    {
        Free((*slot).ptr())
    };
    {
        *slot = crate::global::Link::NULL
    };
}

#[unsafe(no_mangle)]
pub fn FreeBattleResources() {
    if battle_type_has(BATTLE_TYPE_TRAINER_HILL) {
        {
            FreeTrainerHillBattleStruct()
        };
    }

    let resources = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*(crate::battle_main::gBattleResources.as_ptr().cast_const())
                .cast::<crate::global::Link<crate::global::Link<u8>>>()
                .cast_mut()))
                .read()
        }
    };
    if resources.is_null() {
        return;
    }
    Free(crate::battle_main::gBattleStruct.ptr().cast());
    crate::battle_main::gBattleStruct.clear();
    for i in 0..RESOURCE_SIZES.len() {
        {
            free_and_clear((resources.add(i)).cast())
        };
    }
    {
        free_and_clear(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                (&raw mut (*(crate::battle_main::gBattleResources.as_ptr().cast_const())
                    .cast::<crate::global::Link<crate::global::Link<u8>>>()
                    .cast_mut()))
                    .cast(),
            )
        })
    };
    {
        free_and_clear(crate::global::Loan::to(crate::gl!(&gLinkBattleSendBuffer)))
    };
    {
        free_and_clear(crate::global::Loan::to(crate::gl!(&gLinkBattleRecvBuffer)))
    };
    free_and_clear(crate::global::Loan::to(crate::gl!(
        &gBattleAnimBgTileBuffer
    )));
    free_and_clear(crate::global::Loan::to(crate::gl!(
        &gBattleAnimBgTilemapBuffer
    )));
}

#[unsafe(no_mangle)]
pub fn AdjustFriendshipOnBattleFaint(battler: u8) {
    let mut opponent = { GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT) };
    if battle_type_has(BATTLE_TYPE_DOUBLE) {
        let opponent2 = { GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT) };
        if { level(opponent2) } > { level(opponent) } {
            opponent = opponent2;
        }
    }

    let their_level = { level(opponent) };
    let our_level = { level(battler) };
    let event = if their_level > our_level && their_level - our_level > 29 {
        FRIENDSHIP_EVENT_FAINT_LARGE
    } else {
        FRIENDSHIP_EVENT_FAINT_SMALL
    };
    let party_index = usize::from({
        (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerPartyIndexes;))
            .cast::<[u16; 4]>())[usize::from(battler) % 4]
    });
    let mon = {
        crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
            .cast::<u8>()
            .cast::<u8>()
            .add(party_index * POKEMON_SIZE)
    };
    {
        AdjustFriendship(mon, event)
    };
}

#[unsafe(no_mangle)]
pub fn SwitchPartyOrderInGameMulti(battler: u8, arg1: u8) {
    if { GetBattlerSide(battler) } == B_SIDE_OPPONENT {
        return;
    }
    let orders = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*(crate::battle_main::gBattleStruct.as_ptr().cast_const())
                .cast::<crate::global::Link<u8>>()
                .cast_mut()))
                .read()
                .add(BATTLE_STRUCT_PARTY_ORDERS)
        }
    };
    let current =
        crate::global::Loan::to(crate::gl!(&@at crate::party_menu::gBattlePartyCurrentOrder;))
            .cast::<[u8; PARTY_ORDER_SIZE]>()
            .cast::<u8>();
    crate::c::copy(current, orders, PARTY_ORDER_SIZE as u32);

    let index = {
        (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerPartyIndexes;))
            .cast::<[u16; 4]>())[usize::from(battler) % 4]
    } as u8;
    let slot = { GetPartyIdFromBattlePartyId(index) };
    let slot2 = { GetPartyIdFromBattlePartyId(arg1) };
    {
        SwitchPartyMonSlots(slot, slot2)
    };

    crate::c::copy(orders, current, PARTY_ORDER_SIZE as u32);
}

fn set_script(script: crate::global::Rom<u8>) {
    crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlescriptCurrInstr;))
        .cast::<crate::global::Rom<u8>>()
        .write(script);
}

/// Called when a Pokémon can't attack in the Battle Palace: if it's asleep
/// or frozen, try to cure that.
#[unsafe(no_mangle)]
pub fn BattlePalace_TryEscapeStatus(battler: u8) -> u32 {
    let mut effect = 0u32;
    let state = { communication(MULTIUSE_STATE) };
    let status1 = { status(battler, BM_STATUS1) };
    let status2 = { status(battler, BM_STATUS2) };

    loop {
        match { state.read() } {
            0 => {
                if { status1.read() } & STATUS1_SLEEP != 0 {
                    if { UproarWakeUpCheck(battler) } != 0 {
                        {
                            status1.write(status1.read() & !STATUS1_SLEEP)
                        };
                        status2.write(status2.read() & !STATUS2_NIGHTMARE);
                        {
                            BattleScriptPushCursor()
                        };
                        {
                            communication(MULTISTRING_CHOOSER).write(B_MSG_WOKE_UP_UPROAR)
                        };
                        {
                            set_script(crate::label!(BattleScript_MoveUsedWokeUp))
                        };
                    } else {
                        let ability = { battle_mon(battler).add(BM_ABILITY).read() };
                        let to_sub = if ability == ABILITY_EARLY_BIRD { 2 } else { 1 };
                        let value = { status1.read() };
                        if value & STATUS1_SLEEP < to_sub {
                            {
                                status1.write(value & !STATUS1_SLEEP)
                            };
                        } else {
                            {
                                status1.write(value - to_sub)
                            };
                        }

                        if { status1.read() } & STATUS1_SLEEP != 0 {
                            {
                                set_script(crate::label!(BattleScript_MoveUsedIsAsleep))
                            };
                        } else {
                            status2.write(status2.read() & !STATUS2_NIGHTMARE);
                            {
                                BattleScriptPushCursor()
                            };
                            {
                                communication(MULTISTRING_CHOOSER).write(B_MSG_WOKE_UP)
                            };
                            {
                                set_script(crate::label!(BattleScript_MoveUsedWokeUp))
                            };
                        }
                    }
                    effect = 2;
                }
                {
                    state.write(state.read().wrapping_add(1))
                };
            }
            1 => {
                if { status1.read() } & STATUS1_FREEZE != 0 {
                    if Random() % 5 != 0 {
                        {
                            set_script(crate::label!(BattleScript_MoveUsedIsFrozen))
                        };
                    } else {
                        {
                            status1.write(status1.read() & !STATUS1_FREEZE)
                        };
                        {
                            BattleScriptPushCursor()
                        };
                        {
                            set_script(crate::label!(BattleScript_MoveUsedUnfroze))
                        };
                        {
                            communication(MULTISTRING_CHOOSER).write(B_MSG_DEFROSTED)
                        };
                    }
                    effect = 2;
                }
                {
                    state.write(state.read().wrapping_add(1))
                };
            }
            _ => {}
        }
        if { state.read() } == 2 || effect != 0 {
            break;
        }
    }

    if effect == 2 {
        {
            crate::global::Loan::to(&gActiveBattler).write(battler)
        };
        {
            BtlController_EmitSetMonData(
                B_COMM_TO_CONTROLLER,
                REQUEST_STATUS_BATTLE,
                0,
                4,
                status1.cast(),
            )
        };
        {
            MarkBattlerForControllerExec(battler)
        };
    }

    effect
}
