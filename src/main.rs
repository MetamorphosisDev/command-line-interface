
use colored::Colorize;
use std::fs;

fn main() {
    let banner = fs::read_to_string("assets/banner.txt")
        .unwrap_or_else(|_| String::from("ASCII ART NOT FOUND"));

    println!();

    for line in banner.lines() {
        for character in line.chars() {
            let colored_char = match character {
                '@' | '%' | '#' | '&' => {
                    character.to_string().truecolor(140, 169, 201)
                }

                '*' | '+' | '=' | '-' | ':' | ';' => {
                    character.to_string().truecolor(183, 201, 221)
                }

                '.' | ',' | '\'' | '`' => {
                    character.to_string().truecolor(226, 232, 240)
                }

                _ => character.to_string().normal(),
            };

            print!("{}", colored_char);
        }

        println!();
    }

    println!();

    println!(
        "{}",
        "  Command Line Interface".truecolor(213, 220, 230)
    );

    println!(
        "{}",
        "  Version 0.1.0".truecolor(132, 144, 159)
    );

    println!();
}
