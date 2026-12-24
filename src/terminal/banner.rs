use console::style;
use ratatui::{
    style::Color,
    text::{Line, Span},
};

const BANNER: &str = include_str!("../../assets/banner.txt");

const SCALE: f32 = 1.7;

fn rgb_for(character: char) -> (u8, u8, u8) {
    match character {
        '@' | '%' | '#' | '&' => (140, 169, 201),
        '*' | '+' | '=' | '-' | ':' | ';' => (183, 201, 221),
        '.' | ',' | '\'' | '`' => (226, 232, 240),
        _ => (213, 220, 230),
    }
}

/// Reduces the banner dimensions while preserving its colors.
fn scaled_lines() -> Vec<Vec<char>> {
    let source: Vec<Vec<char>> = BANNER.lines().map(|line| line.chars().collect()).collect();

    if source.is_empty() {
        return Vec::new();
    }

    let original_height = source.len();
    let original_width = source.iter().map(Vec::len).max().unwrap_or(0);

    let target_height = (original_height as f32 / SCALE).ceil() as usize;
    let target_width = (original_width as f32 / SCALE).ceil() as usize;

    (0..target_height)
        .map(|y| {
            (0..target_width)
                .map(|x| {
                    let source_y = (y as f32 * SCALE) as usize;
                    let source_x = (x as f32 * SCALE) as usize;

                    source
                        .get(source_y)
                        .and_then(|line| line.get(source_x))
                        .copied()
                        .unwrap_or(' ')
                })
                .collect()
        })
        .collect()
}

/// Returns colored and scaled banner lines for Ratatui.
pub fn lines() -> Vec<Line<'static>> {
    scaled_lines()
        .into_iter()
        .map(|line| {
            let spans = line
                .into_iter()
                .map(|character| {
                    let (r, g, b) = rgb_for(character);

                    Span::styled(character.to_string(), Color::Rgb(r, g, b))
                })
                .collect::<Vec<_>>();

            Line::from(spans)
        })
        .collect()
}

/// Displays the scaled banner in a regular terminal.
pub fn display() -> anyhow::Result<()> {
    println!();

    for line in scaled_lines() {
        for character in line {
            let (r, g, b) = rgb_for(character);

            print!("{}", style(character).true_color(r, g, b));
        }

        println!();
    }

    println!();

    Ok(())
}
