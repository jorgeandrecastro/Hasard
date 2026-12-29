//! rtos_al ABI shim for Bouffalo WiFi blobs, backed by hasard-rtos.
//! WIP, not hardware-validated.

#![allow(non_camel_case_types, dead_code, unused_variables)]

use core::ffi::c_void;
use core::ptr;
#[cfg(not(feature = "portable-atomic"))]
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
#[cfg(feature = "portable-atomic")]
use portable_atomic::{AtomicBool, AtomicU32, Ordering};

pub static DBG_TASK_CREATE: AtomicU32 = AtomicU32::new(0);
pub static DBG_SEM_WAIT: AtomicU32 = AtomicU32::new(0);
pub static DBG_SEM_SIG: AtomicU32 = AtomicU32::new(0);
pub static DBG_MUTEX_LOCK: AtomicU32 = AtomicU32::new(0);
pub static DBG_QUEUE_READ: AtomicU32 = AtomicU32::new(0);
pub static DBG_QUEUE_WRITE: AtomicU32 = AtomicU32::new(0);
pub static DBG_NOTIFY_WAIT: AtomicU32 = AtomicU32::new(0);
pub static DBG_NOTIFY: AtomicU32 = AtomicU32::new(0);
pub static DBG_MALLOC: AtomicU32 = AtomicU32::new(0);
pub static DBG_LOCK: AtomicU32 = AtomicU32::new(0);
pub static DBG_SLEEP: AtomicU32 = AtomicU32::new(0);
pub static DBG_SEM_CREATE: AtomicU32 = AtomicU32::new(0);
pub static DBG_MUTEX_CREATE: AtomicU32 = AtomicU32::new(0);
pub static DBG_QUEUE_CREATE: AtomicU32 = AtomicU32::new(0);

use crate::sched;
use crate::port;

pub type rtos_task_fct = unsafe extern "C" fn(*mut c_void);
pub type rtos_task_handle = *mut c_void;
pub type rtos_prio = u32;
pub type rtos_queue = *mut c_void;
pub type rtos_semaphore = *mut c_void;
pub type rtos_mutex = *mut c_void;
pub type rtos_time_t = u32;

const MAX_MUTEX: usize = 64;
const MAX_SEM: usize = 64;
const MAX_TASKS: usize = 8;

#[repr(C)]
struct MutexObj { locked: AtomicBool, owner: AtomicU32, count: AtomicU32 }
#[repr(C)]
struct SemObj { count: AtomicU32, max: u32 }
#[repr(C)]
struct QueueObj { elt_size: u32, nb_elt: u32, head: u32, tail: u32, count: u32 }
struct TaskSlot { entry: core::cell::UnsafeCell<rtos_task_fct>, arg: core::cell::UnsafeCell<*mut c_void> }
unsafe impl Sync for TaskSlot {}

static MUTEX_POOL: [MutexObj; MAX_MUTEX] = [const { MutexObj { locked: AtomicBool::new(false), owner: AtomicU32::new(u32::MAX), count: AtomicU32::new(0) } }; MAX_MUTEX];
static SEM_POOL: [SemObj; MAX_SEM] = [const { SemObj { count: AtomicU32::new(0), max: 1 } }; MAX_SEM];
static TASK_POOL: [TaskSlot; MAX_TASKS] = [const { TaskSlot { entry: core::cell::UnsafeCell::new(trampoline_empty), arg: core::cell::UnsafeCell::new(ptr::null_mut()) } }; MAX_TASKS];
static MUTEX_USED: AtomicU32 = AtomicU32::new(0);
static SEM_USED: AtomicU32 = AtomicU32::new(0);
static TASK_USED: AtomicU32 = AtomicU32::new(0);

unsafe extern "C" fn trampoline_empty(_: *mut c_void) {}

fn now_ms() -> u32 { crate::now_ms() }

#[unsafe(no_mangle)]
pub extern "C" fn rtos_al_ms2tick(ms: i32) -> u32 { let hz = port::TICK_HZ; ((ms.max(0) as u32).saturating_mul(hz) + 999) / 1000 }
#[unsafe(no_mangle)]
pub extern "C" fn rtos_al_tick2ms(ticks: u32) -> u32 { ticks.saturating_mul(1000 / port::TICK_HZ) }
#[unsafe(no_mangle)]
pub extern "C" fn rtos_now(_isr: bool) -> rtos_time_t { now_ms() }
#[unsafe(no_mangle)]
pub extern "C" fn rtos_time_get(_isr: bool) -> rtos_time_t { now_ms() }
#[unsafe(no_mangle)]
pub extern "C" fn rtos_time_ms(_isr: bool) -> u32 { now_ms() }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_get_handle(_name: *const u8) -> rtos_task_handle {
    (sched::current_task_id() as usize) as rtos_task_handle
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_timeouts_start(_delay_ms: u32, _cb: Option<unsafe extern "C" fn(*mut c_void)>, _arg: *mut c_void) -> i32 { 0 }

const HEAP_SIZE: usize = 128 * 1024;
struct HeapMem(core::cell::UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for HeapMem {}
static HEAP_MEM: HeapMem = HeapMem(core::cell::UnsafeCell::new([0; HEAP_SIZE]));
static HEAP_OFF: AtomicU32 = AtomicU32::new(0);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_malloc(size: u32) -> *mut c_void {
    DBG_MALLOC.fetch_add(1, Ordering::Relaxed);
    let size = ((size as usize) + 7) & !7;
    let off = HEAP_OFF.fetch_add(size as u32, Ordering::Relaxed) as usize;
    if off + size > HEAP_SIZE { return ptr::null_mut(); }
    unsafe { ((*HEAP_MEM.0.get()).as_mut_ptr().add(off)).cast() }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_calloc(n: u32, size: u32) -> *mut c_void {
    let total = (n as usize).saturating_mul(size as usize) as u32;
    let p = unsafe { rtos_malloc(total) };
    if !p.is_null() { unsafe { ptr::write_bytes(p as *mut u8, 0, total as usize); } }
    p
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_free(_ptr: *mut c_void) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_dma_pool_prepare(pool: *mut c_void, _size: u32) -> *mut c_void {
    let p = pool as usize;
    if (0x62FC_0000..0x6300_0000).contains(&p) { (p - 0x4000_0000) as *mut c_void } else { pool }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void { unsafe { rtos_malloc(size as u32) } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(n: usize, size: usize) -> *mut c_void { unsafe { rtos_calloc(n as u32, size as u32) } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(_ptr: *mut c_void) {}


#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_create(mutex: *mut rtos_mutex) -> i32 {
    DBG_MUTEX_CREATE.fetch_add(1, Ordering::Relaxed);
    if mutex.is_null() { return -1; }
    let i = MUTEX_USED.fetch_add(1, Ordering::Relaxed) as usize;
    if i >= MAX_MUTEX { return -1; }
    MUTEX_POOL[i].locked.store(false, Ordering::Relaxed);
    MUTEX_POOL[i].owner.store(u32::MAX, Ordering::Relaxed);
    MUTEX_POOL[i].count.store(0, Ordering::Relaxed);
    unsafe { *mutex = (&MUTEX_POOL[i] as *const MutexObj as *mut MutexObj).cast(); }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_delete(_mutex: rtos_mutex) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_lock(mutex: rtos_mutex, _timeout_ms: i32) {
    DBG_MUTEX_LOCK.fetch_add(1, Ordering::Relaxed);
    if mutex.is_null() { return; }
    let m = unsafe { &*(mutex as *const MutexObj) };
    let me = sched::current_task_id() as u32;
    loop {
        let mask = crate::port::irq_disable();
        if !m.locked.load(Ordering::Relaxed) {
            m.locked.store(true, Ordering::Relaxed);
            m.owner.store(me, Ordering::Relaxed);
            m.count.store(1, Ordering::Relaxed);
            crate::port::irq_restore(mask);
            return;
        }
        if m.owner.load(Ordering::Relaxed) == me {
            m.count.fetch_add(1, Ordering::Relaxed);
            crate::port::irq_restore(mask);
            return;
        }
        crate::port::irq_restore(mask);
        sched::yield_now();
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_unlock(mutex: rtos_mutex) {
    if mutex.is_null() { return; }
    let m = unsafe { &*(mutex as *const MutexObj) };
    let mask = crate::port::irq_disable();
    let me = sched::current_task_id() as u32;
    if m.locked.load(Ordering::Relaxed) && m.owner.load(Ordering::Relaxed) == me {
        let c = m.count.load(Ordering::Relaxed);
        if c <= 1 { m.count.store(0, Ordering::Relaxed); m.owner.store(u32::MAX, Ordering::Relaxed); m.locked.store(false, Ordering::Release); }
        else { m.count.store(c-1, Ordering::Relaxed); }
    }
    crate::port::irq_restore(mask);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_create(sem: *mut rtos_semaphore, max_count: u32, init_count: u32) -> i32 {
    DBG_SEM_CREATE.fetch_add(1, Ordering::Relaxed);
    if sem.is_null() { return -1; }
    let i = SEM_USED.fetch_add(1, Ordering::Relaxed) as usize;
    if i >= MAX_SEM { return -1; }
    let slot = &SEM_POOL[i] as *const SemObj as *mut SemObj;
    unsafe { (*slot).count.store(init_count, Ordering::Relaxed); (*slot).max = max_count.max(1); *sem = slot.cast(); }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_delete(_sem: rtos_semaphore) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_wait(sem: rtos_semaphore, timeout_ms: i32) -> i32 {
    DBG_SEM_WAIT.fetch_add(1, Ordering::Relaxed);
    if sem.is_null() { return -1; }
    let s = unsafe { &*(sem as *const SemObj) };
    let start = now_ms();
    loop {
        let m = crate::port::irq_disable();
        let c = s.count.load(Ordering::Relaxed);
        if c > 0 { s.count.store(c-1, Ordering::Relaxed); crate::port::irq_restore(m); return 1; }
        crate::port::irq_restore(m);
        if timeout_ms == 0 { return 0; }
        if timeout_ms >= 0 && now_ms().wrapping_sub(start) >= timeout_ms as u32 { return 0; }
        sched::yield_now();
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_signal(sem: rtos_semaphore, _isr: bool) {
    DBG_SEM_SIG.fetch_add(1, Ordering::Relaxed);
    if sem.is_null() { return; }
    let s = unsafe { &*(sem as *const SemObj) };
    let m = crate::port::irq_disable();
    let c = s.count.load(Ordering::Relaxed);
    if c < s.max { s.count.store(c + 1, Ordering::Relaxed); }
    crate::port::irq_restore(m);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_create(elt_size: i32, nb_elt: i32, queue: *mut rtos_queue) -> i32 {
    DBG_QUEUE_CREATE.fetch_add(1, Ordering::Relaxed);
    if queue.is_null() || elt_size <= 0 || nb_elt <= 0 { return -1; }
    let hdr = core::mem::size_of::<QueueObj>();
    let cap = (elt_size as usize) * (nb_elt as usize);
    // SAFETY: static bump by leaking via a simple static buffer is not available here; use rtos_malloc-like stub not present.
    // Minimal: allocate from a fixed static arena.
    struct Arena(core::cell::UnsafeCell<[u8; 4096]>);
    unsafe impl Sync for Arena {}
    static ARENA: Arena = Arena(core::cell::UnsafeCell::new([0; 4096]));
    static ARENA_OFF: AtomicU32 = AtomicU32::new(0);
    let need = (hdr + cap + 3) & !3;
    let off = ARENA_OFF.fetch_add(need as u32, Ordering::Relaxed) as usize;
    if off + need > 4096 { return -1; }
    let mem = unsafe { ((*ARENA.0.get()).as_mut_ptr().add(off)) as *mut QueueObj };
    unsafe { (*mem).elt_size = elt_size as u32; (*mem).nb_elt = nb_elt as u32; (*mem).head=0; (*mem).tail=0; (*mem).count=0; *queue = mem.cast(); }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_delete(_queue: rtos_queue) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_is_empty(queue: rtos_queue) -> bool { if queue.is_null(){true}else{ unsafe{(*(queue as *mut QueueObj)).count==0} } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_is_full(queue: rtos_queue) -> bool { if queue.is_null(){true}else{ let q=unsafe{&*(queue as *mut QueueObj)}; q.count>=q.nb_elt } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_cnt(queue: rtos_queue) -> i32 { if queue.is_null(){0}else{ unsafe{(*(queue as *mut QueueObj)).count as i32} } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_write(queue: rtos_queue, msg: *mut c_void, timeout_ms: i32, _isr: bool) -> i32 {
    DBG_QUEUE_WRITE.fetch_add(1, Ordering::Relaxed);
    if queue.is_null() || msg.is_null() { return -1; }
    let start = now_ms();
    loop {
        let m = crate::port::irq_disable();
        let q = unsafe { &mut *(queue as *mut QueueObj) };
        if q.count < q.nb_elt {
            let storage = unsafe { (queue as *mut u8).add(core::mem::size_of::<QueueObj>()) };
            let off = (q.tail as usize) * (q.elt_size as usize);
            unsafe { ptr::copy_nonoverlapping(msg as *const u8, storage.add(off), q.elt_size as usize); }
            q.tail = (q.tail + 1) % q.nb_elt; q.count += 1;
            crate::port::irq_restore(m);
            return 0;
        }
        crate::port::irq_restore(m);
        if timeout_ms == 0 { return -1; }
        if timeout_ms >= 0 && now_ms().wrapping_sub(start) >= timeout_ms as u32 { return -1; }
        sched::yield_now();
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_read(queue: rtos_queue, msg: *mut c_void, timeout_ms: i32, _isr: bool) -> i32 {
    DBG_QUEUE_READ.fetch_add(1, Ordering::Relaxed);
    if queue.is_null() || msg.is_null() { return -1; }
    let start = now_ms();
    loop {
        let m = crate::port::irq_disable();
        let q = unsafe { &mut *(queue as *mut QueueObj) };
        if q.count > 0 {
            let storage = unsafe { (queue as *mut u8).add(core::mem::size_of::<QueueObj>()) };
            let off = (q.head as usize) * (q.elt_size as usize);
            unsafe { ptr::copy_nonoverlapping(storage.add(off), msg as *mut u8, q.elt_size as usize); }
            q.head = (q.head + 1) % q.nb_elt; q.count -= 1;
            crate::port::irq_restore(m);
            return 0;
        }
        crate::port::irq_restore(m);
        if timeout_ms == 0 { return -1; }
        if timeout_ms >= 0 && now_ms().wrapping_sub(start) >= timeout_ms as u32 { return -1; }
        sched::yield_now();
    }
}

// Task API: map to hasard-rtos static spawn slots.
unsafe extern "C" fn task_trampoline(arg: *mut c_void) {
    // not used; we pass through wrapper below
    let _ = arg;
}

fn make_task_fn(entry: rtos_task_fct, arg: *mut c_void) -> fn() -> ! {
    fn t0() -> ! { unsafe { ((*TASK_POOL[0].entry.get()))((*TASK_POOL[0].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t1() -> ! { unsafe { ((*TASK_POOL[1].entry.get()))((*TASK_POOL[1].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t2() -> ! { unsafe { ((*TASK_POOL[2].entry.get()))((*TASK_POOL[2].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t3() -> ! { unsafe { ((*TASK_POOL[3].entry.get()))((*TASK_POOL[3].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t4() -> ! { unsafe { ((*TASK_POOL[4].entry.get()))((*TASK_POOL[4].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t5() -> ! { unsafe { ((*TASK_POOL[5].entry.get()))((*TASK_POOL[5].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t6() -> ! { unsafe { ((*TASK_POOL[6].entry.get()))((*TASK_POOL[6].arg.get())) }; loop { sched::sleep_ms(1000); } }
    fn t7() -> ! { unsafe { ((*TASK_POOL[7].entry.get()))((*TASK_POOL[7].arg.get())) }; loop { sched::sleep_ms(1000); } }
    let idx = TASK_USED.fetch_add(1, Ordering::Relaxed) as usize;
    if idx >= MAX_TASKS { return t0; }
    unsafe { *TASK_POOL[idx].entry.get() = entry; *TASK_POOL[idx].arg.get() = arg; }
    match idx { 0=>t0,1=>t1,2=>t2,3=>t3,4=>t4,5=>t5,6=>t6,_=>t7 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_create(func: rtos_task_fct, name: *const u8, task_type: u32, stack_depth: u16, params: *mut c_void, prio: rtos_prio, task_handle: *mut rtos_task_handle) -> i32 {
    DBG_TASK_CREATE.fetch_add(1, Ordering::Relaxed);
    let _ = (name, task_type, stack_depth);
    let f = make_task_fn(func, params);
    let pr = ((prio as u8).saturating_add(1)).min(10);
    let id = sched::spawn_prio(f, pr);
    if !task_handle.is_null() { unsafe { *task_handle = id as rtos_task_handle; } }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_delete(_task_handle: rtos_task_handle) { /* not supported */ }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_suspend(duration_ms: i32) { if duration_ms > 0 { sched::sleep_ms(duration_ms as u32); } else { sched::yield_now(); } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_msleep(ms: u32) {
    DBG_SLEEP.fetch_add(1, Ordering::Relaxed); sched::sleep_ms(ms); }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_delay_ms(ms: u32) { sched::sleep_ms(ms); }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_trace(_fmt: *const u8) -> i32 { 0 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_yield(_isr: bool) { sched::yield_now(); }
#[unsafe(no_mangle)]
pub extern "C" fn rtos_priority_get(prio: rtos_prio) -> rtos_prio { prio }

static mut LOCK_NEST: u32 = 0;
static mut LOCK_MSTATUS: usize = 0;
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_lock() {
    DBG_LOCK.fetch_add(1, Ordering::Relaxed);
    let m = crate::port::irq_disable();
    unsafe { if LOCK_NEST == 0 { LOCK_MSTATUS = m; } LOCK_NEST = LOCK_NEST.saturating_add(1); }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_unlock() {
    unsafe {
        if LOCK_NEST > 0 { LOCK_NEST -= 1; }
        if LOCK_NEST == 0 { crate::port::irq_restore(LOCK_MSTATUS); }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_protect() -> u32 { crate::port::irq_disable() as u32 }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_unprotect(level: u32) { crate::port::irq_restore(level as usize); }


#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_init_notification(task: rtos_task_handle) -> i32 {
    let id = task as usize;
    sched::task_init_notification(id);
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_wait_notification(timeout: i32) -> i32 {
    DBG_NOTIFY_WAIT.fetch_add(1, Ordering::Relaxed);
    sched::task_wait_notification(timeout) as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_notify(task: rtos_task_handle, _isr: bool) {
    DBG_NOTIFY.fetch_add(1, Ordering::Relaxed);
    let id = task as usize;
    sched::task_notify(id);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_get_task_handle() -> rtos_task_handle {
    (sched::current_task_id() as usize) as rtos_task_handle
}

// macsw compatibility symbols (libmacsw expects these names)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_task_wait_notification(timeout_ms: u32) -> i32 {
    if timeout_ms == u32::MAX { return sched::task_wait_notification(-1) as i32; }
    sched::task_wait_notification(timeout_ms as i32) as i32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_task_notify_from_isr(task: rtos_task_handle) {
    let id = task as usize;
    sched::task_notify(id);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_task_resume() { /* wake via notification path; no-op */ }

