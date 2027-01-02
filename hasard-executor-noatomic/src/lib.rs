#![no_std]
//! Experimental no-atomic single-core executor for BK7238/thumbv5te.
//!
//! Minimal static-task executor. No heap allocation, no native atomics.
//! Uses IRQ masking for queue/state (single-core).

use core::cell::Cell;
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use core::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

#[cfg(target_arch = "arm")]
unsafe extern "C" {
    fn hasard_bk7238_irq_disable() -> u32;
    fn hasard_bk7238_irq_restore(state: u32);
}

#[inline(always)]
fn cs_acquire() -> u32 {
    #[cfg(target_arch = "arm")]
    unsafe {
        hasard_bk7238_irq_disable()
    }
    #[cfg(not(target_arch = "arm"))]
    {
        0
    }
}

#[inline(always)]
fn cs_release(state: u32) {
    #[cfg(target_arch = "arm")]
    unsafe {
        hasard_bk7238_irq_restore(state);
    }
    #[cfg(not(target_arch = "arm"))]
    {
        let _ = state;
    }
}

#[inline(always)]
fn with_cs<R>(f: impl FnOnce() -> R) -> R {
    let s = cs_acquire();
    let r = f();
    cs_release(s);
    r
}

/// Max tasks supported by one executor instance.
pub const MAX_TASKS: usize = 8;

#[derive(Clone, Copy)]
struct TaskRef {
    exec: *const Executor,
    idx: usize,
}

impl TaskRef {
    const fn null() -> Self {
        Self {
            exec: core::ptr::null(),
            idx: usize::MAX,
        }
    }
}

const ST_IDLE: u8 = 0;
const ST_QUEUED: u8 = 1;
const ST_RUNNING: u8 = 2;
const ST_RUNNING_QUEUED: u8 = 3; // wake arrived while running

struct TaskSlot {
    fut: Cell<Option<Pin<&'static mut (dyn Future<Output = ()> + 'static)>>>,
    state: Cell<u8>,
    next: Cell<usize>,
    task_ref: Cell<TaskRef>,
}

impl TaskSlot {
    const fn new() -> Self {
        Self {
            fut: Cell::new(None),
            state: Cell::new(ST_IDLE),
            next: Cell::new(usize::MAX),
            task_ref: Cell::new(TaskRef::null()),
        }
    }
}

pub struct Executor {
    slots: [TaskSlot; MAX_TASKS],
    head: Cell<usize>,
    tail: Cell<usize>,
    _not_send: PhantomData<*const ()>,
}

// SAFETY: single-core access serialized by IRQ masking in enqueue/dequeue/poll paths.
unsafe impl Sync for Executor {}

impl Executor {
    pub const fn new() -> Self {
        Self {
            slots: [const { TaskSlot::new() }; MAX_TASKS],
            head: Cell::new(usize::MAX),
            tail: Cell::new(usize::MAX),
            _not_send: PhantomData,
        }
    }

    pub fn spawner(&'static self) -> Spawner {
        Spawner { exec: self }
    }

    fn enqueue(&'static self, idx: usize) {
        with_cs(|| {
            if idx >= MAX_TASKS {
                return;
            }
            match self.slots[idx].state.get() {
                ST_IDLE => {
                    self.slots[idx].state.set(ST_QUEUED);
                    self.push_back(idx);
                }
                ST_RUNNING => {
                    self.slots[idx].state.set(ST_RUNNING_QUEUED);
                }
                ST_QUEUED | ST_RUNNING_QUEUED => {}
                _ => {}
            }
        });
    }

    fn push_back(&'static self, idx: usize) {
        self.slots[idx].next.set(usize::MAX);
        let tail = self.tail.get();
        if tail == usize::MAX {
            self.head.set(idx);
            self.tail.set(idx);
        } else {
            self.slots[tail].next.set(idx);
            self.tail.set(idx);
        }
    }

    fn dequeue(&'static self) -> usize {
        with_cs(|| {
            let head = self.head.get();
            if head == usize::MAX {
                return usize::MAX;
            }
            let next = self.slots[head].next.get();
            self.head.set(next);
            if next == usize::MAX {
                self.tail.set(usize::MAX);
            }
            self.slots[head].next.set(usize::MAX);
            self.slots[head].state.set(ST_RUNNING);
            head
        })
    }

    /// # Safety
    /// `slot` must be unique for this executor and the future must live forever.
    pub unsafe fn spawn_static(
        &'static self,
        slot: usize,
        fut: Pin<&'static mut (dyn Future<Output = ()> + 'static)>,
    ) {
        assert!(slot < MAX_TASKS);
        with_cs(|| {
            self.slots[slot].task_ref.set(TaskRef {
                exec: self as *const Executor,
                idx: slot,
            });
            self.slots[slot].fut.set(Some(fut));
            self.slots[slot].state.set(ST_IDLE);
        });
        self.enqueue(slot);
    }

    /// Spawn a task into a static slot (convenience wrapper).
    ///
    /// # Safety
    /// `slot` must be unique for this executor and the future must live forever.
    pub unsafe fn spawn<F>(&'static self, slot: usize, fut: &'static mut F)
    where
        F: Future<Output = ()> + 'static,
    {
        let fut: Pin<&'static mut (dyn Future<Output = ()> + 'static)> =
            unsafe { Pin::new_unchecked(fut as &mut dyn Future<Output = ()>) };
        unsafe { self.spawn_static(slot, fut) };
    }

    pub fn run(&'static self, init: impl FnOnce(Spawner)) -> ! {
        self.run_with_idle(init, || {})
    }

    pub fn run_with_idle(&'static self, init: impl FnOnce(Spawner), mut idle: impl FnMut()) -> ! {
        init(self.spawner());
        loop {
            let idx = self.dequeue();
            if idx == usize::MAX {
                idle();
                continue;
            }
            let waker = unsafe { waker_for(self, idx) };
            let mut cx = Context::from_waker(&waker);
            let fut = with_cs(|| self.slots[idx].fut.take());
            if let Some(mut f) = fut {
                match f.as_mut().poll(&mut cx) {
                    Poll::Ready(()) => {
                        with_cs(|| {
                            self.slots[idx].state.set(ST_IDLE);
                        });
                    }
                    Poll::Pending => {
                        with_cs(|| {
                            self.slots[idx].fut.set(Some(f));
                            match self.slots[idx].state.get() {
                                ST_RUNNING_QUEUED => {
                                    self.slots[idx].state.set(ST_QUEUED);
                                    self.push_back(idx);
                                }
                                ST_RUNNING => {
                                    self.slots[idx].state.set(ST_IDLE);
                                }
                                _ => {}
                            }
                        });
                    }
                }
            } else {
                with_cs(|| self.slots[idx].state.set(ST_IDLE));
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct Spawner {
    exec: &'static Executor,
}

impl Spawner {
    /// # Safety
    /// Caller must provide a unique slot and a future that lives forever.
    pub unsafe fn spawn_static(
        &self,
        slot: usize,
        fut: Pin<&'static mut (dyn Future<Output = ()> + 'static)>,
    ) {
        unsafe { self.exec.spawn_static(slot, fut) };
    }

    /// # Safety
    /// Caller must provide a unique slot and a future that lives forever.
    pub unsafe fn spawn<F>(&self, slot: usize, fut: &'static mut F)
    where
        F: Future<Output = ()> + 'static,
    {
        unsafe { self.exec.spawn(slot, fut) };
    }

    pub fn executor(&self) -> &'static Executor {
        self.exec
    }
}

fn clone_waker(ptr: *const ()) -> RawWaker {
    RawWaker::new(ptr, &VTABLE)
}
fn wake_waker(ptr: *const ()) {
    wake_by_ref_waker(ptr);
}
fn wake_by_ref_waker(ptr: *const ()) {
    let slot = unsafe { &*(ptr as *const TaskSlot) };
    let tr = slot.task_ref.get();
    if !tr.exec.is_null() && tr.idx < MAX_TASKS {
        unsafe { (*tr.exec).enqueue(tr.idx) };
    }
}
fn drop_waker(_ptr: *const ()) {}

static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_waker, wake_waker, wake_by_ref_waker, drop_waker);

unsafe fn waker_for(exec: &'static Executor, idx: usize) -> Waker {
    let ptr = &exec.slots[idx] as *const TaskSlot as *const ();
    unsafe { Waker::from_raw(RawWaker::new(ptr, &VTABLE)) }
}

/// Store a future in a named static slot and spawn it.
///
/// Hides `static mut`/`MaybeUninit` boilerplate at the call site.
/// Use a unique `$storage` identifier per spawned task.
///
/// `hasard_executor_noatomic::spawn!(spawner, 0, OLED_FUT: OledFut = oled_future(...));`
#[macro_export]
macro_rules! spawn {
    ($spawner:expr, $slot:expr, $storage:ident : $ty:ty = $fut:expr) => {{
        static mut $storage: ::core::mem::MaybeUninit<$ty> = ::core::mem::MaybeUninit::uninit();
        unsafe {
            let __slot = (&raw mut $storage).as_mut().unwrap().write($fut);
            $spawner.spawn($slot, __slot)
        }
    }};
}
