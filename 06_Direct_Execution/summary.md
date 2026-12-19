# OSTEP Chapter 6 (Limited Direct Execution) Concepts in Shorte
GOAL 
> **How can the OS run user programs directly on the CPU to keep them fast, while still maintaining complete control over them?**

### 4 core concepts you need to know before reading the chapter
##### I. The Two Modes (User Mode vs. Kernel Mode)
* What it is: A hardware-enforced security barrier.
* How it works: Applications run in User Mode, meaning they are banned from accessing raw hardware (like the hard drive or network card) directly. The Operating System runs in Kernel Mode, which has unrestricted access to everything.

##### II. The System Call and the Trap Table

* What it is: How a user program asks the kernel to do something privileged (like writing a file).
* How it works: The program executes a special hardware instruction called a trap (or syscall in modern assembly). This instantly halts the application and jumps execution into the kernel.
* The Trap Table: To prevent user programs from jumping to random malicious code inside the kernel, the hardware utilizes a "Trap Table" (configured by the OS at boot). The trap instruction can only jump to the safe, pre-defined memory addresses listed in this table. When the kernel finishes, it calls a return-from-trap instruction to hand control back to the user program.

---
Think of the word "trap" not like a mouse trap, but like a "trapdoor."
When a user program is running, it is securely locked inside a room called User Mode. It cannot see or touch the hardware outside. When it needs something from the outside world (like printing text to your screen or reading a file), it cannot walk out the front door. Instead, it pulls a lever that opens a trapdoor in the floor.
The program drops through this trapdoor directly into the Kernel Mode control room. That is why the instruction is called a trap.
Here is the exact mechanism broken down step-by-step in the simplest possible way:
## Step 1: Setting up the Safeguards (At Boot Time)
When you turn on your computer, the Operating System boots up first. Before it lets any user program run, it tells the CPU hardware: "If any program pulls the trapdoor lever, here is the exact list of safe places they are allowed to land."
This list of memory locations is called the Trap Table (or Interrupt Descriptor Table). The OS configures this while it is in total control, ensuring a user program cannot manipulate it.
## Step 2: Running the Program (Direct Execution)
The OS starts your Rust backend program. The CPU switches to User Mode and executes your code at full, raw hardware speed. This is the Direct Execution part.
## Step 3: Hitting the Barrier (The Trap)
Your Rust program wants to send a network packet. Because it is in User Mode, it cannot talk to the network card. Your code uses a system call wrapper. Under the hood, this triggers the special assembly instruction: syscall (or int on older x86 CPUs).
The moment the CPU sees this instruction, the Trap Mechanism triggers automatically in hardware:

   1. The CPU freezes your program mid-execution.
   2. It saves your program's current location (the Program Counter) and Registers onto a special kernel stack so it doesn't forget where you were.
   3. The CPU hardware forces the privilege level to switch from User Mode to Kernel Mode.
   4. The CPU looks at the Trap Table from Step 1 and jumps directly to the OS kernel's system call handler.

## Step 4: The Kernel Executes
Now the OS is running in Kernel Mode. It looks at what your program requested, checks if your program has permission to access the network, and talks to the hardware to send your packet.
## Step 5: Returning from Trap
Once the OS finishes, it executes a return-from-trap instruction (like sysret or iret).
The CPU hardware automatically:

   1. Pops your saved registers and Program Counter off the kernel stack.
   2. Lowers the privilege level back down to User Mode.
   3. Jumps right back to the exact next line of code in your Rust program. Your program resumes running, completely unaware that it just dropped through a trapdoor and came back!

------------------------------
## Why this matters for your Rust & eBPF goals
In normal programming, you write functions that call other functions using standard memory jumps.
A trap is completely different. It is a hardware-assisted transition where the CPU changes its entire security state.

* When you build the CPU Emulator in Rust in Action Chapter 5, you will write the code that simulates this exact process: pausing an execution loop, saving state arrays, and shifting to a different instruction pointer.
* When you write eBPF later, your code will be attached directly to these system call trap handlers, executing right inside Step 4!

Now that the trapdoor analogy makes sense, does the distinction between User Mode and Kernel Mode feel clear, or would you like to see how a raw syscall instruction looks in Rust code before you start reading the chapter?





##### III. The Problem of Control (How does the OS get the CPU back?)

* What it is: If a user program is running directly on the CPU, and it gets stuck in an infinite loop, how does the OS regain control to stop it?
* The Cooperative Approach (Old way): The OS waits for the program to voluntarily give up control via a system call or a yield. (If the program hangs, the whole computer freezes).
* The Non-Cooperative Approach (Modern way): The hardware contains a Timer Interrupt. Every few milliseconds, a physical timer chip fires an interrupt signal. This forces the CPU to instantly pause the running user program and hand control back to the OS.

##### IV. The Context Switch

* What it is: How the OS switches execution from Process A to Process B.
* How it works: When the timer interrupt fires, the OS decides to switch tasks. It performs a Context Switch: it saves the current hardware register states (Program Counter, stack pointer, etc.) of Process A into its memory (the process structure), loads the previously saved register states of Process B, and switches the stack. To the CPU, it looks like it flawlessly resumed Process B right where it left off.

------------------------------
## Your Next Step
Now that you have this mental roadmap, go read OSTEP Chapter 6. Look specifically for how the hardware registers change during a trap and a context switch. Once you see how registers are manipulated conceptually, jumping into the CHIP-8 CPU Emulator in Chapter 5 of Rust in Action will make perfect sense, as you will be writing code to simulate this exact register-shuffling behavior.
As you dive into the chapter, would you like me to show you a quick example of how a raw system call (syscall) looks in Rust assembly versus how you usually call it using standard library functions?
