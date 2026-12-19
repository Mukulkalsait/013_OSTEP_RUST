This is the lifecycle of a program in OSTEP's limited direct execution discussion. The list describes what an operating system and runtime do to get a program running and eventually clean it up.
Let's go through the lines you asked about.

## 1. Create entry for process list 
#### *Basically "/proc/<pid>/status" thing* => Entry in internal process table.
This record tracks information such as:

- Process ID (PID)
- Process state (running, ready, sleeping, etc.)
- Memory-management information
- Scheduling and resource information
Think of this as the OS registering: “This process exists, and I need to manage it.”

## 2. Allocate memory for program
  - process's virtual address space
  - regions needed for its code, data, heap, and stack.
  - Paging & swapping.
Rust program has machine instructions, global/static data, dynamically allocated memory, and a stack for function calls and local variables.

## 3. Load program into memory
  - Loading of executable's contents into the process's address space
  - On Linux, an **ELF executable describes** things  
      * code and data segments. 
      * the required memory mappings.
  - Linux often maps **executable file contents** rather than copying the entire executable into RAM immediately. Pages may be brought into physical memory on demand.
Dynamically linked programs also involve the dynamic linker loading shared libraries.

## 4. Set up stack with `argc` / `argv`
  1st. runtime environment establishes the initial process stack.

  - `argc`: number of command-line arguments
  - `argv`: pointers to the argument strings
  - Environment variables (`envp`)
  - Auxiliary-vector entries that communicate information to the runtime

> example: ./my_program hello world
```
argc = 3
argv[0] = "./my_program"
argv[1] = "hello"
argv[2] = "world"
argv[3] = NULL
```
The exact initial stack layout is architecture- and ABI-dependent.

## 5. Clear registers
 - OS establish the **CPU's initial register state** before transferring control to program.
 - Registers holds 
    * instruction addresses
    * stack pointers 
    * function arguments.
    The required initial values depend on the architecture and executable ABI.
This doesn't mean every CPU register must universally be zeroed. It means the process must begin with a valid, defined execution state.

## 6. Why is this called limited direct execution?
 - Direct execution of Prog-Instructions on CPU Hardware -> No OS interepreation
 - However OS retains control over privileged operations  
 - OS can regain control through mechanisms such as system calls, interrupts, and exceptions.
For example, when your Rust program calls `libc::write()`, execution enters the kernel so it can validate the request and perform the write.

## 7. What happens during cleanup?
Your list ends with:
  - Free memory of process: the OS releases process's memory mappings, other resources when the process terminates.
  - Remove from process list: the OS eventually removes the process's remaining bookkeeping state.

There is an important Linux nuance: an exited child can remain as a zombie until its parent collects its exit status using `wait()` or `waitpid()`. During that period, most resources have been released, but a small amount of process information remains.

