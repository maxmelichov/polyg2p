/// The processor time of this thread in seconds: waiting for a core while others work does not count.
#[cfg(unix)]
pub fn now() -> f64 {
    // SAFETY: a time of zeros is one (the struct has hidden fields on some systems), and the clock writes into it
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }, 0);
    t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
}

#[cfg(windows)]
pub fn now() -> f64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut std::ffi::c_void;
        fn GetThreadTimes(thread: *mut std::ffi::c_void, made: *mut [u32; 2], ended: *mut [u32; 2], kernel: *mut [u32; 2], user: *mut [u32; 2]) -> i32;
    }
    let mut t = [[0u32; 2]; 4];
    let [made, ended, kernel, user] = &mut t;
    // SAFETY: four FILETIMEs (low and high half, units of 100 ns) to write into
    assert_ne!(unsafe { GetThreadTimes(GetCurrentThread(), made, ended, kernel, user) }, 0);
    let seconds = |x: [u32; 2]| (u64::from(x[1]) << 32 | u64::from(x[0])) as f64 / 1e7;
    seconds(t[2]) + seconds(t[3])
}

#[cfg(not(any(unix, windows)))]
pub fn now() -> f64 {
    static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
    START.elapsed().as_secs_f64()
}
