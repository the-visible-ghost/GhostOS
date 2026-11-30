default rel
bits 64

section .bss
    ; Kernel Stack
    align 16
    __stack_top: resb 0x100000 ; 1 MB
    __stack_bottom:


section .text
    global _start

    ; extern bootstrap
    ; extern kernel_main

_start:
    ; Temp stack setup
    lea rbp, [rel __stack_bottom]
    mov rsp, rbp

    ; Save boot_info ptr
    push [rdi]

    ; Fill a cool gradient
    mov rdi, 0x80000000 ; HARDCODED --- GOP framebuffer ptr
    mov rsi, 0x0000FFFF000000FF ; Colors
    lea rax, [rel fill_gradient]
    call rax

    ; Recover boot_info ptr
    pop rdi

    ; Disable IRQs
    cli

    ; Takeover Paging
    ; NOTE: Dont forget to pass args

    ; lea rax, [rel bootstrap]
    ; call bootstrap

    ; Enable IRQs
    sti

    ; call kernel_main
    ; lea rax, [rel kernel_main]
    ; jmp rax

halt: jmp $

fill_color:
    mov rax, rdi
    mov rcx, 0x1FA400 ; 1920 x 1080
    shl rcx, 2

    .loop:
        mov [rax], rsi
        add rax, 8
        sub rcx, 8
        jnz .loop
    ret

fill_gradient:
    push rbx
    push rbp
    push r12
    push r13
    push r14
    push r15

    ; Extract endpoint colors
    mov rax, rsi
    shr rax, 32
    mov ebx, eax                 ; top-left color

    mov ebp, esi                 ; bottom-right color

    ; --------------------------------
    ; Red channel
    ; --------------------------------
    mov eax, ebx
    shr eax, 16
    and eax, 255
    mov r8d, eax                 ; start R

    mov eax, ebp
    shr eax, 16
    and eax, 255
    sub eax, r8d

    cdqe
    shl rax, 16
    cqo
    mov ecx, 2998
    idiv rcx
    mov r9d, eax                 ; delta R (16.16)

    ; --------------------------------
    ; Green channel
    ; --------------------------------
    mov eax, ebx
    shr eax, 8
    and eax, 255
    mov r10d, eax                ; start G

    mov eax, ebp
    shr eax, 8
    and eax, 255
    sub eax, r10d

    cdqe
    shl rax, 16
    cqo
    mov ecx, 2998
    idiv rcx
    mov r11d, eax                ; delta G (16.16)

    ; --------------------------------
    ; Blue channel
    ; --------------------------------
    mov r12d, ebx
    and r12d, 255                ; start B

    mov eax, ebp
    and eax, 255
    sub eax, r12d

    cdqe
    shl rax, 16
    cqo
    mov ecx, 2998
    idiv rcx
    mov r13d, eax                ; delta B (16.16)

    ; --------------------------------
    ; Fill framebuffer
    ; --------------------------------
    xor r14d, r14d               ; y = 0
    xor r15d, r15d               ; x = 0

    .loop:
        ; t = x + y
        mov edx, r14d
        add edx, r15d

        ; Exact bottom-right endpoint
        cmp edx, 2998
        je .last

        ; R = startR + deltaR * t
        movsxd rax, r9d
        imul rax, rdx
        sar rax, 16
        add eax, r8d
        shl eax, 16
        mov ecx, eax

        ; G = startG + deltaG * t
        movsxd rax, r11d
        imul rax, rdx
        sar rax, 16
        add eax, r10d
        shl eax, 8
        or ecx, eax

        ; B = startB + deltaB * t
        movsxd rax, r13d
        imul rax, rdx
        sar rax, 16
        add eax, r12d
        or ecx, eax

        jmp .store

        .last:
            mov ecx, ebp

        .store:
            mov [rdi], ecx
            add rdi, 4

            inc r15d
            cmp r15d, 1920
            jb .loop

            xor r15d, r15d
            inc r14d
            cmp r14d, 1080
            jb .loop

    pop r15
    pop r14
    pop r13
    pop r12
    pop rbp
    pop rbx
    ret

