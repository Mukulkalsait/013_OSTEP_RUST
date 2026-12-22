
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

---
---
---

### 1. General-Purpose Registers (GPRs)
  - Storage slots -> ~0.1–0.3 nanosec (1 CPU cycle) -> Variables & pointers
    - 64-bit | 16x on x86-64 (`RAX`, `RBX`, `RCX`, `RDX`, `RSI`, `RDI`, `RBP`, `RSP`, `R8`–`R15`) | 31x on ARM64 (`X0`–`X30`)

### 2. Accumulator Register: `RAX`
  - Historically preferred math register; now any GPR can do general math.
  - Still hardcoded for specific operations:
    - `DIV`/`IDIV` and single-operand `MUL`/`IMUL` implicitly use `RDX:RAX`.
    - String instructions (`REP MOVSB`, `STOSB`, `SCASB`) implicitly use `RAX`/`RSI`/`RDI`/`RCX`.
    - Holds the **function return value** in both System V (Linux) and Windows calling conventions.
 
### 3. Program Counter / Instruction Pointer (`RIP` x86-64 / `PC` ARM64) {Next Turn on Map}
  - Next Instruction Addr Holder
  - [if else/ Switch Case] -> Multy roads 
  - [Loop] Circut Racing Track (backward jump)
  - [Exception] Instant teleport to kernel trap handler 
  - [Fn] Lane Change (`CALL` pushes return address & jumps)

### 4. Instruction Register (IR) {Your Current Location}
  *`Internal pipeline latch, not directly software-readable`*
  - Holds the fetched instruction bits 
  - while the CPU decoder decodes 
  - and dispatches it to execution units. 

### 5. MemoAddr Reg [MAR] & 6.MemData Reg [MDR] 
#### Textbook Von Neumann / MIPS-style conceptual registers
  1. `MAR`:
  - when cpu need Data Read/Write or Instruction Fetch AT xxxx on RAM.
  - addr xxxx -> put in `MAR` | Cordanetes of Data in ram.
  - 64 bit wide => 16 ExaBite Ram Addresses. We only ahve 16gb
  - `While pointers are 64 bits wide`(16 Exabytes theoretically) current x86-64 hardware uses:
   - 48-bit (256 TB)
   - 57-bit (128 PB with 5-level paging) canonical virtual addresses
   - and physical RAM limits are typically 46–52 bits.
  2. **`MDR` (Loading Truck):** 64-bit middleman buffer between CPU and RAM.
  - [CPU <==> 'MDR' <==> RAM] | 64bit wide Middle Man.
  - [RAM -> CPU] :  MDR stores the data fetched by MAR
  - [CPU -> RAM] :  MDR stores the data That MAR is going to transfer to RAM.

## [OUT-OF-ORDER] NO SINGLE EXPOSED MAR/MDR in CPU registers: 
  - Modern superscalar CPUs do **not** have a single exposed `MAR`/`MDR`.
  #### INSTEAD use:
  - **Load/Store Buffers**
  - **Miss Status Holding Registers (MSHRs)** inside the 
  - **Memory Order Buffer (MOB)** to track dozens of parallel memory operations in flight.

### 7. Stack Pointer: LIFO [ RSP - x86 | SP - ARM64 ]
  - Top of Stack `Last Come First Out`
  - Stack Grow DownWords -> Lower Addresses.
  - If Lost -> StackOverflow.
  - Unbounded recursion / deep stack usage -> **Stack Overflow** (hits guard page -> segfault).
  - **16-byte Alignment (128-bit):** Required by both x86-64 and ARM64 ABIs before a `CALL` instruction (needed for aligned SIMD moves).
  - Stack Alignment (Point 7): You wrote 16bit Alignment. In x86-64 and ARM64, the ABI requires 16-byte alignment (128 bits) before a CALL instruction, not 16-bit.

### 8. Base Pointer / Frame Pointer (`RBP` on x86-64 | `X29` on ARM64)
  - Anchors the base of the current function's stack frame; stays fixed while `RSP` moves.
  - 

### 8. Base Pointer/ Frame Pointer: RBP :
  - Begining of current function Stack Frame.
  - Stays locked for full Function Executioni.
  - Stack Tracing | DEBUGING | Revers Eng | stack unwinding | profiling.
  - `"Frame Pointer Omission"` : ** (`-fomit-frame-pointer`):**
    - Compiler optimization -> Free `RBP` as an extra general-purpose register.
    - Not using [RBP] for base point and utilizing for Something else.
    - Optimised Released/Production Builds.
    - Hard Debuging.

### 9. Index Registers: Offset & String Pointers (`RSI`, `RDI`) | Fast Array Looping
  - RSI : Register Source Index
  - RDI : Register Destination Index
  - SystemWide/System-V calling Convension: Linux
  - `RSI` (Source Index) & `RDI` (Destination Index): Used for array offsets and hardware string/memory copy instructions (`REP MOVSB`).
  - In **System V AMD64 ABI (Linux/macOS)**, `RDI` and `RSI` also serve as the **1st and 2nd integer/pointer function arguments**.

### 10. Status Register (`RFLAGS` on x86-64 | `NZCV`/`PSTATE` on ARM64) {Dashboard Lights}
  - Key flags: `ZF` (Zero), `CF` (Carry), `OF` (Overflow), `SF` (Sign).
  - Updated by comparisons (`CMP`, `TEST`) and most ALU math (`ADD`, `SUB`) => [Automatically Change Flags |>] 
  - **not** all instructions (`MOV` and `LEA` leave flags untouched; ARM64 distinguishes `ADD` vs. flag-setting `ADDS`).
  - `if` / `match` statements compile down to: **Compare (sets flags) -> Conditional Jump (`JE`, `JG`, `JNE`)**.

### 11. FLOATING-Point Registers: Vectors and SIMD registers
  - Huge Parallel Crunching of Data | Heavy weight data.
  - Gaming/VideoEditing/ScientificCOmputing/ML

  - **SIMD (Single Instruction, Multiple Data):** 
    - Crunches multiple numbers in parallel for gaming, video, scientific computing, and ML matrix math.
  - 128bit XMM(SSE) -> 256bit YMM(AVX) -> 512bit ZMM(AVX-521)
    - **128-bit `XMM0`–`XMM15` (SSE):** Holds 4 × 32-bit floats (or 2 × 64-bit doubles).
    - **256-bit `YMM0`–`YMM15` (AVX/AVX2):** Holds 8 × 32-bit floats.
    - **512-bit `ZMM0`–`ZMM31` (AVX-512):** Holds 16 × 32-bit floats (32 registers total).
  - On modern x86-64, `XMM`/`YMM`/`ZMM` handle **both** scalar floating-point math and SIMD vector math (legacy x87 `ST0`–`ST7` stack registers are rarely used).

### 12. Segment Registers (`CS`, `DS`, `SS`, `ES`, `FS`, `GS`)
  - Legacy segmentation 
    - (`CS`-Code, `DS`-Data, `SS`-Stack, `ES`-Extra) 
    - largely disabled in 64-bit mode via the **Flat Memory Model** (base = `0`).
  - **`FS` and `GS` are still actively used** as fast hardware base offsets:
    - **Linux x86-64:** 
      - `FS` -> User-space Thread-Local Storage (TLS);
      - `GS` -> Per-CPU kernel structures (`per_cpu` data, swapped on syscall via `SWAPGS`).
    - **Windows x86-64:** `GS` -> User-space Thread Environment Block (TEB/TLS); `FS` -> Legacy 32-bit WOW64.

### 13. Control Registers ([CR0..CR4] on x86-64) — *Ring 0 / Kernel Only*
  - **`CR0`:** System control flags (Protected Mode enable, Paging enable, FPU/write-protect settings).
  - **`CR1`:** Reserved by CPU (accessing it triggers `#UD` Invalid Opcode exception).
  - **`CR2`:** Holds the **Page Fault Linear Address** (the exact virtual address that triggered a `#PF`).
  - **`CR3`:** Holds the **physical base address of the top-level Page Table** (PML4/PML5). *(ARM64 equivalent: `TTBR0_EL1` for user space and `TTBR1_EL1` for kernel space).* [Multiple in ARM via Banked Reg -> CPSR]
  - **`CR4`:** Enables architectural extensions (PAE, PSE, SMEP, SMAP, AVX/OSXSAVE, 5-level paging).
