mod context_benchmark;
mod syscall_benchmark;
mod xv6_context_switch_demo;

use context_benchmark::benchmark_context_switches;
use std::env;
use syscall_benchmark::behchmark_syscall;

const SYSCALL_ITERATIONS: usize = 1_000_000;
const _CONTEXT_ITERATIONS: usize = 200_000;
const _WARMUP_ITERATINOS: usize = 10_000;

fn main() {
    match env::args().nth(1).as_deref() {
        Some("syscall") => behchmark_syscall(SYSCALL_ITERATIONS),
        Some("context") => benchmark_context_switches(_CONTEXT_ITERATIONS, _WARMUP_ITERATINOS),
        Some("both") => {
            behchmark_syscall(SYSCALL_ITERATIONS);
            benchmark_context_switches(_CONTEXT_ITERATIONS, _WARMUP_ITERATINOS);
        }
        _ => {
            eprintln!("🇺🇦 Usage: cargo run --release -- [syscall|context|both]");
        }
    }
}
