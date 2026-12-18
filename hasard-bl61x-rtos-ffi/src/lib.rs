#![no_std]
//! BL61x FreeRTOS/SDK C FFI bring-up primitives (WIP).

pub mod ffi {
    unsafe extern "C" {
        pub fn vTaskDelay(ticks: u32);
        pub fn vTaskStartScheduler();
        pub fn xTaskCreate(
            entry: unsafe extern "C" fn(*mut core::ffi::c_void),
            name: *const u8,
            stack: u16,
            arg: *mut core::ffi::c_void,
            prio: u32,
            handle: *mut *mut core::ffi::c_void,
        ) -> i32;
        pub fn pvPortMalloc(size: usize) -> *mut core::ffi::c_void;
        pub fn vPortFree(p: *mut core::ffi::c_void);
        pub fn hasard_start_freertos_app() -> !;
    }
}
