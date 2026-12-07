default rel
bits 64

section .bss
    ; Kernel Stack
    align 16
    stack_bottom: resb 0x100000 ; 1 MB
    stack_top:

    ; Temp IDT
    temp_idt: resb 0x1000

    ; GDT
    align 8
    gdt_start: resq 5
    gdt_end:


section .text
    global _start

    global halt:function
    global com_print:function
    global com_write:function
    global com1_putchar:function
    global com2_putchar:function
    global isr_fatal:function
    global load_gdt:function
    global load_temp_idt:function
    global load_page_tables:function

    extern bootstrap
    extern kernel_main

_start:
    ; Temp stack setup
    lea rbp, [rel stack_top]
    mov rsp, rbp

    push rbp


    ; Gradient Purple -> Red Start
    push rdi
    mov rdi, [rdi] ; Framebuffer PTR
    mov rsi, 0x00AA00FF00FF0000 ; Colors
    call fill_gradient
    pop rdi
    ; Gradient Purple -> Red end


    ; Disable IRQs
    cli

    ; Call Bootstrap
    push rdi
    lea rsi, [rel gdt_start]
    mov rdx, 5
    ; mov rcx, [rdi+96]
    call bootstrap
    pop rdi

    ; Enable IRQs
    sti


    ; Gradient Cyan -> Blue Start
    push rdi
    mov rdi, [rdi] ; Framebuffer PTR
    mov rsi, 0x0000FFFF000000FF ; Colors
    call fill_gradient
    pop rdi
    ; Gradient Cyan -> Blue end


    sub rsp, 8 ; align stack
    movabs rax, kernel_main
    call rax
    add rsp, 8 ; again mis-align
    pop rbp

    jmp halt

load_temp_idt:
    lea rdi, [rel temp_idt]
    lea rax, [rel isr_fatal]

    mov word [rdi + 0], ax
    mov word [rdi + 2],0x08
    mov byte [rdi + 4], 0
    mov byte [rdi + 5], 0x8E

    shr rax, 16
    mov word [rdi + 6], ax

    shr rax, 16
    mov dword [rdi + 8], eax

    mov dword [rdi + 12], 0

    ; Load IDTR
    sub rsp, 16
    mov word [rsp], 0x0FFF ; 4095
    lea rax, [rel temp_idt]
    mov [rsp + 2], rax
    lidt [rsp]
    add rsp, 16

    ret

load_gdt:
    sub rsp, 16

    mov word [rsp], gdt_end - gdt_start - 1
    lea rax, [rel gdt_start]
    mov [rsp+2], rax
    lgdt [rsp]

    add rsp, 16

    push qword 0x08
    lea rax, [rel reload_cs]
    push rax

    retfq ; Reload CS

load_page_tables:
    mov cr3, rdi

    .flush_full_TLB:
        mov rax, cr4
        btr rax, 7
        mov cr4, rax

        bts rax, 7
        mov cr4, rax

    ret

    ; push qword 0x08
    ; lea rax, [rel reload_cs]
    ; push rax
    ;
    ; retfq ; Reload CS

reload_cs:
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov ss, ax

    xor eax, eax
    mov fs, ax
    mov gs, ax

    ret

isr_fatal:
    cli

halt:
    hlt
    jmp halt


com_write:
    test rsi, rsi
    jz .done

    .loop:
        mov al, [rdi]

        push rdi
        push rsi

        mov dil, al
        call com1_putchar
        call com2_putchar

        pop rsi
        pop rdi

        inc rdi
        dec rsi

        jnz .loop

    .done:
        ret

com_print:
    push rbx
    push rbp

    mov al, [rdi] ; AL has the character
    test al, al
    jz .done

    push rdi
    mov dil, al
    call com1_putchar
    call com2_putchar
    pop rdi

    inc rdi
    jmp com_print

    .done:
    pop rbp
    pop rbx
    ret

com1_putchar:
    push rbx
    push rbp

    mov bl, dil     ; rdi has the character
    mov dx, 0x3FD
    .wait:
        in al, dx
        test al, 0x20
        jz .wait
    mov dx, 0x3F8
    mov al, bl      ; loading the character
    out dx, al      ; Printing to COM1

    pop rbp
    pop rbx
    ret

com2_putchar:
    push rbx
    push rbp

    mov bl, dil     ; rdi has the character
    mov dx, 0x2FD
    .wait:
        in al, dx
        test al, 0x20
        jz .wait
    mov dx, 0x2F8
    mov al, bl      ; loading the character
    out dx, al      ; Printing to COM1

    pop rbp
    pop rbx
    ret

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

