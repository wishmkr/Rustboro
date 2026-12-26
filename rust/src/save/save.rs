//! Translated from `src/save.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_flash::{
    EraseFlashSector, ProgramFlashByte, ProgramFlashSectorAndVerify, ReadFlash,
};
use crate::agb_main::gSoftResetDisabled;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::fieldmap::SaveMapView;
use crate::link::{IsLinkTaskFinished, SetLinkStandbyCallback};
use crate::load_save::{
    ClearContinueGameWarpStatus2, CopyPartyAndObjectsFromSave, CopyPartyAndObjectsToSave,
    SetContinueGameWarpStatusToDynamicWarp, gFlashMemoryPresent,
};
use crate::load_save::{gSaveBlock1Ptr, gSaveBlock2Ptr};
use crate::overworld::{GetGameStat, IncrementGameStat};
use crate::save_failed_screen::DoSaveFailedScreen;
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::trainer_hill::gTrainerHillVBlankCounter;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sSaveSlotLayout

/// `__typeof__(sSaveSlotLayout[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sSaveSlotLayout_0_t {
    pub offset: u16,
    pub size: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sSaveSlotLayout_0_t {}

unsafe impl Sync for sSaveSlotLayout_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sSaveSlotLayout_0_t>() == 4);
    assert!(offset_of!(sSaveSlotLayout_0_t, offset) == 0);
    assert!(offset_of!(sSaveSlotLayout_0_t, size) == 2);
};

static sSaveSlotLayout: Table<CArray<sSaveSlotLayout_0_t, 14>> =
    Table((&raw const crate::data::save::sSaveSlotLayout).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gLastWrittenSector: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gLastSaveCounter: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gLastKnownGoodSector: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gDamagedSaveSectors: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveCounter: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gReadWriteSector: crate::global::Slot<SaveSector> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gIncrementalSectorId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveUnusedVar: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveFileStatus: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gGameContinueCallback: crate::global::Global<Option<fn()>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gRamSaveSectorLocations: crate::global::Global<CArray<SaveSectorLocation, 14>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveUnusedVar2: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveAttemptStatus: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSaveDataBuffer: crate::global::Global<SaveSector> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnusedVar: crate::global::Global<u8> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
pub fn ClearSaveData() {
    for i in 0..16u16 {
        EraseFlashSector
            .get()
            .unwrap_or_else(|| crate::c::missing())(i);
        EraseFlashSector
            .get()
            .unwrap_or_else(|| crate::c::missing())(i + 16);
    }
}
#[unsafe(no_mangle)]
pub fn Save_ResetSaveCounters() {
    gSaveCounter.set(0);
    gLastWrittenSector.set(0);
    gDamagedSaveSectors.set(0);
}
fn SetDamagedSectorBits(op: u8, sectorId: u8) -> u32 {
    let mut retVal: u32 = FALSE as u32;
    match op {
        ENABLE => {
            {
                let rhs = shl_i32(1, sectorId as u32) as u32;
                gDamagedSaveSectors.set(gDamagedSaveSectors.get() | rhs)
            };
        }
        DISABLE => {
            {
                let rhs = !(shl_i32(1, sectorId as u32) as u32);
                gDamagedSaveSectors.set(gDamagedSaveSectors.get() & rhs)
            };
        }
        CHECK if gDamagedSaveSectors.get() & shl_i32(1, sectorId as u32) as u32 != 0 => {
            retVal = TRUE as u32;
        }
        _ => {}
    }
    retVal
}
fn WriteSaveSectorOrSlot(
    sectorId: u16,
    locations: &crate::global::Global<SaveSectorLocation>,
) -> u8 {
    let mut status: u32 = 0;
    gReadWriteSector.point_at(crate::gl!(&gSaveDataBuffer));
    if sectorId != FULL_SAVE_SLOT {
        status = HandleWriteSector(sectorId, crate::global::Loan::to(locations)) as u32;
    } else {
        gLastKnownGoodSector.set(gLastWrittenSector.get());
        gLastSaveCounter.set(gSaveCounter.get());
        gLastWrittenSector.set(gLastWrittenSector.get() + 1);
        gLastWrittenSector.set((gLastWrittenSector.get() as i32 % 14) as u16);
        gSaveCounter.set(gSaveCounter.get() + 1);
        status = SAVE_STATUS_OK as u32;
        for i in 0..NUM_SECTORS_PER_SLOT {
            HandleWriteSector(i, crate::global::Loan::to(locations));
        }
        if gDamagedSaveSectors.get() != 0 {
            status = SAVE_STATUS_ERROR as u32;
            gLastWrittenSector.set(gLastKnownGoodSector.get());
            gSaveCounter.set(gLastSaveCounter.get());
        }
    }
    status as u8
}
fn HandleWriteSector(sectorId: u16, locations: crate::global::Loan<'_, SaveSectorLocation>) -> u8 {
    let mut data: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut size: u16 = 0;
    let mut sector: u16 = sectorId + gLastWrittenSector.get();
    sector = (sector as i32 % 14) as u16;
    sector += NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    data = (*locations.at(sectorId)).data;
    size = (*locations.at(sectorId)).size;
    let mut i: u16 = 0;
    while i < SECTOR_SIZE as u16 {
        *gReadWriteSector.link().cast::<u8>().at(i) = 0;
        i += 1;
    }
    crate::gl!((gReadWriteSector.r()).id = sectorId);
    crate::gl!((gReadWriteSector.r()).signature = SECTOR_SIGNATURE);
    crate::gl!((gReadWriteSector.r()).counter = gSaveCounter.get());
    for i in 0..size {
        crate::gl!((gReadWriteSector.r()).data[i] = *data.at(i));
    }
    crate::gl!((gReadWriteSector.r()).checksum = CalculateChecksum(data.cast(), size));
    TryWriteSector(
        sector as u8,
        crate::global::Loan::to(crate::gl!(&(gReadWriteSector.r()).data[0])),
    )
}
fn HandleWriteSectorNBytes(sectorId: u8, data: crate::global::Loan<'_, u8>, size: u16) -> u8 {
    let mut sector: crate::global::Loan<'_, SaveSector> =
        crate::global::Loan::to(crate::gl!(&gSaveDataBuffer));
    let mut i: u16 = 0;
    while i < SECTOR_SIZE as u16 {
        *sector.cast::<u8>().at(i) = 0;
        i += 1;
    }
    (*sector).signature = SECTOR_SIGNATURE;
    for i in 0..size {
        (*sector).data[i] = *data.at(i);
    }
    (*sector).id = CalculateChecksum(data.cast(), size);
    TryWriteSector(
        sectorId,
        crate::global::Loan::to(crate::gl!(&(sector.r()).data[0])),
    )
}
fn TryWriteSector(sector: u8, data: crate::global::Loan<'_, u8>) -> u8 {
    if ProgramFlashSectorAndVerify(sector as u16, data.ptr()) != 0 {
        SetDamagedSectorBits(ENABLE, sector);
        return SAVE_STATUS_ERROR;
    } else {
        SetDamagedSectorBits(DISABLE, sector);
        return SAVE_STATUS_OK;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn RestoreSaveBackupVarsAndIncrement(locations: &crate::global::Global<SaveSectorLocation>) -> u32 {
    gReadWriteSector.point_at(crate::gl!(&gSaveDataBuffer));
    gLastKnownGoodSector.set(gLastWrittenSector.get());
    gLastSaveCounter.set(gSaveCounter.get());
    gLastWrittenSector.set(gLastWrittenSector.get() + 1);
    gLastWrittenSector.set((gLastWrittenSector.get() as i32 % 14) as u16);
    gSaveCounter.set(gSaveCounter.get() + 1);
    gIncrementalSectorId.set(0);
    gDamagedSaveSectors.set(0);
    0
}
fn RestoreSaveBackupVars(locations: &crate::global::Global<SaveSectorLocation>) -> u32 {
    gReadWriteSector.point_at(crate::gl!(&gSaveDataBuffer));
    gLastKnownGoodSector.set(gLastWrittenSector.get());
    gLastSaveCounter.set(gSaveCounter.get());
    gIncrementalSectorId.set(0);
    gDamagedSaveSectors.set(0);
    0
}
fn HandleWriteIncrementalSector(
    numSectors: u16,
    locations: &crate::global::Global<SaveSectorLocation>,
) -> u8 {
    let mut status: u8 = 0;
    if (gIncrementalSectorId.get() as i32) < numSectors as i32 - 1 {
        status = SAVE_STATUS_OK;
        HandleWriteSector(
            gIncrementalSectorId.get(),
            crate::global::Loan::to(locations),
        );
        gIncrementalSectorId.set(gIncrementalSectorId.get() + 1);
        if gDamagedSaveSectors.get() != 0 {
            status = SAVE_STATUS_ERROR;
            gLastWrittenSector.set(gLastKnownGoodSector.get());
            gSaveCounter.set(gLastSaveCounter.get());
        }
    } else {
        status = SAVE_STATUS_ERROR;
    }
    status
}
fn HandleReplaceSectorAndVerify(
    sectorId: u16,
    locations: &crate::global::Global<SaveSectorLocation>,
) -> u8 {
    let mut status: u8 = SAVE_STATUS_OK;
    HandleReplaceSector(sectorId - 1, crate::global::Loan::to(locations));
    if gDamagedSaveSectors.get() != 0 {
        status = SAVE_STATUS_ERROR;
        gLastWrittenSector.set(gLastKnownGoodSector.get());
        gSaveCounter.set(gLastSaveCounter.get());
    }
    status
}
fn HandleReplaceSector(
    sectorId: u16,
    locations: crate::global::Loan<'_, SaveSectorLocation>,
) -> u8 {
    let mut data: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut size: u16 = 0;
    let mut sector: u16 = sectorId + gLastWrittenSector.get();
    sector = (sector as i32 % 14) as u16;
    sector += NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    data = (*locations.at(sectorId)).data;
    size = (*locations.at(sectorId)).size;
    for i in 0..(SECTOR_SIZE as u16) {
        *gReadWriteSector.link().cast::<u8>().at(i) = 0;
    }
    crate::gl!((gReadWriteSector.r()).id = sectorId);
    crate::gl!((gReadWriteSector.r()).signature = SECTOR_SIGNATURE);
    crate::gl!((gReadWriteSector.r()).counter = gSaveCounter.get());
    for i in 0..size {
        crate::gl!((gReadWriteSector.r()).data[i] = *data.at(i));
    }
    crate::gl!((gReadWriteSector.r()).checksum = CalculateChecksum(data.cast(), size));
    EraseFlashSector
        .get()
        .unwrap_or_else(|| crate::c::missing())(sector);
    let mut status: u8 = SAVE_STATUS_OK;
    let mut i: u16 = 0;
    while i < 4088 {
        if ProgramFlashByte
            .get()
            .unwrap_or_else(|| crate::c::missing())(
            sector,
            i as u32,
            *gReadWriteSector.link().cast::<u8>().at(i),
        ) != 0
        {
            status = SAVE_STATUS_ERROR;
            break;
        }
        i += 1;
    }
    if status == SAVE_STATUS_ERROR {
        SetDamagedSectorBits(ENABLE, sector as u8);
        return SAVE_STATUS_ERROR;
    } else {
        status = SAVE_STATUS_OK;
        for i in 0..7u16 {
            if ProgramFlashByte
                .get()
                .unwrap_or_else(|| crate::c::missing())(
                sector,
                4089 + i as u32,
                *gReadWriteSector.link().cast::<u8>().at(4089 + i as u32),
            ) != 0
            {
                status = SAVE_STATUS_ERROR;
                break;
            }
        }
        if status == SAVE_STATUS_ERROR {
            SetDamagedSectorBits(ENABLE, sector as u8);
            return SAVE_STATUS_ERROR;
        } else {
            SetDamagedSectorBits(DISABLE, sector as u8);
            return SAVE_STATUS_OK;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn WriteSectorSignatureByte_NoOffset(
    sectorId: u16,
    locations: &crate::global::Global<SaveSectorLocation>,
) -> u8 {
    let mut sector: u16 = sectorId + gLastWrittenSector.get();
    sector = (sector as i32 % 14) as u16;
    sector += NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    if ProgramFlashByte
        .get()
        .unwrap_or_else(|| crate::c::missing())(sector, 4088, 37)
        != 0
    {
        SetDamagedSectorBits(ENABLE, sector as u8);
        gLastWrittenSector.set(gLastKnownGoodSector.get());
        gSaveCounter.set(gLastSaveCounter.get());
        return SAVE_STATUS_ERROR;
    } else {
        SetDamagedSectorBits(DISABLE, sector as u8);
        return SAVE_STATUS_OK;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CopySectorSignatureByte(
    sectorId: u16,
    locations: &crate::global::Global<SaveSectorLocation>,
) -> u8 {
    let mut sector: u16 = sectorId + gLastWrittenSector.get() - 1;
    sector = (sector as i32 % 14) as u16;
    sector += NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    if ProgramFlashByte
        .get()
        .unwrap_or_else(|| crate::c::missing())(
        sector,
        4088,
        *gReadWriteSector.link().cast::<u8>().at(4088),
    ) != 0
    {
        SetDamagedSectorBits(ENABLE, sector as u8);
        gLastWrittenSector.set(gLastKnownGoodSector.get());
        gSaveCounter.set(gLastSaveCounter.get());
        return SAVE_STATUS_ERROR;
    } else {
        SetDamagedSectorBits(DISABLE, sector as u8);
        return SAVE_STATUS_OK;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn WriteSectorSignatureByte(
    sectorId: u16,
    locations: &crate::global::Global<SaveSectorLocation>,
) -> u8 {
    let mut sector: u16 = sectorId + gLastWrittenSector.get() - 1;
    sector = (sector as i32 % 14) as u16;
    sector += NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    if ProgramFlashByte
        .get()
        .unwrap_or_else(|| crate::c::missing())(sector, 4088, 37)
        != 0
    {
        SetDamagedSectorBits(ENABLE, sector as u8);
        gLastWrittenSector.set(gLastKnownGoodSector.get());
        gSaveCounter.set(gLastSaveCounter.get());
        return SAVE_STATUS_ERROR;
    } else {
        SetDamagedSectorBits(DISABLE, sector as u8);
        return SAVE_STATUS_OK;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TryLoadSaveSlot(sectorId: u16, locations: &crate::global::Global<SaveSectorLocation>) -> u8 {
    let mut status: u8 = 0;
    gReadWriteSector.point_at(crate::gl!(&gSaveDataBuffer));
    if sectorId != FULL_SAVE_SLOT {
        status = SAVE_STATUS_ERROR;
    } else {
        status = GetSaveValidStatus(crate::global::Loan::to(locations));
        CopySaveSlotData(FULL_SAVE_SLOT, crate::global::Loan::to(locations));
    }
    status
}
fn CopySaveSlotData(sectorId: u16, locations: crate::global::Loan<'_, SaveSectorLocation>) -> u8 {
    let mut checksum: u16 = 0;
    let slotOffset: u16 = NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    let mut id: u16 = 0;
    for i in 0..NUM_SECTORS_PER_SLOT {
        ReadFlashSector(i as u8 + slotOffset as u8, gReadWriteSector.r());
        id = crate::gl!((gReadWriteSector.r()).id);
        if id == 0 {
            gLastWrittenSector.set(i);
        }
        checksum = CalculateChecksum(
            crate::global::Loan::to(crate::gl!(&(gReadWriteSector.r()).data[0])).cast(),
            (*locations.at(id)).size,
        );
        if crate::gl!((gReadWriteSector.r()).signature) == SECTOR_SIGNATURE
            && crate::gl!((gReadWriteSector.r()).checksum) == checksum
        {
            let mut j: u16 = 0;
            while j < (*locations.at(id)).size {
                *(*locations.at(id)).data.at(j) = crate::gl!((gReadWriteSector.r()).data[j]);
                j += 1;
            }
        }
    }
    SAVE_STATUS_OK
}
fn GetSaveValidStatus(locations: crate::global::Loan<'_, SaveSectorLocation>) -> u8 {
    let mut checksum: u16 = 0;
    let mut saveSlot1Counter: u32 = 0;
    let mut saveSlot2Counter: u32 = 0;
    let mut validSectorFlags: u32 = 0;
    let mut signatureValid: u8 = FALSE;
    let mut saveSlot1Status: u8 = 0;
    let mut saveSlot2Status: u8 = 0;
    let mut i: u16 = 0;
    while i < NUM_SECTORS_PER_SLOT {
        ReadFlashSector(i as u8, gReadWriteSector.r());
        if crate::gl!((gReadWriteSector.r()).signature) == SECTOR_SIGNATURE {
            signatureValid = TRUE;
            checksum = CalculateChecksum(
                crate::global::Loan::to(crate::gl!(&(gReadWriteSector.r()).data[0])).cast(),
                (*locations.at(crate::gl!((gReadWriteSector.r()).id))).size,
            );
            if crate::gl!((gReadWriteSector.r()).checksum) == checksum {
                saveSlot1Counter = crate::gl!((gReadWriteSector.r()).counter);
                validSectorFlags |= shl_i32(1, crate::gl!((gReadWriteSector.r()).id) as u32) as u32;
            }
        }
        i += 1;
    }
    if signatureValid != 0 {
        if validSectorFlags == 16383 {
            saveSlot1Status = SAVE_STATUS_OK;
        } else {
            saveSlot1Status = SAVE_STATUS_ERROR;
        }
    } else {
        saveSlot1Status = SAVE_STATUS_EMPTY;
    }
    validSectorFlags = 0;
    signatureValid = FALSE;
    for i in 0..NUM_SECTORS_PER_SLOT {
        ReadFlashSector(i as u8 + NUM_SECTORS_PER_SLOT as u8, gReadWriteSector.r());
        if crate::gl!((gReadWriteSector.r()).signature) == SECTOR_SIGNATURE {
            signatureValid = TRUE;
            checksum = CalculateChecksum(
                crate::global::Loan::to(crate::gl!(&(gReadWriteSector.r()).data[0])).cast(),
                (*locations.at(crate::gl!((gReadWriteSector.r()).id))).size,
            );
            if crate::gl!((gReadWriteSector.r()).checksum) == checksum {
                saveSlot2Counter = crate::gl!((gReadWriteSector.r()).counter);
                validSectorFlags |= shl_i32(1, crate::gl!((gReadWriteSector.r()).id) as u32) as u32;
            }
        }
    }
    if signatureValid != 0 {
        if validSectorFlags == 16383 {
            saveSlot2Status = SAVE_STATUS_OK;
        } else {
            saveSlot2Status = SAVE_STATUS_ERROR;
        }
    } else {
        saveSlot2Status = SAVE_STATUS_EMPTY;
    }
    if saveSlot1Status == SAVE_STATUS_OK && saveSlot2Status == SAVE_STATUS_OK {
        if saveSlot1Counter == 0xffffffff && saveSlot2Counter == 0
            || saveSlot1Counter == 0 && saveSlot2Counter == 0xffffffff
        {
            if saveSlot1Counter + 1 < saveSlot2Counter + 1 {
                gSaveCounter.set(saveSlot2Counter);
            } else {
                gSaveCounter.set(saveSlot1Counter);
            }
        } else {
            if saveSlot1Counter < saveSlot2Counter {
                gSaveCounter.set(saveSlot2Counter);
            } else {
                gSaveCounter.set(saveSlot1Counter);
            }
        }
        return SAVE_STATUS_OK;
    }
    if saveSlot1Status == SAVE_STATUS_OK {
        gSaveCounter.set(saveSlot1Counter);
        if saveSlot2Status == SAVE_STATUS_ERROR {
            return SAVE_STATUS_ERROR;
        }
        return 1;
    }
    if saveSlot2Status == SAVE_STATUS_OK {
        gSaveCounter.set(saveSlot2Counter);
        if saveSlot1Status == SAVE_STATUS_ERROR {
            return SAVE_STATUS_ERROR;
        }
        return 1;
    }
    if saveSlot1Status == SAVE_STATUS_EMPTY && saveSlot2Status == SAVE_STATUS_EMPTY {
        gSaveCounter.set(0);
        gLastWrittenSector.set(0);
        return SAVE_STATUS_EMPTY;
    }
    gSaveCounter.set(0);
    gLastWrittenSector.set(0);
    SAVE_STATUS_CORRUPT as u8
}
fn TryLoadSaveSector(sectorId: u8, data: crate::global::Loan<'_, u8>, size: u16) -> u8 {
    let sector: &crate::global::Global<SaveSector> = crate::gl!(&gSaveDataBuffer);
    ReadFlashSector(sectorId, sector);
    if crate::gl!(sector.signature) == SECTOR_SIGNATURE {
        let checksum: u16 = CalculateChecksum(
            crate::global::Loan::to(crate::gl!(&sector.data[0])).cast(),
            size,
        );
        if crate::gl!(sector.id) == checksum {
            for i in 0..size {
                *data.at(i) = crate::gl!(sector.data[i]);
            }
            return SAVE_STATUS_OK;
        } else {
            return SAVE_STATUS_CORRUPT as u8;
        }
    } else {
        return SAVE_STATUS_EMPTY;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ReadFlashSector(sectorId: u8, sector: &crate::global::Global<SaveSector>) -> u8 {
    ReadFlash(
        sectorId as u16,
        0,
        crate::gl!(&raw sector.data[0]),
        SECTOR_SIZE,
    );
    TRUE
}
fn CalculateChecksum(mut data: crate::global::Loan<'_, u8>, size: u16) -> u16 {
    let mut checksum: u32 = 0;
    let mut i: u16 = 0;
    while (i as i32) < size as i32 / 4 {
        checksum += *data.cast::<u32>();
        data = data.cast::<u8>().at(4).cast();
        i += 1;
    }
    (checksum >> 16) as u16 + checksum as u16
}
fn UpdateSaveAddresses() {
    let mut i: i32 = SECTOR_ID_SAVEBLOCK2 as i32;
    crate::gl!(
        gRamSaveSectorLocations[i].data = {
            gSaveBlock2Ptr
                .link()
                .cast::<u8>()
                .at(sSaveSlotLayout[i].offset)
                .cast()
        }
    );
    crate::gl!(gRamSaveSectorLocations[i].size = sSaveSlotLayout[i].size);
    i = SECTOR_ID_SAVEBLOCK1_START;
    while i <= SECTOR_ID_SAVEBLOCK1_END as i32 {
        crate::gl!(
            gRamSaveSectorLocations[i].data = {
                gSaveBlock1Ptr
                    .link()
                    .cast::<u8>()
                    .at(sSaveSlotLayout[i].offset)
                    .cast()
            }
        );
        crate::gl!(gRamSaveSectorLocations[i].size = sSaveSlotLayout[i].size);
        i += 1;
    }
    while i <= SECTOR_ID_PKMN_STORAGE_END {
        crate::gl!(
            gRamSaveSectorLocations[i].data = {
                crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
                    .cast::<crate::global::Link<u8>>()
                    .read()
                    .at(sSaveSlotLayout[i].offset)
                    .cast()
            }
        );
        crate::gl!(gRamSaveSectorLocations[i].size = sSaveSlotLayout[i].size);
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn HandleSavingData(saveType: u8) -> u8 {
    let mut i: u8 = 0;
    let backupVar: crate::global::Loan<'_, u32> = crate::gl!(gTrainerHillVBlankCounter);
    let mut tempAddr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    crate::gl!(gTrainerHillVBlankCounter = crate::global::Link::NULL);
    UpdateSaveAddresses();
    'l1: {
        let sw1: u8 = saveType;
        let matched = sw1 == SAVE_HALL_OF_FAME_ERASE_BEFORE
            || sw1 == SAVE_HALL_OF_FAME
            || sw1 == SAVE_NORMAL
            || sw1 == SAVE_LINK
            || sw1 == SAVE_EREADER
            || sw1 == SAVE_OVERWRITE_DIFFERENT_FILE;
        let mut fall = false;
        if sw1 == SAVE_HALL_OF_FAME_ERASE_BEFORE {
            fall = true;
            for i in SECTOR_ID_HOF_1..SECTORS_COUNT {
                EraseFlashSector
                    .get()
                    .unwrap_or_else(|| crate::c::missing())(i as u16);
            }
        }
        if fall || sw1 == SAVE_HALL_OF_FAME {
            if GetGameStat(GAME_STAT_ENTERED_HOF) < 999 {
                IncrementGameStat(GAME_STAT_ENTERED_HOF);
            }
            CopyPartyAndObjectsToSave();
            WriteSaveSectorOrSlot(FULL_SAVE_SLOT, crate::gl!(&gRamSaveSectorLocations[0]));
            tempAddr =
                crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0]));
            HandleWriteSectorNBytes(SECTOR_ID_HOF_1, tempAddr, SECTOR_DATA_SIZE);
            HandleWriteSectorNBytes(SECTOR_ID_HOF_2, tempAddr.at(3968), SECTOR_DATA_SIZE);
            break 'l1;
        }
        if sw1 == SAVE_NORMAL || !matched {
            CopyPartyAndObjectsToSave();
            WriteSaveSectorOrSlot(FULL_SAVE_SLOT, crate::gl!(&gRamSaveSectorLocations[0]));
            break 'l1;
        }
        if sw1 == SAVE_LINK || sw1 == SAVE_EREADER {
            CopyPartyAndObjectsToSave();
            i = SECTOR_ID_SAVEBLOCK2;
            while i <= SECTOR_ID_SAVEBLOCK1_END {
                HandleReplaceSector(
                    i as u16,
                    crate::global::Loan::to(crate::gl!(&gRamSaveSectorLocations[0])),
                );
                i += 1;
            }
            i = SECTOR_ID_SAVEBLOCK2;
            while i <= SECTOR_ID_SAVEBLOCK1_END {
                WriteSectorSignatureByte_NoOffset(
                    i as u16,
                    crate::gl!(&gRamSaveSectorLocations[0]),
                );
                i += 1;
            }
            break 'l1;
        }
        if sw1 == SAVE_OVERWRITE_DIFFERENT_FILE {
            for i in SECTOR_ID_HOF_1..SECTORS_COUNT {
                EraseFlashSector
                    .get()
                    .unwrap_or_else(|| crate::c::missing())(i as u16);
            }
            CopyPartyAndObjectsToSave();
            WriteSaveSectorOrSlot(FULL_SAVE_SLOT, crate::gl!(&gRamSaveSectorLocations[0]));
            break 'l1;
        }
    }
    crate::gl!(gTrainerHillVBlankCounter = backupVar);
    0
}
#[unsafe(no_mangle)]
pub fn TrySavingData(saveType: u8) -> u8 {
    if gFlashMemoryPresent.get() != TRUE as u32 {
        gSaveAttemptStatus.set(SAVE_STATUS_ERROR as u16);
        return SAVE_STATUS_ERROR;
    }
    HandleSavingData(saveType);
    if gDamagedSaveSectors.get() == 0 {
        gSaveAttemptStatus.set(SAVE_STATUS_OK as u16);
        return SAVE_STATUS_OK;
    } else {
        DoSaveFailedScreen(saveType);
        gSaveAttemptStatus.set(SAVE_STATUS_ERROR as u16);
        return SAVE_STATUS_ERROR;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn LinkFullSave_Init() -> u8 {
    if gFlashMemoryPresent.get() != TRUE as u32 {
        return TRUE;
    }
    UpdateSaveAddresses();
    CopyPartyAndObjectsToSave();
    RestoreSaveBackupVarsAndIncrement(crate::gl!(&gRamSaveSectorLocations[0]));
    FALSE
}
pub fn LinkFullSave_WriteSector() -> u8 {
    let status: u8 = HandleWriteIncrementalSector(
        NUM_SECTORS_PER_SLOT,
        crate::gl!(&gRamSaveSectorLocations[0]),
    );
    if gDamagedSaveSectors.get() != 0 {
        DoSaveFailedScreen(SAVE_NORMAL);
    }
    if status == SAVE_STATUS_ERROR {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn LinkFullSave_ReplaceLastSector() -> u8 {
    HandleReplaceSectorAndVerify(
        NUM_SECTORS_PER_SLOT,
        crate::gl!(&gRamSaveSectorLocations[0]),
    );
    if gDamagedSaveSectors.get() != 0 {
        DoSaveFailedScreen(SAVE_NORMAL);
    }
    FALSE
}
pub fn LinkFullSave_SetLastSectorSignature() -> u8 {
    CopySectorSignatureByte(
        NUM_SECTORS_PER_SLOT,
        crate::gl!(&gRamSaveSectorLocations[0]),
    );
    if gDamagedSaveSectors.get() != 0 {
        DoSaveFailedScreen(SAVE_NORMAL);
    }
    FALSE
}
pub fn WriteSaveBlock2() -> u8 {
    if gFlashMemoryPresent.get() != TRUE as u32 {
        return TRUE;
    }
    UpdateSaveAddresses();
    CopyPartyAndObjectsToSave();
    RestoreSaveBackupVars(crate::gl!(&gRamSaveSectorLocations[0]));
    HandleReplaceSectorAndVerify(
        gIncrementalSectorId.get() + 1,
        crate::gl!(&gRamSaveSectorLocations[0]),
    );
    FALSE
}
pub fn WriteSaveBlock1Sector() -> u8 {
    let mut finished: u8 = FALSE;
    let sectorId: u16 = {
        gIncrementalSectorId.set(gIncrementalSectorId.get() + 1);
        gIncrementalSectorId.get()
    };
    if sectorId <= SECTOR_ID_SAVEBLOCK1_END as u16 {
        HandleReplaceSectorAndVerify(
            gIncrementalSectorId.get() + 1,
            crate::gl!(&gRamSaveSectorLocations[0]),
        );
        WriteSectorSignatureByte(sectorId, crate::gl!(&gRamSaveSectorLocations[0]));
    } else {
        WriteSectorSignatureByte(sectorId, crate::gl!(&gRamSaveSectorLocations[0]));
        finished = TRUE;
    }
    if gDamagedSaveSectors.get() != 0 {
        DoSaveFailedScreen(SAVE_LINK);
    }
    finished
}
#[unsafe(no_mangle)]
pub fn LoadGameSave(saveType: u8) -> u8 {
    let mut status: u8 = 0;
    if gFlashMemoryPresent.get() != TRUE as u32 {
        gSaveFileStatus.set(SAVE_STATUS_NO_FLASH);
        return SAVE_STATUS_ERROR;
    }
    UpdateSaveAddresses();
    match saveType {
        SAVE_HALL_OF_FAME => {
            status = TryLoadSaveSector(
                SECTOR_ID_HOF_1,
                crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])),
                SECTOR_DATA_SIZE,
            );
            if status == SAVE_STATUS_OK {
                status = TryLoadSaveSector(
                    SECTOR_ID_HOF_2,
                    crate::global::Loan::to(crate::gl!(
                        &(crate::global::decompression_buffer())[3968]
                    )),
                    SECTOR_DATA_SIZE,
                );
            }
        }
        _ => {
            status = TryLoadSaveSlot(FULL_SAVE_SLOT, crate::gl!(&gRamSaveSectorLocations[0]));
            CopyPartyAndObjectsFromSave();
            gSaveFileStatus.set(status as u16);
            crate::gl!(gGameContinueCallback = None);
        }
    }
    status
}
#[unsafe(no_mangle)]
pub fn GetSaveBlocksPointersBaseOffset() -> u16 {
    let sector: &crate::global::Global<SaveSector> = {
        gReadWriteSector.point_at(crate::gl!(&gSaveDataBuffer));
        gReadWriteSector.r()
    };
    if gFlashMemoryPresent.get() != TRUE as u32 {
        return 0;
    }
    UpdateSaveAddresses();
    GetSaveValidStatus(crate::global::Loan::to(crate::gl!(
        &gRamSaveSectorLocations[0]
    )));
    let slotOffset: u16 = NUM_SECTORS_PER_SLOT * (gSaveCounter.get() % 2) as u16;
    for i in 0..NUM_SECTORS_PER_SLOT {
        ReadFlashSector(i as u8 + slotOffset as u8, gReadWriteSector.r());
        if crate::gl!((gReadWriteSector.r()).id) == SECTOR_ID_SAVEBLOCK2 as u16 {
            return crate::gl!(sector.data[10]) as u16
                + crate::gl!(sector.data[11]) as u16
                + crate::gl!(sector.data[12]) as u16
                + crate::gl!(sector.data[13]) as u16;
        }
    }
    0
}
pub fn TryReadSpecialSaveSector(sector: u8, dst: crate::global::Loan<'_, u8>) -> u32 {
    if sector != SECTOR_ID_TRAINER_HILL && sector != SECTOR_ID_RECORDED_BATTLE {
        return SAVE_STATUS_ERROR as u32;
    }
    ReadFlash(
        sector as u16,
        0,
        crate::gl!(&raw gSaveDataBuffer) as *mut u8,
        SECTOR_SIZE,
    );
    if crate::global::Loan::to(crate::gl!(&gSaveDataBuffer.data[0]))
        .cast::<u32>()
        .read()
        != SPECIAL_SECTOR_SENTINEL
    {
        return SAVE_STATUS_ERROR as u32;
    }
    let mut i: i32 = 0;
    let size: i32 = 4091;
    let savData: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gSaveDataBuffer.data[4]));
    while i <= size {
        *dst.at(i) = *savData.at(i);
        i += 1;
    }
    SAVE_STATUS_OK as u32
}
pub fn TryWriteSpecialSaveSector(sector: u8, src: crate::global::Loan<'_, u8>) -> u32 {
    if sector != SECTOR_ID_TRAINER_HILL && sector != SECTOR_ID_RECORDED_BATTLE {
        return SAVE_STATUS_ERROR as u32;
    }
    let savDataBuffer: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gSaveDataBuffer)).cast();
    *savDataBuffer.cast::<u32>() = SPECIAL_SECTOR_SENTINEL;
    let mut i: i32 = 0;
    let size: i32 = 4091;
    let savData: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gSaveDataBuffer.data[4]));
    while i <= size {
        *savData.at(i) = *src.at(i);
        i += 1;
    }
    if ProgramFlashSectorAndVerify(sector as u16, savDataBuffer.ptr()) != 0 {
        return SAVE_STATUS_ERROR as u32;
    }
    SAVE_STATUS_OK as u32
}
pub fn Task_LinkFullSave(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            gSoftResetDisabled.set(TRUE);
            *data = 1;
        }
        1 => {
            SetLinkStandbyCallback();
            *data = 2;
        }
        2 => {
            if IsLinkTaskFinished() != 0 {
                if *data.at(2) == 0 {
                    SaveMapView();
                }
                *data = 3;
            }
        }
        3 => {
            if *data.at(2) == 0 {
                SetContinueGameWarpStatusToDynamicWarp();
            }
            LinkFullSave_Init();
            *data = 4;
        }
        4 => {
            if ({
                *data.at(1) += 1;
                *data.at(1)
            }) == 5
            {
                *data.at(1) = 0;
                *data = 5;
            }
        }
        5 => {
            if LinkFullSave_WriteSector() != 0 {
                *data = 6;
            } else {
                *data = 4;
            }
        }
        6 => {
            LinkFullSave_ReplaceLastSector();
            *data = 7;
        }
        7 => {
            if *data.at(2) == 0 {
                ClearContinueGameWarpStatus2();
            }
            SetLinkStandbyCallback();
            *data = 8;
        }
        8 => {
            if IsLinkTaskFinished() != 0 {
                LinkFullSave_SetLastSectorSignature();
                *data = 9;
            }
        }
        9 => {
            SetLinkStandbyCallback();
            *data = 10;
        }
        10 => {
            if IsLinkTaskFinished() != 0 {
                *data += 1;
            }
        }
        11 if ({
            *data.at(1) += 1;
            *data.at(1)
        }) > 5 =>
        {
            gSoftResetDisabled.set(FALSE);
            DestroyTask(taskId);
        }
        _ => {}
    }
}
