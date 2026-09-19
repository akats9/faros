//! Exception handlers

use core::arch::asm;

#[unsafe(no_mangle)]
pub extern "C" fn current_el_sp0_handler() {
    panic!("CURRENT EL WITH SP0 EXCEPTION")
}

#[unsafe(no_mangle)]
pub extern "C" fn lower_el_aarch32_handler() {
    panic!("LOWER EL AARCH32 EXCEPTION")
}

#[derive(Debug, Copy, Clone, Default)]
#[repr(C)]
struct InterruptFrame {
    x0: u64, 
    x1: u64,
    x2: u64,
    x3: u64,
    x4: u64,
    x5: u64,
    x6: u64,
    x7: u64,
    x8: u64,
    x9: u64,
    x10: u64,
    x11: u64,
    x12: u64,
    x13: u64,
    x14: u64, 
    x15: u64,
    x16: u64,
    x17: u64,
    x18: u64,
    x19: u64,
    x20: u64,
    x21: u64,
    x22: u64,
    x23: u64,
    x24: u64,
    x25: u64,
    x26: u64,
    x27: u64,
    x28: u64,
    x29: u64, 
    x30: u64,
    elr: u64,
    esr: u64,
    far: u64,
}

#[derive(Debug, Copy, Clone)]
enum ExceptionClass {
    Unknown = 0x00,
    WfiWfe = 0x01,
    SimdFp = 0x07,
    IllegalExecution = 0x0e,
    SvcAarch32 = 0x11,
    SvcAarch64 = 0x15,
    MsrMrsTrap = 0x18,
    InstructionAbortLowerEL = 0x20,
    InstructionAbortSameEL = 0x21,
    PcAlignment = 0x22,
    DataAbortLowerEL = 0x24,
    DataAbortSameEL = 0x25,
    SpAlignment = 0x26,
    FpAarch32 = 0x28, 
    FpAarch64 = 0x2c,
    Serror = 0x2f,
    BreakpointLowerEL = 0x30,
    BreakpointSameEL = 0x31,
    SoftwareStepLowerEL = 0x32,
    SoftwareStepSameEL = 0x33,
    WatchpointLowerEL = 0x34,
    WatchpointSameEL = 0x35,
    BkptAarch32 = 0x38,
    BrkAarch64 = 0x3c,
}

impl From<u8> for ExceptionClass {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Unknown,
            0x01 => Self::WfiWfe,
            0x07 => Self::SimdFp,
            0x0E => Self::IllegalExecution,
            0x11 => Self::SvcAarch32,
            0x15 => Self::SvcAarch64,
            0x18 => Self::MsrMrsTrap,
            0x20 => Self::InstructionAbortLowerEL,
            0x21 => Self::InstructionAbortSameEL,
            0x22 => Self::PcAlignment,
            0x24 => Self::DataAbortLowerEL,
            0x25 => Self::DataAbortSameEL,
            0x26 => Self::SpAlignment,
            0x28 => Self::FpAarch32,
            0x2C => Self::FpAarch64,
            0x2F => Self::Serror,
            0x30 => Self::BreakpointLowerEL,
            0x31 => Self::BreakpointSameEL,
            0x32 => Self::SoftwareStepLowerEL,
            0x33 => Self::SoftwareStepSameEL,
            0x34 => Self::WatchpointLowerEL,
            0x35 => Self::WatchpointSameEL,
            0x38 => Self::BkptAarch32,
            0x3C => Self::BrkAarch64,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug)]
struct EsrInfo {
    exception_class: ExceptionClass,
    instruction_length: bool, // 0 = 16bit, 1 = 32bit
    instruction_specific_syndrome: u32,
}

impl EsrInfo {
    fn parse(esr: u64) -> Self {
        let exception_class = ExceptionClass::from(((esr >> 26) & 0x3f) as u8);
        let instruction_length = (esr & (1 << 25)) != 0;
        let instruction_specific_syndrome = (esr & 0x1ffffff) as u32;

        Self {
            exception_class,
            instruction_length,
            instruction_specific_syndrome,
        }
    }
}

#[derive(Debug)]
struct DataAbortInfo {
    valid: bool,
    write_not_read: bool,
    s1ptw: bool, 
    cache_maintenance: bool, 
    external_abort_type: u8,
    fault_status_code: u8,
    access_size: u8,
}

impl DataAbortInfo {
    fn parse_data_abort_iss(iss: u32) -> Self {
        Self {
            valid: (iss & (1 << 24)) != 0,
            write_not_read: (iss & (1 << 6)) != 0,
            s1ptw: (iss & (1 << 7)) != 0,
            cache_maintenance: (iss & (1 << 8)) != 0,
            external_abort_type: ((iss >> 9) & 0x3) as u8,
            fault_status_code: (iss & 0x3F) as u8,
            access_size: ((iss >> 22) & 0x3) as u8,
        }
    }

    fn get_fault_type(&self) -> &'static str {
        let fsc = self.fault_status_code;
        match fsc & 0x3C {
            0x00 => match fsc & 0x03 {
                0 => "Address size fault, level 0",
                1 => "Address size fault, level 1", 
                2 => "Address size fault, level 2",
                3 => "Address size fault, level 3",
                _ => unreachable!(),
            },
            0x04 => match fsc & 0x03 {
                0 => "Translation fault, level 0",
                1 => "Translation fault, level 1",
                2 => "Translation fault, level 2", 
                3 => "Translation fault, level 3",
                _ => unreachable!(),
            },
            0x08 => match fsc & 0x03 {
                0 => "Access flag fault, level 0",
                1 => "Access flag fault, level 1",
                2 => "Access flag fault, level 2",
                3 => "Access flag fault, level 3", 
                _ => unreachable!(),
            },
            0x0C => match fsc & 0x03 {
                0 => "Permission fault, level 0",
                1 => "Permission fault, level 1",
                2 => "Permission fault, level 2",
                3 => "Permission fault, level 3",
                _ => unreachable!(),
            },
            0x10 => "Synchronous external abort",
            0x18 => "Synchronous parity or ECC error",
            0x1C => "Synchronous parity or ECC error on translation table walk",
            0x20 => "Alignment fault",
            0x30 => "TLB conflict abort",
            0x34 => "Implementation defined fault",
            _ => "Unknown fault",
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn kernel_sync_handler(frame: *mut InterruptFrame) {
    let mut frame = *frame;

    unsafe {
        asm!(
            "mrs x0, elr_el1",
            "mov {elr}, x0",
            "mrs x0, esr_el1",
            "mov {esr}, x0",
            "mrs x0, far_el1",
            "mov {far}, x0",
            elr = out(reg) frame.elr,
            esr = out(reg) frame.esr,
            far = out(reg) frame.far,
            );
    }

    let esr_info = EsrInfo::parse(frame.esr);
    match esr_info.exception_class {
        ExceptionClass::DataAbortLowerEL | ExceptionClass::DataAbortSameEL => {
            let abort_info = DataAbortInfo::parse_data_abort_iss(esr_info.instruction_specific_syndrome);
            let fault_addr = frame.far;
            let fault_pc = frame.elr;

            // TODO: serial output + page fault handler
        },

        ExceptionClass::InstructionAbortLowerEL | ExceptionClass::InstructionAbortSameEL => {
            let fault_addr = frame.elr;

            // TODO serial output + instruction abort handler
        
        },

        ExceptionClass::PcAlignment => {
            // TODO serial output
            panic!("UNALIGNED PC");
        },

        ExceptionClass::SpAlignment => {
            // TODO serial output
            panic!("UNALIGNED SP");
        },

        _ => {
            // TODO serial output
            crate::halt();
        }
    }


    restore_regs_eret(frame);
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_irq_handler() {
    unimplemented!()
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_serror_handler() {
    panic!("KERNEL SERROR")
}

#[unsafe(no_mangle)]
pub extern "C" fn user_sync_handler() {
    unimplemented!()
}

#[unsafe(no_mangle)]
pub extern "C" fn user_irq_handler() {
    unimplemented!()
}

#[unsafe(no_mangle)]
pub extern "C" fn user_serror_handler() {
    panic!("USER SERROR")
}

#[inline(always)]
extern "C" fn save_regs() -> InterruptFrame {
    let mut frame = InterruptFrame::default();
    unsafe {
        asm!(
            "mov {x0}, x0",
            "mov {x1}, x1",
            "mov {x2}, x2",
            "mov {x3}, x3",
            "mov {x4}, x4",
            "mov {x5}, x5",
            "mov {x6}, x6",
            "mov {x7}, x7",
            "mov {x8}, x8",
            "mov {x9}, x9",
            "mov {x10}, x10",
            "mov {x11}, x11",
            "mov {x12}, x12",
            "mov {x13}, x13",
            "mov {x14}, x14",
            "mov {x15}, x15",
            "mov {x16}, x16",
            "mov {x17}, x17",
            "mov {x18}, x18",
            "mov {x19}, x19",
            "mov {x20}, x20",
            "mov {x21}, x21",
            "mov {x22}, x22",
            "mov {x23}, x23",
            "mov {x24}, x24",
            "mov {x25}, x25",
            "mov {x26}, x26",
            "mov {x27}, x27",
            "mov {x28}, x28",
            "mov {x29}, x29",
            "mov {x30}, x30",
            "mrs x0, elr_el1",
            "mov {elr}, x0",
            "mrs x0, esr_el1",
            "mov {esr}, x0",
            "mrs x0, far_el1",
            "mov {far}, x0",
            x0 = out(reg) frame.x0,
            x1 = out(reg) frame.x1,
            x2 = out(reg) frame.x2,
            x3 = out(reg) frame.x3,
            x4 = out(reg) frame.x4,
            x5 = out(reg) frame.x5,
            x6 = out(reg) frame.x6,
            x7 = out(reg) frame.x7,
            x8 = out(reg) frame.x8,
            x9 = out(reg) frame.x9,
            x10 = out(reg) frame.x10,
            x11 = out(reg) frame.x11,
            x12 = out(reg) frame.x12,
            x13 = out(reg) frame.x13,
            x14 = out(reg) frame.x14, 
            x15 = out(reg) frame.x15,
            x16 = out(reg) frame.x16,
            x17 = out(reg) frame.x17,
            x18 = out(reg) frame.x18,
            x19 = out(reg) frame.x19,
            x20 = out(reg) frame.x20,
            x21 = out(reg) frame.x21,
            x22 = out(reg) frame.x22,
            x23 = out(reg) frame.x23,
            x24 = out(reg) frame.x24,
            x25 = out(reg) frame.x25, 
            x26 = out(reg) frame.x26,
            x27 = out(reg) frame.x27,
            x28 = out(reg) frame.x28,
            x29 = out(reg) frame.x29,
            x30 = out(reg) frame.x30,
            elr = out(reg) frame.elr,
            esr = out(reg) frame.esr,
            far = out(reg) frame.far,
            );
    }
    frame
}

#[inline(always)]
extern "C" fn restore_regs_eret(frame: InterruptFrame) {
    unsafe {
        asm!(
            "mov x0, {x0}",
            "mov x1, {x1}",
            "mov x2, {x2}",
            "mov x3, {x3}",
            "mov x4, {x4}",
            "mov x5, {x5}",
            "mov x6, {x6}",
            "mov x7, {x7}",
            "mov x8, {x8}",
            "mov x9, {x9}",
            "mov x10, {x10}",
            "mov x11, {x11}",
            "mov x12, {x12}",
            "mov x13, {x13}",
            "mov x14, {x14}",
            "mov x15, {x15}",
            "mov x16, {x16}",
            "mov x17, {x17}",
            "mov x18, {x18}",
            "mov x19, {x19}",
            "mov x20, {x20}",
            "mov x21, {x21}",
            "mov x22, {x22}",
            "mov x23, {x23}",
            "mov x24, {x24}",
            "mov x25, {x25}",
            "mov x26, {x26}",
            "mov x27, {x27}",
            "mov x28, {x28}",
            "mov x29, {x29}",
            "mov x30, {x30}",
            x0 = in(reg) frame.x0,
            x1 = in(reg) frame.x1,
            x2 = in(reg) frame.x2,
            x3 = in(reg) frame.x3,
            x4 = in(reg) frame.x4,
            x5 = in(reg) frame.x5,
            x6 = in(reg) frame.x6,
            x7 = in(reg) frame.x7,
            x8 = in(reg) frame.x8,
            x9 = in(reg) frame.x9,
            x10 = in(reg) frame.x10,
            x11 = in(reg) frame.x11,
            x12 = in(reg) frame.x12,
            x13 = in(reg) frame.x13,
            x14 = in(reg) frame.x14, 
            x15 = in(reg) frame.x15,
            x16 = in(reg) frame.x16, 
            x17 = in(reg) frame.x17,
            x18 = in(reg) frame.x18,
            x19 = in(reg) frame.x19,
            x20 = in(reg) frame.x20,
            x21 = in(reg) frame.x21,
            x22 = in(reg) frame.x22, 
            x23 = in(reg) frame.x23,
            x24 = in(reg) frame.x24, 
            x25 = in(reg) frame.x25,
            x26 = in(reg) frame.x26,
            x27 = in(reg) frame.x27,
            x28 = in(reg) frame.x28,
            x29 = in(reg) frame.x29,
            x30 = in(reg) frame.x30,
            );

        asm!("eret", options(noreturn));
    }
}
