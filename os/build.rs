use std::fs::{File, read_dir};
use std::io::{Result, Write};

static TARGET_PATH: &str = "../user/target/riscv64gc-unknown-none-elf/release/";

fn main() {
    println!("cargo:rerun-if-changed=../user/src/");
    println!("cargo:rerun-if-changed={TARGET_PATH}");
    insert_app_data().unwrap();
}

fn insert_app_data() -> Result<()> {
    let mut file = File::create("src/link_app.S")?;
    let mut apps: Vec<_> = read_dir("../user/src/bin")?
        .map(|entry| {
            entry
                .unwrap()
                .file_name()
                .into_string()
                .unwrap()
                .trim_end_matches(".rs")
                .to_string()
        })
        .collect();
    apps.sort();

    writeln!(
        file,
        r#"
    .align 3
    .section .data
    .global _num_app
_num_app:
    .quad {}"#,
        apps.len()
    )?;

    for index in 0..apps.len() {
        writeln!(file, "    .quad app_{index}_start")?;
    }
    writeln!(file, "    .quad app_{}_end", apps.len() - 1)?;

    for (index, app) in apps.iter().enumerate() {
        println!("app_{index}: {app}");
        writeln!(
            file,
            r#"
    .section .data
    .global app_{index}_start
    .global app_{index}_end
app_{index}_start:
    .incbin "{TARGET_PATH}{app}.bin"
app_{index}_end:"#
        )?;
    }
    Ok(())
}
