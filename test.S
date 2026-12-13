BITS 64

section .rodata
    message db "Hello from kernel userspace!", 10
    message_len equ $ - message

section .text
global _start

_start:
    ; syscall 0: write(str, len)
    mov rax, 0
    mov rdi, message
    mov rsi, message_len
    syscall

    ; syscall 1: tick loop
    mov rax, 1
    syscall

hang:
    jmp hang