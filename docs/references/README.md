# References

This folder contains a copy of all the relevante MIPS references.

It exists as a way to avoid loosing access to the content in case the original
URLs stop working.

- MIPS CPU:
  - MIPS IV Instruction Set (Revision 3.2): <https://www.cs.cmu.edu/afs/cs/academic/class/15740-f97/public/doc/mips-isa.pdf>
    - [mips-isa.pdf](mips_cpu/mips-isa.pdf)
  - MIPS Calling Convention Summary: <https://courses.cs.washington.edu/courses/cse410/09sp/examples/MIPSCallingConventionsSummary.pdf>
    - [MIPSCallingConventionsSummary.pdf](mips_cpu/MIPSCallingConventionsSummary.pdf)
  - mipt-mips pseudo instructions: <https://github.com/MIPT-ILab/mipt-mips/wiki/MIPS-pseudo-instructions>
    - [MIPS-pseudo-instructions.md](mips_cpu/MIPS-pseudo-instructions.md)
  - IDT R30xx Family Software Reference Manual, page 325 (for `rfe`): <https://psx.arthus.net/docs/R3000.pdf>
    - [R3000.pdf](mips_cpu/R3000.pdf)
  - SYSTEM V APPLICATION BINARY INTERFACE: <https://refspecs.linuxfoundation.org/elf/mipsabi.pdf>
    - [mipsabi.pdf](mips_cpu/mipsabi.pdf)
  - Community research on register's names based on each ABI.
    - MIPS register names for each ABI: <https://hackmd.io/mybJeh7IRE-3BYuv1uo4TQ>
      - [MIPS-register-names-for-each-ABI.md](mips_cpu/MIPS-register-names-for-each-ABI.md)
    - <https://gist.github.com/EllipticEllipsis/27eef11205c7a59d8ea85632bc49224d#general-purpose-registers>
      - [Converting-a-MIPS-decompilation-project-to-ABI-FPR-names.md#general-purpose-registers](mips_cpu/Converting-a-MIPS-decompilation-project-to-ABI-FPR-names.md#general-purpose-registers)

- N64's RSP (Reality Signal Processor):
  - Nintendo Ultra64 RSP Programmer’s Guide: <https://ultra64.ca/files/documentation/silicon-graphics/SGI_Nintendo_64_RSP_Programmers_Guide.pdf>
    - [SGI_Nintendo_64_RSP_Programmers_Guide.pdf](n64_rsp/SGI_Nintendo_64_RSP_Programmers_Guide.pdf)
  - N64brew Reality Signal Processor/CPU Core: <https://n64brew.dev/wiki/Reality_Signal_Processor/CPU_Core>
    - [Reality Signal Processor_CPU Core - N64brew Wiki.html](n64_rsp/Reality Signal Processor_CPU Core - N64brew Wiki.html)
  - Tharo's binutils rsp: <https://github.com/Thar0/binutils-rsp/>
    - VICE MSP binutils port: <https://web.archive.org/web/20220704165937/https://www.linux-mips.org/~glaurung/VICE/binutils-2.13-msp.diff>

- R3000 GTE:
  - PSYQ SDK headers: <https://github.com/FoxdieTeam/psyq_sdk/blob/master/psyq_4.4/INCLUDE/INLINE_A.H>
    - [INLINE_A.h](r3000gte/INLINE_A.H)
  - no$psx documentation: <https://problemkaputt.de/psxspx-gte-opcode-summary.htm>
    - [PSXSPX GTE Opcode Summary.html](r3000gte/PSXSPX GTE Opcode Summary.html)
  - no$psx documentation: <http://problemkaputt.de/psx-spx.htm#geometrytransformationenginegte>
    - [PSXSPX Specifications.html](r3000gte/PSXSPX Specifications.html#geometrytransformationenginegte)
  - <http://www.raphnet.net/electronique/psx_adaptor/Playstation.txt>
    - [Playstation.txt](r3000gte/Playstation.txt)

- R4000 ALLEGREX:
  - ALLEGREX-Instruction_Manual-English <https://github.com/Decompollaborate/rabbitizer/files/11356332/ALLEGREX-Instruction_Manual-English.pdf>
    - [ALLEGREX-Instruction_Manual-English.pdf](r4000allegrex/ALLEGREX-Instruction_Manual-English.pdf)
  - FPU-Instruction_Manual-English
    - [FPU-Instruction_Manual-English.pdf](r4000allegrex/FPU-Instruction_Manual-English.pdf)
  - VFPU-Instruction_Manual-English
    - [VFPU-Instruction_Manual-English.pdf](r4000allegrex/VFPU-Instruction_Manual-English.pdf)
  - VFPU-Users_Manual-English
    - [VFPU-Users_Manual-English.pdf](r4000allegrex/VFPU-Users_Manual-English.pdf)
  - yet another PlayStationPortable Documentation <http://hitmen.c02.at/files/yapspd/psp_doc/frames.html>
    - Chapter "4.8  Allegrex Instructions" <http://hitmen.c02.at/files/yapspd/psp_doc/chap4.html#sec4.8>
    - [r4000allegrex/yet another PlayStationPortable Documentation.html](r4000allegrex/yet another PlayStationPortable Documentation.html#sec4.8)
  - GNU binutils: <https://github.com/bminor/binutils-gdb/compare/011365b...a0176d8>

- R5900EE:
  - EmotionEngine instruction decoding: <https://psi-rockin.github.io/ps2tek/#eeinstructiondecoding>
    - [ps2tek - Documentation on PS2 internals.html](r5900ee/ps2tek - Documentation on PS2 internals.html#eeinstructiondecoding)
  - Official documentation from Toshiba: <https://wiki.qemu.org/images/2/2a/C790.pdf>
    - [C790.pdf](r5900ee/C790.pdf)
  - VU instruction manual: <http://lukasz.dk/files/vu-instruction-manual.pdf>
    - [vu-instruction-manual.pdf](r5900ee/vu-instruction-manual.pdf)
  - VU User's Manual
    - [VU_Users_Manual.pdf](r5900ee/VU_Users_Manual.pdf)
  - GNU binutils: <https://github.com/bminor/binutils-gdb/blob/master/opcodes/mips-opc.c>
  - EE Core User's Manual <https://github.com/DarrenRainey/PS2-Programming-Docs/blob/master/EE_Core_Users_Manual.pdf>
    - [EE_Core_Users_Manual.pdf](r5900ee/EE_Core_Users_Manual.pdf)
