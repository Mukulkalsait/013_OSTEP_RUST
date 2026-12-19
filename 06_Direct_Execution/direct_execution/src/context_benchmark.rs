use std::time::Instant;

use libc::{close, write};

/// write exactly 1 byte throught pipe.
fn write_byte(fd: libc::c_int, byte: u8) -> bool {
    unsafe { libc::write(fd, (&byte as *const u8).cast(), 1) == 1 }
}

/// read exactly 1 byte throught pipe.
fn read_byte(fd: libc::c_int, byte: &mut u8) -> bool {
    unsafe { libc::read(fd, (byte as *mut u8).cast(), 1) == 1 }
}

pub fn benchmark_context_switches(context_iter: usize, warmup_iter: usize) {
    println!("|=== Pipe/context-switch benchmark ===|");

    unsafe {
        let mut p2c = [0; 2]; // parent write child read
        assert_eq!(libc::pipe(p2c.as_mut_ptr()), 0, "pipe p2c Failed");

        let mut c2p = [0; 2]; // child write parent read.
        assert_eq!(libc::pipe(c2p.as_mut_ptr()), 0, "pipe c2p Failed");

        let pid = libc::fork();
        assert!(pid >= 0, "Pipe Faild: Linux return -1");

        if pid == 0 {
            // Y: child
            libc::close(p2c[1]);
            libc::close(c2p[0]);

            for _ in 0..(context_iter + warmup_iter) {
                let mut byte = 0_u8;

                // Wait parent to send byte.
                if !read_byte(p2c[0], &mut byte) {
                    libc::_exit(2);
                }

                // Reply to the parent
                if !write_byte(c2p[1], byte) {
                    libc::_exit(3)
                }
            }
            libc::close(p2c[0]);
            libc::close(c2p[1]);
            libc::_exit(0);
        } else {
            // Y: Parent
            libc::close(p2c[0]);
            libc::close(c2p[1]);

            for _ in 0..warmup_iter {
                let mut byte = 0_u8;
                assert!(write_byte(p2c[1], 42));
                assert!(read_byte(c2p[0], &mut byte));
            }

            let start_time = Instant::now();

            for _ in 0..context_iter {
                let mut byte = 0_u8;

                assert!(write_byte(p2c[1], byte));
                assert!(read_byte(c2p[0], &mut byte));
            }

            let elapsed_time = start_time.elapsed();

            println!(
                " 3. Round Trip Via Pipe '{}' Resualt:\n     ⏰ Total Time = {:?} ✅ | Time to complete the task.\n    ♾️ Avg Time   = {:?}micro-s ✅ | Time per Iter |\n",
                context_iter,
                elapsed_time,
                elapsed_time.as_nanos() as f64 / context_iter as f64 / 1_000.0,
            );

            libc::close(p2c[1]);
            libc::close(c2p[0]);
            let mut status = 0;
            let waitpid = libc::waitpid(pid, &mut status, 0);

            assert_eq!(waitpid, pid, "Wait Pid Faild");
            assert!(
                libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0,
                "child Faild."
            );
        }
    }
}
