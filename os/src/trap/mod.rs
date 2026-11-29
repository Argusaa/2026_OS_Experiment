mod context;

use core::arch::{asm, global_asm};

use crate::batch::run_next_app;
use crate::syscall::syscall;

pub use context::TrapContext;

global_asm!(include_str!("trap.S"));

const USER_ENV_CALL: usize = 8;
const STORE_ACCESS_FAULT: usize = 7;
const STORE_PAGE_FAULT: usize = 15;
const ILLEGAL_INSTRUCTION: usize = 2;

pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }
    unsafe {
        asm!("csrw stvec, {}", in(reg) __alltraps as *const () as usize);
    }
}

fn read_scause() -> usize {
    let value: usize;
    unsafe {
        asm!("csrr {}, scause", out(reg) value);
    }
    value
}

fn read_stval() -> usize {
    let value: usize;
    unsafe {
        asm!("csrr {}, stval", out(reg) value);
    }
    value
}

#[unsafe(no_mangle)]
pub fn trap_handler(context: &mut TrapContext) -> &mut TrapContext {
    let scause = read_scause();
    let stval = read_stval();

    if scause >> 63 != 0 {
        panic!("Unsupported interrupt, scause = {:#x}!", scause);
    }

    match scause {
        USER_ENV_CALL => {
            context.sepc += 4;
            context.x[10] = syscall(
                context.x[17],
                [context.x[10], context.x[11], context.x[12]],
            ) as usize;
        }
        STORE_ACCESS_FAULT | STORE_PAGE_FAULT => {
            println!("[kernel] PageFault in application, core dumped.");
            run_next_app();
        }
        ILLEGAL_INSTRUCTION => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            run_next_app();
        }
        _ => {
            panic!(
                "Unsupported trap {:#x}, stval = {:#x}!",
                scause, stval
            );
        }
    }
    context
}
