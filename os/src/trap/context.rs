use core::arch::asm;

const SSTATUS_SPP: usize = 1 << 8;

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: usize,
    pub sepc: usize,
}

impl TrapContext {
    pub fn set_sp(&mut self, sp: usize) {
        self.x[2] = sp;
    }

    pub fn app_init_context(entry: usize, sp: usize) -> Self {
        let mut sstatus: usize;
        unsafe {
            asm!("csrr {}, sstatus", out(reg) sstatus);
        }
        sstatus &= !SSTATUS_SPP;

        let mut context = Self {
            x: [0; 32],
            sstatus,
            sepc: entry,
        };
        context.set_sp(sp);
        context
    }
}
