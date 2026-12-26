//! Safe global variables.
//!
//! The game keeps its state in globals, as C does. `static mut` makes every
//! access unsafe; [`Global`] is the safe replacement for globals that are
//! read and written whole (counters, flags, ids, small structs): a `Cell`
//! that can live in a static.
//!
//! It is sound because the GBA has a single CPU core. The only concurrency
//! is interrupts, and `get`/`set` never hand out a reference, so an
//! interrupt can't observe a half-finished borrow; like in C, a
//! read-modify-write interrupted by a handler that writes the same global
//! loses one of the two writes, which the game already lives with.
//!
//! `Global<T>` has the layout of `T`, so the symbol stays compatible with
//! code that still declares it as a plain `T` (`extern { static gRngValue: u32; }`).

use core::cell::Cell;

#[repr(transparent)]
pub struct Global<T>(Cell<T>);

// SAFETY: single core; see the module documentation. No `T: Send` bound:
// there are no threads to send to, and the game's structs hold raw pointers.
unsafe impl<T> Sync for Global<T> {}

impl<T> Global<T> {
    pub const fn new(value: T) -> Self {
        Self(Cell::new(value))
    }

    /// A raw pointer to the value, for code that still works through pointers.
    pub const fn as_ptr(&self) -> *mut T {
        self.0.as_ptr()
    }
}

impl<T> Global<T> {
    /// For `gl!`: a cell, however it is given.
    #[doc(hidden)]
    #[inline(always)]
    pub fn itself(&self) -> &Self {
        self
    }
    /// For `gl!`: `cell` for no longer than what it is a part of.
    #[doc(hidden)]
    #[inline(always)]
    pub fn part<'a, U>(&'a self, cell: &'a Global<U>) -> &'a Global<U> {
        cell
    }
}

impl<T: Copy> Global<T> {
    /// For what an interrupt handler or a DMA changes behind the compiler.
    #[inline(always)]
    pub fn read_volatile(&self) -> T {
        Loan::to(self).peek()
    }
    #[inline(always)]
    pub fn write_volatile(&self, value: T) {
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        Loan::to(self).poke(value)
    }
    /// The current value.
    #[inline(always)]
    pub fn get(&self) -> T {
        self.0.get()
    }

    /// Replaces the value.
    #[inline(always)]
    pub fn set(&self, value: T) {
        self.0.set(value)
    }

    /// Sets the value to `f(value)` and returns the new value.
    #[inline(always)]
    pub fn update(&self, f: impl FnOnce(T) -> T) -> T {
        let new = f(self.get());
        self.set(new);
        new
    }
}

/// A field (or element) of a struct or array [`Global`], read or written by
/// value, like [`Global::get`] / [`Global::set`] for the whole value.
///
/// ```ignore
/// let keys = gl!(gMain.newKeys);          // read
/// gl!(gMain.state = 3);                   // write
/// gl!(gSprites[id].x2 += 1);              // read-modify-write
/// let p: *mut u8 = gl!(&raw gMain.state); // address, for pointer code
/// ```
///
/// The path after the static may only be `.field` and `[index]`, where an
/// index is a local variable or a literal (anything else is a compile
/// error): no method call, no dereference, nothing that runs code while the
/// place is formed. A value to store is evaluated before the place. So no
/// reference into the static outlives the one load or store, exactly as
/// with `get`/`set`. Any other index expression is evaluated into a local
/// before the place is formed. Rust arrays are bounds-checked; a [`CArray`]
/// is not, like C's (see its documentation).
///
/// The path may end in a call of a bitfield accessor (`gl!(gSprites[i].oam.
/// set_priority(1))`), only for the types marked [`BitFields`]. It may start
/// with any expression that is a [`Global`] (or a reference to one) in
/// parentheses, and `gl!(&gSprites[i])` is the element itself as a `Global`.
///
/// [`CArray`]: crate::c::CArray
#[macro_export]
macro_rules! gl {
    // the address of the place
    (&raw $g:ident $($p:tt)*) => { $crate::gl!(@raw ($g) [] $($p)*) };
    (&raw @at $g:path; $($p:tt)*) => { $crate::gl!(@raw ($g) [] $($p)*) };
    (&raw ($g:expr) $($p:tt)*) => { $crate::gl!(@raw ($g) [] $($p)*) };
    (@raw $g:tt [$($acc:tt)*]) => {{
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@cell $g [$($acc)*]).as_ptr()
    }};
    (@raw $g:tt [$($acc:tt)*] [$i:ident] $($rest:tt)*) => { $crate::gl!(@raw $g [$($acc)* [$i]] $($rest)*) };
    (@raw $g:tt [$($acc:tt)*] [$i:literal] $($rest:tt)*) => { $crate::gl!(@raw $g [$($acc)* [$i]] $($rest)*) };
    (@raw $g:tt [$($acc:tt)*] [$i:expr] $($rest:tt)*) => {{
        let index = $i;
        $crate::gl!(@raw $g [$($acc)* [index]] $($rest)*)
    }};
    (@raw $g:tt [$($acc:tt)*] $t:tt $($rest:tt)*) => { $crate::gl!(@raw $g [$($acc)* $t] $($rest)*) };
    // the place as a cell of its own
    (& $g:ident $($p:tt)*) => { $crate::gl!(@cell ($g) [] $($p)*) };
    (& @at $g:path; $($p:tt)*) => { $crate::gl!(@cell ($g) [] $($p)*) };
    (& ($g:expr) $($p:tt)*) => { $crate::gl!(@cell ($g) [] $($p)*) };
    (@cell $g:tt [$($acc:tt)*]) => {{
        $crate::gl!(@path $($acc)*);
        let whole = $g.itself();
        let at = whole.as_ptr();
        // SAFETY: a field/element projection of a valid `Global` is one too,
        // for as long (`part`), and `Global<U>` has `U`'s layout.
        #[allow(unused_unsafe, dangerous_implicit_autorefs)]
        let cell = unsafe { &*$crate::global::as_cell(&raw mut (*at)$($acc)*) };
        whole.part(cell)
    }};
    (@cell $g:tt [$($acc:tt)*] [$i:ident] $($rest:tt)*) => { $crate::gl!(@cell $g [$($acc)* [$i]] $($rest)*) };
    (@cell $g:tt [$($acc:tt)*] [$i:literal] $($rest:tt)*) => { $crate::gl!(@cell $g [$($acc)* [$i]] $($rest)*) };
    (@cell $g:tt [$($acc:tt)*] [$i:expr] $($rest:tt)*) => {{
        let index = $i;
        $crate::gl!(@cell $g [$($acc)* [index]] $($rest)*)
    }};
    (@cell $g:tt [$($acc:tt)*] $t:tt $($rest:tt)*) => { $crate::gl!(@cell $g [$($acc)* $t] $($rest)*) };
    // `place = value`, `place op= value` or a read of `place`
    (@w $g:tt [$($acc:tt)*] = $v:expr) => {{
        // `Place::set` computes the value before it forms the place. (The
        // place's type is known when the value is checked, so `Some(func)`
        // coerces to the field's fn pointer type.)
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).set($v);
    }};
    (@w $g:tt [$($acc:tt)*] += $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it += value);
    }};
    (@w $g:tt [$($acc:tt)*] -= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it -= value);
    }};
    (@w $g:tt [$($acc:tt)*] *= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it *= value);
    }};
    (@w $g:tt [$($acc:tt)*] /= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it /= value);
    }};
    (@w $g:tt [$($acc:tt)*] %= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it %= value);
    }};
    (@w $g:tt [$($acc:tt)*] &= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it &= value);
    }};
    (@w $g:tt [$($acc:tt)*] |= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it |= value);
    }};
    (@w $g:tt [$($acc:tt)*] ^= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it ^= value);
    }};
    (@w $g:tt [$($acc:tt)*] <<= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it <<= value);
    }};
    (@w $g:tt [$($acc:tt)*] >>= $v:expr) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it >>= value);
    }};
    (@w $g:tt [$($acc:tt)*]) => {{
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).touch(|it| *it)
    }};
    // a bitfield accessor
    (@w $g:tt [$($acc:tt)*] . $m:ident ()) => {{
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).fields().touch(|it| it.$m())
    }};
    (@w $g:tt [$($acc:tt)*] . $m:ident ($v:expr $(,)?)) => {{
        let value = $v;
        $crate::gl!(@path $($acc)*);
        $crate::gl!(@place $g [$($acc)*]).fields().touch(|it| it.$m(value))
    }};
    // the place itself, formed only when it is used
    (@place $g:tt [$($acc:tt)*]) => {
        $crate::global::Place::of($crate::gl!(@cell $g [$($acc)*]))
    };
    // an index: a local or a literal as is, anything else computed first
    (@w $g:tt [$($acc:tt)*] [$i:ident] $($rest:tt)*) => { $crate::gl!(@w $g [$($acc)* [$i]] $($rest)*) };
    (@w $g:tt [$($acc:tt)*] [$i:literal] $($rest:tt)*) => { $crate::gl!(@w $g [$($acc)* [$i]] $($rest)*) };
    (@w $g:tt [$($acc:tt)*] [$i:expr] $($rest:tt)*) => {{
        let index = $i;
        $crate::gl!(@w $g [$($acc)* [index]] $($rest)*)
    }};
    (@w $g:tt [$($acc:tt)*] $t:tt $($rest:tt)*) => {
        $crate::gl!(@w $g [$($acc)* $t] $($rest)*)
    };
    // the path may only be `.field` and `[local or literal]`
    (@path) => {};
    (@path . $f:ident $($rest:tt)*) => { $crate::gl!(@path $($rest)*) };
    (@path . 0 $($rest:tt)*) => { $crate::gl!(@path $($rest)*) };
    (@path [$i:ident] $($rest:tt)*) => { $crate::gl!(@path $($rest)*) };
    (@path [$i:literal] $($rest:tt)*) => { $crate::gl!(@path $($rest)*) };
    (@at $g:path; $($rest:tt)*) => { $crate::gl!(@w ($g) [] $($rest)*) };
    (($g:expr) $($rest:tt)*) => { $crate::gl!(@w ($g) [] $($rest)*) };
    ($g:ident $($rest:tt)*) => { $crate::gl!(@w ($g) [] $($rest)*) };
}

/// A cell that lives as long as the program: what the game's `T *` is when
/// it points into a global. Copied and compared like a pointer, but never
/// null (`Option<Ref<T>>` is the nullable one, with a pointer's layout).
#[allow(dead_code)]
pub type Ref<T> = &'static Global<T>;

/// A global that points to a struct set up while the game runs: a screen's
/// state on the heap, mostly. C's `static struct Foo *sFoo`.
///
/// Reaching the struct is safe; `unsafe` is where the pointer is set and
/// where the memory is freed, which is where it can go wrong.
///
/// While the pointer is null, [`Slot::r`] gives a page of zeros in ROM:
/// what's read is 0 and writes are ignored, like C's accesses through NULL
/// on the console (address 0 is the BIOS, which can't be written either).
#[repr(transparent)]
pub struct Slot<T>(Global<*mut T>);

const NULL_PAGE_SIZE: usize = 0x10000;

#[repr(C, align(8))]
struct NullPage(Cell<[u8; NULL_PAGE_SIZE]>);

// SAFETY: as for `Global`.
unsafe impl Sync for NullPage {}

#[cfg_attr(target_os = "none", unsafe(link_section = ".rodata.null_page"))]
static NULL_PAGE: NullPage = NullPage(Cell::new([0; NULL_PAGE_SIZE]));

impl<T> Slot<T> {
    /// Pointing nowhere yet.
    pub const fn new() -> Self {
        Self(Global::new(core::ptr::null_mut()))
    }

    /// Points the slot where `link` points.
    #[inline(always)]
    pub fn follow(&self, link: Link<T>) {
        self.0.set(link.0);
    }

    /// Points the slot at (part of) a global.
    #[inline(always)]
    pub fn point_at(&self, cell: Ref<T>) {
        self.0.set(cell.as_ptr());
    }

    /// Points the slot at `size` bytes from the heap, not cleared; null if
    /// there is no room (or `size` is too small for a `T`).
    ///
    /// The memory may be freed while a [`Ref`] into it is still around: that
    /// cell then shows whatever the heap keeps there next, which is valid
    /// for every `Zeroed` type as they have no invalid bytes.
    pub fn alloc(&self, size: u32) -> *mut T
    where
        T: crate::c::Zeroed,
    {
        let enough = size as usize >= size_of::<T>();
        let p = if enough {
            crate::malloc::Alloc(size).cast()
        } else {
            core::ptr::null_mut()
        };
        self.0.set(p);
        p
    }

    /// [`Slot::alloc`], cleared.
    pub fn alloc_zeroed(&self, size: u32) -> *mut T
    where
        T: crate::c::Zeroed,
    {
        let enough = size as usize >= size_of::<T>();
        let p = if enough {
            crate::malloc::AllocZeroed(size).cast()
        } else {
            core::ptr::null_mut()
        };
        self.0.set(p);
        p
    }

    /// Points the slot nowhere.
    #[inline(always)]
    pub fn clear(&self) {
        self.0.set(core::ptr::null_mut());
    }

    /// The pointer itself.
    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        self.0.get()
    }

    /// The same pointer as a [`Link`].
    #[inline(always)]
    pub fn link(&self) -> Link<T> {
        Loan(self.0.get(), core::marker::PhantomData)
    }

    /// The struct it points to.
    #[inline(always)]
    pub fn r(&self) -> Ref<T> {
        self.link().r()
    }
}

/// A local as a cell, for as long as it is borrowed (`Cell::from_mut`).
#[inline(always)]
#[allow(dead_code)]
pub fn lend<T: 'static>(value: &mut T) -> &Global<T> {
    Loan::of(value).r()
}

/// A pointer to data that is there for good: a table in ROM, or a global.
/// What C's `const T *` is in the game's structs. Null means "none".
///
/// Making one from a bare pointer is `unsafe`, and is where the promise is
/// made; reading through it is not. [`Rom::at`] is C's `p + i`: like a
/// [`CArray`](crate::c::CArray) index it is not checked, since the tables
/// don't know their length.
#[repr(transparent)]
pub struct View<'a, T>(*const T, core::marker::PhantomData<&'a Global<T>>);

/// A [`View`] of what is there for good.
pub type Rom<T> = View<'static, T>;

impl<'a, T> Clone for View<'a, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, T> Copy for View<'a, T> {}
impl<'a, T> PartialEq for View<'a, T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
// SAFETY: as for `Global`.
unsafe impl<'a, T> Sync for View<'a, T> {}
// SAFETY: null is a `Rom`.
unsafe impl<'a, T> crate::c::Zeroed for View<'a, T> {}

#[allow(dead_code)]
impl<'a, T> View<'a, T> {
    pub const NULL: Self = Self(core::ptr::null(), core::marker::PhantomData);

    pub const fn of(value: &'static T) -> Self {
        Self(value, core::marker::PhantomData)
    }
    /// The same pointer for something that keeps it after the borrow ends;
    /// `None` if it points into the stack, where only locals live.
    pub fn outliving(self) -> Option<Rom<T>> {
        #[cfg(target_os = "none")]
        const STACK: usize = 0x8000;
        #[cfg(not(target_os = "none"))]
        const STACK: usize = 0x80_0000;
        let here = 0u8;
        let above = (self.0 as usize).wrapping_sub(core::hint::black_box(&raw const here) as usize);
        (above >= STACK).then_some(View(self.0, core::marker::PhantomData))
    }
    /// A slice, from its first item on.
    #[inline(always)]
    pub const fn items(slice: &'a [T]) -> Self {
        Self(slice.as_ptr(), core::marker::PhantomData)
    }
    /// A local, for as long as it is borrowed.
    #[inline(always)]
    pub const fn lent(value: &'a T) -> Self {
        Self(value, core::marker::PhantomData)
    }
    pub const fn of_cell(cell: &'a Global<T>) -> Self {
        Self(cell.as_ptr(), core::marker::PhantomData)
    }
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
    pub const fn as_ptr(self) -> *mut T {
        self.0.cast_mut()
    }
    /// For what takes a [`Link`] but only reads. The console ignores writes
    /// to ROM.
    pub const fn link(self) -> Loan<'a, T> {
        Loan(self.0.cast_mut(), core::marker::PhantomData)
    }
    /// The same data seen as another type of the same bytes, for [`crate::c`].
    pub(crate) const fn seen<U>(self) -> View<'a, U> {
        View(self.0.cast(), core::marker::PhantomData)
    }
    /// The same data seen as another type of the same bytes.
    pub const fn cast<U: Copy>(self) -> View<'a, U> {
        View(self.0.cast(), core::marker::PhantomData)
    }
    #[inline(always)]
    pub fn at<I: crate::c::CIndex>(self, i: I) -> Self {
        Self(
            self.0.wrapping_offset(i.offset()),
            core::marker::PhantomData,
        )
    }
    /// As on a pointer. Defined here so that `p.wrapping_add(1)` can't mean
    /// the integer method of what `p` derefs to.
    #[inline(always)]
    pub fn wrapping_add(self, n: usize) -> Self {
        Self(self.0.wrapping_add(n), core::marker::PhantomData)
    }
    #[inline(always)]
    pub fn add(self, n: usize) -> Self {
        Self(self.0.wrapping_add(n), core::marker::PhantomData)
    }
    #[inline(always)]
    pub fn read(self) -> T
    where
        T: Copy + 'static,
    {
        self.get()
    }
    /// What it points at, for as long as the data is there: for good.
    #[inline(always)]
    pub fn whole(self) -> &'a T
    where
        T: 'static,
    {
        // SAFETY: the promise of `new`; for null, a page of zeros.
        unsafe { &*self.link().r().as_ptr() }
    }
    /// A read the compiler may not leave out or repeat.
    #[inline(always)]
    pub fn read_volatile(self) -> T
    where
        T: Copy + 'static,
    {
        self.link().r().read_volatile()
    }
    #[inline(always)]
    pub fn offset(self, i: isize) -> Self {
        Self(self.0.wrapping_offset(i), core::marker::PhantomData)
    }
    /// The value; for null, what a page of zeros holds.
    #[inline(always)]
    pub fn get(self) -> T
    where
        T: Copy + 'static,
    {
        self.link().r().get()
    }
}

/// A byte of a script.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Op(u8);

/// A place in one of the game's scripts (battle, AI or animation).
///
/// Making one from an address (`Script::new`) promises that a script is
/// there: that it goes on to its end command, and that the addresses in it,
/// where commands expect them, are of scripts and of the game's variables.
/// The commands then read their operands safely.
pub type Script = Rom<Op>;

#[allow(dead_code)]
impl Rom<Op> {
    #[inline(always)]
    pub fn byte<I: crate::c::CIndex>(self, i: I) -> u8 {
        self.at(i).get().0
    }
    /// The little-endian halfword at `i`, which need not be aligned.
    #[inline(always)]
    pub fn half<I: crate::c::CIndex>(self, i: I) -> u16 {
        let p = self.at(i);
        u16::from(p.byte(0)) | u16::from(p.byte(1)) << 8
    }
    #[inline(always)]
    pub fn word<I: crate::c::CIndex>(self, i: I) -> u32 {
        let p = self.at(i);
        u32::from(p.half(0)) | u32::from(p.half(2)) << 16
    }
    /// The script whose address is at `i`.
    #[inline(always)]
    pub fn target<I: crate::c::CIndex>(self, i: I) -> Self {
        Self(
            self.word(i) as usize as *const Op,
            core::marker::PhantomData,
        )
    }
    /// What the address at `i` is of.
    #[inline(always)]
    pub fn link_at<T: crate::c::AnyBits>(self, i: impl crate::c::CIndex) -> Link<T> {
        Link::mapped(self.word(i) as usize)
    }
    /// The function whose address is at `i`, as an `Option` of its type.
    #[inline(always)]
    pub fn code<F: Copy>(self, i: impl crate::c::CIndex) -> F {
        const { assert!(size_of::<F>() == size_of::<usize>()) };
        // SAFETY: what `Script` promises: where a command expects a function,
        // the scripts have the address of one of that type, or zero.
        unsafe { core::mem::transmute_copy(&(self.word(i) as usize)) }
    }
    /// The variable whose address is at `i`.
    #[inline(always)]
    pub fn var<I: crate::c::CIndex>(self, i: I) -> Ref<u8> {
        self.link_at::<u8>(i).r()
    }
}

#[allow(dead_code)]
impl<'a, T: 'static> Loan<'a, T> {
    /// The struct there, seen as another type of the same bytes.
    #[inline(always)]
    pub fn seen<U: Copy + 'static>(self) -> &'a Global<U> {
        self.cast::<U>().r()
    }
    /// One of the PokéNav's structs, which are bytes from the heap; null
    /// while that part of it isn't open.
    #[inline(always)]
    pub fn substruct(index: u32) -> Self
    where
        T: Copy,
    {
        crate::pokenav::GetSubstructPtr(index).cast()
    }
    /// A hardware register; null for any other address.
    pub const fn io(address: usize) -> Self
    where
        T: crate::c::AnyBits,
    {
        if address >= 0x0400_0000 && address < 0x0400_0400 && address % align_of::<T>() == 0 {
            Self(address as *mut T, core::marker::PhantomData)
        } else {
            Self::NULL
        }
    }
    #[inline(always)]
    pub fn read_volatile(self) -> T
    where
        T: Copy + 'static,
    {
        self.r().read_volatile()
    }
    #[inline(always)]
    pub fn write_volatile(self, value: T)
    where
        T: Copy,
    {
        self.r().write_volatile(value);
    }
    /// The table `TABLE`, stored as bytes, from its first element on.
    pub const fn table<S: crate::c::Constant>(table: &'static S) -> Self
    where
        T: crate::c::AnyBits,
    {
        Self(
            {
                assert!(size_of::<T>() <= size_of::<S>() && align_of::<T>() <= align_of::<S>());
                (&raw const *table).cast_mut().cast()
            },
            core::marker::PhantomData,
        )
    }
    /// An array in ROM, from its first element on.
    pub const fn first<const N: usize>(array: &'static crate::c::CArray<T, N>) -> Self {
        Self(array.0.as_ptr().cast_mut(), core::marker::PhantomData)
    }
    /// A place in video memory; null for any other address.
    pub const fn vram(address: usize) -> Self
    where
        T: crate::c::AnyBits,
    {
        if address >= 0x0600_0000 && address < 0x0601_8000 && address % align_of::<T>() == 0 {
            Self(address as *mut T, core::marker::PhantomData)
        } else {
            Self::NULL
        }
    }
    /// A place in the palettes, video memory or the sprite table (OAM); null
    /// for any other address.
    #[inline(always)]
    pub const fn video(address: usize) -> Self
    where
        T: crate::c::AnyBits,
    {
        let palette = address >= 0x0500_0000 && address < 0x0500_0400;
        let vram = address >= 0x0600_0000 && address < 0x0601_8000;
        let oam = address >= 0x0700_0000 && address < 0x0700_0400;
        if (palette || vram || oam) && address % align_of::<T>() == 0 {
            Self(address as *mut T, core::marker::PhantomData)
        } else {
            Self::NULL
        }
    }
    /// An address kept as a number (in a script, or split over a task's data):
    /// null unless the console has memory there and it is aligned for a `T`.
    #[inline(always)]
    pub const fn mapped(address: usize) -> Self
    where
        T: crate::c::AnyBits,
    {
        #[cfg(target_os = "none")]
        let there = match address >> 24 {
            2 => address < 0x0204_0000,
            3 => address < 0x0300_8000,
            4 => address < 0x0400_0400,
            5 | 7 => address & 0xFF_FFFF < 0x400,
            6 => address < 0x0601_8000,
            8 | 9 => true,
            0xE => address < 0x0E01_0000,
            _ => false,
        };
        // the unit tests keep whole addresses of their own globals
        #[cfg(not(target_os = "none"))]
        let there = address != 0;
        if there && address % align_of::<T>() == 0 {
            Self(address as *mut T, core::marker::PhantomData)
        } else {
            Self::NULL
        }
    }
    /// The cartridge's own ports: the clock's pins and the flash chip. Null
    /// for any other address.
    pub const fn bus(address: usize) -> Self
    where
        T: crate::c::AnyBits,
    {
        let pins = address >= 0x0800_00C4 && address < 0x0800_00CA;
        let flash = address >= 0x0E00_0000 && address < 0x0E01_0000;
        if (pins || flash) && address % align_of::<T>() == 0 {
            Self(address as *mut T, core::marker::PhantomData)
        } else {
            Self::NULL
        }
    }
    /// `size` bytes from the heap, or null. Fresh memory holds whatever was
    /// there before, which any `AnyBits` type can take.
    #[inline(always)]
    pub fn heap(zeroed: bool, size: u32) -> Self
    where
        T: crate::c::AnyBits,
    {
        let p = if zeroed {
            crate::malloc::AllocZeroed(size)
        } else {
            crate::malloc::Alloc(size)
        };
        Self(p.cast(), core::marker::PhantomData)
    }
    pub const fn rom(self) -> View<'a, T> {
        View(self.0, core::marker::PhantomData)
    }
    /// The address, for comparisons and arithmetic.
    #[inline(always)]
    pub fn addr(self) -> usize {
        self.0 as usize
    }
}

/// Compares the addresses.
impl<'a, T: 'static> View<'a, T> {
    /// A table stored as bytes.
    pub const fn table<S: crate::c::Constant>(table: &'static S) -> Self
    where
        T: crate::c::AnyBits,
    {
        Link::<T>::table(table).rom()
    }
    pub const fn first<const N: usize>(array: &'static crate::c::CArray<T, N>) -> Self {
        Link::first(array).rom()
    }
}

impl<'a, T> core::fmt::Debug for View<'a, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

impl<'a, T> PartialOrd for View<'a, T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

/// Null reads as a page of zeros.
impl<'a, T: 'static> core::ops::Deref for View<'a, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.whole()
    }
}

impl<'a, T> PartialOrd for Loan<'a, T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

/// `*p`, as in C. Null is a page of zeros, see [`Loan::r`].
impl<'a, T: 'static> core::ops::Deref for Loan<'a, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.rom().whole()
    }
}

impl<'a, T: 'static> core::ops::DerefMut for Loan<'a, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the promise of `new`; there are no threads, and the
        // reference lives for one expression.
        unsafe { &mut *self.r().as_ptr() }
    }
}

/// The script at a label of `asmdata`; with an index, an entry of a table of
/// scripts there.
/// The bytes at a label of the assembled data: `label!(gText_X)`.
#[macro_export]
macro_rules! label {
    ($name:ident) => {{
        // SAFETY: the labels are constants that point into `asmdata`'s statics.
        #[allow(unused_unsafe)]
        let label =
            unsafe { $crate::global::Link::<u8>::new($crate::asmdata::$name.cast_mut().cast()) }
                .rom();
        label
    }};
}

#[macro_export]
macro_rules! script {
    ($label:ident) => {{
        let s: $crate::global::Script = $crate::label!($label).cast();
        s
    }};
    ($table:ident [$i:expr]) => {{
        let i = $i;
        let s: $crate::global::Script = $crate::label!($table)
            .cast::<$crate::global::Script>()
            .at(i)
            .get();
        s
    }};
}

/// A struct's pointer to another struct (or a table of them) that the game
/// sets up while it runs. Null means "none yet".
///
/// Reaching the struct is safe, as with [`Slot`]; `unsafe` is where the
/// pointer is made.
#[repr(transparent)]
pub struct Loan<'a, T>(*mut T, core::marker::PhantomData<&'a Global<T>>);

/// A [`Loan`] of what is there for good: a global, or a struct on the heap.
///
/// A function that takes a `Loan<'_, T>` can't keep it, which the compiler
/// checks, so it can be given a local ([`Loan::of`]). One that stores the
/// pointer has to take a `Link<T>`.
pub type Link<T> = Loan<'static, T>;

impl<'a, T> Clone for Loan<'a, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, T> Copy for Loan<'a, T> {}
impl<'a, T> PartialEq for Loan<'a, T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
// SAFETY: as for `Global`.
unsafe impl<'a, T> Sync for Loan<'a, T> {}
// SAFETY: null is a `Link`.
unsafe impl<'a, T> crate::c::Zeroed for Loan<'a, T> {}

#[allow(dead_code)]
impl<'a, T> Loan<'a, T> {
    /// The same data seen as another type of the same bytes.
    pub const fn cast<U: Copy>(self) -> Loan<'a, U> {
        Loan(self.0.cast(), core::marker::PhantomData)
    }
    /// As on a pointer. Defined here so that `p.wrapping_add(1)` can't mean
    /// the integer method of what `p` derefs to.
    #[inline(always)]
    pub fn wrapping_add(self, n: usize) -> Self {
        Self(self.0.wrapping_add(n), core::marker::PhantomData)
    }
    #[inline(always)]
    pub fn add(self, n: usize) -> Self {
        Self(self.0.wrapping_add(n), core::marker::PhantomData)
    }
    #[inline(always)]
    pub fn sub(self, n: usize) -> Self {
        Self(self.0.wrapping_sub(n), core::marker::PhantomData)
    }
    /// What it points at. The pointer needs no alignment beyond the type's.
    #[inline(always)]
    pub fn read(self) -> T
    where
        T: Copy + 'static,
    {
        self.r().get()
    }
    #[inline(always)]
    pub fn write(self, value: T)
    where
        T: Copy + 'static,
    {
        self.r().set(value);
    }
    /// A plain volatile read: nothing but the load, so that code copied to RAM
    /// can use it. Unlike [`Loan::r`] it doesn't look out for null.
    #[inline(always)]
    pub fn peek(self) -> T
    where
        T: Copy,
    {
        // SAFETY: the promise of `new`.
        unsafe { self.0.read_volatile() }
    }
    /// The write to go with [`Loan::peek`].
    #[inline(always)]
    pub fn poke(self, value: T)
    where
        T: Copy,
    {
        // SAFETY: the promise of `new`.
        unsafe { self.0.write_volatile(value) }
    }
    /// C's `memmove`, `n` items long.
    #[inline(always)]
    pub fn copy_from(self, src: View<'_, T>, n: usize)
    where
        T: crate::c::AnyBits,
    {
        // SAFETY: the promises of both `new`s; the two may overlap.
        unsafe { core::ptr::copy(src.0, self.0, n) }
    }
    /// C's `memset`, `n` items long.
    #[inline(always)]
    pub fn write_bytes(self, value: u8, n: usize)
    where
        T: crate::c::AnyBits,
    {
        // SAFETY: the promise of `new`; any byte makes a valid `T`.
        unsafe { self.0.write_bytes(value, n) }
    }
    pub const NULL: Self = Self(core::ptr::null_mut(), core::marker::PhantomData);

    /// # Safety
    ///
    /// `p` must be null, or point to a valid `T` (or a table of them) that stays
    /// there as long as the result is used. Moving on with [`Loan::at`] isn't
    /// checked.
    pub const unsafe fn new(p: *mut T) -> Self {
        Self(p, core::marker::PhantomData)
    }
    /// A local, for as long as it is borrowed: `f(Loan::of(&mut x))`.
    #[inline(always)]
    pub const fn of(value: &'a mut T) -> Self {
        Self(value, core::marker::PhantomData)
    }
    /// A local array, from its first item on. Going past its end isn't
    /// checked, see [`Loan::at`].
    #[inline(always)]
    pub fn items<A: crate::c::Items<T> + ?Sized>(array: &'a mut A) -> Self {
        Self(array.first_item(), core::marker::PhantomData)
    }
    pub const fn to(cell: &'a Global<T>) -> Self {
        Self(cell.as_ptr(), core::marker::PhantomData)
    }
    #[inline(always)]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
    #[inline(always)]
    pub const fn ptr(self) -> *mut T {
        self.0
    }
    /// `size` bytes from the heap, cleared; null if there is no room (or
    /// `size` is too small for a `T`). See [`Slot::alloc`].
    pub fn alloc_zeroed(size: u32) -> Self
    where
        T: crate::c::Zeroed,
    {
        if size as usize >= size_of::<T>() {
            Self(
                crate::malloc::AllocZeroed(size).cast(),
                core::marker::PhantomData,
            )
        } else {
            Self::NULL
        }
    }
    /// The `i`th of the structs. Like a [`CArray`](crate::c::CArray) index
    /// it is not checked.
    #[inline(always)]
    pub fn at<I: crate::c::CIndex>(self, i: I) -> Self {
        Self(
            self.0.wrapping_offset(i.offset()),
            core::marker::PhantomData,
        )
    }
    /// The struct; for null, a page of zeros.
    #[inline(always)]
    pub fn r(self) -> &'a Global<T>
    where
        T: 'static,
    {
        const { assert!(size_of::<T>() <= NULL_PAGE_SIZE && align_of::<T>() <= 8) };
        let p = if self.0.is_null() {
            NULL_PAGE.0.as_ptr().cast()
        } else {
            self.0
        };
        // SAFETY: the promise of `new`, or a page of zeros big enough.
        unsafe { &*p.cast() }
    }
}

/// The first `len` items of a table, such as a pocket of the bag: a `Loan`
/// that knows where it ends.
#[derive(Clone, Copy)]
pub struct List<'a, T> {
    first: Loan<'a, T>,
    len: usize,
}

#[allow(dead_code)]
impl<'a, T: Copy + 'static> List<'a, T> {
    pub fn new(first: Loan<'a, T>, len: usize) -> Self {
        Self { first, len }
    }
    pub fn of(items: &'a mut [T]) -> Self {
        let len = items.len();
        Self::new(Loan::items(items), len)
    }
    pub fn len(self) -> usize {
        self.len
    }
    pub fn get(self, i: usize) -> Option<T> {
        (i < self.len).then(|| self.first.add(i).read())
    }
    /// Past the end this does nothing.
    pub fn set(self, i: usize, item: T) {
        if i < self.len {
            self.first.add(i).write(item);
        }
    }
    pub fn iter(self) -> impl Iterator<Item = T> + 'a {
        (0..self.len).map(move |i| self.first.add(i).read())
    }
    pub fn swap(self, i: usize, j: usize) {
        if let (Some(a), Some(b)) = (self.get(i), self.get(j)) {
            self.set(i, b);
            self.set(j, a);
        }
    }
    /// C's sorting loop: for every pair i < j in order, swaps them when
    /// `should_swap(self[i], self[j])`.
    pub fn swap_pairs(self, should_swap: impl Fn(T, T) -> bool) {
        for i in 0..self.len {
            for j in i + 1..self.len {
                if let (Some(a), Some(b)) = (self.get(i), self.get(j)) {
                    if should_swap(a, b) {
                        self.swap(i, j);
                    }
                }
            }
        }
    }
}

/// For `gl!`: the address of a value, as that of a cell.
#[doc(hidden)]
#[inline(always)]
pub fn as_cell<T>(value: *mut T) -> *const Global<T> {
    value.cast()
}

/// Whether two cells are the same one.
#[inline(always)]
#[allow(dead_code)]
pub fn same<T>(a: &Global<T>, b: &Global<T>) -> bool {
    core::ptr::eq(a, b)
}

/// Structs whose `&self` / `&mut self` methods are bitfield accessors.
///
/// # Safety
///
/// No method of the type may reach a [`Global`]: `gl!` calls them with a
/// reference into one.
pub unsafe trait BitFields {}

/// A place in a [`Global`] about to be written; see `gl!`.
#[doc(hidden)]
pub struct Place<'a, T>(&'a Global<T>);

impl<'a, T> Place<'a, T> {
    #[inline(always)]
    pub fn of(cell: &'a Global<T>) -> Self {
        Self(cell)
    }

    /// Reads or changes the place.
    #[inline(always)]
    pub fn touch<R>(self, f: impl FnOnce(&mut T) -> R) -> R {
        // SAFETY: a cell's value; `gl!` passes closures that do one load, one
        // store or one accessor of a `BitFields` type.
        unsafe { f(&mut *self.0.as_ptr()) }
    }

    /// Stores `value` (already computed by the caller) in the place.
    #[inline(always)]
    pub fn set(self, value: T) {
        self.touch(|it| *it = value);
    }

    /// The place, if its type's methods are bitfield accessors.
    #[inline(always)]
    pub fn fields(self) -> Self
    where
        T: BitFields,
    {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Global;

    static COUNTER: Global<u32> = Global::new(0);

    #[test]
    fn get_set_update() {
        COUNTER.set(41);
        assert_eq!(COUNTER.update(|n| n + 1), 42);
        assert_eq!(COUNTER.get(), 42);
    }

    #[derive(Clone, Copy)]
    struct Inner {
        a: [u16; 4],
        b: u8,
    }
    struct Outer {
        x: u32,
        inner: [Inner; 3],
    }
    static OUTER: Global<Outer> = Global::new(Outer {
        x: 0,
        inner: [Inner { a: [0; 4], b: 0 }; 3],
    });

    #[test]
    fn field_places() {
        let i = 2;
        gl!(OUTER.x = 7);
        gl!(OUTER.x += 3);
        gl!(OUTER.x <<= 1);
        gl!(OUTER.inner[i].a[1] = 5);
        gl!(OUTER.inner[i].a[1] |= 0x30);
        gl!(OUTER.inner[0].b = gl!(OUTER.inner[i].a[1]) as u8);
        gl!(@at crate::global::tests::OUTER; .inner[1].b -= 1);
        assert_eq!(gl!(OUTER.x), 20);
        assert_eq!(gl!(OUTER.inner[i].a[1]), 0x35);
        assert_eq!(gl!(OUTER.inner[0].b), 0x35);
        assert_eq!(gl!(OUTER.inner[1].b), 0xff_u8.wrapping_add(0));
        let one = |n: usize| n - 1;
        gl!(OUTER.inner[one(3)].a[one(1)] = 9);
        assert_eq!(gl!(OUTER.inner[i].a[0]), 9);
        let cell = gl!(&OUTER.inner[one(3)]);
        gl!(cell.b = 4);
        assert_eq!(gl!((gl!(&OUTER.inner[2])).b), 4);
        let p = gl!(&raw OUTER.inner[i].a[1]);
        fn f() {}
        static FNS: Global<[Option<fn()>; 2]> = Global::new([None; 2]);
        gl!(FNS[1] = Some(f));
        assert!(gl!(FNS[1]).is_some());
        assert_eq!(
            p as usize,
            OUTER.as_ptr() as usize
                + core::mem::offset_of!(Outer, inner)
                + 2 * core::mem::size_of::<Inner>()
                + 2
        );
    }
}

/// What a null pointer to a struct stands for: a page of zeros.
#[inline(always)]
pub fn nothing<T: 'static>() -> Ref<T> {
    Link::<T>::NULL.r()
}

/// A global seen as another type of the same size, whose bytes are plain data.
macro_rules! seen_as {
    ($($(#[$doc:meta])* $name:ident: $g:path => $t:ty;)*) => { $(
        $(#[$doc])*
        #[inline(always)]
        pub fn $name() -> Ref<$t> {
            const fn check<A, B: crate::c::AnyBits>(_: &Global<A>) {
                assert!(size_of::<A>() == size_of::<B>() && align_of::<A>() >= align_of::<B>());
            }
            const { check::<_, $t>(&$g) };
            Loan::to(&$g).cast::<$t>().r()
        }
    )* };
}
seen_as! {
    scanline_buffers: crate::scanline_effect::gScanlineEffectRegBuffers => crate::c::CArray<crate::c::CArray<u16, 960>, 2>;
    decompression_buffer: crate::decompress::gDecompressionBuffer => crate::c::CArray<u8, 0x4000>;
    oam_matrices: crate::sprite::gOamMatrices => crate::c::CArray<crate::types::OamMatrix, 32>;
}
