mod cli;
mod json;

fn main() {
    match cli::run(std::env::args().skip(1).collect()) {
        Ok(output) if !output.is_empty() => println!("{}", output),
        Ok(_) => {}
        Err(error) => {
            eprintln!("Error: {}", error);
            std::process::exit(1);
        }
    }
}

