
---
#### Registor Types
---
 1. Architectural registers: 
  - Full set of software-visible registers 
  - defined by an `Instruction Set Architecture` (ISA, like x86-64 or ARM64) 
 2. General-purpose registers (GPRs):
  - Specific subset of registers => used for everyday math, pointers, and data handling.
###### DAIGRAM: Big Cricle -> Arch Reg -> Inside Small Circle -> GP Reg
 - ==All general-purpose registers -> architectural registers==
 - ==But NOT ALL architectural registers are general-purpose.==


| Register Category | What It Means | Examples (x86-64 / ARM64) |
| :--- | :--- | :--- |
| **Architectural Registers** | The software-visible "contract" exposed to compilers and assembly programmers (as opposed to hidden **physical registers** used internally for out-of-order register renaming). | All GPRs, `RIP`/`PC`, `RFLAGS`/`PSTATE`, `CR3`/`TTBR0_EL1`, SIMD registers |
| **General-Purpose Registers (GPRs)** | The workhorse architectural registers used for integer arithmetic, memory addresses, loop counters, and function arguments. | **x86-64:** 16 GPRs (`RAX`, `RBX`, `RCX`, `RDX`, `RSI`, `RDI`, `RBP`, `RSP`, `R8`–`R15`)<br>**ARM64:** 31 GPRs (`X0`–`X30`) |
| **Physical Registers** *(Non-Architectural)* | Hundreds of hidden hardware slots inside the CPU's Physical Register File (PRF) that eliminate false data hazards during out-of-order execution. | Invisible to software (mapped via the Register Alias Table / RAT) |


###### Other Types of Architectural Registers

 1. Beyond general-purpose registers, an ISA defines several specialized architectural register groups:
  - InstructionPointer/ProgramCounter: MemAddr of the next instruction to execute (RIP on x86-64; PC on ARM64).
  - Stack Pointer: Top of the current call stack (RSP on x86-64; SP_EL0/SP_EL1 on ARM64).
  - Status/Flags Registers: 
    - Store condition flags (Zero, Carry, Negative, Overflow) 
    - set by comparisons and arithmetic (RFLAGS on x86-64; NZCV / PSTATE on ARM64).
  - Vector / SIMD & Floating-Point Registers: 
    - Wide registers (128-bit to 512-bit) 
    - process multiple numbers in parallel for math, media, and ML workloads (XMM0–ZMM31 on x86-64; V0–V31 / Z0–Z31 on ARM64).
  - Control & System Registers: Privileged registers used by OS kernel to configure 
    - paging/MMU
    - CPU modes
    - and exceptions (CR0, CR3, CR4 on x86-64; SCTLR_EL1, TTBR0_EL1, ELR_EL1 on ARM64).
  - Model-Specific/ Sys Config Registers: [{Vendor/implementation}-specific registers] control features like 
    - APIC, performance counters, 
    - system call entry points (MSRs read via RDMSR/WRMSR on x86-64; MRS/MSR system registers on ARM64).
  - Segment Registers (x86 legacy/TLS): 
    - Mostly flat in 64-bit mode, except FS and GS,
    - OS kernels use as fast base pointers for thread-local storage (TLS) and per-CPU kernel structures.
