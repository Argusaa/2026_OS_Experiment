mod context;
mod manager;
mod pid;
mod processor;
mod switch;
mod task;

use switch::__switch;

use crate::loader::get_app_data_by_name;
use alloc::sync::Arc;
use lazy_static::*;

pub use context::TaskContext;
pub use manager::{add_task, fetch_task};
pub use pid::{KernelStack, PidHandle, pid_alloc};
pub use processor::{
    current_task, current_trap_cx, current_user_token, run_tasks, schedule, take_current_task,
};
pub use task::{TaskControlBlock, TaskStatus};

lazy_static! {
    pub static ref INITPROC: Arc<TaskControlBlock> = Arc::new(
        TaskControlBlock::new(get_app_data_by_name("initproc").unwrap())
    );
}

pub fn add_initproc() {
    add_task(INITPROC.clone());
}
