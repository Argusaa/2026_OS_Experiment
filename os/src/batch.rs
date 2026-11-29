use core::arch::asm;
use core::cell::{RefCell, UnsafeCell};
use core::mem::MaybeUninit;

use crate::trap::TrapContext;

const MAX_APP_NUM: usize = 16;
const APP_BASE_ADDRESS: usize = 0x80400000;
const APP_SIZE_LIMIT: usize = 0x20000;
const USER_STACK_SIZE: usize = 4096 * 2;
const KERNEL_STACK_SIZE: usize = 4096 * 2;

struct AppManager {
    inner: RefCell<AppManagerInner>,
}

struct AppManagerInner {
    num_app: usize,
    current_app: usize,
    app_start: [usize; MAX_APP_NUM + 1],
}

struct SyncCell<T>(UnsafeCell<MaybeUninit<T>>);

unsafe impl<T> Sync for SyncCell<T> {}

#[repr(align(4096))]
struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

#[repr(align(4096))]
struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

static APP_MANAGER: SyncCell<AppManager> = SyncCell(UnsafeCell::new(MaybeUninit::uninit()));
static KERNEL_STACK: KernelStack = KernelStack {
    data: [0; KERNEL_STACK_SIZE],
};
static USER_STACK: UserStack = UserStack {
    data: [0; USER_STACK_SIZE],
};

impl KernelStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + KERNEL_STACK_SIZE
    }

    pub fn push_context(&self, context: TrapContext) -> &'static mut TrapContext {
        let context_ptr = (self.get_sp() - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
        unsafe {
            context_ptr.write(context);
            &mut *context_ptr
        }
    }
}

impl UserStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + USER_STACK_SIZE
    }
}

fn app_manager() -> &'static AppManager {
    unsafe { (*APP_MANAGER.0.get()).assume_init_ref() }
}

impl AppManagerInner {
    pub fn print_app_info(&self) {
        println!("[kernel] num_app = {}", self.num_app);
        for index in 0..self.num_app {
            println!(
                "[kernel] app_{} [{:#x}, {:#x})",
                index,
                self.app_start[index],
                self.app_start[index + 1]
            );
        }
    }

    unsafe fn load_app(&self, app_id: usize) {
        if app_id >= self.num_app {
            panic!("All applications completed!");
        }

        println!("[kernel] Loading app_{}", app_id);
        unsafe {
            asm!("fence.i");
        }
        (APP_BASE_ADDRESS..APP_BASE_ADDRESS + APP_SIZE_LIMIT).for_each(|address| unsafe {
            (address as *mut u8).write_volatile(0);
        });
        let app_src = unsafe {
            core::slice::from_raw_parts(
                self.app_start[app_id] as *const u8,
                self.app_start[app_id + 1] - self.app_start[app_id],
            )
        };
        let app_dst =
            unsafe { core::slice::from_raw_parts_mut(APP_BASE_ADDRESS as *mut u8, app_src.len()) };
        app_dst.copy_from_slice(app_src);
        unsafe {
            asm!("fence.i");
        }
    }

    pub fn get_current_app(&self) -> usize {
        self.current_app
    }

    pub fn move_to_next_app(&mut self) {
        self.current_app += 1;
    }
}

pub fn init() {
    unsafe extern "C" {
        fn _num_app();
    }

    let num_app_ptr = _num_app as *const () as *const usize;
    let num_app = unsafe { num_app_ptr.read_volatile() };
    if num_app > MAX_APP_NUM {
        panic!("Too many applications!");
    }

    let mut app_start = [0usize; MAX_APP_NUM + 1];
    let start_values = unsafe { core::slice::from_raw_parts(num_app_ptr.add(1), num_app + 1) };
    app_start[..=num_app].copy_from_slice(start_values);

    let manager = AppManager {
        inner: RefCell::new(AppManagerInner {
            num_app,
            current_app: 0,
            app_start,
        }),
    };
    unsafe {
        (APP_MANAGER.0.get() as *mut AppManager).write(manager);
    }
    print_app_info();
}

pub fn print_app_info() {
    app_manager().inner.borrow().print_app_info();
}

pub fn run_next_app() -> ! {
    let current_app = {
        let inner = app_manager().inner.borrow();
        let current_app = inner.get_current_app();
        unsafe {
            inner.load_app(current_app);
        }
        current_app
    };

    app_manager().inner.borrow_mut().move_to_next_app();
    let context = KERNEL_STACK.push_context(TrapContext::app_init_context(
        APP_BASE_ADDRESS,
        USER_STACK.get_sp(),
    ));

    unsafe extern "C" {
        fn __restore(context_address: usize);
    }
    unsafe {
        __restore(context as *const _ as usize);
    }

    panic!("Unreachable after starting app_{current_app}");
}
