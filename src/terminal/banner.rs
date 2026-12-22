
use anyhow::{Context, Result};
use console::style;
use std::fs;

use crate::config::BANNER_PATH;

pub fn display() -> Result<()> {
    let banner = fs::read_to_string(BANNER_PATH)
        .with_context(|| format!("Failed to read banner: {BANNER_PATH}"))?;

    println!();

    for line in banner.lines() {
        for character in line.chars() {
            let colored = match character {
                '@' | '%' | '#' | '&' => {
                    style(character).true_color(140, 169, 201)
                }
                '*' | '+' | '=' | '-' | ':' | ';' => {
                    style(character).true_color(183, 201, 221)
                }
                '.' | ',' | '\'' | '`' => {
                    style(character).true_color(226, 232, 240)
                }
                _ => style(character).true_color(213, 220, 230),
            };

            print!("{colored}");
        }

        println!();
    }

    println!();

    Ok(())
}
