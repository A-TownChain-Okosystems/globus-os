/* ShivaCore Init: getrennte RX-Code- und RW-Datensegmente im Userspace.
 *
 * Der Kernel mappt den Codebereich ab 0x400000 read-only/executable und den
 * Datenbereich ab 0x500000 writable/NX. Statische Daten und der globale
 * Allocator muessen deshalb in einem eigenen RW-PT_LOAD liegen.
 */
ENTRY(_start)

PHDRS
{
    text PT_LOAD FLAGS(5); /* PF_R | PF_X */
    data PT_LOAD FLAGS(6); /* PF_R | PF_W */
}

SECTIONS
{
    . = 0x400000;

    .text : ALIGN(16) {
        *(.text._start)
        *(.text .text.*)
    } :text

    .rodata : ALIGN(16) {
        *(.rodata .rodata.*)
    } :text

    /* Keep a full page boundary between executable and writable mappings. */
    . = 0x500000;

    .data : ALIGN(16) {
        *(.data .data.*)
    } :data

    .bss (NOLOAD) : ALIGN(16) {
        *(.bss .bss.*)
        *(COMMON)
    } :data

    /DISCARD/ : {
        *(.eh_frame)
        *(.comment)
    }
}

ASSERT(ADDR(.text) == 0x400000, "init text must start at 0x400000")
ASSERT(ADDR(.data) >= 0x500000, "init data must be in the writable window")
