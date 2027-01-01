PHDRS
{
    headers PT_LOAD FILEHDR PHDRS FLAGS(4);
    text PT_LOAD FLAGS(5);
}

SECTIONS
{
    . = 0x200000 + SIZEOF_HEADERS;
    .rodata : { *(.rodata*) } :headers

    . = ALIGN(0x1000);
    .text : { *(.text*) } :text
}
