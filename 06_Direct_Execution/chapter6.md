# LDE => Limited Direct Execution:

##### Sys Call Library.
- For open()/any sys-call,library & kernel put the arguments to open() 
- in well-known locations (e.g., on the stack, or in specific registers)
- also put system-call number into IDTR  
- then executes TRAP 
- Library-code after trap unpacks return values and returns control to  program with SysCall

- SysCall => Trap Instruction Execution -> Trap **Elevate EL/CPL**
- now Inside -> OS Decides if SysCall Needed (if Allowed) -> do Work => RETURN from Trap [SYS-RET] DownGrade EL/CPL.
- HW needs to be a bit careful when executing a trap
- must make sure to [save enough of the caller’s registers] -> to be ==able to return correctly==
- when OS issues SYS_RET.

#### On x86
  - CPU push PC(progCou), flags, reg -> per-process k-stack; 
  - SYS-RET -> pop's these val off the stack -> resume execution of -> user-mode prog. (Intel systems manuals [I11] for details). 
  - U-mode prog Unallowed to specify Addr to jump in SYS-Call -> otherwise Anywhere jump in kernel -> Dangerously Bad.
  - kernel carefully control what code executes upon a trap.
  - SO [Set up a trap table] at boot time => IDTR

### HANDLING OF ARGUMENTS at system call:
 - check and ensure -> Proper Arguments -> REJECT THE CALL.
 - write() Need => specified address of buffer as a source of the write call.
 - If bad Addr (eg. K-SBM) OS detect -> reject. if not -> DANGEROUS
 - Kernal SBM include -> PHY-mem or CPU, even MORE DANGER. 
 - Compromise other Proc/memory.
###### A secure system must treat user inputs with great suspicion.

  - Every SysCall => Number -> UserCode add => OS SysCall Handler -> Examine + Ensure (Valid No) := [OS LEVEL PROTECTION]
  - Hacking Trick => if you can Modify IDTR ? => Own Trap => Take Over Os | Prevention => Modifing IDTR => ==Privileged Operation==
  
### LDE 2 Phases: 
  - at boot Kernel => Initialised TRAP table => IDTR -> Store in RAM => Pointer in CPU-REG.
  
  > [!IMPORTANT]
  > - Process Start by Kernel => **K-Mode**
  > - Process Need **U-Mode** -> 
  > - KERNEL DO THIS: 
  >> - SetUp few thigns -> 1.Node add in Process list 2.Mem-allocation
  >> - NOW it do [RET_FROM_TRAP] -> ==SYS-RET== call => **U-Mode** Started.
  >> - Proc Exec Start now.
  >> - 


# SWITCHING & Control:
> Switching Between Processes.
  - Switching between processes IS COMPLEX for OS.
  - A User-Process Running on CPU => Means =>  ⛔ [OS NOT RUNNING]
  - OS not running -> IT FUCKING CANT DO ANYTHING at all.

####  Cooperative Approach
    - Macintosh operating system [M11]/ Xerox Alto system [A79]
    - OS trusts Proc to => behave reasonably 
    - too long running Proc -> Expect to do Perodic SysCall. 
    - so they do Frequent SysCalls -> Open(), Read().
    - This OS had explicit "YIELD SYS-Call" -> does nothing -> transfer control.
###### ILLEGAL Approach:
    - Procss Tries ILLEGAL activity => Trigger SYS-Call -> Back to System.
       + eg:  -> divides by zero | -> tries to access SBM 
    - this will Generate -> SYS-Call -> Controll back to OS. 
    - in Cooperative Approach => if process loop only Option is REBOOT.
> **so COOPERATIVE APPROCH -> Watch for SysCall / ILLEGAL Activity. for CONTROL & if Loopped REBOOT**

#### NON-Cooperative Approach:
    - The solution was a => "TIMER INTERRUPT" 
    - [M+63] timer device -> raise interrupt every x milliseconds
    - at interrupt -> Processes -> halted -> pre-configured INTERRUPT-HANDLER of OS runs.
    - OS regains control -> can do Whatever it wants. 
  
    - AT Boot OS => starts timer(PrivilegedOperation) -> safe OS && Control Will return -> free to run user programs.
    - Timer can also be turned off -> concurrency Part. 
    - HW responsible -> save enough state -> at interrupt --SO THAT-- return-from-trap -> resume Proc correctly.
    - This set of actions is quite 
    - similar -> system-call trap.


## OS -> Regain control => Scheduling Decision.

> CONCEPTS: 
## 1. Context-Switch: "[switch()]"
  > What OS do is: 
  - save a few register values of currently-executing Process-A (onto its kernel stack, for example)
  - and restore a few for the soon-to-be-executing Process-B (from its kernel stack).
  - so -> return-from-trap, Process-A -> ⛔ | Process-B -> ✅ (another process)
  > HERE:
  - for Context-Saving -> Low-Level Assembly code 

  >[!IMPORTANT]
  > two types of register saves/restores happen in CONTEXT SWITCHING.
  > 1. when timer interrupt occurs -> 
  >  - user registers -> running process are implicitly at HW -> by kernel stack of that process
  > 2. when the OS Scheduler -> say switch from A to B
  >  - kernel registers are explicitly saved by the software
  >  - into [RAM -> Process Stracture of the Process]. 
  >> The latter action moves the system from running 
  >> as if it just trapped into the kernel from A to 
  >> as if it just trapped into the kernel from B.

## 2. Concurrency via -> New-Interrupt while Old is working.
  - if, during interrupt or trap handling, another interrupt occurs.
  - CONCURRENCY -> entire second piece of this book.
  - SIMPLELY -> OS might disable interrupts during interrupt processing 
  - too long disabling could lead to lost interrupts -> bad.
  - OS -> Many sophisticated locking schemes -> to protect concurrent access/internal data structures.

```text 
┌──────────────────────────────────────────────────────────────────────────────┐
│                         SYSTEM BOOT — KERNEL MODE                            │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  OS initializes CPU and memory management:                                   │
│                                                                              │
│  x86-64                              ARM64                                   │
│  ──────                              ─────                                   │
│  • GDT / segment descriptors         • Exception-level configuration         │
│  • IDTR → IDT address                • VBAR_ELx → exception vector table     │
│  • TSS loaded through TR             • SP_ELx / ELR_ELx / SPSR_ELx           │
│  • TSS.RSP0 → kernel entry stack     • Stack selected for exception level    │
│  • TSS.IST1–IST7 → special stacks                                            │
│  • MSRs configure syscall entry                                              │
│                                                                              │
│  OS also initializes:                                                        │
│  • Process/thread records and kernel stacks                                  │
│  • Virtual address spaces and executable mappings                            │
│  • Scheduler, interrupt handlers IDT, and timer                              │
│                                                                              │
│  Timer configured ───────────────────────► interrupt after X time            │
└──────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                       CPU RUNS PROCESS A — USER MODE                         │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  CPU execution hardware                                                      │
│  ┌────────────────────────────────────────────────────────────────────────┐  │
│  │ Fetch → Decode → Execute → Retire instructions                         │  │
│  │                                                                        │  │
│  │ Architectural state for the running logical CPU:                       │  │
│  │   PC (x86: RIP / ARM64: PC)                                            │  │
│  │   General-purpose registers                                            │  │
│  │   SP (x86: RSP / ARM64: selected SP_ELx)                               │  │
│  │   Privilege / exception state                                          │  │
│  │                                                                        │  │
│  │ L1 caches ↔ L2 cache ↔ shared L3 cache ↔ memory                        │  │
│  │                                                                        │  │
│  │ Intel Core i5-13500HX: P-cores and E-cores execute instructions;       │  │
│  │ the OS schedules software threads on logical CPUs.                     │  │
│  └────────────────────────────────────────────────────────────────────────┘  │
│                                                                              │
│  Process A's instructions run directly on the CPU.                           │
│  No OS instruction-by-instruction emulation is required.                     │
└──────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      │ TIMER INTERRUPT
                                      ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                     HARDWARE EXCEPTION / TRAP ENTRY                          │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  x86-64                              ARM64                                   │
│  ──────                              ─────                                   │
│  1. Interrupt/exception accepted     1. Exception taken                      │
│  2. IDT selects handler gate         2. Vector selected via VBAR_ELx         │
│  3. CPU changes privilege as needed  3. PSTATE/exception level updated       │
│  4. CPU saves return state           4. ELR_ELx saves return PC              │
│     on kernel stack or special stack 5. SPSR_ELx saves prior processor state │
│     (RIP, CS, RFLAGS, etc.)          6. Appropriate SP_ELx selected          │
│  5. TSS.RSP0 or IST may supply       7. Vector code saves additional         │
│     the target stack pointer             general-purpose registers           │
│                                                                              │
│  NOTE: exact hardware-saved state and stack transitions differ by            │
│  exception type, privilege transition, CPU configuration, and OS.            │
│                                                                              │
│  Privileged entry gives the OS control; it does not mean a new process       │
│  has automatically been selected.                                            │
└──────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                     KERNEL MODE — TIMER HANDLER                              │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  Hardware transfers control to the registered timer handler.                 │
│                                                                              │
│  Handler / low-level entry code:                                             │
│  • Saves remaining registers needed by the OS                                │
│  • Establishes a usable kernel execution context                             │
│  • Acknowledges/handles the interrupt as required                            │
│  • Calls scheduler logic                                                     │
│                                                                              │
│                  ┌───────────────────────────┐                               │
│                  │ Scheduler chooses next    │                               │
│                  │ runnable thread/process   │                               │
│                  └───────────────────────────┘                               │
│                              │                                               │
│                    Select Process B                                          │
└──────────────────────────────┬───────────────────────────────────────────────┘
                               │
                               ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                      CONTEXT SWITCH: A → B                                   │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  Save A's schedulable CPU context          Restore B's saved context         │
│  ┌────────────────────────────┐            ┌────────────────────────────┐    │
│  │ Registers / kernel context │            │ Registers / kernel context │    │
│  │ A's saved stack position   │            │ B's saved stack position   │    │
│  │ Saved execution state      │            │ Saved execution state      │    │
│  └─────────────┬──────────────┘            └──────────────▲─────────────┘    │
│                │                                          │                  │
│                ▼                                          │                  │
│          proc/thread A                               proc/thread B           │
│                │                                          ▲                  │
│                └────────── scheduler / switch() ──────────┘                  │
│                                                                              │
│  Kernel stack:  k-stack(A) ───────────────────────► k-stack(B)               │
│                                                                              │
│  x86-64: RSP is the live stack-pointer register. TSS fields such as          │
│          RSP0/IST provide stack pointers for specific entry situations;      │
│          they are not separate live RSP registers.                           │
│                                                                              │
│  ARM64:   SP_EL0, SP_EL1, SP_EL2, and SP_EL3 provide banked stack-pointer    │
│          state for exception levels, with selection governed by the          │
│          current execution state and exception-return rules.                 │
│                                                                              │
│  Context-switch code is software running in kernel mode. Hardware does       │
│  not independently decide which process should run next.                     │
└──────────────────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                      RETURN TO PROCESS B                                     │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  Kernel prepares B's return state and performs the architecture-specific     │
│  exception/trap return.                                                      │
│                                                                              │
│  x86-64                              ARM64                                   │
│  ──────                              ─────                                   │
│  Restore return frame                Restore required registers              │
│  Restore RIP / CS / RFLAGS            Exception return uses ELR_ELx          │
│  Restore user RSP as required         and SPSR_ELx                           │
│  IRETQ returns across privilege      ERET returns to saved execution state   │
│  boundary when applicable                                                    │
│                                                                              │
│  CPU resumes B at its saved user-mode instruction address.                   │
└──────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                        PROCESS B — USER MODE                                 │
│                                                                              │
│  B continues from where it previously stopped.                               │
│  A remains saved and can resume during a later scheduling decision.          │
└──────────────────────────────────────────────────────────────────────────────┘


┌──────────────────────────── RELATED MECHANISMS ──────────────────────────────┐
│                                                                              │
│  SYSTEM CALL ENTRY                                                           │
│  User program → syscall instruction → configured entry point → kernel mode   │
│                                                                              │
│  x86-64: SYSCALL/SYSRET or other supported entry/return path; MSRs such as   │
│          IA32_STAR, IA32_LSTAR, IA32_FMASK, and IA32_KERNEL_GS_BASE support  │
│          configured entry/return and kernel bookkeeping.                     │
│                                                                              │
│  ARM64:   SVC instruction → synchronous exception → higher exception level   │
│                                                                              │
│  A system call is not the same event as a timer interrupt, but both can      │
│  transfer control from user execution to privileged OS code.                 │
│                                                                              │
│  STACKS AND MEMORY                                                           │
│  • User stack: application calls, local variables, user-space frames         │
│  • Kernel stack: kernel entry state and kernel call frames for a thread      │
│  • Process/thread record: saved scheduler context and OS bookkeeping         │
│  • TSS, IDT, MSRs and exception registers serve different CPU/OS purposes    │
│                                                                              │
│  IMPORTANT DISTINCTION                                                       │
│  Privilege level controls what code may do; the scheduler controls which     │
│  runnable thread gets CPU time. A transition to kernel mode does not by      │
│  itself imply a context switch.                                              │
└──────────────────────────────────────────────────────────────────────────────┘

```

### Benchmarking
  - how long does something like a context switch take -> [**lmbench**] -> measures.
  - Other Benchmarking && Performance tools on linux.
  - 1996 -> Linux 1.3.37 -> 200-MHz P6 CPU =>> [system calls] 4 micro-sec && [context switch] roughly 6 micro-sec.
  - Modern SYS -> better order of magnitude -> sub-microsecond results on systems with 2-3GHz processors.
  > [!IMPORTANT]
  > - NOT All task are CPU dependent.
  > - Many RAM Intensive.
  > - All this years -> [CPU Speed Improvement <<<< RAM Bandwidth improvement] 
  > - Hence sometimes -> Fastest CPU cant do much due to RAM Dependency.


