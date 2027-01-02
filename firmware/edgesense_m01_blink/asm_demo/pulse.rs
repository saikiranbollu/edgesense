#![no_std]
use core::ptr::write_volatile;

const BIT10: u32 = 1 << 10;

#[unsafe(no_mangle)]
pub unsafe fn pulse_plain(reg: *mut u32) {
    unsafe {
        *reg = BIT10;
        *reg = 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe fn pulse_volatile(reg: *mut u32) {
    unsafe {
        write_volatile(reg, BIT10);
        write_volatile(reg, 0);
    }
}
