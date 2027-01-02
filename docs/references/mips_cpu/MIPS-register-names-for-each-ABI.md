# MIPS registers

There are 6 MIPS ABIs:

- o32 (old/original 32-bit)
- o64 (gnu invention)
- n32 (new 32-bit: 64-bit registers, 32-bit addresses)
- n64 (64-bit)
- eabi32
- eabi64

## General-purpose registers


| Numeric | o32 / o64 | n32 / n64 / eabi32 / eabi64 | Notes                                       |
| ------- | --------- | --------------------------- | ------------------------------------------- |
| $0      | zero      | zero                        | Always 0                                    |
| $1      | at        | at                          | Reserved for assembler                      |
| $2      | v0        | v0                          | First return value                          |
| $3      | v1        | v1                          | Second return value                         |
| $4      | a0        | a0                          | Argument registers                          |
| $5      | a1        | a1                          | "                                           |
| $6      | a2        | a2                          | "                                           |
| $7      | a3        | a3                          | "                                           |
| $8      | t0        | a4                          | Temporary (old ABIs) / arguments (new ABIs) |
| $9      | t1        | a5                          | "                                           |
| $10     | t2        | a6                          | "                                           |
| $11     | t3        | a7                          | "                                           |
| $12     | t4        | t0                          | Temporary                                   |
| $13     | t5        | t1                          | "                                           |
| $14     | t6        | t2                          | "                                           |
| $15     | t7        | t3                          | "                                           |
| $16     | s0        | s0                          | Saved                                       |
| $17     | s1        | s1                          | "                                           |
| $18     | s2        | s2                          | "                                           |
| $19     | s3        | s3                          | "                                           |
| $20     | s4        | s4                          | "                                           |
| $21     | s5        | s5                          | "                                           |
| $22     | s6        | s6                          | "                                           |
| $23     | s7        | s7                          | "                                           |
| $24     | t8        | t8                          | Temporary                                   |
| $25     | t9        | t9                          | "                                           |
| $26     | k0        | k0                          | Reserved for kernel                         |
| $27     | k1        | k1                          | "                                           |
| $28     | gp        | gp                          | Global pointer                              |
| $29     | sp        | sp                          | Stack pointer                               |
| $30     | fp/s8     | fp/s8                       | Frame pointer (or an extra s reg)           |
| $31     | ra        | ra                          | Return address                              |


## Floating-point registers

| Numeric | o32  | o64  | n32  | n64  | eabi32 | eabi64 |
| ------- | ---- | ---- | ---- | ---- | ------ | ------ |
| $f0     | fv0  | fv0  | fv0  | fv0  | fv0    | fv0    |
| $f1     | fv0f | fv1  | ft14 | ft12 | fv0f   | fv1    |
| $f2     | fv1  | ft0  | fv1  | fv1  | fv1    | ft0    |
| $f3     | fv1f | ft1  | ft15 | ft13 | fv1f   | ft1    |
| $f4     | ft0  | ft2  | ft0  | ft0  | ft0    | ft2    |
| $f5     | ft0f | ft3  | ft1  | ft1  | ft0f   | ft3    |
| $f6     | ft1  | ft4  | ft2  | ft2  | ft1    | ft4    |
| $f7     | ft1f | ft5  | ft3  | ft3  | ft1f   | ft5    |
| $f8     | ft2  | ft6  | ft4  | ft4  | ft2    | ft6    |
| $f9     | ft2f | ft7  | ft5  | ft5  | ft2f   | ft7    |
| $f10    | ft3  | ft8  | ft6  | ft6  | ft3    | ft8    |
| $f11    | ft3f | ft9  | ft7  | ft7  | ft3f   | ft9    |
| $f12    | fa0  | fa0  | fa0  | fa0  | fa0    | fa0    |
| $f13    | fa0f | fa1  | fa1  | fa1  | fa0f   | fa1    |
| $f14    | fa1  | ft10 | fa2  | fa2  | fa1    | fa2    |
| $f15    | fa1f | ft11 | fa3  | fa3  | fa1f   | fa3    |
| $f16    | ft4  | ft12 | fa4  | fa4  | fa2    | fa4    |
| $f17    | ft4f | ft13 | fa5  | fa5  | fa2f   | fa5    |
| $f18    | ft5  | ft14 | fa6  | fa6  | fa3    | fa6    |
| $f19    | ft5f | ft15 | fa7  | fa7  | fa3f   | fa7    |
| $f20    | fs0  | fs0  | fs0  | ft8  | fs0    | fs0    |
| $f21    | fs0f | fs1  | ft8  | ft9  | fs0f   | fs1    |
| $f22    | fs1  | fs2  | fs1  | ft10 | fs1    | fs2    |
| $f23    | fs1f | fs3  | ft9  | ft11 | fs1f   | fs3    |
| $f24    | fs2  | fs4  | fs2  | fs0  | fs2    | fs4    |
| $f25    | fs2f | fs5  | ft10 | fs1  | fs2f   | fs5    |
| $f26    | fs3  | fs6  | fs3  | fs2  | fs3    | fs6    |
| $f27    | fs3f | fs7  | ft11 | fs3  | fs3f   | fs7    |
| $f28    | fs4  | fs8  | fs4  | fs4  | fs4    | fs8    |
| $f29    | fs4f | fs9  | ft12 | fs5  | fs4f   | fs9    |
| $f30    | fs5  | fs10 | fs5  | fs6  | fs5    | fs10   |
| $f31    | fs5f | fs11 | ft13 | fs7  | fs5f   | fs11   |

The `..f` registers are used very rarely (but are used, for the other half of a double).

## References

- https://gist.github.com/EllipticEllipsis/27eef11205c7a59d8ea85632bc49224d#general-purpose-registers
- https://sourceware.org/legacy-ml/binutils/2003-06/msg00436.html
- https://gcc.gnu.org/projects/mipso64-abi.html
  - At the time of writing, this docs do not actually reflect how GCC uses o64 floating point registers. Regardless, it is linked for completeness' sake.
- https://sourceware.org/pipermail/binutils/2025-February/139485.html
- https://sourceware.org/pipermail/binutils/2025-February/139495.html
