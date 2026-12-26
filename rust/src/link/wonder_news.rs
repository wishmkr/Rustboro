use crate::event_data::IsMysteryEventEnabled;
use crate::ffi::{GetVarPointer, VarSet, gSpecialVar_Result};
use crate::mystery_gift::ValidateSavedWonderNews;
use crate::random::Random;
use core::ptr::{addr_of, addr_of_mut};

const VAR_WONDER_NEWS_STEP_COUNTER: u16 = 0x402e;
const FIRST_BERRY_INDEX: u32 = 134;
const MAX_SENT_REWARD: u8 = 4;
const MAX_REWARD: u8 = 5;

const NEWS_REWARD_NONE: u16 = 0;
const NEWS_REWARD_RECV_SMALL: u16 = 1;
const NEWS_REWARD_RECV_BIG: u16 = 2;
const NEWS_REWARD_WAITING: u16 = 3;
const NEWS_REWARD_SENT_SMALL: u16 = 4;
const NEWS_REWARD_SENT_BIG: u16 = 5;
const NEWS_REWARD_AT_MAX: u16 = 6;

#[repr(C)]
#[derive(Clone, Copy)]
struct WonderNewsMetadata {
    counters: u8,
    berry: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WonderNewsMetadata {}

/// `GetSavedWonderNewsMetadata` with this module's view of its types.
#[inline]
fn GetSavedWonderNewsMetadata() -> crate::global::Link<WonderNewsMetadata> {
    // SAFETY: a global.
    crate::mystery_gift::GetSavedWonderNewsMetadata().cast()
}

fn news_type(data: crate::global::View<'_, WonderNewsMetadata>) -> u8 {
    ({
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data).counters).read()
        }
    }) & 0x03
}

fn set_news_type(data: &crate::global::Global<WonderNewsMetadata>, value: u8) {
    let counters = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data.as_ptr()).counters).read()
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data.as_ptr()).counters).write((counters & !0x03) | (value & 0x03))
        }
    };
}

fn sent_reward_counter(data: crate::global::View<'_, WonderNewsMetadata>) -> u8 {
    ({
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data).counters).read()
        }
    } >> 2)
        & 0x07
}

fn set_sent_reward_counter(data: &crate::global::Global<WonderNewsMetadata>, value: u8) {
    let counters = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data.as_ptr()).counters).read()
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data.as_ptr()).counters)
                .write((counters & !(0x07 << 2)) | ((value & 7) << 2))
        }
    };
}

fn reward_counter(data: crate::global::View<'_, WonderNewsMetadata>) -> u8 {
    ({
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data).counters).read()
        }
    }) >> 5
}

fn set_reward_counter(data: &crate::global::Global<WonderNewsMetadata>, value: u8) {
    let counters = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data.as_ptr()).counters).read()
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data.as_ptr()).counters).write((counters & 0x1f) | ((value & 7) << 5))
        }
    };
}

fn increment_reward_counter(data: &crate::global::Global<WonderNewsMetadata>) {
    {
        set_reward_counter(
            data,
            reward_counter(crate::global::View::of_cell(data))
                .saturating_add(1)
                .min(MAX_REWARD),
        )
    };
}

fn increment_sent_reward_counter(data: &crate::global::Global<WonderNewsMetadata>) {
    {
        set_sent_reward_counter(
            data,
            sent_reward_counter(crate::global::View::of_cell(data))
                .saturating_add(1)
                .min(MAX_SENT_REWARD),
        )
    };
}

fn reward_type(data: crate::global::View<'_, WonderNewsMetadata>) -> u16 {
    if { reward_counter(data) } == MAX_REWARD {
        return NEWS_REWARD_AT_MAX;
    }
    match { news_type(data) } {
        0 => NEWS_REWARD_WAITING,
        1 => NEWS_REWARD_RECV_SMALL,
        2 => NEWS_REWARD_RECV_BIG,
        3 if { sent_reward_counter(data) } < MAX_SENT_REWARD - 1 => NEWS_REWARD_SENT_SMALL,
        3 => NEWS_REWARD_SENT_BIG,
        _ => NEWS_REWARD_NONE,
    }
}

fn take_reward_item(data: &crate::global::Global<WonderNewsMetadata>) -> u32 {
    {
        set_news_type(data, 0)
    };
    let item = u32::from({
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*data.as_ptr()).berry).read()
        }
    }) + FIRST_BERRY_INDEX
        - 1;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data.as_ptr()).berry).write(0)
        }
    };
    {
        increment_reward_counter(data)
    };
    item
}

#[unsafe(no_mangle)]
pub fn WonderNews_SetReward(value: u32) {
    let mut data = { GetSavedWonderNewsMetadata() };
    {
        set_news_type(data.r(), value as u8)
    };
    let berry = match value {
        1 | 2 => ({ Random() } % 15) as u8 + 16,
        3 => ({ Random() } % 15) as u8 + 1,
        _ => return,
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data).berry).write(berry)
        }
    };
}

#[unsafe(no_mangle)]
pub fn WonderNews_Reset() {
    let mut data = { GetSavedWonderNewsMetadata() };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data).counters).write(0)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!((*data).berry).write(0)
        }
    };
    let _ = { VarSet(VAR_WONDER_NEWS_STEP_COUNTER, 0) };
}

#[unsafe(no_mangle)]
pub fn WonderNews_IncrementStepCounter() {
    let step_counter = { GetVarPointer(VAR_WONDER_NEWS_STEP_COUNTER) };
    let data = { GetSavedWonderNewsMetadata() };
    if { reward_counter(data.rom()) } >= MAX_REWARD {
        let steps = { step_counter.read() }.wrapping_add(1);
        {
            step_counter.write(steps)
        };
        if steps >= 500 {
            {
                set_reward_counter(data.r(), 0)
            };
            {
                step_counter.write(0)
            };
        }
    }
}

#[unsafe(no_mangle)]
pub fn WonderNews_GetRewardInfo() -> u16 {
    if { IsMysteryEventEnabled() } == 0 || { ValidateSavedWonderNews() } == 0 {
        return NEWS_REWARD_NONE;
    }

    let data = { GetSavedWonderNewsMetadata() };
    let kind = { reward_type(data.rom()) };
    match kind {
        NEWS_REWARD_RECV_SMALL | NEWS_REWARD_RECV_BIG => {
            {
                gSpecialVar_Result.set(take_reward_item(data.r()) as u16)
            };
        }
        NEWS_REWARD_SENT_SMALL => {
            {
                gSpecialVar_Result.set(take_reward_item(data.r()) as u16)
            };
            {
                increment_sent_reward_counter(data.r())
            };
        }
        NEWS_REWARD_SENT_BIG => {
            {
                gSpecialVar_Result.set(take_reward_item(data.r()) as u16)
            };
            {
                set_sent_reward_counter(data.r(), 0)
            };
        }
        _ => {}
    }
    kind
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_matches_the_packed_c_bitfields() {
        assert_eq!(core::mem::size_of::<WonderNewsMetadata>(), 2);
        let mut data = WonderNewsMetadata {
            counters: 0,
            berry: 0,
        };
        set_news_type(crate::global::lend(&mut data), 3);
        set_sent_reward_counter(crate::global::lend(&mut data), 4);
        set_reward_counter(crate::global::lend(&mut data), 5);

        assert_eq!(data.counters, 0b1011_0011);
    }
}
