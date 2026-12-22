# 1.

  - SysCall/Trap 
  - Adder_Space
  - TaskReg
  - Privi-leged Ring 
  - Reg(0..3)
  - IST(1..7)
  - CSR 16
  - CPL ..2
  - TSS => Hybrid CPU + RAM.
  - ASF
  - CPSR
  - BR(arm) MultiStackPtr-Reg
  - SP_EL(0..3)
  - CPU Wiring
  - Multiplexer
  - Privileged Instructions
    - critical task/IO access/ kernal mode.
  - CPU::HW_block::CpuFault::AccessDenied.
  - RSP 
  - KSP
  - TR "taks reg" Incredably fast 64 bit Transistor on CPU
    - IST(0-7)
    - RSP(0) => 64bit (Stored on TR)
  - Ring3->0 Switch machanism.
    - Locate TSS via TR(Hidden 64bit data) -> usualy in L1.
    - fetch [64bit TSS_Base + 0x04(RSP0)] 
    - Old State save + overwrite RSP3-> RSP0.
    - push old state into stack. + kernal entry point.
  - kernal ["SBM"] = TSS::new()
  - IST's 
    1. NSM -> Catastropic HW failure
    2. Double fault - Tripple falure 
    3. HW Check
    4. Kernal Debuging Stack
    5. Memory bugs MCE 
    ==6 & 7== Reserved for future.

```text 
# both x86_64 + ARM64
[ CPU Package / Socket ]
 └── [ Physical Core 0 ] (Repeated for Core 1, Core 2, ...)
      ├── [ Front-End ] (Fetch, Decode, Branch Prediction)
      ├── [ Execution Engine ] (ALUs, FPUs, Registers)
      └── [ Memory Subsystem / Load-Store Unit (LSU) ]
           ├── [ MMU ] ──> Contains TLBs (L1/L2) + Hardware Page Table Walker
           └── [ L1 Data & Instruction Caches ]

```
  - i5-13500HX -> 14C/20T 
  - UniCore(x86) = CoreExecutor(arm)
    - Northen Bridge
    - ExecutionEng (ALUs,FPUs MulDataMatrix, AGUs[AddrGenUnit] Mem)
    - Decoder,ALU,SVE,NEON,VecMathUnit.
    - iGPU
  - L3 Caches.
  - each [THREAD]
    - L1 cache
    - RIP(IP) + RSP(SP) + CSR(CPL) + TR(TSS)
    - PC + CSPR(EL0/EL1) -> Multiplexer -> BR
      - Banked Stack Pointers (Banked stack pointer)
      - SP_EL(0..2) 
        - activation on CSPR value HardWiring.
        - points to -> Application Stack Space 
      - ExceptionLinkReg-> Return addr.
        - ELR_EL1 -> (EL0->EL1 old values.)
  - IDTR: Intruptions Descriptor Table Reg => IDT location
    - IDTable => TrapTable/IntruptionVecTable

  - MSRs -> Update of IDTR.
    - No Name -> 32bit Index.
    - Only KernalSpace can use.
      - RDMSR & WRMSR funciotns.
    - [Bypass IDT lookup as its slower.]
    - MSR -> OS writes-> ConfigData-> Specific MSR_Addr.


## CORE & THREADS:  T0 => Thread0 , T1 => Thread1 ...

>>> SEPERATES: 
  - REG's: 
    - GeneralPurpose: [RAX, RBX, RSP ...]
    - SIMD/AVX2 VecReg (YMM0..YMM15)
    - Seg_Reg
  - Instruction Pointers (RIP's) + Flags (RFLAGS): Seperated.
  - Control + Mem Reg: (CR0..CR4) 
    - CR3 -> Point Page table Root.
    - Allwo 2 Complete diff Process run Simultaneously on same core.
  - Local APIC [AdvProgrammableIntuptController]: (Timer & Intruption Controller):
    - LocalTime, IntruptPriority, EndOfIntrupt Signal.
    - Teamwork with I/O APIC + Core-Core message.
    - Voltage control ? 
  - ReturnStackBuffer[RSB] & StoreBuffPartetion: 
    - Per Thread -> FunctionCalls -> Pending Mem | No other corruption.

>>> COMMONS: 
  - ExeEngine: ALUs, FPUs, SIMD VecUnit, BranchExecPorts |if T0 waiting -> T1 Using ALUs.
  - FrontEnd Decoder & MicroOp Cache: Fetch&Decode units > between T0 and T1 
  - ROB(ReOrderBuffer) & Scheduler Queue: Dynamic Partition OutOfOrder Execution Win.
  - MMUs (MemManagementUnit) & TLBs(TransLookasideBuff): 
    - Single Shared HW PageTable & 
    - Shared L1/L2 TLBs [With PCID Tags] so T0 & T1 Seperate.
  - L1 & L2 Cache Shared: 48kb L1 Data, 32kb L1 Instruction, 1.25mb Private L2 Cache.
  
### SHARED BY ALL THREADS & CORES: CPU wide:
  - ["UNICORE-SYSTEM-AGENT"]
  - 24mb L3 SmartCache -> High Speed Ring BUS to access.
  - IMC(IntigratedMemController) -> DualChannel DDR4/5 -> DRAM access.
  - PCIe 4/5 RootComplex + DMI Link: Shared I/O Lanes -> GPUs, NVMe SSDs, MoBo Chipset.
  - Intel Thread Director: HW Microcontroller in CPU => Monitor Instructions -> Every Thread RealTime -> Hints OS on Scheduling.


#### vs AMD vs Appple M5
*`ANALOGY: Every PhyCORE separates => MMU, TLBs, EE, L1 Caches | Every HW_Thread Seperates => Architectural States only.`*

>>>AMD:
  1. 1 Core => 2 THread | SMT everywhere.
   - Core has: MMU, TLBs, EE, 48kbL1Data, 32kbL1Ins,1MB L2 Private Caches.
   - Thread Seperates: ArchRegs, RIP, CR3.
  2. L3 Boundries (CCD/CCX):
   - 8 Cores => [Core Complex Die]=> Physical separate Die => (CCD-0 + CCD-1) => [[**16 core Processor**]]
   - Per CCD => 32MB L3 Caches
   - if CCD_0 wants to talk to CCD_1 => [{AMD Infinity Fabric}] (Separate I/O die) --> Latency increased.

>>>Apple M5: **`Goal: Massive Single-Threaded Die + Unified Memory.`**
  1. No SMT (1-Core => 1-Thread)
   - Core has: EE, MMU, TLBs, L1.
  2. Massive Private L1 Caches.
   - ARM64 Instructions width (32Bit) Always `-->` SuperWide Cores 10-wide decode/dispatch M5 Super.
   - Huge Private L1.
     - 192kb L1I + 128kb L1D => S/P-core
     - 128kb L1I + 64kb L1D  => E core
  3. Cluster Shared L2 Caches.
   - All S/P Core shared Massive 16mb L2 Caches.
   - All E cores Seperate 6mb L2 Caches.
  4. SLC [SystemLevelCaches] instead of L3:
   - instead of just CPU Apple share L3 Over CPU + GPU => System Level Caches.
   - build right in front of Unified LPDDR5x MemController.
     `Advantages: Zero Copy Data Shairing on CPU -> GPU / AI Acceleration`
  5. ARM64 => 2 Page Tables | instead single CR3 register => 
   - TT_BR0_EL1 "User Space VirtualAddr 0x0000..."
   - TT_BR1_EL1 "Kernel Space VirtualAddr 0xFFFF..."
     - NO Swapping => CPU wiring flip.

--- 

# 2.

  - PageTable=> VirtualMasterBooklet(4kb/page) -> RAM Actual area. (SuperSlow vs TLB)
    - MathBlock:Giant array list -> index=virtual page number.
    - 0-> PhyRAM 9438-(00x4) | 1-> phyRAM 12 | 2-> phyRAM 499238 ...
  - TLB=> (TransLookasideBuff)-> Superfact CPU-HW cache.
    - Store Most recent Page Translation (from page table)
    - TLB HIT vs TLB MISS.
  - SegFault => cannalball on tracepassing.
  - Critical Section -> unsafe code.
  - Semaphore(Bould of keys) & Cond-Var(Waiting Room, One out next in.)
  - DeadLock (MutexStandoff)
--- 

# 3.

  - Illusionray Land of 2 Opposite Earths.
  - Plots + Barriers betwwen + Expandable + Limits
  - Ground of 2 Layers (Context Switching Machanism)
    - Intilegent Layer (Which)
    - Worker Layer (How)
  - Higs Speed lanes in-out the plots going to 
    - L3
    - OUT of CITY=>CORE
    - Join Cities => P-Core (L2 Cache)
    - Registors Bank billow `2 Layers of city` => 
      - RIP(IP) + RSP(SP) + CSR(CPL) + TR(TSS)
      - [PC + CSPR] + BR [SP_EL(0..2)] + ELR_EL1
      - MSRs-? | IDTR (inside TSS) ? 
    - Virtual Plots: Virtual Processes
      - Rack in a corner | from Ground -> 0,1,2,3... => FD
      - Flash -> CPU WORKERS -> Building Builder in plots.
      - ProgramCodeBook -> BuildingBlueprint -> ON AddrSpace.
      - Stack -> Collumns/Beams. ( ❌ CHANGE IN FUTURE)
      - HEAP  -> Open Garder Area 
      - Rooms in Building -> Program Threads.
        - Threads body :
          - Stack + Registors + Program Counter/IP
  
## SYS CALLS: 
  - Fork: 
    - Copies whole Plot into adjusent Plot
    - put child Addr -> Parents garden table | child table -> 0 
  - WaitPID:
    - parent Observ childrens life: wait till he finishes.
  - exec: 
    - Sever the Parent-Child bond.

## SYS-Signals:
  - SIGSEGV: Cannanball to blast a tracepassing home.
  - SEGTERM: Buldozer Home saving some residue.
  - SIGKILL: ATOMIC BOMB home -> everything vaporise No return.
  eg...

---
---
# LETS CHANGE THE WORLD: 
---
---
```rust 
// R: CHANGE THE BILLOW INFORMATION INTO VISUAL CITY...
```

  1. sepearte HUGE ADDR SPACE into 20 cities: 
>>> ["Intel"]
   - 2*6 big cities {State_0}
   - 4*2 small cities {State_1}
>>> Or ["AMD"]
   - ( 2*8 Big City States ) * 2 Core Cluster Die {States}
>>> Or ["Apple M5"]
   - Single Core -> Sin Thr * 8 => S/P core {State}
   - Single Core -> Sin Thr * 6 => E   core {State}
   - Completely different L1,L2 and SLC caches.

### 1.Complete COUNTRY has: 
   - Unicore-SysAgent {Centerl Goverment}
   - L3, IntigratedMemController
   - PCIE root Complex & DMI link
  >>> M5:
   - 8Mb SLC (Sys Level Cache) => Front of LPDDR5x Mem Controller
   - CPU + GPU + Neural Engine => access SLCs. => `Zero-Copy Data shair.`


|Uncore Role|Intel (e.g., i5-13500HX)|AMD Ryzen (Zen 5)|Apple Silicon (e.g., M5)|
| --- | --- | --- | --- |
|Shared Last-Level Cache| L3 Smart Cache (Ring Bus slices)|L3 Cache (inside each CCD)|System Level Cache (SLC) (shared by CPU, GPU, & NPU)|
| Interconnect Fabric |Ring Bus (or Mesh on servers)|Infinity Fabric (Data Fabric + Control Fabric)|Apple Silicon Fabric (high-bandwidth unified crossbar)|
| Memory & I/O Controllers |System Agent (IMC, PCIe, Display)|cIOD (Client I/O Die) or SoC block|Unified Memory Controllers & I/O blocks on the SoC|


### 2.States: 
  1. Different in Different arch.
  >>> INTEL    : P-Core vs E-Cores
  >>> AMD      : 8 Cores Separate CoreComplexDie.
  >>> Apple M5 : S/P-Core vs E-Cores

  2. ADM: 
   - State L3: Infinity-Fabric I/O-Die for EnterState Travel. (Cross Chip Latency)
  3. Apple M5:
   - Massive State Wide L2 Cache: 16Mb S/P-core 6Mb E-core.

### 3.Each City will have:
  >> SMT City:
   - Devided into 2 Threads {CLANS} => Common Administration.
   - MMU, TLBs, ExeEng Unit, L1(d/i), L2, ALU, FPUs, SIMD, FrontEnd Decoders.
   - Strictly Private L2 Cache {AMDs}
  >> NON SMT City (NO Clan):
   - EE, MMU, TLBs, L1 + All Registors.
   - Massive PRIVATE L1 Cache (32Bit ARM Ins) 320kb(S/P-core)/192kb(E-core)
   - Multi CR3 -> TTBR0_EL1(user) + TTBR1_EL1(Kernel)

### 4.Each Thread {Clan}:
   - GP-Reg (rax,rbx,rsp,etx..)
   - Architectural Reg, RIP, SegReg, RFlags(L1 caches seperation), [Control-MemReg] (CR0..CR4) CR3-->PageTable, SIMD
   - APIC (AdvProgrammable-Intupt-Controller): LocalTime, Intruption, EndOfIntrupt | RSB (returnStackBuf)

---
---
---
---
# CLOCK TOWER: 
[ Motherboard Clock Generator ]
 └── Universal Base Clock (BCLK — typically 100 MHz)
      └── [ CPU Package ]
           ├── [ Core 0 ] ──> Internal PLL/FLL (BCLK × 52 = 5.2 GHz) ──> Active workload
           ├── [ Core 1 ] ──> Internal PLL/FLL (BCLK × 8  = 0.8 GHz) ──> Idle / Power saving
           ├── [ Core 2 ] ──> Internal PLL/FLL (BCLK × 38 = 3.8 GHz) ──> Background task
           └── [ Uncore / Ring Bus / L3 ] ──> Separate Uncore Clock Domain
---
 - [BCLK] universal clock 100MHz (x84 + arm) -> CrystalOscilator -> CPU,PCIE,MEM,Chipset SYNCHRONIZATION...
 - PER_CORE_CLOCK: On (Phase/Frequency)[LockLoop] PLL/FLL * 45 => 4.5Gh 
   - Multiplayer make each core boost differently
   - CPU 0 Boost |  CPU 1 to 6 Ideal | Power & Thermal management.
   - Intels P-Core/E-Core | ARM's Big/Little Core different frequencies.
 - RDTSC (Wall clock): for RealWorldTime HW(Invarint TimeStamp Counter) each core ->
   - Constant Time Across Cores reguardless => Frequency, boost, throttle, sleep.
   - kernal -> clock_gettime().

## FLASH WORKERS:
  - 



## cores and threads: 
```text

[ i5-13500HX Die — 24 MB Shared L3 Cache & Ring Bus ]
 ├── [ P-Core 0..5 ] (Raptor Cove, 2 Threads each)
 │    ├── Thread 0 State (Registers, PC, CR3, APIC) ──┐
 │    ├── Thread 1 State (Registers, PC, CR3, APIC) ──┼──> Shared Core Engine + 48KB L1D + 32KB L1I + MMU + 1.25MB L2
 │
 └── [ E-Core Cluster 0 & 1 ] (4 Gracemont Cores per cluster, 1 Thread per core)
      ├── E-Core 0 (Own Registers + Execution + 32KB L1D + 64KB L1I + MMU) ──┐
      ├── E-Core 1 (Own Registers + Execution + 32KB L1D + 64KB L1I + MMU) ──┼──> Shared 2 MB L2 Cache per Cluster
      ├── E-Core 2 (Own Registers + Execution + 32KB L1D + 64KB L1I + MMU) ──┤
      └── E-Core 3 (Own Registers + Execution + 32KB L1D + 64KB L1I + MMU) ──┘
    
----------------------------------------------------------------------------------
```

  1. Single P-Core (Raptor Cove): Thread 0 vs. Thread 1
   - When Hyper-Threading (SMT SmartMultiThreading) runs 2 threads on one P-core, 
   - the hardware duplicates the state-holding components 
   - OS sees two logical CPUs,
   - while sharing the heavy math and memory circuits so silicon isn't wasted.


