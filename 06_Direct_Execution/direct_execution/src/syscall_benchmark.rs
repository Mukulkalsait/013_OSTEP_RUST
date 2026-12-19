use std::time::Instant;

use crate::SYSCALL_ITERATIONS;

pub fn behchmark_syscall(iter: usize) {
    println!("|=== SysCall Benchmarking ===|");

    unsafe {
        let fd = libc::open(c"/dev/null".as_ptr(), libc::O_RDONLY); // fd-3
        assert!(fd >= 0, "open failed");

        let mut byte = 0_u8; //bites.
        let start_time = Instant::now(); // timer
        for _ in 0..iter{
            let res = libc::read(fd,(&mut byte as *mut u8).cast() , 0);
            assert_eq!(res, 0, "read() failed")
        }
        let elapsed_time = start_time.elapsed();

        libc::close(fd);
        println!(
            " 1. READING 'Zero-byt1 file' Resualts:\n    ⏰ Total Time = {:?} ✅ | Time to complete the task.\n    ♾️ Avg Time   = {:?}ns ✅ | Time per SYS call | Total-Time/Total-Iter\n",
            elapsed_time, 
            elapsed_time.as_nanos() as f64 / SYSCALL_ITERATIONS as f64
        );
    }

    unsafe {
        let start_time = Instant::now();
        for _ in 0..iter{
            let pid = libc::getpid();
            assert!(pid >=0, "getpid() failed.");
        }
        let elapsed_time = start_time.elapsed();

        println!(
            " 2. GetPid() sys  call Resualts:\n    ⏰ Total Time = {:?} ✅ | Time to complete the task.\n    ♾️ Avg Time   = {:?}ns ✅ | Time per SYS call | Total-Time/Total-Iter\n",
            elapsed_time,
            elapsed_time.as_nanos() as f64 / SYSCALL_ITERATIONS as f64,
        );
    }
}
