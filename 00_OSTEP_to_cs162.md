
# OSTEP to UC Berkeley CS 162 Lecture Mapping

## 1. OS Foundations & Process Virtualization

| OSTEP Chapters | CS 162 Lecture PDFs | Key Diagrams to Look For in CS 162 |
| :--- | :--- | :--- |
| **Ch 1–2:** Intro & Overview | **Lec 1–2:** What is an OS? & Four Fundamental Concepts | The "Illusionist, Referee, Glue" stack and full hardware-to-app system block diagrams. |
| **Ch 4–6:** Processes, Process API (`fork`/`exec`), Direct Execution | **Lec 3:** Abstractions 1: Threads & Processes | Process Control Block (PCB) memory maps, user/kernel mode switch transitions, and trap frames. |
| **Ch 7–10:** CPU Scheduling (FIFO, SJF, MLFQ, Lottery, Multi-CPU) | **Lec 10–11:** Scheduling 1 & 2 (Policies, Linux CFS, Real-Time) | Gantt charts comparing response vs. turnaround time, MLFQ priority queues, and Linux CFS red-black trees. |

## 2. Concurrency & Synchronization

| OSTEP Chapters | CS 162 Lecture PDFs | Key Diagrams to Look For in CS 162 |
| :--- | :--- | :--- |
| **Ch 26–27:** Concurrency & Thread API | **Lec 3 & Lec 6:** Threads & Concurrency Intro | Multi-threaded address spaces showing shared heap/code vs. separate per-thread stacks and TCBs. |
| **Ch 28–29:** Locks & Locked Data Structures | **Lec 6–7:** Mutual Exclusion, Atomic Instructions & Lock Implementation | Hardware bus-locking (`Test&Set`, `Compare&Swap`), disabling interrupts, and spin-vs-sleep queues. |
| **Ch 30–31:** Condition Variables & Semaphores | **Lec 7–9:** Semaphores, Monitors & Readers/Writers | Mesa vs. Hoare monitor internals (lock queue + condition variable wait queues). |
| **Ch 32:** Common Concurrency Bugs & Deadlock | **Lec 12:** Scheduling 3: Deadlock | Resource allocation graphs, circular wait cycles, and Banker's Algorithm matrices. |
| **Ch 33:** Event-Based Concurrency | **Lec 5:** Abstractions 3: IPC, Pipes & Sockets | `select`/`poll`/`epoll` event loops and non-blocking I/O descriptors. |

## 3. Memory Virtualization

| OSTEP Chapters | CS 162 Lecture PDFs | Key Diagrams to Look For in CS 162 |
| :--- | :--- | :--- |
| **Ch 13–14:** Address Spaces & Memory API (`malloc`/`free`) | **Lec 3 & Lec 13:** Address Spaces & Virtual Memory Intro | Exact x86/RISC-V virtual memory layouts (kernel space at top, stack growing down, heap growing up). |
| **Ch 15–17:** Address Translation, Segmentation & Free Space | **Lec 13:** Memory 1: Address Translation | Base-and-bounds MMU hardware circuits and segmented virtual address bit-splits. |
| **Ch 18–20:** Paging, TLBs & Multi-Level Page Tables | **Lec 14–15:** Memory 2 & 3: Paging, Caching & TLBs | Bit-level VPN/offset splits, 64-bit 4-level page table walks, and L1/TLB hardware lookups. |
| **Ch 21–23:** Swapping Mechanisms & Page Replacement Policies | **Lec 15–16:** Memory 3 & 4: Demand Paging & Policies | Page fault handling timeline (hardware trap -> disk I/O -> PTE update) and Clock algorithm circular buffers. |

## 4. Persistence, I/O & File Systems

| OSTEP Chapters | CS 162 Lecture PDFs | Key Diagrams to Look For in CS 162 |
| :--- | :--- | :--- |
| **Ch 36–38:** I/O Devices, Hard Disks & RAID | **Lec 4 & Lec 17–18:** Files/I/O, General I/O & Storage Devices | PCIe/memory bus topology, DMA controller data paths, SSD flash translation layers (FTL), and queuing theory latency curves. |
| **Ch 39–41:** Files, Directories, FS Implementation & FFS | **Lec 4 & Lec 19–20:** Filesystems 1 & 2 (FAT, FFS, NTFS, Inodes) | File descriptor -> open file table -> vnode/inode kernel struct chains, and multi-level indirect block pointers. |
| **Ch 42–45:** FSCK, Journaling, LFS & Data Integrity | **Lec 20:** Filesystems 2: Durability & Case Studies | Write-ahead logging (WAL) commit records, Copy-on-Write (CoW) trees, and RAID parity blocks. |

## 5. Beyond OSTEP (Networking & Distributed Systems)

| Topic Area | CS 162 Lecture PDFs | Key Diagrams & Concepts |
| :--- | :--- | :--- |
| **Networking & TCP/IP Internals** | **Lec 22–25:** Networking, Layering, TCP/IP & Flow Control | Ethernet/IP headers, kernel socket buffers, and TCP sliding-window congestion control state machines. |
| **Distributed Systems & RPCs** | **Lec 21, 26–28:** RPCs, Distributed Storage (NFS/AFS), 2PC & Raft | Remote Procedure Call stubs, Two-Phase Commit (2PC), Raft consensus, and MapReduce (maps to OSTEP Ch 48–50). |
