#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!(
        "\n==============================================\n\
         >>> NEW APP: 04hello_world <<<\n\
         Hello from user app!\n\
         ==============================================\n"
    );
    0
}
