default rel
global _start
bits 64

extern bootstrap
extern kernel_main


section .text
_start:
    ; Initial Steps ----------------------------
    ; Temporary Relative stack setup
    lea rbp, [rel __stack_bottom]
    mov rsp, rbp

    ; Save boot_info ptr
    ; Original arg from bootloader 
    push [rdi]

    ; Calling bootstrap -----------------------
    ; Setting up PtArena
    push __pt_arena_cap
    push 0
    lea rax, [__pt_arena]
    push rax

    ; rdi already has boot_info ptr
    mov rsi, rsp ; PtArena ptr
    lea rax, [rel bootstrap]
    call rax

    ; Freeing PtArena Reference from stack
    add rsp, 24

    ; Takeover Paging ------------------------
    ; lea rax, [__pt_arena]
    ; mov cr3, rax

    ; Calling fill_color ---------------------
    pop rdi ; GOP framebuffer ptr
    mov rsi, -1
    lea rax, [rel fill_color]
    call rax

    jmp $   ; while (true) {}

fill_color:
    mov rax, rdi
    mov rcx, 0x1FA400   ; 1920 x 1080
    shl rcx, 2

    .loop:
    mov [rax], rsi
    add rax, 8
    sub rcx, 8
    jnz .loop
    ret


section .bss

; Page Table Arena
align 0x1000
__pt_arena: resb 0xF00000 ; 15 MB
__pt_arena_cap equ ($ - __pt_arena) >> 12
; __pt_arena_cap equ 0

; Kernel Stack
align 16
__stack_top: resb 0x100000 ; 1 MB
__stack_bottom:
