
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


### 1. General-Purpose Reg: 
  - Storage slots -> 0.1 nanosec -> Variables..
    - 64bit | 16x  x86-64 | 31x Arm | 
    - rax rbx rcx ...

### 2. Accmulator Reg: 'RAX'
  - Math Prefered regsitor 'RAX' (old) now any GP-reg can do this.
  - Do math here -> get result here.
  - Preffered fro Division / String Data
 
### 3. Program Counter / Instruction Pointer. {Next turn on Map}
  - Next Instruction Addr Holder
  - [if else/ Switch Case] -> Multy roads | [Loop] Circut Racing Track | [Exception] Random Location Teleport | [Fn] Lane Change

### 4. Instruction Registor: {Your Location}
  - Store Instruction of Instruction Pointer once its fetched.
  - Decoder Read it
  - execute

### 5. Memory Addr Registor: MAR:
  - when cpu need Data Read/Write or Instruction Fetch AT xxxx on RAM.
  - addr xxxx -> put in `MAR` | Cordanetes of Data in ram.
  - 64 bit wide => 16 ExaBite Ram Addresses. We only ahve 16gb

### 6. Memory Data Registor: MDR: (Memory Buffer Reg) {Loading Truck/Docker}
  - [CPU <==> 'MDR' <==> RAM] | 64bit wide Middle Man.
  - [RAM -> CPU] :  MDR stores the data fetched by MAR
  - [CPU -> RAM] :  MDR stores the data That MAR is going to transfer to RAM.

### 7. Stack Pointer: LIFO [ RSP - x86 | SP - ARM64 ]
  - Top of Stack `Last Come First Out`
  - Stack Grow DownWords -> Lower Addresses.
  - If Lost -> StackOverflow.
  - 16bit Alignment "IMP"
  - 

### 8. Base Pointer/ Frame Pointer: RBP :
  - Begining of current function Stack Frame.
  - Stays locked for full Function Executioni.
  - Stack Tracing | DEBUGING | Revers Eng.
  - `"Frame Pointer Emmission"` :
    - Not using RBP for base point and utilizing for Something else.
    - Optimised Released/Production Builds.
    - Hard Debuging.

### 9. Index Registors: Ofset Holder | Fast Array Looping : RSI , RDI:
  - RSI : Register Source Index
  - RDI : Register Destination Index
  - SystemWide/System-V calling Convension: Linux

### Status Registors: RFlags: {Dashboard Lights}
  - Z | C | O | S
  - **Every Arthmetic & Comparision Instruction** => [Automatically Change Flags |>] Decision/Choice Made by CPU
  - Every If/MatchSteatement --> Compiled to Comparision (which Set FLAGS) --> Conditional Jump --> Flag Set.

### FLOATING-Point Registors: 
  - 128bit XMM(SSE) -> 256bit YMM(AVX) -> 512bit ZMM(AVX-521)
  - Huge Parallel Crunching of Data | Heavy Data.
  - Gaming/VideoEditing/ScientificCOmputing/ML

### Segment Registors: 
  - Segment List Registors: 
    - CS-Code, DS-Data, SS-Stack, ES-Spare, FS- ,GS-
    - Used to locate data.
    - Now replaced by Modern 64bit FLAT Mem Lane, 
    - FS-Linux , GS-Win still used for thread Local Storage.

### Control Registors: [CR0..CR4]
  - [CR_]:
   - 0. Protected mode, Paging, FPU,
   - 1.
   - 2.
   - 3. Base Addr of Page Table [Multiple in ARM via Banked Reg -> CPSR]
   - 4. CPU extensions
  - Kernal only Access.
### Vectors and SIMD registors: 
  - Heavy Weight
  - SIMD => Single Instruction Multiple Data.
    - XMM -> 4*32bitFloat Point => 128bit (SSE) -> 8* YMM, 16* ZMM in Floating point.
    - Metrix Multiplecation.
    - Modern ZMM => 32* AVX-512... => Massive storage.

