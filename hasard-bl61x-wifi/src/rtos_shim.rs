//! RTOS shim for Bouffalo WiFi blobs (no FreeRTOS).
//!
//! ABI follows wifi6 `rtos_al.h` as used by the prebuilt BL616 libs.
//! This is a bring-up shim (spin/blocking, bump heap) to be validated on HW.

#![allow(non_camel_case_types, dead_code, unused_variables)]

use core::cell::UnsafeCell;
use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub type rtos_task_t = *mut c_void;
pub type rtos_task_handle = *mut c_void;
pub type rtos_prio = u32;
pub type rtos_queue = *mut c_void;
pub type rtos_semaphore = *mut c_void;
pub type rtos_mutex = *mut c_void;

#[repr(C)]
struct MutexObj {
    locked: AtomicBool,
}
#[repr(C)]
struct SemObj {
    count: AtomicU32,
    max: u32,
}

const MAX_MUTEX: usize = 64;
const MAX_SEM: usize = 64;
static MUTEX_POOL: [MutexObj; MAX_MUTEX] =
    [const { MutexObj { locked: AtomicBool::new(false) } }; MAX_MUTEX];
static SEM_POOL: [SemObj; MAX_SEM] =
    [const { SemObj { count: AtomicU32::new(0), max: 1 } }; MAX_SEM];
static MUTEX_USED: AtomicU32 = AtomicU32::new(0);
static SEM_USED: AtomicU32 = AtomicU32::new(0);
static TICKS: AtomicU32 = AtomicU32::new(1);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_create(mutex: *mut rtos_mutex) -> i32 {
    if mutex.is_null() {
        return -1;
    }
    let i = MUTEX_USED.fetch_add(1, Ordering::Relaxed) as usize;
    if i >= MAX_MUTEX {
        return -1;
    }
    MUTEX_POOL[i].locked.store(false, Ordering::Relaxed);
    unsafe { *mutex = (&MUTEX_POOL[i] as *const MutexObj as *mut MutexObj).cast() };
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_lock(mutex: rtos_mutex, _timeout_ms: i32) {
    if mutex.is_null() {
        return;
    }
    let m = unsafe { &*(mutex as *const MutexObj) };
    while m
        .locked
        .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        core::hint::spin_loop();
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_unlock(mutex: rtos_mutex) {
    if mutex.is_null() {
        return;
    }
    let m = unsafe { &*(mutex as *const MutexObj) };
    m.locked.store(false, Ordering::Release);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_mutex_delete(_mutex: rtos_mutex) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_create(
    sem: *mut rtos_semaphore,
    max_count: u32,
    init_count: u32,
) -> i32 {
    if sem.is_null() {
        return -1;
    }
    let i = SEM_USED.fetch_add(1, Ordering::Relaxed) as usize;
    if i >= MAX_SEM {
        return -1;
    }
    let slot = &SEM_POOL[i] as *const SemObj as *mut SemObj;
    unsafe {
        (*slot).count.store(init_count, Ordering::Relaxed);
        (*slot).max = max_count.max(1);
        *sem = slot.cast();
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_delete(_sem: rtos_semaphore) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_wait(sem: rtos_semaphore, _timeout_ms: i32) -> i32 {
    if sem.is_null() {
        return -1;
    }
    let s = unsafe { &*(sem as *const SemObj) };
    loop {
        let c = s.count.load(Ordering::Acquire);
        if c > 0
            && s.count
                .compare_exchange_weak(c, c - 1, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        {
            return 1; // got it (FreeRTOS-like pdTRUE)
        }
        core::hint::spin_loop();
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_semaphore_signal(sem: rtos_semaphore, _isr: bool) {
    if sem.is_null() {
        return;
    }
    let s = unsafe { &*(sem as *const SemObj) };
    loop {
        let c = s.count.load(Ordering::Relaxed);
        let n = if c < s.max { c + 1 } else { c };
        if s.count
            .compare_exchange_weak(c, n, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
        {
            return;
        }
    }
}

// Queue: rtos_queue_create(elt_size, nb_elt, *queue) -> int
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_create(elt_size: i32, nb_elt: i32, queue: *mut rtos_queue) -> i32 {
    if queue.is_null() || elt_size <= 0 || nb_elt <= 0 {
        return -1;
    }
    // minimal ring buffer allocated from bump heap
    let cap = (elt_size as usize) * (nb_elt as usize);
    let hdr = core::mem::size_of::<QueueObj>();
    let mem = unsafe { rtos_malloc((hdr + cap) as u32) } as *mut QueueObj;
    if mem.is_null() {
        return -1;
    }
    unsafe {
        (*mem).elt_size = elt_size as u32;
        (*mem).nb_elt = nb_elt as u32;
        (*mem).head = 0;
        (*mem).tail = 0;
        (*mem).count = 0;
        *queue = mem.cast();
    }
    0
}

#[repr(C)]
struct QueueObj {
    elt_size: u32,
    nb_elt: u32,
    head: u32,
    tail: u32,
    count: u32,
    // followed by storage
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_delete(_queue: rtos_queue) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_is_empty(queue: rtos_queue) -> bool {
    if queue.is_null() {
        return true;
    }
    unsafe { (*(queue as *mut QueueObj)).count == 0 }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_is_full(queue: rtos_queue) -> bool {
    if queue.is_null() {
        return true;
    }
    let q = unsafe { &*(queue as *mut QueueObj) };
    q.count >= q.nb_elt
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_cnt(queue: rtos_queue) -> i32 {
    if queue.is_null() {
        return 0;
    }
    unsafe { (*(queue as *mut QueueObj)).count as i32 }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_write(
    queue: rtos_queue,
    msg: *mut c_void,
    _timeout_ms: i32,
    _isr: bool,
) -> i32 {
    if queue.is_null() || msg.is_null() {
        return -1;
    }
    let q = unsafe { &mut *(queue as *mut QueueObj) };
    if q.count >= q.nb_elt {
        // spin a bit; bring-up only
        return -1;
    }
    let storage = unsafe { (queue as *mut u8).add(core::mem::size_of::<QueueObj>()) };
    let off = (q.tail as usize) * (q.elt_size as usize);
    unsafe {
        ptr::copy_nonoverlapping(msg as *const u8, storage.add(off), q.elt_size as usize);
    }
    q.tail = (q.tail + 1) % q.nb_elt;
    q.count += 1;
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_queue_read(
    queue: rtos_queue,
    msg: *mut c_void,
    _timeout_ms: i32,
    _isr: bool,
) -> i32 {
    if queue.is_null() || msg.is_null() {
        return -1;
    }
    let q = unsafe { &mut *(queue as *mut QueueObj) };
    if q.count == 0 {
        return -1;
    }
    let storage = unsafe { (queue as *mut u8).add(core::mem::size_of::<QueueObj>()) };
    let off = (q.head as usize) * (q.elt_size as usize);
    unsafe {
        ptr::copy_nonoverlapping(storage.add(off), msg as *mut u8, q.elt_size as usize);
    }
    q.head = (q.head + 1) % q.nb_elt;
    q.count -= 1;
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_time_ms(_isr: bool) -> u32 {
    TICKS.load(Ordering::Relaxed)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_now(_isr: bool) -> u32 {
    TICKS.load(Ordering::Relaxed)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_al_ms2tick(ms: i32) -> u32 {
    ms.max(0) as u32
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_al_tick2ms(ticks: u32) -> u32 {
    ticks
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_create(
    _func: Option<unsafe extern "C" fn(*mut c_void)>,
    _name: *const u8,
    _task_id: u8,
    _stack_depth: u16,
    _params: *mut c_void,
    _prio: rtos_prio,
    task_handle: *mut rtos_task_handle,
) -> i32 {
    // Bring-up: do NOT spawn a real task (no RTOS). Blobs' tasks will be
    // driven differently once we wire a real scheduler; for now record a handle.
    if !task_handle.is_null() {
        unsafe { *task_handle = ptr::dangling_mut::<u8>().cast() };
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_get_handle(_name: *const u8) -> rtos_task_t {
    ptr::dangling_mut::<u8>().cast()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_delete(_task_handle: rtos_task_handle) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_suspend(duration_ms: i32) {
    // crude spin delay (cpu MHz rough); just to avoid tight loops
    let loops = (duration_ms.max(0) as u32).saturating_mul(1000);
    for _ in 0..loops {
        core::hint::spin_loop();
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_init_notification(_task: rtos_task_handle) -> i32 {
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_wait_notification(_timeout: i32) -> i32 {
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_task_notify(_task: rtos_task_handle, _isr: bool) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_lock() {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_unlock() {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_protect() -> u32 {
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_unprotect(_level: u32) {}

const HEAP_SIZE: usize = 128 * 1024;
struct HeapMem(UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for HeapMem {}
static HEAP_MEM: HeapMem = HeapMem(UnsafeCell::new([0; HEAP_SIZE]));
static HEAP_OFF: AtomicU32 = AtomicU32::new(0);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_malloc(size: u32) -> *mut c_void {
    let size = ((size as usize) + 7) & !7;
    let off = HEAP_OFF.fetch_add(size as u32, Ordering::Relaxed) as usize;
    if off + size > HEAP_SIZE {
        return ptr::null_mut();
    }
    unsafe { (HEAP_MEM.0.get() as *mut u8).add(off).cast() }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_calloc(n: u32, size: u32) -> *mut c_void {
    let total = (n as usize).saturating_mul(size as usize) as u32;
    let p = unsafe { rtos_malloc(total) };
    if !p.is_null() {
        unsafe { ptr::write_bytes(p as *mut u8, 0, total as usize) };
    }
    p
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_free(_ptr: *mut c_void) {}

/// Caches a cacheable DMA pool and returns the uncached alias (BL61x: alias 0x22xxxxxx).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_dma_pool_prepare(pool: *mut c_void, _size: u32) -> *mut c_void {
    let p = pool as usize;
    // BL616: cacheable 0x62xxxxxx -> non-cacheable alias 0x22xxxxxx
    if (0x62FC_0000..0x6300_0000).contains(&p) {
        (p - 0x4000_0000) as *mut c_void
    } else {
        pool
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
    unsafe { rtos_malloc(size as u32) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(n: usize, size: usize) -> *mut c_void {
    unsafe { rtos_calloc(n as u32, size as u32) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(_ptr: *mut c_void) {}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pvPortMalloc(size: usize) -> *mut c_void {
    unsafe { rtos_malloc(size as u32) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vPortFree(_ptr: *mut c_void) {}

/// Time source used by some wifi code paths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_sys_now_ms() -> u32 {
    TICKS.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_get_task_handle() -> rtos_task_handle {
    ptr::dangling_mut::<u8>().cast()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtos_timeouts_start(_delay_ms: u32, _cb: Option<unsafe extern "C" fn(*mut c_void)>, _arg: *mut c_void) -> i32 {
    0
}
