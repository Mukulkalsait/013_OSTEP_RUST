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
  - i5-13500HX -> 14C/20T 
  - UniCore(x86) = CoreExecutor(arm)
    - 
  - each [THREAD]
    - RIP + RSP + CSR + TR + L1 cache
  - 
