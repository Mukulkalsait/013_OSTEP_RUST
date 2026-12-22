
## Even though Intel, AMD, and Apple use different brand names and physical chip layouts
 - any cache, bus, or controller that sits outside 
 - the individual CPU cores 
 - and serves the whole chip falls under 
 - the umbrella concept of the Uncore.

#### How Uncore Components Map Across Vendors

|Uncore Role|Intel (e.g., i5-13500HX)|AMD Ryzen (Zen 5)|Apple Silicon (e.g., M5)|
| --- | --- | --- | --- |
|Shared Last-Level Cache| L3 Smart Cache (Ring Bus slices)|L3 Cache (inside each CCD)|System Level Cache (SLC) (shared by CPU, GPU, & NPU)|
| Interconnect Fabric |Ring Bus (or Mesh on servers)|Infinity Fabric (Data Fabric + Control Fabric)|Apple Silicon Fabric (high-bandwidth unified crossbar)|
| Memory & I/O Controllers |System Agent (IMC, PCIe, Display)|cIOD (Client I/O Die) or SoC block|Unified Memory Controllers & I/O blocks on the SoC|


###### Key Nuances to Keep in Mind
  - "Uncore" is an Intel term: 
    - Intel coined Uncore (and System Agent) to distinguish everything outside the execution cores.
    - AMD and Apple don't formally call their blocks "Uncore," 
    - even though engineers use the term generically for all three.
  - What stays inside the Core: 
    - Everything up through L1 cache, L2 cache (or shared L2 clusters like Intel E-cores and Apple clusters), 
    - and the MMU is considered part of the Core domain. 
    - Once a memory request misses L2 and hits L3/SLC or goes out to RAM, 
    - it crosses into the Uncore domain.
  - Separate clock domains: 
    - Because the Uncore is separate from the cores, 
    - CPUs can scale Uncore/Ring/Fabric clocks independently from core frequencies 
    - to save power or boost memory bandwidth.

### Yes, conceptually there is 1 unified Uncore infrastructure per CPU socket,
 == On very large server or multi-chiplet processors==
 == it can be split across multiple interconnected dies==
 == NUMA nodes that act together as one system== 

 1. Consumer Laptops & Desktops (1 Physical Uncore): 
  - Monolithic chips (like Intel i5-13500HX or Apple M5) 
    - have 1 single Uncore 
    - shared by all cores on the die. 
  - On dual-CCD Ryzen chips (like Ryzen 9 9950X), 
    - there is 1 central I/O Die (cIOD) handling RAM and PCIe, 
    - though each CCD holds its own local L3 slice.
 2. High-Core-Count Servers (Partitioned Uncore / Sub-NUMA): 
  - Massive server chips (like AMD EPYC or Intel Xeon Scalable) 
  -  split the Uncore into multiple NUMA domains or tiles/multi-chiplet
  - each with its own local memory controllers 
  - and L3 slices—linked together over high-speed interconnects 
  - so the OS still sees one cohesive CPU socket.
 3. Dual-Socket Motherboards (1 Uncore per Socket): 
  - If a workstation or server motherboard has two physical CPU sockets,
  - each CPU socket has its own separate Uncore, 
  - connected across the motherboard via `Intel UPI or AMD Infinity Fabric links.`
