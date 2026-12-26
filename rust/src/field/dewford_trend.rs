//! The Dewford Trend: a pair of Easy Chat words repeated around Dewford
//! Hall. Up to five submitted phrases are kept, sorted by "trendiness",
//! which rises and falls a little every day. See the original file's
//! header comment for the whole design.

use crate::Random;
use crate::easy_chat::GetRandomEasyChatWordFromGroup;
use crate::event_data::{FlagGet, FlagSet};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_Result, gStringVar1};
use crate::link::GetLinkPlayerCount;
use crate::load_save::gSaveBlock1Ptr;
use crate::malloc::{Alloc, Free};

const SAVED_TRENDS_COUNT: usize = 5;
const SB1_DEWFORD_TRENDS: usize = 0x2e68;
const EC_GROUP_CONDITIONS: u16 = 0x0a;
const EC_GROUP_LIFESTYLE: u16 = 0x0c;
const EC_GROUP_HOBBIES: u16 = 0x0d;
const FLAG_SYS_CHANGED_DEWFORD_TREND: u16 = 0x893;
const FLAG_SYS_MIX_RECORD: u16 = 0x894;
/// `max(sizeof(trend) * 5 * MAX_LINK_PLAYERS, 0x100)`
const BUFFER_SIZE: u32 = 0x100;

const SORT_MODE_NORMAL: u8 = 0;
const SORT_MODE_MAX_FIRST: u8 = 1;
const SORT_MODE_FULL: u8 = 2;

/// `struct DewfordTrend`: `trendiness:7`, `maxTrendiness:7`,
/// `gainingTrendiness:1` in one halfword, then `rand` and two words.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DewfordTrend {
    bits: u16,
    rand: u16,
    words: [u16; 2],
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DewfordTrend {}

impl DewfordTrend {
    fn trendiness(&self) -> u16 {
        self.bits & 0x7f
    }
    fn max_trendiness(&self) -> u16 {
        (self.bits >> 7) & 0x7f
    }
    fn gaining(&self) -> bool {
        self.bits & (1 << 14) != 0
    }
    fn set_trendiness(&mut self, value: u32) {
        self.bits = (self.bits & !0x7f) | (value as u16 & 0x7f);
    }
    fn set_max_trendiness(&mut self, value: u32) {
        self.bits = (self.bits & !(0x7f << 7)) | ((value as u16 & 0x7f) << 7);
    }
    fn set_gaining(&mut self, value: u32) {
        self.bits = (self.bits & !(1 << 14)) | ((value as u16 & 1) << 14);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for DewfordTrend {}

/// `TryPutTrendWatcherOnAir` with this module's view of its types.
#[inline]
fn TryPutTrendWatcherOnAir(a0: crate::global::View<'_, u16>) {
    {
        crate::tv::TryPutTrendWatcherOnAir(a0.link().cast());
    }
}
/// `ConvertEasyChatWordsToString` with this module's view of its types.
#[inline]
fn ConvertEasyChatWordsToString<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::View<'a, u16>,
    a2: u16,
    a3: u16,
) -> crate::global::Loan<'a, u8> {
    crate::easy_chat::ConvertEasyChatWordsToString(a0 as _, a1.link().cast(), a2, a3).cast()
}

#[inline]
fn saved_trends() -> crate::global::Link<DewfordTrend> {
    {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                (gSaveBlock1Ptr.as_ptr().cast_const())
                    .read()
                    .cast::<u8>()
                    .add(SB1_DEWFORD_TRENDS)
                    .cast(),
            )
        }
    }
}

#[inline]
fn random_bit() -> u32 {
    u32::from(Random() & 1)
}

#[unsafe(no_mangle)]
pub fn InitDewfordTrend() {
    let trends = { saved_trends() };
    for i in 0..SAVED_TRENDS_COUNT {
        let trend = { &mut *trends.add(i) };
        trend.words[0] = GetRandomEasyChatWordFromGroup(EC_GROUP_CONDITIONS);
        let group = if random_bit() != 0 {
            EC_GROUP_LIFESTYLE
        } else {
            EC_GROUP_HOBBIES
        };
        trend.words[1] = GetRandomEasyChatWordFromGroup(group);
        trend.set_gaining(random_bit());
        seed_trend_rng(trend);
    }
    {
        sort_trends(trends, SAVED_TRENDS_COUNT as u16, SORT_MODE_NORMAL)
    };
}

#[unsafe(no_mangle)]
pub fn UpdateDewfordTrendPerDay(days: u16) {
    if days == 0 {
        return;
    }
    let clock_rand = u32::from(days) * 5;
    let trends = { saved_trends() };
    for i in 0..SAVED_TRENDS_COUNT {
        let trend = { &mut *trends.add(i) };
        let mut rand = clock_rand;
        if !trend.gaining() {
            // A "boring" trend loses trendiness until it reaches 0.
            if trend.trendiness() >= rand as u16 {
                trend.set_trendiness(u32::from(trend.trendiness()).wrapping_sub(rand));
                if trend.trendiness() == 0 {
                    trend.set_gaining(1);
                }
                continue;
            }
            rand = rand.wrapping_sub(u32::from(trend.trendiness()));
            trend.set_trendiness(0);
            trend.set_gaining(1);
        }
        let trendiness = u32::from(trend.trendiness()).wrapping_add(rand);
        let max = u32::from(trend.max_trendiness());
        if trendiness as u16 > trend.max_trendiness() {
            // Reached the limit: bounce back and forth within it.
            let new_trendiness = trendiness.checked_rem(max).unwrap_or(0);
            let laps = trendiness.checked_div(max).unwrap_or(0);
            trend.set_gaining(laps ^ 1);
            if trend.gaining() {
                trend.set_trendiness(new_trendiness);
            } else {
                trend.set_trendiness(max.wrapping_sub(new_trendiness));
            }
        } else {
            trend.set_trendiness(trendiness);
            // At its peak the trend becomes boring and starts to fall.
            if trend.trendiness() == trend.max_trendiness() {
                trend.set_gaining(0);
            }
        }
    }
    {
        sort_trends(trends, SAVED_TRENDS_COUNT as u16, SORT_MODE_NORMAL)
    };
}

/// Saves the phrase among the trends, and says whether it became the
/// current trendy phrase.
#[unsafe(no_mangle)]
pub fn TrySetTrendyPhrase(phrase: crate::global::View<'_, u16>) -> u8 {
    if is_phrase_in_saved_trends(phrase) {
        return 0;
    }
    let mut trends = { saved_trends() };
    let words = { [phrase.get(), phrase.at(1).get()] };
    if { FlagGet(FLAG_SYS_CHANGED_DEWFORD_TREND) } == 0 {
        {
            FlagSet(FLAG_SYS_CHANGED_DEWFORD_TREND)
        };
        // The very first submission (and no phrases received by mixing
        // records) just replaces the words.
        if { FlagGet(FLAG_SYS_MIX_RECORD) } == 0 {
            {
                (*trends).words = words
            };
            return 1;
        }
    }

    let mut trend = DewfordTrend {
        words,
        ..Default::default()
    };
    trend.set_gaining(1);
    seed_trend_rng(&mut trend);
    for i in 0..SAVED_TRENDS_COUNT {
        if compare_trends(&trend, &*trends.add(i), SORT_MODE_NORMAL) {
            // Trendier than trend i: shift the rest down and insert it.
            let mut j = SAVED_TRENDS_COUNT - 1;
            while j > i {
                {
                    *trends.at(j) = *trends.at(j - 1)
                };
                j -= 1;
            }
            {
                *trends.at(i) = trend
            };
            if i == SAVED_TRENDS_COUNT - 1 {
                {
                    TryPutTrendWatcherOnAir(phrase)
                };
            }
            return u8::from(i == 0);
        }
    }
    {
        *trends.at(SAVED_TRENDS_COUNT - 1) = trend
    };
    {
        TryPutTrendWatcherOnAir(phrase)
    };
    0
}

fn sort_trends(trends: crate::global::Loan<'_, DewfordTrend>, count: u16, mode: u8) {
    for i in 0..usize::from(count) {
        for j in i + 1..usize::from(count) {
            let (a, b) = { ((*trends.at(j)), (*trends.at(i))) };
            if compare_trends(&a, &b, mode) {
                {
                    *trends.at(j) = b
                };
                {
                    *trends.at(i) = a
                };
            }
        }
    }
}

/// Merges the trends received by record mixing with our own.
#[unsafe(no_mangle)]
pub fn ReceiveDewfordTrendData(
    linked_trends: crate::global::View<'_, u8>,
    size: usize,
    _unused: u8,
) {
    let linked = { Alloc(BUFFER_SIZE) }.cast::<DewfordTrend>();
    if linked.is_null() {
        return;
    }
    let saved = { Alloc(BUFFER_SIZE) }.cast::<DewfordTrend>();
    if saved.is_null() {
        {
            Free(linked.cast())
        };
        return;
    }

    let players = usize::from(GetLinkPlayerCount());
    for i in 0..players {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                core::ptr::copy_nonoverlapping(
                    (linked_trends.at(i * size)).as_ptr(),
                    linked.add(i * SAVED_TRENDS_COUNT).cast::<u8>(),
                    SAVED_TRENDS_COUNT * core::mem::size_of::<DewfordTrend>(),
                )
            }
        };
    }

    // Keep each distinct phrase once, preferring the trendier copy.
    let mut num_trends = 0usize;
    for k in 0..players * SAVED_TRENDS_COUNT {
        let src = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                linked.add(k).read()
            }
        };
        match {
            saved_trend_index(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(saved)
                },
                &src,
                num_trends,
            )
        } {
            None => {
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        saved.add(num_trends).write(src)
                    }
                };
                num_trends += 1;
            }
            Some(index) => {
                let existing = {
                    unsafe {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        &mut *saved.add(index)
                    }
                };
                if existing.trendiness() < src.trendiness() {
                    *existing = src;
                }
            }
        }
    }
    {
        sort_trends(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(saved)
            },
            num_trends as u16,
            SORT_MODE_FULL,
        )
    };

    let trends = { saved_trends() };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(saved, trends.ptr(), SAVED_TRENDS_COUNT)
        }
    };
    {
        Free(linked.cast())
    };
    {
        Free(saved.cast())
    };
}

#[unsafe(no_mangle)]
pub fn BufferTrendyPhraseString() {
    let index = usize::from(gSpecialVar_0x8004.get());
    let trend = { saved_trends().add(index) };
    {
        ConvertEasyChatWordsToString(
            crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((&raw const (*trend).words).cast())
            },
            2,
            1,
        )
    };
}

/// Whether the current phrase is "boring" (only changes an NPC's comment).
#[unsafe(no_mangle)]
pub fn IsTrendyPhraseBoring() {
    let trends = { saved_trends() };
    let (first, second) = { ((*trends), (*trends.at(1))) };
    let boring = i32::from(first.trendiness()) - i32::from(second.trendiness()) <= 1
        && !first.gaining()
        && second.gaining();
    {
        gSpecialVar_Result.set(u16::from(boring))
    };
}

/// The Dewford Hall painting's title depends on the current phrase.
#[unsafe(no_mangle)]
pub fn GetDewfordHallPaintingNameIndex() {
    let words = { (*saved_trends()).words };
    {
        gSpecialVar_Result.set(words[0].wrapping_add(words[1]) & 7)
    };
}

/// Whether `a` is trendier than `b`. Ties are broken at random, except in
/// the full mode, which compares everything and then says TRUE.
fn compare_trends(a: &DewfordTrend, b: &DewfordTrend, mode: u8) -> bool {
    use core::cmp::Ordering::{Equal, Greater, Less};
    let keys: &[(u16, u16)] = match mode {
        SORT_MODE_NORMAL => &[
            (a.trendiness(), b.trendiness()),
            (a.max_trendiness(), b.max_trendiness()),
        ],
        SORT_MODE_MAX_FIRST => &[
            (a.max_trendiness(), b.max_trendiness()),
            (a.trendiness(), b.trendiness()),
        ],
        SORT_MODE_FULL => &[
            (a.trendiness(), b.trendiness()),
            (a.max_trendiness(), b.max_trendiness()),
            (a.rand, b.rand),
            (a.words[0], b.words[0]),
            (a.words[1], b.words[1]),
        ],
        _ => &[],
    };
    for (x, y) in keys {
        match x.cmp(y) {
            Greater => return true,
            Less => return false,
            Equal => {}
        }
    }
    if mode == SORT_MODE_FULL {
        return true;
    }
    random_bit() != 0
}

fn seed_trend_rng(trend: &mut DewfordTrend) {
    let mut rand = Random() % 98;
    if rand > 50 {
        rand = Random() % 98;
        if rand > 80 {
            rand = Random() % 98;
        }
    }
    trend.set_max_trendiness(u32::from(rand) + 30);
    let roll = Random() % (rand + 1);
    trend.set_trendiness(u32::from(roll) + 30);
    trend.rand = Random();
}

fn is_phrase_in_saved_trends(phrase: crate::global::View<'_, u16>) -> bool {
    let words = { [phrase.get(), phrase.at(1).get()] };
    let trends = { saved_trends() };
    (0..SAVED_TRENDS_COUNT).any(|i| { (*trends.add(i)).words } == words)
}

fn saved_trend_index(
    saved: crate::global::View<'_, DewfordTrend>,
    trend: &DewfordTrend,
    count: usize,
) -> Option<usize> {
    (0..count).find(|&i| { (*saved.at(i)).words } == trend.words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitfields_pack_like_gcc() {
        let mut t = DewfordTrend::default();
        t.set_trendiness(0x7f);
        assert_eq!(t.bits, 0x007f);
        t.set_max_trendiness(0x7f);
        assert_eq!(t.bits, 0x3fff);
        t.set_gaining(1);
        assert_eq!(t.bits, 0x7fff);
        assert_eq!(core::mem::size_of::<DewfordTrend>(), 8);
    }

    #[test]
    fn full_mode_prefers_the_first_on_a_tie() {
        let a = DewfordTrend::default();
        assert!(compare_trends(&a, &a, SORT_MODE_FULL));
    }
}
