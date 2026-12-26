//! Translated from `src/battle_records.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_main::gBattleOutcome;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, IsDma3ManagerBusyWithBgCopy,
    ResetBgsAndClearDma3BusyFlags, ShowBg,
};
use crate::bg::{CopyToBgTilemapBufferRect, LoadBgTiles};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::international_string_util::GetStringCenterAlignXOffset;
use crate::link::gLinkPlayers;
use crate::menu::{ClearStdWindowAndFrame, DrawStdWindowFrame};
use crate::overworld::{
    CB2_ReturnToFieldContinueScriptPlayMapMusic, GetGameStat, IncrementGameStat, SetGameStat,
};
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::PlaySE;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{
    ConvertIntToDecimalStringN, StringCompareN, StringCopyN, StringExpandPlaceholders,
};
use crate::string_util::{ConvertInternationalString, StringFillWithTerminator};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::gTasks;
use crate::task::task_set_func;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::text::DeactivateAllTextPrinters;
use crate::trainer_card::gTrainerCards;
use crate::trainer_hill::PrintOnTrainerHillRecordsWindow;
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::InUnionRoom;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
// Data tables (translate with cdata.py): sTrainerHillWindowTileset sTrainerHillWindowPalette sTrainerHillWindowTilemap sTrainerHillRecordsBgTemplates sTrainerHillRecordsWindowTemplates sLinkBattleRecordsWindow sText_DashesNoPlayer sText_DashesNoScore

static sLinkBattleRecordsWindow: Table<WindowTemplate> =
    Table((&raw const crate::data::battle_records::sLinkBattleRecordsWindow).cast());
static sText_DashesNoPlayer: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::battle_records::sText_DashesNoPlayer).cast());
static sText_DashesNoScore: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_records::sText_DashesNoScore).cast());
static sTrainerHillRecordsBgTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::battle_records::sTrainerHillRecordsBgTemplates).cast());
static sTrainerHillRecordsWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::battle_records::sTrainerHillRecordsWindowTemplates).cast());
static sTrainerHillWindowPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_records::sTrainerHillWindowPalette).cast());
static sTrainerHillWindowTilemap: Table<CArray<u32, 512>> =
    Table((&raw const crate::data::battle_records::sTrainerHillWindowTilemap).cast());
static sTrainerHillWindowTileset: Table<CArray<u32, 48>> =
    Table((&raw const crate::data::battle_records::sTrainerHillWindowTileset).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gRecordsWindowId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTilemapBuffer: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Loan<'_, u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `AllocZeroed` with this module's view of its types.
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}

fn ClearLinkBattleRecord(mut record: crate::global::Loan<'_, LinkBattleRecord>) {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                record.cast(),
                0x1000008,
            );
        }
    }
    (*record).name[0] = EOS;
    (*record).trainerId = 0;
    (*record).wins = 0;
    (*record).losses = 0;
    (*record).draws = 0;
}
fn ClearLinkBattleRecords(records: crate::global::Loan<'_, LinkBattleRecord>) {
    for i in 0..LINK_B_RECORDS_COUNT {
        ClearLinkBattleRecord(records.at(i));
    }
    SetGameStat(GAME_STAT_LINK_BATTLE_WINS, 0);
    SetGameStat(GAME_STAT_LINK_BATTLE_LOSSES, 0);
    SetGameStat(GAME_STAT_LINK_BATTLE_DRAWS, 0);
}
fn GetLinkBattleRecordTotalBattles(record: &crate::global::Global<LinkBattleRecord>) -> i32 {
    crate::gl!(record.wins) as i32
        + crate::gl!(record.losses) as i32
        + crate::gl!(record.draws) as i32
}
fn FindLinkBattleRecord(
    records: crate::global::Loan<'_, LinkBattleRecord>,
    name: crate::global::Loan<'_, u8>,
    trainerId: u16,
) -> i32 {
    for i in 0..LINK_B_RECORDS_COUNT {
        if StringCompareN(
            crate::global::Loan::to(crate::gl!(&(records.at(i).r()).name[0])).rom(),
            name.rom(),
            PLAYER_NAME_LENGTH as u32,
        ) == 0
            && (*records.at(i)).trainerId == trainerId
        {
            return i;
        }
    }
    LINK_B_RECORDS_COUNT
}
fn SortLinkBattleRecords(records: &crate::global::Global<LinkBattleRecords>) {
    let mut j: i32 = 0;
    let mut i: i32 = 4;
    while i > 0 {
        j = i - 1;
        while j >= 0 {
            let totalBattlesI: i32 =
                GetLinkBattleRecordTotalBattles(crate::gl!(&records.entries[i]));
            let totalBattlesJ: i32 =
                GetLinkBattleRecordTotalBattles(crate::gl!(&records.entries[j]));
            if totalBattlesI > totalBattlesJ {
                let temp1: LinkBattleRecord = crate::gl!(records.entries[i]);
                crate::gl!(records.entries[i] = crate::gl!(records.entries[j]));
                crate::gl!(records.entries[j] = temp1);
                let temp2: u8 = crate::gl!(records.languages[i]);
                crate::gl!(records.languages[i] = crate::gl!(records.languages[j]));
                crate::gl!(records.languages[j] = temp2);
            }
            j -= 1;
        }
        i -= 1;
    }
}
fn UpdateLinkBattleRecord(record: &crate::global::Global<LinkBattleRecord>, battleOutcome: i32) {
    match battleOutcome {
        1 => {
            crate::gl!(record.wins += 1);
            if crate::gl!(record.wins) > 9999 {
                crate::gl!(record.wins = 9999);
            }
        }
        2 => {
            crate::gl!(record.losses += 1);
            if crate::gl!(record.losses) > 9999 {
                crate::gl!(record.losses = 9999);
            }
        }
        3 => {
            crate::gl!(record.draws += 1);
            if crate::gl!(record.draws) > 9999 {
                crate::gl!(record.draws = 9999);
            }
        }
        _ => {}
    }
}
fn UpdateLinkBattleGameStats(battleOutcome: i32) {
    let mut stat: u8 = 0;
    match battleOutcome {
        1 => {
            stat = GAME_STAT_LINK_BATTLE_WINS;
        }
        2 => {
            stat = GAME_STAT_LINK_BATTLE_LOSSES;
        }
        3 => {
            stat = GAME_STAT_LINK_BATTLE_DRAWS;
        }
        _ => {
            return;
        }
    }
    if GetGameStat(stat) < 9999 {
        IncrementGameStat(stat);
    }
}
fn UpdateLinkBattleRecords(
    records: &crate::global::Global<LinkBattleRecords>,
    name: crate::global::Loan<'_, u8>,
    trainerId: u16,
    battleOutcome: i32,
    battler: u8,
) {
    UpdateLinkBattleGameStats(battleOutcome);
    SortLinkBattleRecords(records);
    let mut index: i32 = FindLinkBattleRecord(
        crate::global::Loan::to(crate::gl!(&records.entries[0])),
        name,
        trainerId,
    );
    if index == LINK_B_RECORDS_COUNT {
        index = 4;
        ClearLinkBattleRecord(crate::global::Loan::to(crate::gl!(&records.entries[index])));
        StringCopyN(
            crate::global::Loan::to(crate::gl!(&records.entries[index].name[0])),
            name.rom(),
            PLAYER_NAME_LENGTH as u8,
        );
        crate::gl!(records.entries[index].trainerId = trainerId);
        crate::gl!(records.languages[index] = crate::gl!(gLinkPlayers[battler].language) as u8);
    }
    UpdateLinkBattleRecord(crate::gl!(&records.entries[index]), battleOutcome);
    SortLinkBattleRecords(records);
}
#[unsafe(no_mangle)]
pub fn ClearPlayerLinkBattleRecords() {
    ClearLinkBattleRecords(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).linkBattleRecords.entries[0]
    )));
}
fn IncTrainerCardWins(battler: i32) {
    let mut wins: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTrainerCards[battler].linkBattleWins));
    *wins += 1;
    if *wins > 9999 {
        *wins = 9999;
    }
}
fn IncTrainerCardLosses(battler: i32) {
    let mut losses: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTrainerCards[battler].linkBattleLosses));
    *losses += 1;
    if *losses > 9999 {
        *losses = 9999;
    }
}
fn UpdateTrainerCardWinsLosses(battler: i32) {
    match gBattleOutcome.get() {
        B_OUTCOME_WON => {
            IncTrainerCardWins(battler ^ 1);
            IncTrainerCardLosses(battler);
        }
        B_OUTCOME_LOST => {
            IncTrainerCardLosses(battler ^ 1);
            IncTrainerCardWins(battler);
        }
        _ => {}
    }
}
pub fn UpdatePlayerLinkBattleRecords(battler: i32) {
    if InUnionRoom() != TRUE as u32 {
        UpdateTrainerCardWinsLosses(battler);
        UpdateLinkBattleRecords(
            crate::gl!(&(crate::save_blocks::save1()).linkBattleRecords),
            crate::global::Loan::to(crate::gl!(&gTrainerCards[battler].playerName[0])),
            crate::gl!(gTrainerCards[battler].trainerId),
            gBattleOutcome.get() as i32,
            battler as u8,
        );
    }
}
fn PrintLinkBattleWinsLossesDraws(records: &crate::global::Global<LinkBattleRecord>) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetGameStat(GAME_STAT_LINK_BATTLE_WINS) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        4,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        GetGameStat(GAME_STAT_LINK_BATTLE_LOSSES) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        4,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        GetGameStat(GAME_STAT_LINK_BATTLE_DRAWS) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_TotalRecordWLD),
    );
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        0xD0,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x as u8,
        0x11,
        0,
        None,
    );
}
fn PrintLinkBattleRecord(record: &crate::global::Global<LinkBattleRecord>, y: u8, language: i32) {
    if crate::gl!(record.wins) == 0
        && crate::gl!(record.losses) == 0
        && crate::gl!(record.draws) == 0
    {
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Link::first(&sText_DashesNoPlayer),
            8,
            y * 8 + 1,
            0,
            None,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Link::first(&sText_DashesNoScore),
            80,
            y * 8 + 1,
            0,
            None,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Link::first(&sText_DashesNoScore),
            128,
            y * 8 + 1,
            0,
            None,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Link::first(&sText_DashesNoScore),
            176,
            y * 8 + 1,
            0,
            None,
        );
    } else {
        StringFillWithTerminator(crate::global::Loan::to(crate::gl!(&gStringVar1[0])), 8);
        StringCopyN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::View::of_cell(crate::gl!(&record.name[0])),
            7,
        );
        ConvertInternationalString(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            language as u8,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            8,
            y * 8 + 1,
            0,
            None,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!(record.wins) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            4,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            80,
            y * 8 + 1,
            0,
            None,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!(record.losses) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            4,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            128,
            y * 8 + 1,
            0,
            None,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!(record.draws) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            4,
        );
        AddTextPrinterParameterized(
            gRecordsWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            176,
            y * 8 + 1,
            0,
            None,
        );
    }
}
#[unsafe(no_mangle)]
pub fn ShowLinkBattleRecords() {
    gRecordsWindowId.set(AddWindow(&*sLinkBattleRecordsWindow) as u8);
    DrawStdWindowFrame(gRecordsWindowId.get(), FALSE);
    FillWindowPixelBuffer(gRecordsWindowId.get(), 17);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_PlayersBattleResults),
    );
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        208,
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x as u8,
        1,
        0,
        None,
    );
    PrintLinkBattleWinsLossesDraws(crate::gl!(
        &(crate::save_blocks::save1()).linkBattleRecords.entries[0]
    ));
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_WinLoseDraw),
    );
    AddTextPrinterParameterized(
        gRecordsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        41,
        0,
        None,
    );
    for i in 0..LINK_B_RECORDS_COUNT {
        PrintLinkBattleRecord(
            crate::gl!(&(crate::save_blocks::save1()).linkBattleRecords.entries[i]),
            7 + i as u8 * 2,
            crate::gl!((crate::save_blocks::save1()).linkBattleRecords.languages[i]) as i32,
        );
    }
    PutWindowTilemap(gRecordsWindowId.get());
    CopyWindowToVram(gRecordsWindowId.get(), COPYWIN_FULL);
}
#[unsafe(no_mangle)]
pub fn RemoveRecordsWindow() {
    ClearStdWindowAndFrame(gRecordsWindowId.get(), FALSE);
    RemoveWindow(gRecordsWindowId.get());
}
pub(crate) fn Task_TrainerHillWaitForPaletteFade(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        task_set_func(taskId, Some(Task_CloseTrainerHillRecordsOnButton));
    }
}
pub(crate) fn Task_CloseTrainerHillRecordsOnButton(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        PlaySE(SE_SELECT);
        crate::gl!(task.func = Some(Task_BeginPaletteFade));
    }
}
pub(crate) fn Task_BeginPaletteFade(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
    task_set_func(taskId, Some(Task_ExitTrainerHillRecords));
}
pub(crate) fn Task_ExitTrainerHillRecords(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
        Free(crate::gl!(sTilemapBuffer).cast());
        RemoveTrainerHillRecordsWindow(0);
        FreeAllWindowBuffers();
        DestroyTask(taskId);
    }
}
fn RemoveTrainerHillRecordsWindow(windowId: u8) {
    FillWindowPixelBuffer(windowId, 0);
    ClearWindowTilemap(windowId);
    CopyWindowToVram(windowId, COPYWIN_GFX);
    RemoveWindow(windowId);
}
fn ClearVramOamPlttRegs() {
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
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG2HOFS, 0);
    SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
    SetGpuReg(REG_OFFSET_BG3HOFS, 0);
    SetGpuReg(REG_OFFSET_BG3VOFS, 0);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
}
fn ClearTasksAndGraphicalStructs() {
    ScanlineEffect_Stop();
    ResetTasks();
    ResetSpriteData();
    ResetPaletteFade();
    FreeAllSpritePalettes();
}
fn ResetBgCoordinates() {
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
}
fn SetDispcntReg() {
    SetGpuReg(REG_OFFSET_DISPCNT, 2368);
}
fn LoadTrainerHillRecordsWindowGfx(bgId: u8) {
    LoadBgTiles(
        bgId,
        crate::global::Rom::of(&*sTrainerHillWindowTileset).cast(),
        192,
        0,
    );
    CopyToBgTilemapBufferRect(
        bgId,
        crate::global::Rom::of(&*sTrainerHillWindowTilemap).cast(),
        0,
        0,
        0x20,
        0x20,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTrainerHillWindowPalette)
            .link()
            .cast(),
        0,
        32,
    );
}
pub(crate) fn VblankCB_TrainerHillRecords() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn MainCB2_TrainerHillRecords() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
#[unsafe(no_mangle)]
pub fn ShowTrainerHillRecords() {
    SetVBlankCallback(None);
    SetMainCallback2(Some(CB2_ShowTrainerHillRecords));
}
pub(crate) fn CB2_ShowTrainerHillRecords() {
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankCallback(None);
            ClearVramOamPlttRegs();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ClearTasksAndGraphicalStructs();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            crate::gl!(sTilemapBuffer = crate::global::Link::<u8>::alloc_zeroed(BG_SCREEN_SIZE));
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(
                0,
                crate::global::Link::first(&sTrainerHillRecordsBgTemplates),
                2,
            );
            SetBgTilemapBuffer(3, crate::gl!(sTilemapBuffer).cast());
            ResetBgCoordinates();
            crate::gl!(gMain.state += 1);
        }
        3 => {
            LoadTrainerHillRecordsWindowGfx(3);
            LoadPalette((GetTextWindowPalette(0)).cast(), 240, 32);
            crate::gl!(gMain.state += 1);
        }
        4 => {
            if IsDma3ManagerBusyWithBgCopy() != TRUE {
                ShowBg(0);
                ShowBg(3);
                CopyBgTilemapBufferToVram(3);
                crate::gl!(gMain.state += 1);
            }
        }
        5 => {
            InitWindows(crate::global::Rom::of(
                &sTrainerHillRecordsWindowTemplates[0],
            ));
            DeactivateAllTextPrinters();
            crate::gl!(gMain.state += 1);
        }
        6 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            SetDispcntReg();
            SetVBlankCallback(Some(VblankCB_TrainerHillRecords));
            PrintOnTrainerHillRecordsWindow();
            CreateTask(Some(Task_TrainerHillWaitForPaletteFade), 8);
            SetMainCallback2(Some(MainCB2_TrainerHillRecords));
            crate::gl!(gMain.state = 0);
        }
        _ => {}
    }
}
