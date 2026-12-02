    .section .text.start,"ax",@progbits
    .globl _start
_start:
    lui sp, 1
    call main
1:
    j 1b

    .text
main:
    addi sp, sp, -32
    sw s2, 28(sp)
    sw s4, 24(sp)
    sw s5, 20(sp)
    sw s8, 16(sp)
    sw s10, 12(sp)
    lui a0, 53248
    mv s10, a0
    mv s8, a0
    mv a6, a7
    lui a0, 1048547
    addi a1, a0, -1217
    add a1, a1, a6
    addi a0, a0, -1216
    bgeu a1, a0, BAOBAB_I2S_BB3
    lui a0, 765184
    addi a0, a0, 1
    mv s2, a0
BAOBAB_I2S_BB2:
    li s4, 0
    j BAOBAB_I2S_BB2
BAOBAB_I2S_BB3:
    li t0, 0
    lui t3, 32768
    lui a3, 16384
    lui a4, 49152
    li t2, 0
BAOBAB_I2S_BB4:
    mv a0, a7
    mv t1, a7
    slli a0, a0, 16
    srli a0, a0, 1
    mv s5, t0
    li a1, 32
BAOBAB_I2S_BB5:
    srli a5, a0, 31
    slli a0, a0, 1
    slli a5, a5, 24
    mv s5, a5
    li s4, 0
    or a2, a5, t3
    mv s5, a2
    li s4, 0
    addi a1, a1, -1
    mv s5, a5
    bnez a1, BAOBAB_I2S_BB5
    slli a1, t1, 16
    srli a1, a1, 1
    mv s5, a3
    li a0, 32
BAOBAB_I2S_BB7:
    srli a2, a1, 31
    slli a1, a1, 1
    slli a2, a2, 24
    or a5, a2, a3
    mv s5, a5
    li s4, 0
    or a2, a2, a4
    mv s5, a2
    li s4, 0
    addi a0, a0, -1
    mv s5, a5
    bnez a0, BAOBAB_I2S_BB7
    addi t2, t2, 1
    bne t2, a6, BAOBAB_I2S_BB4
    lui a0, 16384
    mv s5, a0
    lui a0, 658705
    addi a0, a0, -1023
    mv s2, a0
BAOBAB_I2S_BB10:
    li s4, 0
    j BAOBAB_I2S_BB10
