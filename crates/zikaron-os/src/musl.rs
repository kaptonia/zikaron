#[cfg(target_arch = "x86_64")]
const SYS_RENAMEAT2: std::ffi::c_long = 316;
#[cfg(target_arch = "aarch64")]
const SYS_RENAMEAT2: std::ffi::c_long = 276;
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
compile_error!("the musl build gives renameat2 for x86_64 and aarch64 only: add this architecture's system call number");

unsafe extern "C" {
    fn syscall(number: std::ffi::c_long, ...) -> std::ffi::c_long;
}

// SAFETY: callers pass what renameat2(2) takes: two directory descriptors and two NUL-terminated paths that live for the call; the symbol is defined once, in this crate, for the musl build only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn renameat2(olddir: i32, from: *const std::ffi::c_char, newdir: i32, to: *const std::ffi::c_char, flags: u32) -> i32 {
    // SAFETY: the arguments are those of renameat2(2), passed through as the kernel takes them; musl's syscall sets errno and answers -1 on failure as the C library's wrapper does.
    unsafe { syscall(SYS_RENAMEAT2, olddir as std::ffi::c_long, from, newdir as std::ffi::c_long, to, flags as std::ffi::c_long) as i32 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_system_call_numbers_are_the_kernels() {
        #[cfg(target_arch = "x86_64")]
        assert_eq!(super::SYS_RENAMEAT2, 316);
        #[cfg(target_arch = "aarch64")]
        assert_eq!(super::SYS_RENAMEAT2, 276);
    }
}
