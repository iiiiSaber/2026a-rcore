    .text
    .globl enter_user
enter_user:
    # the args will be placed at a0, a1, a2 ...
    # a0 is the address of user instruction going to execute.
    csrw sepc, a0

    # save current sp to sscratch
    csrw sscratch, sp

    # a1 is the user stack address
    mv sp, a1

    # this to notify cpu following sret to a U-mode.
    li   t0, 0x100        # 1 << 8, the SPP mask
    csrc sstatus, t0      # Clear bit 8 and preserve the other bits

    sret

    .balign 4
    .global trap_entry

trap_entry:

    # recover kernel stack
    # now sp is user stack, and sscartch is kernel stack
    # swap sp and sscratch
    csrrw sp, sscratch, sp

    mv a2, a0
    mv a1, a7
    csrr a0, scause

    # call foo saves the address of the next instruction in ra, then jumps to foo.
    # tail foo jumps to foo with the existing ra value. If foo returns, it goes to the original caller.
    tail user_trap


    .section .bss.user_stack, "aw", @nobits
    .balign 16
    # reserve 4096 bytes here
    .space 4096
    .globl user_stack_top
user_stack_top:
