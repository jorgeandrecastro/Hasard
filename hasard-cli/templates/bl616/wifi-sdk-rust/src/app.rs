use core::ffi::c_char;

unsafe extern "C" {
    fn hasard_oled_set_line(line: u32, s: *const c_char);
    fn vTaskDelay(ticks: u32);
}

fn set_line(line: u32, text: &[u8]) {
    unsafe { hasard_oled_set_line(line, text.as_ptr() as *const c_char); }
}

/// Your Rust app. Runs as a FreeRTOS task (SDK runtime owns WiFi/lwIP).
/// Status is shown on the SSD1306 (1 card + 1 screen, no UART needed).
pub fn main() -> ! {
    let mut ticks: u32 = 0;
    let mut buf = [0u8; 22];
    loop {
        let (ready, ip) = super::wifi_status();
        if ready {
            // "IP:x.x.x.x t=NNN"
            let mut n = 0;
            for b in b"IP:" { buf[n]=*b; n+=1; }
            n += fmt_u8(ip & 0xff, &mut buf[n..]); buf[n]=b'.'; n+=1;
            n += fmt_u8((ip >> 8) & 0xff, &mut buf[n..]); buf[n]=b'.'; n+=1;
            n += fmt_u8((ip >> 16) & 0xff, &mut buf[n..]); buf[n]=b'.'; n+=1;
            n += fmt_u8((ip >> 24) & 0xff, &mut buf[n..]);
            for b in b" t=" { if n<21 { buf[n]=*b; n+=1; } }
            n += fmt_u32(ticks, &mut buf[n..]);
            while n < 21 { buf[n] = b' '; n += 1; }
            buf[21] = 0;
            set_line(2, &buf);
            set_line(3, b"Rust: running\0");
        } else {
            set_line(3, b"Rust: wait WiFi\0");
        }
        ticks = ticks.wrapping_add(1);
        unsafe { vTaskDelay(1000); }
    }
}

fn fmt_u8(v: u32, out: &mut [u8]) -> usize { fmt_u32(v, out) }
fn fmt_u32(mut v: u32, out: &mut [u8]) -> usize {
    if v == 0 { if !out.is_empty() { out[0]=b'0'; } return 1; }
    let mut tmp = [0u8; 10]; let mut i = 0usize;
    while v > 0 && i < 10 { tmp[i] = b'0' + (v % 10) as u8; v /= 10; i += 1; }
    let mut n = 0usize; while i > 0 && n < out.len() { i -= 1; out[n] = tmp[i]; n += 1; }
    n
}
