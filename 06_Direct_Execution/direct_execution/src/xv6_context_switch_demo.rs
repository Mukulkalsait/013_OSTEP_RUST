struct _Context {
    eip: u32, // Instruction Pointer to resume at.
    esp: u32, // saved stack pointer
    ebx: u32,
    ecx: u32,
    edx: u32,
    esi: u32,
    edi: u32,
    ebp: u32,
}

/// 1. Save current execution context in `old` The assembly saves the return address as the saved instruction pointer.
///    It also saves ESP and the callee-saved/general registers shown.
/// 2. Load the saved registers from `new`.
/// 3. Replace ESP with the saved stack pointer from `new`.
///    The CPU now uses the other context's stack.
/// 4. Put the new context's saved instruction address on that stack
///    and execute `ret`, resuming the other context.
///
/// | Assembly                  | Meaning                                                                   |
/// | ------------------------- | ------------------------------------------------------------------------- |
/// | `movl 4(%esp), %eax`      | Get the `old` context pointer from the stack.                             |
/// | `popl 0(%eax)`            | Pop the current return address into `old.eip`.                            |
/// | `movl %esp, 4(%eax)`      | Save the current stack pointer in `old.esp`.                              |
/// | `movl %ebx, 8(%eax)` etc. | Save the remaining registers into `old`.                                  |
/// | `movl 4(%esp), %eax`      | Get `new`; the earlier `popl` shifted the stack.                          |
/// | `movl 4(%eax), %esp`      | The actual stack switch: start using the new context's stack.             |
/// | `pushl 0(%eax)`           | Place the new context's saved return address on its stack.                |
/// | `ret`                     | Pop that address into the instruction pointer and resume the new context. |
unsafe fn _switch(_old: *mut _Context, _new: *const _Context) {
    todo!()
}
