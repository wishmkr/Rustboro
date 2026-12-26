//! Translated from `src/contest_ai.c` by tools/rustport/c2rs.py.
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
    clippy::manual_clamp,
    clippy::type_complexity,
    unused_assignments
)]

use crate::battle_ai_script_commands::gAIScriptPtr;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::gContestMonRound1Points;
use crate::contest::{
    Contest_GetMoveExcitement, Contest_IsMonsTurnDisabled, IsContestantAllowedToCombo,
    gContestMons, gContestResources, gSpecialVar_ContestCategory,
};
use crate::contest_effect::AreMovesContestCombo;
use crate::random::Random;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sContestAICmdTable

const AI_ACTION_DONE: u8 = 1;

static sContestAICmdTable: Table<CArray<Option<fn()>, 136>> =
    Table((&raw const crate::data::contest_ai::sContestAICmdTable).cast());

pub fn ContestAI_ResetAI(contestantAI: u8) {
    memset(crate::gl!((gContestResources.r()).aiData).cast(), 0, 68);
    for i in 0..MAX_MON_MOVES {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).moveScores[i] = 100);
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId = contestantAI);
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).stackSize = 0);
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).aiFlags = crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .aiFlags
        )
    );
}
pub fn ContestAI_GetActionToUse() -> u8 {
    while crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiFlags) != 0 {
        if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiFlags) & 1 != 0 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).aiData).r()).aiState = CONTESTAI_SETTING_UP
            );
            ContestAI_DoAIProcessing();
        }
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiFlags >>= 1);
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).currentAIFlag += 1);
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex = 0);
    }
    loop {
        let moveIndex: u8 = (if 0 != 0 {
            Random() as i32 % 4
        } else {
            Random() as i32 & 3
        }) as u8;
        let score: u8 =
            crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).moveScores[moveIndex]);
        let mut i: i32 = 0;
        while i < MAX_MON_MOVES {
            if score < crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).moveScores[i]) {
                break;
            }
            i += 1;
        }
        if i == MAX_MON_MOVES {
            return moveIndex;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ContestAI_DoAIProcessing() {
    while crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiState) != CONTESTAI_FINISHED
    {
        match crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiState) {
            CONTESTAI_DO_NOT_PROCESS => {}
            CONTESTAI_SETTING_UP => {
                gAIScriptPtr.set(crate::script!(
                    gContestAI_ScriptsTable[unsafe {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        (*crate::gl!((gContestResources.r()).aiData).r().as_ptr()).currentAIFlag
                    }]
                ));
                if crate::gl!(
                    gContestMons
                        [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                    .moves[crate::gl!(
                        (crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex
                    )]
                ) == MOVE_NONE
                {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).aiData).r()).nextMove = MOVE_NONE
                    );
                } else {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).aiData).r()).nextMove = crate::gl!(
                            gContestMons[crate::gl!(
                                (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                            )]
                            .moves[crate::gl!(
                                (crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex
                            )]
                        )
                    );
                }
                crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiState += 1);
            }
            CONTESTAI_PROCESSING => {
                if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMove)
                    != MOVE_NONE
                {
                    sContestAICmdTable[gAIScriptPtr.get().byte(0)]
                        .unwrap_or_else(|| crate::c::missing())();
                } else {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).aiData).r()).moveScores[crate::gl!(
                            (crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex
                        )] = 0
                    );
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).aiData).r()).aiAction |= AI_ACTION_DONE
                    );
                }
                if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiAction) as i32
                    & AI_ACTION_DONE as i32
                    != 0
                {
                    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex += 1);
                    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)
                        < MAX_MON_MOVES as u8
                    {
                        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiState = 0);
                    } else {
                        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiState += 1);
                    }
                    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiAction &= 254);
                }
            }
            _ => {}
        }
    }
}
fn GetContestantIdByTurn(turn: u8) -> u8 {
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        if crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).turnOrder[i]) == turn
        {
            break;
        }
        i += 1;
    }
    i as u8
}
pub(crate) fn ContestAICmd_score() {
    let mut score: i16 = crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).moveScores
            [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    ) as i16
        + gAIScriptPtr.get().byte(1) as i8 as i16;
    if score > 255 {
        score = 255;
    } else if score < 0 {
        score = 0;
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).moveScores
            [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)] =
            score as u8
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_get_appeal_num() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_appeal_num_less_than() {
    ContestAICmd_get_appeal_num();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_appeal_num_more_than() {
    ContestAICmd_get_appeal_num();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_appeal_num_eq() {
    ContestAICmd_get_appeal_num();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_appeal_num_not_eq() {
    ContestAICmd_get_appeal_num();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_excitement() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_excitement_less_than() {
    ContestAICmd_get_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_excitement_more_than() {
    ContestAICmd_get_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_excitement_eq() {
    ContestAICmd_get_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_excitement_not_eq() {
    ContestAICmd_get_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_user_order() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = crate::gl!(
            (crate::gl!((gContestResources.r()).appealResults).r()).turnOrder
                [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
        ) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_user_order_less_than() {
    ContestAICmd_get_user_order();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_user_order_more_than() {
    ContestAICmd_get_user_order();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_user_order_eq() {
    ContestAICmd_get_user_order();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_user_order_not_eq() {
    ContestAICmd_get_user_order();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_user_condition() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = (crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(crate::gl!(
                    (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                ))
                .r())
            .condition
        ) / 10) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_user_condition_less_than() {
    ContestAICmd_get_user_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_user_condition_more_than() {
    ContestAICmd_get_user_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_user_condition_eq() {
    ContestAICmd_get_user_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_user_condition_not_eq() {
    ContestAICmd_get_user_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_points() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(crate::gl!(
                    (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                ))
                .r())
            .pointTotal
        )
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_points_less_than() {
    ContestAICmd_get_points();
    if (crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32)
        < gAIScriptPtr.get().byte(0) as i16 as i32 | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_points_more_than() {
    ContestAICmd_get_points();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32
        > gAIScriptPtr.get().byte(0) as i16 as i32 | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_points_eq() {
    ContestAICmd_get_points();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32
        == gAIScriptPtr.get().byte(0) as i16 as i32
            | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_points_not_eq() {
    ContestAICmd_get_points();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32
        != gAIScriptPtr.get().byte(0) as i16 as i32
            | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_get_preliminary_points() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = crate::gl!(
            gContestMonRound1Points
                [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
        )
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_preliminary_points_less_than() {
    ContestAICmd_get_preliminary_points();
    if (crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32)
        < gAIScriptPtr.get().byte(0) as i16 as i32 | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_preliminary_points_more_than() {
    ContestAICmd_get_preliminary_points();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32
        > gAIScriptPtr.get().byte(0) as i16 as i32 | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_preliminary_points_eq() {
    ContestAICmd_get_preliminary_points();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32
        == gAIScriptPtr.get().byte(0) as i16 as i32
            | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_preliminary_points_not_eq() {
    ContestAICmd_get_preliminary_points();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) as i32
        != gAIScriptPtr.get().byte(0) as i16 as i32
            | (gAIScriptPtr.get().byte(1) as i16 as i32) << 8
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_get_contest_type() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            gSpecialVar_ContestCategory.get() as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_contest_type_eq() {
    ContestAICmd_get_contest_type();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_contest_type_not_eq() {
    ContestAICmd_get_contest_type();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_move_excitement() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            Contest_GetMoveExcitement(crate::gl!(
                gContestMons
                    [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
            )) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_move_excitement_less_than() {
    ContestAICmd_get_move_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i8 as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_move_excitement_more_than() {
    ContestAICmd_get_move_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i8 as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_move_excitement_eq() {
    ContestAICmd_get_move_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i8 as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_move_excitement_not_eq() {
    ContestAICmd_get_move_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i8 as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_move_effect() {
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            (*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves
            ))[r#move]
                .effect as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_move_effect_eq() {
    ContestAICmd_get_move_effect();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_move_effect_not_eq() {
    ContestAICmd_get_move_effect();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_move_effect_type() {
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            (*crate::c::view::<CArray<ContestEffect, 0>, _>(
                &crate::data::contest_effect::gContestEffects
            ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves
            ))[r#move]
                .effect]
                .effectType as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_move_effect_type_eq() {
    ContestAICmd_get_move_effect_type();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_move_effect_type_not_eq() {
    ContestAICmd_get_move_effect_type();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_check_most_appealing_move() {
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    let appeal: u8 = (*crate::c::view::<CArray<ContestEffect, 0>, _>(
        &crate::data::contest_effect::gContestEffects,
    ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
        [r#move]
        .effect]
        .appeal;
    let mut i: i32 = 0;
    while i < MAX_MON_MOVES {
        let newMove: u16 = crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
        );
        if newMove != 0
            && appeal
                < (*crate::c::view::<CArray<ContestEffect, 0>, _>(
                    &crate::data::contest_effect::gContestEffects,
                ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                    &crate::data::contest_effect::gContestMoves,
                ))[newMove]
                    .effect]
                    .appeal
        {
            break;
        }
        i += 1;
    }
    if i == MAX_MON_MOVES {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = TRUE as i16);
    } else {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = FALSE as i16);
    }
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_most_appealing_move() {
    ContestAICmd_check_most_appealing_move();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != FALSE as i16 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_check_most_jamming_move() {
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    let jam: u8 = (*crate::c::view::<CArray<ContestEffect, 0>, _>(
        &crate::data::contest_effect::gContestEffects,
    ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
        [r#move]
        .effect]
        .jam;
    let mut i: i32 = 0;
    while i < MAX_MON_MOVES {
        let newMove: u16 = crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
        );
        if newMove != MOVE_NONE
            && jam
                < (*crate::c::view::<CArray<ContestEffect, 0>, _>(
                    &crate::data::contest_effect::gContestEffects,
                ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                    &crate::data::contest_effect::gContestMoves,
                ))[newMove]
                    .effect]
                    .jam
        {
            break;
        }
        i += 1;
    }
    if i == MAX_MON_MOVES {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = TRUE as i16);
    } else {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = FALSE as i16);
    }
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_most_jamming_move() {
    ContestAICmd_check_most_jamming_move();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != FALSE as i16 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_num_move_hearts() {
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            ((*crate::c::view::<CArray<ContestEffect, 0>, _>(
                &crate::data::contest_effect::gContestEffects
            ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves
            ))[r#move]
                .effect]
                .appeal as i32
                / 10) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_num_move_hearts_less_than() {
    ContestAICmd_get_num_move_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_num_move_hearts_more_than() {
    ContestAICmd_get_num_move_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_num_move_hearts_eq() {
    ContestAICmd_get_num_move_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_num_move_hearts_not_eq() {
    ContestAICmd_get_num_move_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_num_move_jam_hearts() {
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            ((*crate::c::view::<CArray<ContestEffect, 0>, _>(
                &crate::data::contest_effect::gContestEffects
            ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves
            ))[r#move]
                .effect]
                .jam as i32
                / 10) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_num_move_jam_hearts_less_than() {
    ContestAICmd_get_num_move_jam_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_num_move_jam_hearts_more_than() {
    ContestAICmd_get_num_move_jam_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_num_move_jam_hearts_eq() {
    ContestAICmd_get_num_move_jam_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_num_move_jam_hearts_not_eq() {
    ContestAICmd_get_num_move_jam_hearts();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_move_used_count() {
    let mut result: i16 = 0;
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    if r#move
        != crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(crate::gl!(
                    (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                ))
                .r())
            .prevMove
        )
    {
        result = 0;
    } else {
        result = crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(crate::gl!(
                    (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                ))
                .r())
            .moveRepeatCount()
        ) as i16
            + 1;
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result);
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_most_used_count_less_than() {
    ContestAICmd_get_move_used_count();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_most_used_count_more_than() {
    ContestAICmd_get_move_used_count();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_most_used_count_eq() {
    ContestAICmd_get_move_used_count();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_most_used_count_not_eq() {
    ContestAICmd_get_move_used_count();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_check_combo_starter() {
    let mut result: u8 = 0;
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    for i in 0..MAX_MON_MOVES {
        if crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
        ) != 0
        {
            result = AreMovesContestCombo(
                r#move,
                crate::gl!(
                    gContestMons
                        [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                    .moves[i]
                ),
            );
            if result != 0 {
                result = 1;
                break;
            }
        }
    }
    if result != 0 {
        result = 1;
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_combo_starter() {
    ContestAICmd_check_combo_starter();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_not_combo_starter() {
    ContestAICmd_check_combo_starter();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_check_combo_finisher() {
    let mut result: u8 = 0;
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    for i in 0..MAX_MON_MOVES {
        if crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
        ) != 0
        {
            result = AreMovesContestCombo(
                crate::gl!(
                    gContestMons
                        [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                    .moves[i]
                ),
                r#move,
            );
            if result != 0 {
                result = 1;
                break;
            }
        }
    }
    if result != 0 {
        result = 1;
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_combo_finisher() {
    ContestAICmd_check_combo_finisher();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_not_combo_finisher() {
    ContestAICmd_check_combo_finisher();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_check_would_finish_combo() {
    let mut result: u8 = 0;
    let r#move: u16 = crate::gl!(
        gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
            .moves[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).nextMoveIndex)]
    );
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(crate::gl!(
                (crate::gl!((gContestResources.r()).aiData).r()).contestantId
            ))
            .r())
        .prevMove
    ) != 0
    {
        result = AreMovesContestCombo(
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(crate::gl!(
                        (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                    ))
                    .r())
                .prevMove
            ),
            r#move,
        );
    }
    if result != 0 {
        result = 1;
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_would_finish_combo() {
    ContestAICmd_check_would_finish_combo();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_would_not_finish_combo() {
    ContestAICmd_check_would_finish_combo();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_get_condition() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = (crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .condition
        ) / 10) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_if_condition_less_than() {
    ContestAICmd_get_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_condition_more_than() {
    ContestAICmd_get_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_condition_eq() {
    ContestAICmd_get_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_condition_not_eq() {
    ContestAICmd_get_condition();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_used_combo_starter() {
    let mut result: u16 = FALSE as u16;
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    if IsContestantAllowedToCombo(contestant) != 0 {
        result = (if (*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .prevMove
        )]
        .comboStarterId
            != 0
        {
            TRUE as i32
        } else {
            FALSE as i32
        }) as u16;
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_if_used_combo_starter_less_than() {
    ContestAICmd_get_used_combo_starter();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_combo_starter_more_than() {
    ContestAICmd_get_used_combo_starter();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_combo_starter_eq() {
    ContestAICmd_get_used_combo_starter();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_combo_starter_not_eq() {
    ContestAICmd_get_used_combo_starter();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_check_can_participate() {
    if Contest_IsMonsTurnDisabled(GetContestantIdByTurn(gAIScriptPtr.get().byte(1))) != 0 {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = FALSE as i16);
    } else {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = TRUE as i16);
    }
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_if_can_participate() {
    ContestAICmd_check_can_participate();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_cannot_participate() {
    ContestAICmd_check_can_participate();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_get_completed_combo() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .completedComboFlag()
        ) as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_if_completed_combo() {
    ContestAICmd_get_completed_combo();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_not_completed_combo() {
    ContestAICmd_get_completed_combo();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_get_points_diff() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult = crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .pointTotal
        ) - crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(crate::gl!(
                    (crate::gl!((gContestResources.r()).aiData).r()).contestantId
                ))
                .r())
            .pointTotal
        )
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_if_points_more_than_mon() {
    ContestAICmd_get_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) < 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_points_less_than_mon() {
    ContestAICmd_get_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) > 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_points_eq_mon() {
    ContestAICmd_get_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_points_not_eq_mon() {
    ContestAICmd_get_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_get_preliminary_points_diff() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            crate::gl!(gContestMonRound1Points[contestant])
                - crate::gl!(
                    gContestMonRound1Points
                        [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                )
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_if_preliminary_points_more_than_mon() {
    ContestAICmd_get_preliminary_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) < 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_preliminary_points_less_than_mon() {
    ContestAICmd_get_preliminary_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) > 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_preliminary_points_eq_mon() {
    ContestAICmd_get_preliminary_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_preliminary_points_not_eq_mon() {
    ContestAICmd_get_preliminary_points_diff();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_get_used_moves_effect() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    let round: u8 = gAIScriptPtr.get().byte(2);
    let r#move: u16 = crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).moveHistory[round][contestant]
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            (*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves
            ))[r#move]
                .effect as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(3));
}
pub(crate) fn ContestAICmd_if_used_moves_effect_less_than() {
    ContestAICmd_get_used_moves_effect();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_effect_more_than() {
    ContestAICmd_get_used_moves_effect();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_effect_eq() {
    ContestAICmd_get_used_moves_effect();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_effect_not_eq() {
    ContestAICmd_get_used_moves_effect();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_used_moves_excitement() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    let round: u8 = gAIScriptPtr.get().byte(2);
    let result: i8 = crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).excitementHistory[round][contestant]
    ) as i8;
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(3));
}
pub(crate) fn ContestAICmd_if_used_moves_excitement_less_than() {
    ContestAICmd_get_used_moves_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        < gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_excitement_more_than() {
    ContestAICmd_get_used_moves_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        > gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_excitement_eq() {
    ContestAICmd_get_used_moves_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_excitement_not_eq() {
    ContestAICmd_get_used_moves_excitement();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_get_used_moves_effect_type() {
    let contestant: u8 = GetContestantIdByTurn(gAIScriptPtr.get().byte(1));
    let round: u8 = gAIScriptPtr.get().byte(2);
    let r#move: u16 = crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).moveHistory[round][contestant]
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).scriptResult =
            (*crate::c::view::<CArray<ContestEffect, 0>, _>(
                &crate::data::contest_effect::gContestEffects
            ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves
            ))[r#move]
                .effect]
                .effectType as i16
    );
    gAIScriptPtr.set(gAIScriptPtr.get().at(3));
}
pub(crate) fn ContestAICmd_if_used_moves_effect_type_eq() {
    ContestAICmd_get_used_moves_effect_type();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        == gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_if_used_moves_effect_type_not_eq() {
    ContestAICmd_get_used_moves_effect_type();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
        != gAIScriptPtr.get().byte(0) as i16
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(1));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(5));
    }
}
pub(crate) fn ContestAICmd_save_result() {
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!((gContestResources.r()).aiData).r().as_ptr()).vars
            [gAIScriptPtr.get().byte(1)] =
            crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult)
    };
    gAIScriptPtr.set(gAIScriptPtr.get().at(2));
}
pub(crate) fn ContestAICmd_setvar() {
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!((gContestResources.r()).aiData).r().as_ptr()).vars
            [gAIScriptPtr.get().byte(1)] = gAIScriptPtr.get().half(2) as i16
    };
    gAIScriptPtr.set(gAIScriptPtr.get().at(4));
}
pub(crate) fn ContestAICmd_add() {
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!((gContestResources.r()).aiData).r().as_ptr()).vars
            [gAIScriptPtr.get().byte(1)] +=
            gAIScriptPtr.get().byte(2) as i8 as i16 | (gAIScriptPtr.get().byte(3) as i16) << 8
    };
    gAIScriptPtr.set(gAIScriptPtr.get().at(4));
}
pub(crate) fn ContestAICmd_addvar() {
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!((gContestResources.r()).aiData).r().as_ptr()).vars
            [gAIScriptPtr.get().byte(1)] += crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(2)]
        )
    };
    gAIScriptPtr.set(gAIScriptPtr.get().at(3));
}
pub(crate) fn ContestAICmd_addvar_duplicate() {
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::gl!((gContestResources.r()).aiData).r().as_ptr()).vars
            [gAIScriptPtr.get().byte(1)] += crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(2)]
        )
    };
    gAIScriptPtr.set(gAIScriptPtr.get().at(3));
}
pub(crate) fn ContestAICmd_if_less_than() {
    if (crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)]
    ) as i32)
        < gAIScriptPtr.get().half(2) as i32
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(4));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(8));
    }
}
pub(crate) fn ContestAICmd_if_greater_than() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        as i32
        > gAIScriptPtr.get().half(2) as i32
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(4));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(8));
    }
}
pub(crate) fn ContestAICmd_if_eq() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        as i32
        == gAIScriptPtr.get().half(2) as i32
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(4));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(8));
    }
}
pub(crate) fn ContestAICmd_if_not_eq() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        as i32
        != gAIScriptPtr.get().half(2) as i32
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(4));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(8));
    }
}
pub(crate) fn ContestAICmd_if_less_than_var() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        < crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(2)]
        )
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(3));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(7));
    }
}
pub(crate) fn ContestAICmd_if_greater_than_var() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        > crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(2)]
        )
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(3));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(7));
    }
}
pub(crate) fn ContestAICmd_if_eq_var() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        == crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(2)]
        )
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(3));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(7));
    }
}
pub(crate) fn ContestAICmd_if_not_eq_var() {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(1)])
        != crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).vars[gAIScriptPtr.get().byte(2)]
        )
    {
        gAIScriptPtr.set(gAIScriptPtr.get().target(3));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(7));
    }
}
pub(crate) fn ContestAICmd_if_random_less_than() {
    if Random() as i32 & 0xFF < gAIScriptPtr.get().byte(1) as i32 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_if_random_greater_than() {
    if Random() as i32 & 0xFF > gAIScriptPtr.get().byte(1) as i32 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(2));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(6));
    }
}
pub(crate) fn ContestAICmd_goto() {
    gAIScriptPtr.set(gAIScriptPtr.get().target(1));
}
pub(crate) fn ContestAICmd_call() {
    AIStackPushVar(gAIScriptPtr.get().at(5));
    gAIScriptPtr.set(gAIScriptPtr.get().target(1));
}
pub(crate) fn ContestAICmd_end() {
    if AIStackPop() == 0 {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).aiAction |= AI_ACTION_DONE);
    }
}
pub(crate) fn AIStackPushVar(ptr: crate::global::Script) {
    crate::gl!(
        (crate::gl!((gContestResources.r()).aiData).r()).stack[{
            let t1 = crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).stackSize);
            crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).stackSize += 1);
            t1
        }] = ptr
    );
}
pub(crate) fn AIStackPop() -> u8 {
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).stackSize) != 0 {
        crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).stackSize -= 1);
        gAIScriptPtr.set(crate::gl!(
            (crate::gl!((gContestResources.r()).aiData).r()).stack
                [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).stackSize)]
        ));
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn ContestAICmd_check_user_has_exciting_move() {
    let mut result: i32 = 0;
    for i in 0..MAX_MON_MOVES {
        if crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
        ) != 0
            && Contest_GetMoveExcitement(crate::gl!(
                gContestMons
                    [crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
            )) == 1
        {
            result = 1;
            break;
        }
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = result as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(1));
}
pub(crate) fn ContestAICmd_if_user_has_exciting_move() {
    ContestAICmd_check_user_has_exciting_move();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_user_doesnt_have_exciting_move() {
    ContestAICmd_check_user_has_exciting_move();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_check_user_has_move() {
    let mut hasMove: i32 = FALSE as i32;
    let targetMove: u16 = gAIScriptPtr.get().half(1) as u16;
    for i in 0..MAX_MON_MOVES {
        let r#move: u16 = crate::gl!(
            gContestMons[crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).contestantId)]
                .moves[i]
        );
        if r#move == targetMove {
            hasMove = TRUE as i32;
            break;
        }
    }
    crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult = hasMove as i16);
    gAIScriptPtr.set(gAIScriptPtr.get().at(3));
}
pub(crate) fn ContestAICmd_if_user_has_move() {
    ContestAICmd_check_user_has_move();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) != 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
pub(crate) fn ContestAICmd_if_user_doesnt_have_move() {
    ContestAICmd_check_user_has_move();
    if crate::gl!((crate::gl!((gContestResources.r()).aiData).r()).scriptResult) == 0 {
        gAIScriptPtr.set(gAIScriptPtr.get().target(0));
    } else {
        gAIScriptPtr.set(gAIScriptPtr.get().at(4));
    }
}
