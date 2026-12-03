ENTRY(_start)

SECTIONS
{
    /* . = 0xffff800000000000; */
    . = 0xFFFFFFFF80000000;

    .text : ALIGN(4096) {
        *(.text*)
    }

    .rodata : ALIGN(4096) {
        *(.rodata*)
    }

    .data : ALIGN(4096) {
        *(.data*)
    }

    .bss : ALIGN(4096) {
        *(.bss*)
    }

}
