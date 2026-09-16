.section .text
.global exception_vectors
.align 11

exception_vectors:
    // Current EL with SP0
    .align 7
    b current_el_sp0_handler
    .align 7
    b current_el_sp0_handler
    .align 7
    b current_el_sp0_handler
    .align 7
    b current_el_sp0_handler

    // Current EL with SPx (Kernel exceptions)
    .align 7
    b kernel_sync_handler
    .align 7
    b kernel_irq_handler
    .align 7
    b kernel_irq_handler
    .align 7
    b kernel_serror_handler

    // Lower EL aarch64 (Userspace exceptions)
    .align 7
    b user_sync_handler
    .align 7
    b user_irq_handler
    .align 7
    b user_irq_handler
    .align 7
    b user_serror_handler

    // Lower EL aarch32 
    .align 7
    b lower_el_aarch32_handler
    .align 7
    b lower_el_aarch32_handler
    .align 7
    b lower_el_aarch32_handler
    .align 7
    b lower_el_aarch32_handler