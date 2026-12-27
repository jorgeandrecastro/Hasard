use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::port::{self, Context, STACK_CANARY, STACK_WORDS, SyncCell};

pub const MAX_TASKS: usize = 4;
pub type TaskId = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Empty,
    Ready,
    Running,
}

#[repr(C)]
struct Task {
    ctx: Context,
    stack: [usize; STACK_WORDS],
    state: State,
    id: TaskId,
}

impl Task {
    const fn empty() -> Self {
        Self {
            ctx: Context::new(),
            stack: [STACK_CANARY; STACK_WORDS],
            state: State::Empty,
            id: 0,
        }
    }
}

struct Scheduler {
    tasks: [Task; MAX_TASKS],
    current: usize,
    count: usize,
    started: bool,
}

impl Scheduler {
    const fn new() -> Self {
        Self {
            tasks: [const { Task::empty() }; MAX_TASKS],
            current: 0,
            count: 0,
            started: false,
        }
    }
}

static SCHED: SyncCell<Scheduler> = SyncCell::new(Scheduler::new());
static SCHED_LOCK: AtomicBool = AtomicBool::new(false);
static TRACE_UART: AtomicUsize = AtomicUsize::new(0x2000_A000);

pub fn set_trace_uart(base: usize) {
    TRACE_UART.store(base, Ordering::Relaxed);
}

/// Trace one byte to UART (assumes UART already configured by bootloader/app).
pub fn trace_byte(b: u8) {
    let base = TRACE_UART.load(Ordering::Relaxed);
    port::trace_byte(base, b);
}

pub fn trace_str(s: &str) {
    for &b in s.as_bytes() {
        if b == b'\n' {
            trace_byte(b'\r');
        }
        trace_byte(b);
    }
}

/// Spawn a task that never returns.
///
/// # Panics
/// Panics if task slots are full.
pub fn spawn(entry: fn() -> !) -> TaskId {
    SCHED.with(&SCHED_LOCK, |s| {
        assert!(s.count < MAX_TASKS, "rtos: task slots full");
        let id = s.count;
        let t = &mut s.tasks[id];
        t.id = id;
        let mut i = 0;
        while i < STACK_WORDS {
            t.stack[i] = STACK_CANARY;
            i += 1;
        }
        t.ctx = port::make_context(entry as usize, &mut t.stack);
        t.state = State::Ready;
        s.count += 1;
        id
    })
}

fn pick_next(s: &Scheduler) -> usize {
    let n = s.count;
    if n == 0 {
        return 0;
    }
    let mut i = 1;
    while i <= n {
        let cand = (s.current + i) % n;
        if s.tasks[cand].state == State::Ready || s.tasks[cand].state == State::Running {
            return cand;
        }
        i += 1;
    }
    s.current
}

/// Called by port yield asm. Saves old sp, picks next task, returns next sp.
#[unsafe(no_mangle)]
pub extern "C" fn hasard_rtos_schedule(old_sp: usize) -> usize {
    SCHED.with(&SCHED_LOCK, |s| {
        let cur = s.current;
        s.tasks[cur].ctx.sp = old_sp;
        if s.tasks[cur].state == State::Running {
            s.tasks[cur].state = State::Ready;
        }
        let next = pick_next(s);
        s.current = next;
        s.tasks[next].state = State::Running;
        let new_sp = s.tasks[next].ctx.sp;
        trace_byte(b'[');
        trace_byte(b'0' + (cur as u8 % 10));
        trace_byte(b'-');
        trace_byte(b'>');
        trace_byte(b'0' + (next as u8 % 10));
        trace_byte(b']');
        new_sp
    })
}

/// Start scheduler on current hart. Never returns.
pub fn start(cfg: crate::Config) -> ! {
    set_trace_uart(cfg.trace_uart_base);
    let sp = SCHED.with(&SCHED_LOCK, |s| {
        assert!(s.count >= 1, "rtos: no tasks");
        s.current = 0;
        s.tasks[0].state = State::Running;
        s.started = true;
        s.tasks[0].ctx.sp
    });
    trace_str("\n[rtos] start\n");
    // SAFETY: sp points to a prepared context frame for task 0 on its static stack.
    unsafe { port::start_first(sp) }
}

pub fn yield_now() {
    port::yield_now();
}
