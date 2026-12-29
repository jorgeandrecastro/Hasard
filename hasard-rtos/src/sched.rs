#[cfg(not(feature = "portable-atomic"))]
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
#[cfg(feature = "portable-atomic")]
use portable_atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::port::{self, Context, STACK_CANARY, STACK_WORDS, SyncCell};

pub const MAX_TASKS: usize = 12;
pub type TaskId = usize;
pub type Priority = u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Empty,
    Ready,
    Running,
    Sleeping,
}

#[repr(C)]
struct Task {
    ctx: Context,
    stack: [usize; STACK_WORDS],
    state: State,
    id: TaskId,
    priority: Priority,
    wake_at: u32,
    notify_pending: u32,
    notify_waiting: bool,
}

impl Task {
    const fn empty() -> Self {
        Self {
            ctx: Context::new(),
            stack: [STACK_CANARY; STACK_WORDS],
            state: State::Empty,
            id: 0,
            priority: 0,
            wake_at: 0,
            notify_pending: 0,
            notify_waiting: false,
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

/// Spawn a task that never returns (priority 1).
pub fn spawn(entry: fn() -> !) -> TaskId { spawn_prio(entry, 1) }

/// Spawn a task that never returns with explicit priority (higher = more important).
///
/// # Panics
/// Panics if task slots are full.
pub fn spawn_prio(entry: fn() -> !, priority: Priority) -> TaskId {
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
        t.priority = priority;
        t.wake_at = 0;
        s.count += 1;
        id
    })
}

fn wake_sleepers(s: &mut Scheduler, now: u32) {
    let mut i = 0;
    while i < s.count {
        if s.tasks[i].state == State::Sleeping && now.wrapping_sub(s.tasks[i].wake_at) < 0x8000_0000 {
            s.tasks[i].state = State::Ready;
        }
        i += 1;
    }
}

fn pick_next(s: &mut Scheduler, now: u32) -> usize {
    wake_sleepers(s, now);
    let n = s.count;
    if n == 0 { return 0; }
    // highest priority among Ready/Running
    let mut best_prio: i16 = -1;
    let mut i = 0;
    while i < n {
        let st = s.tasks[i].state;
        if st == State::Ready || st == State::Running {
            let p = s.tasks[i].priority as i16;
            if p > best_prio { best_prio = p; }
        }
        i += 1;
    }
    if best_prio < 0 { return s.current; }
    // round-robin among best_prio, starting after current
    let mut j = 1;
    while j <= n {
        let cand = (s.current + j) % n;
        let st = s.tasks[cand].state;
        if (st == State::Ready || st == State::Running) && (s.tasks[cand].priority as i16) == best_prio {
            return cand;
        }
        j += 1;
    }
    s.current
}

/// Called by trap handler (port). Interrupts are disabled in trap context on this hart.
#[unsafe(no_mangle)]
pub extern "C" fn schedule_on_trap(old_sp: usize, _from_tick: bool) -> usize {
    SCHED.with(&SCHED_LOCK, |s| {
        let now = port::ticks();
        let cur = s.current;
        s.tasks[cur].ctx.sp = old_sp;
        if s.tasks[cur].state == State::Running {
            s.tasks[cur].state = State::Ready;
        }
        let next = pick_next(s, now);
        s.current = next;
        s.tasks[next].state = State::Running;
        s.tasks[next].ctx.sp
    })
}

pub fn sleep_ticks(ticks: u32) {
    let wake_at = port::ticks().wrapping_add(ticks.max(1));
    SCHED.with(&SCHED_LOCK, |s| {
        let cur = s.current;
        s.tasks[cur].wake_at = wake_at;
        s.tasks[cur].state = State::Sleeping;
    });
    port::yield_now();
}

pub fn sleep_ms(ms: u32) {
    let hz = crate::port::TICK_HZ;
    let t = (ms.saturating_mul(hz) + 999) / 1000;
    sleep_ticks(t.max(1));
}

pub fn current_task_id() -> TaskId {
    SCHED.with(&SCHED_LOCK, |s| s.current)
}

pub fn task_init_notification(task: TaskId) {
    SCHED.with(&SCHED_LOCK, |s| { if task < s.count { s.tasks[task].notify_pending = 0; s.tasks[task].notify_waiting = false; } });
}

pub fn task_notify(task: TaskId) {
    SCHED.with(&SCHED_LOCK, |s| {
        if task < s.count {
            s.tasks[task].notify_pending = s.tasks[task].notify_pending.saturating_add(1);
            if s.tasks[task].notify_waiting { s.tasks[task].notify_waiting = false; s.tasks[task].state = State::Ready; }
        }
    });
}

pub fn task_wait_notification(timeout_ms: i32) -> u32 {
    let start = port::ticks();
    let hz = crate::port::TICK_HZ as u32;
    let timeout_ticks = if timeout_ms < 0 { u32::MAX } else { (((timeout_ms as u32).saturating_mul(hz) + 999) / 1000).max(1) };
    loop {
        let got = SCHED.with(&SCHED_LOCK, |s| {
            let cur = s.current;
            let p = s.tasks[cur].notify_pending;
            if p > 0 { s.tasks[cur].notify_pending = 0; Some(p) } else { s.tasks[cur].notify_waiting = true; s.tasks[cur].state = State::Sleeping; s.tasks[cur].wake_at = start.wrapping_add(timeout_ticks); None }
        });
        if let Some(p) = got { return p; }
        if timeout_ms == 0 { return 0; }
        if timeout_ms >= 0 && port::ticks().wrapping_sub(start) >= timeout_ticks { return 0; }
        port::yield_now();
    }
}


/// Start scheduler on current hart. Never returns.
fn idle_task() -> ! {
    loop { port::wfi(); }
}

/// Start scheduler on current hart. Never returns.
pub fn start(_cfg: crate::Config) -> ! {
    // cfg reserved for future ports (core_hz/tick_hz).
    // spawn idle task at lowest priority (0)
    let _ = spawn_prio(idle_task, 0);
    let sp = SCHED.with(&SCHED_LOCK, |s| {
        assert!(s.count >= 1, "rtos: no tasks");
        s.current = 0;
        s.tasks[0].state = State::Running;
        s.started = true;
        s.tasks[0].ctx.sp
    });
    trace_str("\n[rtos] start\n");
    // debug: print sp
    let mut v = sp; let mut hex=[0u8;8];
    for i in (0..8).rev(){ let n=(v&0xf) as u8; hex[i]=if n<10{b'0'+n}else{b'a'+n-10}; v>>=4; }
    trace_str("[rtos] sp="); for b in hex { trace_byte(b);} trace_str("\n");
    port::init_tick();
    trace_str("[rtos] tick init ok\n");
    {
        let frame = sp as *const u32;
        let mepc = unsafe { core::ptr::read(frame.add(0)) };
        let mstatus = unsafe { core::ptr::read(frame.add(1)) };
        trace_str("[rtos] mepc=");
        let mut v=mepc; for _ in 0..8 { let n=((v>>28)&0xf) as u8; trace_byte(if n<10{b'0'+n}else{b'a'+n-10}); v<<=4; }
        trace_str(" mstatus=");
        v=mstatus; for _ in 0..8 { let n=((v>>28)&0xf) as u8; trace_byte(if n<10{b'0'+n}else{b'a'+n-10}); v<<=4; }
        trace_str("\n");
    }
    trace_str("[rtos] start_first\n");
    // SAFETY: sp points to a prepared context frame for task 0 on its static stack.
    unsafe { port::start_first(sp) }
}

pub fn yield_now() {
    port::yield_now();
}

pub fn ticks() -> u32 { port::ticks() }
pub fn preempt_count() -> u32 { port::preempt_count() }

