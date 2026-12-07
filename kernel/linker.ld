ENTRY(kmain)

PHDRS
{
	requests PT_LOAD;
	text     PT_LOAD;
	rodata   PT_LOAD;
	data     PT_LOAD;
}

SECTIONS 
{
	. = 0xffffffff80000000;

	kernel_start = .;

	.limine_requests : {
		KEEP(*(.limine_requests_start))
		KEEP(*(.limine_requests))
		KEEP(*(.limine_requests_end))
	} :requests

	. = ALIGN(CONSTANT(MAXPAGESIZE));
	.text : { *(.text .text.*) } :text

	. = ALIGN(CONSTANT(MAXPAGESIZE));
	.rodata : { *(.rodata .rodata.*) } :rodata

	. = ALIGN(CONSTANT(MAXPAGESIZE));
	.data : {
		*(.data .data.*)
		*(.data.rel.ro .data.rel.ro.*)
		*(.got .got.plt)
	} :data

	.bss : {
		*(.bss .bss.*)
		*(COMMON)
	} :data

	/DISCARD/ : {
		*(.eh_frame*)
		*(.note .note.*)
		*(.comment)
	}

	. = ALIGN(0x1000);
	kernel_end = .;

	. = ALIGN(0x1000);
	heap_start = .;
	. += 0x2000000;
	heap_end = .;
}
