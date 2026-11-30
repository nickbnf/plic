extern crate clap;
extern crate rustyline;

use clap::Parser;

mod eval;
mod lexer;

#[derive(Parser, Debug)]
#[command(version, about = "A tiny LISP interpreter.", long_about = None)]
struct Args {
    /// Filename of the program to evaluate
    filename: Option<String>,

    /// Evaluate this expression
    #[arg(short, long)]
    eval: Option<String>,

    /// Verbosity level
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
}

fn main() {
    let args = Args::parse();

    match args.verbose {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is kind of on"),
        2 => println!("Debug mode is on"),
        _ => println!("Don't be crazy"),
    }

    if let Some(eval) = args.eval.as_deref() {
        println!("Using expression: {eval}");
        match eval::evaluate_line(eval.to_string()) {
            Ok(n) => println!("{}", n),
            Err(e) => println!("Error: {}", e),
        }
    } else if let Some(filename) = args.filename.as_deref() {
        println!("Value for name: {filename}");
    } else {
        if let Err(err) = repl() {
            eprintln!("REPL error: {err}");
            std::process::exit(1);
        }
    }
}

fn repl() -> rustyline::Result<()> {
    let mut rl = rustyline::DefaultEditor::new()?;
    loop {
        let readline = rl.readline(">> ")?;
        let result = eval::evaluate_line(readline);
        match result {
            Ok(n) => println!("Result: {}", n),
            Err(e) => println!("Error: {}", e),
        };
    }
}
