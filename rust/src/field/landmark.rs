//! Named places inside a map section ("FLOWER SHOP", "ABANDONED SHIP"...),
//! shown on the region map once their flag is set. Tables in `data/landmark.rs`.

use crate::data::landmark::sLandmarkLists;
use crate::event_data::FlagGet;

const MAPSEC_NONE: u8 = 0xd5;
const NO_FLAG: u16 = 0xffff;

/// `struct LandmarkList { u8 mapSection; u8 id; const struct Landmark *const *landmarks; }`
const LIST_SIZE: usize = 8;
const LIST_LANDMARKS: usize = 4;
/// `struct Landmark { const u8 *name; u16 flag; }`
const LANDMARK_FLAG: usize = 4;

fn list_entry(index: usize) -> crate::global::Rom<u8> {
    crate::global::Rom::<u8>::table(&sLandmarkLists).add(index * LIST_SIZE)
}

fn get_landmarks(map_section: u8, id: u8) -> *const *const u8 {
    let mut i = 0usize;
    loop {
        let section = { list_entry(i).get() };
        if section == MAPSEC_NONE {
            return core::ptr::null();
        }
        if section > map_section {
            return core::ptr::null();
        }
        if section == map_section {
            break;
        }
        i += 1;
    }
    while { list_entry(i).get() } == map_section {
        let entry = { list_entry(i) };
        if { entry.at(1).get() } == id {
            return entry.at(LIST_LANDMARKS).cast::<*const *const u8>().read();
        }
        i += 1;
    }
    core::ptr::null()
}

/// The `count`th landmark (among those unlocked) at this map section and id.
#[unsafe(no_mangle)]
pub fn GetLandmarkName(map_section: u8, id: u8, mut count: u8) -> crate::global::Rom<u8> {
    let mut landmarks = { get_landmarks(map_section, id) };
    if landmarks.is_null() {
        return crate::global::Rom::NULL;
    }
    loop {
        let landmark = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                landmarks.read()
            }
        };
        let flag = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                landmark.add(LANDMARK_FLAG).cast::<u16>().read()
            }
        };
        if flag == NO_FLAG || { FlagGet(flag) } == 1 {
            if count == 0 {
                break;
            }
            count -= 1;
        }
        landmarks = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                landmarks.add(1)
            }
        };
        if {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                landmarks.read()
            }
        }
        .is_null()
        {
            return crate::global::Rom::NULL;
        }
    }
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            landmarks.read().cast::<crate::global::Rom<u8>>().read()
        }
    }
}
