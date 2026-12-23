use console::style;
use ratatui::{
    style::Color,
    text::{Line, Span},
};

const BANNER: &str = include_str!("../../assets/banner.txt");

fn rgb_for(character: char) -> (u8, u8, u8) {
    match character {
        '@' | '%' | '#' | '&' => (140, 169, 201),
        '*' | '+' | '=' | '-' | ':' | ';' => (183, 201, 221),
        '.' | ',' | '\'' | '`' => (226, 232, 240),
        _ => (213, 220, 230),
    }
}

/// Returns colored banner lines for the Ratatui dashboard.
pub fn lines() -> Vec<Line<'static>> {
    BANNER
        .lines()
        .map(|line| {
            let spans = line
                .chars()
                .map(|character| {
                    let (r, g, b) = rgb_for(character);

                    Span::styled(character.to_string(), Color::Rgb(r, g, b))
                })
                .collect::<Vec<_>>();

            Line::from(spans)
        })
        .collect()
}

/// Displays the banner in a regular terminal.
pub fn display() -> anyhow::Result<()> {
    println!();

    for line in BANNER.lines() {
        for character in line.chars() {
            let (r, g, b) = rgb_for(character);

            print!("{}", style(character).true_color(r, g, b));
        }

        println!();
    }

    println!();

    Ok(())
}
