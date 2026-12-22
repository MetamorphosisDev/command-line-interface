use std::io::{self, stdout};

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use super::{colors, theme};

const MENU_ITEMS: [&str; 4] = ["Dashboard", "Commands", "About", "Exit"];

pub fn run() -> Result<()> {
    enable_raw_mode()?;

    let mut output = stdout();
    execute!(output, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(output);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let mut selected = 0usize;
    let mut list_state = ListState::default();

    loop {
        list_state.select(Some(selected));

        terminal.draw(|frame| {
            render(frame, &mut list_state);
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                // Navigate upward
                KeyCode::Up | KeyCode::Char('k') => {
                    selected = if selected == 0 {
                        MENU_ITEMS.len() - 1
                    } else {
                        selected - 1
                    };
                }

                // Navigate downward
                KeyCode::Down | KeyCode::Char('j') => {
                    selected = (selected + 1) % MENU_ITEMS.len();
                }

                // Select menu
                KeyCode::Enter => {
                    if MENU_ITEMS[selected] == "Exit" {
                        break;
                    }
                }

                // Quit application
                KeyCode::Esc | KeyCode::Char('q') => {
                    break;
                }

                _ => {}
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame, list_state: &mut ListState) {
    let area = frame.area();

    frame.render_widget(Block::default().style(theme::background()), area);

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .split(area);

    render_header(frame, main_layout[0]);
    render_body(frame, main_layout[1], list_state);
    render_footer(frame, main_layout[2]);
}

fn render_header(frame: &mut Frame, area: Rect) {
    let header = Paragraph::new("COMMAND LINE INTERFACE")
        .style(theme::title())
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(theme::border())
                .padding(ratatui::widgets::Padding::horizontal(1)),
        );

    frame.render_widget(header, area);
}

fn render_body(frame: &mut Frame, area: Rect, list_state: &mut ListState) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(0)])
        .split(area);

    render_sidebar(frame, layout[0], list_state);
    render_content(frame, layout[1]);
}

fn render_sidebar(frame: &mut Frame, area: Rect, list_state: &mut ListState) {
    let items: Vec<ListItem> = MENU_ITEMS
        .iter()
        .map(|item| ListItem::new(format!("  {item}")))
        .collect();

    let menu = List::new(items)
        .block(
            Block::default()
                .title(" MENU ")
                .borders(Borders::RIGHT)
                .border_style(theme::border())
                .style(theme::surface()),
        )
        .highlight_style(theme::selected())
        .highlight_symbol("› ");

    frame.render_stateful_widget(menu, area, list_state);
}

fn render_content(frame: &mut Frame, area: Rect) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Length(5),
            Constraint::Min(0),
        ])
        .margin(1)
        .split(area);

    let welcome = Paragraph::new("Welcome back!\n\nYour command-line workspace is ready.")
        .style(theme::background())
        .block(
            Block::default()
                .title(" OVERVIEW ")
                .borders(Borders::ALL)
                .border_style(theme::border())
                .style(theme::surface())
                .padding(ratatui::widgets::Padding::uniform(1)),
        );

    frame.render_widget(welcome, layout[0]);

    let stats = Paragraph::new("  STATUS     ● Ready       VERSION     0.1.0")
        .style(Style::default().fg(colors::SUCCESS))
        .block(
            Block::default()
                .title(" SYSTEM ")
                .borders(Borders::ALL)
                .border_style(theme::border())
                .style(theme::surface()),
        );

    frame.render_widget(stats, layout[1]);

    let info = Paragraph::new(
        "Use the sidebar to navigate through your workspace.\n\
         More tools and commands will be available here soon.",
    )
    .style(theme::subtitle())
    .block(
        Block::default()
            .title(" QUICK INFO ")
            .borders(Borders::ALL)
            .border_style(theme::border())
            .style(theme::surface())
            .padding(ratatui::widgets::Padding::uniform(1)),
    );

    frame.render_widget(info, layout[2]);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let footer = Paragraph::new(" ↑ ↓ / J K Navigate     Enter Select     Q / Esc Quit ")
        .style(theme::subtitle())
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(theme::border()),
        );

    frame.render_widget(footer, area);
}
