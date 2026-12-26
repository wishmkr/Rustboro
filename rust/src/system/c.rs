//! Small helpers for code translated from C by `tools/rustport/c2rs.py`:
//! C integer semantics that Rust's operators don't give without panics.
#![allow(dead_code)]

/// C `/` on `int`. Division by zero is undefined in C; GCC's runtime
/// (`__aeabi_idiv0`) returns 0, which is what the game gets on hardware.
#[inline]
pub fn div_i32(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.wrapping_div(b) }
}

#[inline]
pub fn rem_i32(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.wrapping_rem(b) }
}

#[inline]
pub fn div_u32(a: u32, b: u32) -> u32 {
    a.checked_div(b).unwrap_or(0)
}

#[inline]
pub fn rem_u32(a: u32, b: u32) -> u32 {
    a.checked_rem(b).unwrap_or(0)
}

#[inline]
pub fn div_i64(a: i64, b: i64) -> i64 {
    if b == 0 { 0 } else { a.wrapping_div(b) }
}

#[inline]
pub fn rem_i64(a: i64, b: i64) -> i64 {
    if b == 0 { 0 } else { a.wrapping_rem(b) }
}

#[inline]
pub fn div_u64(a: u64, b: u64) -> u64 {
    a.checked_div(b).unwrap_or(0)
}

#[inline]
pub fn rem_u64(a: u64, b: u64) -> u64 {
    a.checked_rem(b).unwrap_or(0)
}

// Shifts by a register amount, as the ARM7 does them: the bottom byte of the
// amount counts, and 32 or more shifts everything out (C calls it undefined;
// the game gets what the CPU does).

#[inline]
pub fn shl_u32(x: u32, n: u32) -> u32 {
    let n = n & 0xff;
    if n >= 32 { 0 } else { x << n }
}

#[inline]
pub fn shl_i32(x: i32, n: u32) -> i32 {
    shl_u32(x as u32, n) as i32
}

#[inline]
pub fn shr_u32(x: u32, n: u32) -> u32 {
    let n = n & 0xff;
    if n >= 32 { 0 } else { x >> n }
}

#[inline]
pub fn shr_i32(x: i32, n: u32) -> i32 {
    let n = n & 0xff;
    if n >= 32 { x >> 31 } else { x >> n }
}

/// Types for which any initialized bytes, all zeros among them, are a valid
/// value: integers, raw pointers, optional `unsafe fn` pointers (calling one
/// takes `unsafe` anyway), and arrays and structs of those. Not references,
/// `bool`s, enums or safe function pointers.
///
/// # Safety
/// Exactly that.
pub unsafe trait Zeroed: Sized {}

macro_rules! zeroed_ints {
    ($($t:ty),*) => { $(unsafe impl Zeroed for $t {})* };
}
zeroed_ints!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32);
unsafe impl<T> Zeroed for *mut T {}
unsafe impl<T> Zeroed for *const T {}
macro_rules! zeroed_fns {
    ($(($($a:ident),*))*) => { $(
        unsafe impl<R, $($a),*> Zeroed for Option<fn($($a),*) -> R> {}
    )* };
}
zeroed_fns!(()(A)(A, B)(A, B, C)(A, B, C, D));
unsafe impl<T: Zeroed, const N: usize> Zeroed for [T; N] {}
unsafe impl<T: Zeroed, const N: usize> Zeroed for CArray<T, N> {}
unsafe impl<T: Zeroed> Zeroed for Aligned<T> {}

/// A `union` whose members are all plain data.
///
/// # Safety
///
/// Any bytes must be a value of `M`, which must be a member of the union.
pub unsafe trait Member<M> {}

/// The union seen as its member `M`.
#[inline(always)]
pub fn member<M: 'static, U: Member<M>>(union: &U) -> &M {
    const { assert!(size_of::<M>() <= size_of::<U>() && align_of::<M>() <= align_of::<U>()) };
    crate::global::View::lent(union).seen::<M>().whole()
}

/// C's `= {0}`.
#[inline(always)]
pub const fn zeroed<T: Zeroed>() -> T {
    // SAFETY: what the trait promises.
    unsafe { core::mem::zeroed() }
}

/// A volatile store to a local, after a compiler fence, so every earlier store
/// (say, to a stack buffer a DMA is about to read) has really happened.
#[inline(always)]
pub fn store<T: Copy + 'static>(place: &mut T, v: T) {
    crate::global::lend(place).write_volatile(v)
}

/// A volatile load of a local.
#[inline(always)]
pub fn load<T: Copy + 'static>(place: &T) -> T {
    crate::global::View::lent(place).read_volatile()
}

/// [`store`], with the value worked out before the local is borrowed.
#[macro_export]
macro_rules! store {
    ($place:expr, $value:expr) => {{
        let value = $value;
        $crate::c::store(&mut $place, value)
    }};
}

/// Reads a bitfield `width` bits wide starting `shift` bits into the byte at
/// `p`, byte by byte (the field may straddle bytes).
#[inline(always)]
pub fn bf_read(p: &[u8], shift: u32, width: u32, signed: bool) -> i32 {
    // Called with constant shift/width, so this folds to a byte or halfword
    // load, a shift and a mask.
    let bits = shift + width;
    let value = if bits <= 8 {
        (u32::from(p[0]) >> shift) & (u32::MAX >> (32 - width))
    } else if bits <= 32 {
        let mut raw = 0u32;
        for i in 0..bits.div_ceil(8) as usize {
            raw |= u32::from(p[i]) << (8 * i);
        }
        (raw >> shift) & (u32::MAX >> (32 - width))
    } else {
        let mut raw = 0u64;
        for i in 0..bits.div_ceil(8) as usize {
            raw |= u64::from(p[i]) << (8 * i);
        }
        ((raw >> shift) & (u64::MAX >> (64 - width))) as u32
    };
    if signed && width < 32 && value >> (width - 1) & 1 == 1 {
        (value | (u32::MAX << width)) as i32
    } else {
        value as i32
    }
}

/// Writes the low `width` bits of `value` into a bitfield (see [`bf_read`]).
#[inline(always)]
pub fn bf_write(p: &mut [u8], shift: u32, width: u32, value: i32) {
    let bits = shift + width;
    if bits <= 8 {
        let mask = ((u32::MAX >> (32 - width)) << shift) as u8;
        let old = p[0];
        p[0] = (old & !mask) | (((value as u32) << shift) as u8 & mask);
        return;
    }
    let bytes = bits.div_ceil(8) as usize;
    let mask = (u64::MAX >> (64 - width)) << shift;
    let mut raw = 0u64;
    for i in 0..bytes {
        raw |= u64::from(p[i]) << (8 * i);
    }
    raw = (raw & !mask) | ((u64::from(value as u32) << shift) & mask);
    for i in 0..bytes {
        p[i] = (raw >> (8 * i)) as u8;
    }
}

/// Arrays a [`Loan`](crate::global::Loan) can be made of.
pub trait Items<T> {
    fn first_item(&mut self) -> *mut T;
}
impl<T> Items<T> for [T] {
    #[inline(always)]
    fn first_item(&mut self) -> *mut T {
        self.as_mut_ptr()
    }
}
impl<T, const N: usize> Items<T> for [T; N] {
    #[inline(always)]
    fn first_item(&mut self) -> *mut T {
        self.as_mut_ptr()
    }
}
impl<T, const N: usize> Items<T> for CArray<T, N> {
    #[inline(always)]
    fn first_item(&mut self) -> *mut T {
        self.as_mut_ptr()
    }
}

/// Somewhere [`copy`] and [`fill`] can write: a local, or what a `Link`
/// points to.
pub trait Place<'a> {
    /// Where, and how many bytes there are if that is known.
    fn place(self) -> (crate::global::Loan<'a, u8>, usize);
}
impl<'a, T: AnyBits> Place<'a> for &'a mut T {
    #[inline(always)]
    fn place(self) -> (crate::global::Loan<'a, u8>, usize) {
        (crate::global::Loan::of(self).cast(), size_of::<T>())
    }
}
impl<'a> Place<'a> for crate::global::Loan<'a, u8> {
    #[inline(always)]
    fn place(self) -> (crate::global::Loan<'a, u8>, usize) {
        (self, usize::MAX)
    }
}

/// Somewhere [`copy`] can read.
pub trait Source<'a> {
    fn source(self) -> (crate::global::View<'a, u8>, usize);
}
impl<'a, T: AnyBits> Source<'a> for &'a T {
    #[inline(always)]
    fn source(self) -> (crate::global::View<'a, u8>, usize) {
        (crate::global::View::lent(self).cast(), size_of::<T>())
    }
}
/// A table's content, not the pointer it is known by.
impl<'a, T: AnyBits> Source<'a> for &'a Table<T> {
    #[inline(always)]
    fn source(self) -> (crate::global::View<'a, u8>, usize) {
        (crate::global::View::lent(&**self).cast(), size_of::<T>())
    }
}
impl<'a> Source<'a> for &'a crate::types::TextPrinterTemplate<'_> {
    #[inline(always)]
    fn source(self) -> (crate::global::View<'a, u8>, usize) {
        (
            crate::global::View::lent(self).cast(),
            size_of::<crate::types::TextPrinterTemplate>(),
        )
    }
}
impl<'a> Source<'a> for crate::global::Loan<'a, u8> {
    #[inline(always)]
    fn source(self) -> (crate::global::View<'a, u8>, usize) {
        (self.rom(), usize::MAX)
    }
}
impl<'a> Source<'a> for crate::global::View<'a, u8> {
    #[inline(always)]
    fn source(self) -> (crate::global::View<'a, u8>, usize) {
        (self, usize::MAX)
    }
}

/// Copies the first `halfwords` halfwords of the Thumb function `code` to `to`
/// and gives the copy, a function of the same type. For what can't run from
/// ROM, such as code that reads the save chip. `code` must fit and must not
/// call anything: only its type is checked.
pub fn run_from_ram<F: Copy>(code: F, to: crate::global::Loan<'_, u16>, halfwords: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    let copy = |from: usize| {
        let from = crate::global::Link::<u16>::mapped(from & !1);
        for i in 0..halfwords {
            to.at(i).poke(from.at(i).peek());
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        to.addr() + 1 // Thumb
    };
    // SAFETY: `F` is a function's type and as big as an address; the copy is
    // the same code, so it has the same type.
    unsafe { core::mem::transmute_copy(&copy(core::mem::transmute_copy(&code))) }
}

/// C's `memcpy`, `n` bytes; no more than a local has.
#[inline(always)]
pub fn copy<'a, 'b>(to: impl Place<'a>, from: impl Source<'b>, n: u32) {
    let ((to, room), (from, there)) = (to.place(), from.source());
    to.copy_from(from, (n as usize).min(room).min(there));
}

/// C's `memset`, `n` bytes; no more than a local has.
#[inline(always)]
pub fn fill<'a>(to: impl Place<'a>, value: i32, n: u32) {
    let (to, room) = to.place();
    to.write_bytes(value as u8, (n as usize).min(room));
}

/// The BIOS call; see [`copy`] for what is promised.
#[inline(always)]
pub fn CpuSet(from: crate::global::View<'_, u8>, to: crate::global::Loan<'_, u8>, control: u32) {
    crate::syscall::CpuSet(from, to, control)
}

/// The BIOS call; see [`copy`] for what is promised.
#[inline(always)]
pub fn CpuFastSet(
    from: crate::global::View<'_, u8>,
    to: crate::global::Loan<'_, u8>,
    control: u32,
) {
    crate::syscall::CpuFastSet(from, to, control)
}

/// The BIOS call; see [`copy`] for what is promised.
#[inline(always)]
pub fn LZ77UnCompVram(from: crate::global::View<'_, u8>, to: crate::global::Loan<'_, u8>) {
    crate::syscall::LZ77UnCompVram(from, to)
}

/// The BIOS call; see [`copy`] for what is promised.
#[inline(always)]
pub fn LZ77UnCompWram(from: crate::global::View<'_, u8>, to: crate::global::Loan<'_, u8>) {
    crate::syscall::LZ77UnCompWram(from, to)
}

/// The BIOS call; see [`copy`] for what is promised.
#[inline(always)]
pub fn RLUnCompVram(from: crate::global::View<'_, u8>, to: crate::global::Loan<'_, u8>) {
    crate::syscall::RLUnCompVram(from, to)
}

/// The BIOS call; see [`copy`] for what is promised.
#[inline(always)]
pub fn RLUnCompWram(from: crate::global::View<'_, u8>, to: crate::global::Loan<'_, u8>) {
    crate::syscall::RLUnCompWram(from, to)
}

/// The same to a port: a register, or the cartridge's.
#[inline(always)]
pub fn port<T: AnyBits + Copy + 'static>(to: crate::global::Loan<'_, T>, value: T) {
    to.r().write_volatile(value)
}

// libc functions used by translated code, with C's signatures as c2rs sees
// them (declaring `memcpy` & co. with other types trips a rustc lint).

/// C's `memcpy`.
pub fn memcpy<'a>(
    dst: crate::global::Loan<'a, u8>,
    src: crate::global::Loan<'_, u8>,
    n: u32,
) -> crate::global::Loan<'a, u8> {
    copy(dst, src, n);
    dst
}

/// C's `memset`.
pub fn memset<'a>(dst: crate::global::Loan<'a, u8>, c: i32, n: u32) -> crate::global::Loan<'a, u8> {
    fill(dst, c, n);
    dst
}

/// C's `memcmp`.
pub fn memcmp(a: crate::global::Loan<'_, u8>, b: crate::global::Loan<'_, u8>, n: u32) -> i32 {
    for i in 0..n as usize {
        let (x, y) = (a.add(i).read(), b.add(i).read());
        if x != y {
            return i32::from(x) - i32::from(y);
        }
    }
    0
}

/// C's `strcmp`.
pub fn strcmp(a: crate::global::Loan<'_, u8>, b: crate::global::Loan<'_, u8>) -> i32 {
    let mut i = 0;
    loop {
        let (x, y) = (a.add(i).read(), b.add(i).read());
        if x != y || x == 0 {
            return i32::from(x) - i32::from(y);
        }
        i += 1;
    }
}

/// C's `strcpy`.
pub fn strcpy<'a>(
    dst: crate::global::Loan<'a, u8>,
    src: crate::global::Loan<'_, u8>,
) -> crate::global::Loan<'a, u8> {
    let mut i = 0;
    loop {
        let c = src.add(i).read();
        dst.add(i).write(c);
        if c == 0 {
            return dst;
        }
        i += 1;
    }
}

/// The memory barrier LLVM calls for fences on ARMv4T, which has no barrier
/// instruction. The ARM7TDMI is a single in-order core, so there is nothing
/// to order (newlib's version for this CPU is empty too).
#[cfg(target_arch = "arm")]
#[unsafe(no_mangle)]
pub fn __sync_synchronize() {}

/// A C struct or union passed by value, as its bytes. The alignment matches
/// the C type so the size (and so the calling convention) does too.
#[repr(C, align(1))]
#[derive(Clone, Copy)]
pub struct Rec1<const N: usize>(pub [u8; N]);

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct Rec2<const N: usize>(pub [u8; N]);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Rec4<const N: usize>(pub [u8; N]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitfields_round_trip_across_bytes() {
        let mut bytes = [0u8; 4];
        bf_write(&mut bytes, 5, 7, 0x7f);
        assert_eq!(bytes, [0xe0, 0x0f, 0, 0]);
        assert_eq!(bf_read(&bytes, 5, 7, false), 0x7f);
        assert_eq!(bf_read(&bytes, 5, 7, true), -1);
    }

    #[test]
    fn division_by_zero_is_zero() {
        assert_eq!(div_i32(7, 0), 0);
        assert_eq!(rem_u32(7, 0), 0);
        assert_eq!(div_i32(i32::MIN, -1), i32::MIN);
    }
}

/// A C array: `[T; N]` whose indexing, like C's, is not bounds-checked (the
/// game reads past the end of some arrays, and a check would add panics).
/// Any integer type indexes it; negative indices address before the start.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct CArray<T, const N: usize>(pub [T; N]);

impl<T, const N: usize> CArray<T, N> {
    /// The number of elements (C's `ARRAY_COUNT`).
    pub const LEN: usize = N;

    #[inline(always)]
    pub const fn len(&self) -> usize {
        N
    }

    /// The array decayed to a pointer to its first element.
    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        self.0.as_mut_ptr()
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *const T {
        self.0.as_ptr()
    }
}

/// Where a callback is called that isn't set. C jumped to address 0.
#[cold]
pub fn missing() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// An integer usable as a C array index or pointer offset.
pub trait CIndex: Copy {
    fn offset(self) -> isize;
}

macro_rules! c_index {
    ($($t:ty),*) => {$(
        impl CIndex for $t {
            #[inline(always)]
            fn offset(self) -> isize {
                self as isize
            }
        }
    )*};
}
c_index!(i8, u8, i16, u16, i32, u32, isize, usize);

impl<T, I: CIndex, const N: usize> core::ops::Index<I> for CArray<T, N> {
    type Output = T;
    #[inline(always)]
    fn index(&self, i: I) -> &T {
        unsafe { &*self.0.as_ptr().wrapping_offset(i.offset()) }
    }
}

impl<T, I: CIndex, const N: usize> core::ops::IndexMut<I> for CArray<T, N> {
    #[inline(always)]
    fn index_mut(&mut self, i: I) -> &mut T {
        unsafe { &mut *self.0.as_mut_ptr().wrapping_offset(i.offset()) }
    }
}

// The game's data is only touched from its one thread (and interrupts,
// as in C): let its tables live in statics.
unsafe impl<T, const N: usize> Sync for CArray<T, N> {}

/// Types for which any bytes are a value: numbers, raw pointers, and arrays
/// and structs of them.
///
/// # Safety
///
/// Every bit pattern must be a valid value of the type.
pub unsafe trait AnyBits: Copy {}
macro_rules! any_bits {
    ($($t:ty),* $(,)?) => { $(unsafe impl AnyBits for $t {})* };
}
any_bits!(i8, u8, i16, u16, i32, u32, u64, isize, usize);
unsafe impl<T> AnyBits for *mut T {}
unsafe impl<T: AnyBits, const N: usize> AnyBits for [T; N] {}
unsafe impl<T: AnyBits, const N: usize> AnyBits for CArray<T, N> {}
// the structs of the game's tables: numbers and raw pointers all through
any_bits!(
    crate::types::AffineAnimCmd,
    crate::types::AnimCmd,
    crate::types::ApprenticeTrainer,
    crate::types::BagPocket,
    crate::types::BattleFrontierTrainer,
    crate::types::BattleMove,
    crate::types::Berry,
    crate::types::BerryCrushBerryData,
    crate::types::BgTemplate,
    crate::types::CompressedSpritePalette,
    crate::types::CompressedSpriteSheet,
    crate::types::ContestEffect,
    crate::types::ContestMove,
    crate::types::Decoration,
    crate::types::Evolution,
    crate::types::FacilityMon,
    crate::types::MapPosition,
    crate::types::MonCoords,
    crate::types::OamData,
    crate::types::PokemonCrySong,
    crate::types::RegionMapLocation,
    crate::types::RematchTrainer,
    crate::types::SpeciesInfo,
    crate::types::SpritePalette,
    crate::types::Trainer,
    crate::types::TrainerMoney,
    crate::types::UCoords32,
    crate::types::Weather,
    crate::types::WildPokemonHeader,
    crate::types::WindowTemplate
);

unsafe impl<T> AnyBits for *const T {}
any_bits!(
    crate::ffi::CompressedSpriteSheet,
    crate::ffi::CompressedSpritePalette
);

/// Tables that never change, so that one can be looked at as another type.
///
/// # Safety
///
/// The type must have no interior mutability and no padding.
pub unsafe trait Constant: 'static {}
unsafe impl<const N: usize> Constant for crate::ffi::RomBytes<N> {}
unsafe impl<T: 'static, const N: usize> Constant for [crate::ffi::RomPtr<T>; N] {}
unsafe impl<T: AnyBits + 'static, const N: usize> Constant for CArray<T, N> {}
unsafe impl<T: Constant> Constant for Aligned<T> {}
unsafe impl Constant for crate::ffi::OamData {}
unsafe impl Constant for crate::ffi::CompressedSpriteSheet {}
macro_rules! constant {
    ($($t:ty),*) => { $(unsafe impl<const N: usize> Constant for [$t; N] {})* };
}
constant!(i8, u8, i16, u16, i32, u32);

/// A table seen as the type C declares it with. (`CArray<T, 0>` stands for
/// C's `T x[]`: like all of a `CArray`, its index is not checked.)
#[inline(always)]
pub fn view<T: AnyBits, S: Constant>(table: &'static S) -> &'static T {
    const {
        assert!(size_of::<T>() <= size_of::<S>());
        assert!(align_of::<T>() <= align_of::<S>());
    }
    crate::global::View::of(table).seen::<T>().whole()
}

/// C pointer arithmetic: `p.at(i)` is `p + i` (wrapping, like the hardware).
pub trait CPtr: Sized {
    fn at<I: CIndex>(self, i: I) -> Self;
}

impl<T> CPtr for *mut T {
    #[inline(always)]
    fn at<I: CIndex>(self, i: I) -> Self {
        self.wrapping_offset(i.offset())
    }
}

impl<T> CPtr for *const T {
    #[inline(always)]
    fn at<I: CIndex>(self, i: I) -> Self {
        self.wrapping_offset(i.offset())
    }
}

/// A static that C would align to 4 bytes (GCC word-aligns global arrays
/// and structs; DMA and 32-bit copies rely on it). Derefs to the value, so
/// `sBuffer[i]` and `sState.field` read as usual.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Aligned<T>(pub T);

impl<T> core::ops::Deref for Aligned<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> core::ops::DerefMut for Aligned<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

/// A typed view of a const table that cdata.py stored as bytes: derefs to
/// the table, so `sTable[i].field` reads as in C.
pub struct Table<T: 'static>(crate::global::Rom<T>);

impl<T> Table<T> {
    pub const fn of<S>(table: &'static S) -> Self {
        Self(crate::global::Rom::of(table).seen())
    }
}

impl<T> core::ops::Deref for Table<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.0.whole()
    }
}
