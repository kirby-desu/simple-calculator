#[path = "core/modules/math.rs"] 
mod math;

use std::{io::Write, io, env};

use owo_colors::OwoColorize;


fn main()
{
    program_start();
    let arguments: Vec<String> = env::args().collect();

    enum Actions
    {
        Addition = 0,
        Substract = 1,
        Divide = 2,
        Multiply = 3,
        Power = 4
    }
    // End //

    // Arguments check //
    if arguments.len() <= 1 || arguments.len() > 3 
    {
        println!("{0}: \n- {1}\n- {2}\n- {3}\n", 
            "Usage".white().bold(),
            "cargo run -- -flag <number>".yellow(), 
            "cargo run -- <number> <number>".yellow(),
            "cargo run -- -flag".yellow());
        return;
    }
    if arguments[1].parse::<f32>().is_err()
    {
        match arguments[1].as_str()
        {
            "-help" | "-h" => 
            {   println!("{0}: \n {1}\n {2}\n {3}\n {4}\n {5}\n",
                    "Actions",
                    "Add - Addition of two numbers",
                    "Sub - Substraction of two numbers",
                    "Div - Divide first number by second",
                    "Mul - Multiplying first number on second",
                    "Pow - Exponentiation"); 
                return; 
            },
            "-version" | "-v" => { println!("{0}", env!("CARGO_PKG_VERSION").bright_white().bold()); return; },
            "-fac" => 
            {
                let number = match arguments[2].parse()
                {
                    Ok(value) => value,
                    Err(_) => {
                        println!("{0}!! {1}",
                            "ERROR!!".red().bold(), 
                            "Second number is a something different, but not a number, isn't it?\n".white().bold());
                        return;
                    }
                };
                let result: u128 = match math::math_factorial(number)
                {
                    Some(value) => value,
                    None => {
                        println!("{}", "ERROR: Factorial overflow!".red().bold());
                    return;
                    }
                };
                println!("{0}{1}",
                    "Result is: ".white().bold(),
                    result.green().bold());
                return;
            },
            "-sqrt" =>
            {
                let number: f32 = match arguments[2].parse()
                {
                    Ok(value) => value,
                    Err(_) => {
                        println!("{0}!! {1}",
                            "ERROR!!".red().bold(), 
                            "Second number is a something different, but not a number, isn't it?\n".white().bold());
                        return;
                    }
                };
                let result: f32 = math::math_sqrt(number);
                println!("{0}{1}", "Result is: ".white().bold(), result.green().bold());

                return;
            },
            _ => { println!("{0}", "Unknown Flag!\n".red().bold()); return; }
        }
    }
    // End //
    let first_number: f32 = match arguments[1].parse()
    {
        Ok(value) => value,
        Err(_) => {
            println!("{0}!! {1}",
                "ERROR!!".red().bold(), 
                "First number is a something different, but not a number, isn't it?\n".white().bold());
            return;
        }
    };
    let second_number: f32 = match arguments[2].parse()
    {
        Ok(value) => value,
        Err(_) => {
            println!("{0}!! {1}",
                "ERROR!!".red().bold(), 
                "Second number is a something different, but not a number, isn't it?\n".white().bold());
            return;
        }
    };

    // Main Block //
    /* Input */
    let mut buff = String::new();

    print!("{0}", ">> ".white());
    io::stdout().flush().expect("Couldn't flush!");
    io::stdin().read_line(&mut buff).expect("Couldn't read a line!");

    /* END */


    let action_trimmed = buff.trim().to_lowercase();
    let action_choice = match action_trimmed.as_str()
    {
        "add" => Actions::Addition,
        "sub" => Actions::Substract,
        "div" => Actions::Divide,
        "mul" => Actions::Multiply,
        "pow" => Actions::Power,
        "fac" | "-fac" => { println!("{0}: \n- {1}\n- {2}\n- {3}\n", 
            "Usage".white().bold(),
            "cargo run -- -flag <number>".yellow(), 
            "cargo run -- <number> <number>".yellow(),
            "cargo run -- -flag".yellow()); return; },
        "sqrt" | "-sqrt" => { println!("{0}: \n- {1}\n- {2}\n- {3}\n", 
            "Usage".white().bold(),
            "cargo run -- -flag <number>".yellow(), 
            "cargo run -- <number> <number>".yellow(),
            "cargo run -- -flag".yellow()); return; },
        _ => { println!("{0}", "Unknown Action!\n".red().bold()); return; }
    };

    let result: f32 = match action_choice
    {
        Actions::Addition => math::math_addition(first_number, second_number),
        Actions::Substract => math::math_substract(first_number, second_number),
        Actions::Divide => math::math_divide(first_number, second_number),
        Actions::Multiply => math::math_multiply(first_number, second_number),
        Actions::Power => math::math_power(first_number, second_number)
    };

    println!("{0}{1}",
        "Result is: ".white().bold(),
        result.green().bold());
}

fn program_start()
{
    println!("\n\u{00A9} {0}\n","Copyright 2026 AFLX. All rights reserved.".white().bold());
    println!("Choose an action(Add, Sub, Div, Mul, Pow)\n");
}