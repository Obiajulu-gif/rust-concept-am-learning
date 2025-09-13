use std::fs;
use std::io;
use std::process;
fn main() {
    let write_file = write_to_file();
    match write_file {
        Ok(file) => println!(
            "Successfully wrote to file {file:?}"
        ),
        Err(error) => {
            eprintln!("there was an error {error:?}");
            process::exit(1)
        }
    }
}

fn write_to_file() -> io::Result<String> {
    // collecting first input
    println!("What file would you like to write to?");
    let mut file_to = String::new();
    io::stdin().read_line(&mut file_to)?;

    // collecting second input
    println!("What would you like to write to the file?");
    let mut content = String::new();
    io::stdin().read_line(&mut content)?;

    fs::write(file_to.trim(), content)?;
    Ok(file_to.trim().to_string())
}
