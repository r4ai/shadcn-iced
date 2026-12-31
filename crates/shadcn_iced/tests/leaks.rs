//! The views are rebuilt on every update: what one allocates is freed with it.
use iced::Element;
use shadcn_iced::command::{command, item};
use shadcn_iced::input::input;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// The bytes allocated by the thread and not freed yet.
    static LIVE: Cell<isize> = const { Cell::new(0) };
}

struct Counting;

fn count(bytes: isize) {
    // The allocator outlives the thread locals.
    let _ = LIVE.try_with(|live| live.set(live.get() + bytes));
}

// SAFETY: every call is forwarded to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size() as isize);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        count(-(layout.size() as isize));
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The bytes that building and dropping `view` leaves behind.
fn leaked<'a>(view: impl Fn() -> Element<'a, String>) -> isize {
    // Whatever is allocated once.
    drop(view());

    let before = LIVE.get();
    for _ in 0..100 {
        drop(view());
    }
    LIVE.get() - before
}

#[test]
fn a_command_frees_its_texts() {
    let query = "query ".repeat(100);

    assert_eq!(
        leaked(|| {
            command(&query, |query| query)
                .placeholder("placeholder ".repeat(100))
                .group("Suggestions", [item("Calendar")])
                .into()
        }),
        0
    );
}

#[test]
fn an_input_frees_its_texts() {
    let value = "value ".repeat(100);

    assert_eq!(leaked(|| input("Name", value.clone()).into()), 0);
}
