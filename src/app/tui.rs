use std::{
    io::{self, stdout},
    time::Duration,
};

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    widgets::Block,
};

use crate::{
    features::{about, dashboard, system},
    system::collector,
    ui::{layout, navigation, navigation::Page, theme},
};

/// Runs the TUI starting on the given page.
pub fn run_with_page(initial_page: Page) -> Result<()> {
    enable_raw_mode()?;

    let mut output = stdout();

    if let Err(error) = execute!(output, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(error.into());
    }

    let backend = CrosstermBackend::new(output);

    let mut terminal = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(error) => {
            let _ = disable_raw_mode();
            let _ = execute!(stdout(), LeaveAlternateScreen);
            return Err(error.into());
        }
    };

    let result = run_app(&mut terminal, initial_page);

    let cleanup_result = (|| -> Result<()> {
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        Ok(())
    })();

    match (result, cleanup_result) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    initial_page: Page,
) -> Result<()> {
    let mut selected = if initial_page == Page::System { 1 } else { 0 };
    let mut page = initial_page;

    let mut data = collector::new()?;

    loop {
        terminal.draw(|frame| {
            render(frame, selected, page, &data);
        })?;

        // Wait for input, then refresh resource information.
        if event::poll(Duration::from_secs(1))?
            && let Event::Key(key) = event::read()?
        {
            if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                continue;
            }

            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    selected = if selected == 0 {
                        navigation::MENU_ITEMS.len() - 1
                    } else {
                        selected - 1
                    };
                }

                KeyCode::Down | KeyCode::Char('j') => {
                    selected = (selected + 1) % navigation::MENU_ITEMS.len();
                }

                KeyCode::Home => selected = 0,
                KeyCode::End => selected = navigation::MENU_ITEMS.len() - 1,

                KeyCode::Enter => {
                    page = match selected {
                        0 => Page::Dashboard,
                        1 => Page::System,
                        2 => Page::Commands,
                        3 => Page::About,
                        4 => break,
                        _ => page,
                    };
                }

                KeyCode::Esc => {
                    if page == Page::Welcome {
                        break;
                    }

                    page = Page::Welcome;
                    selected = 0;
                }

                KeyCode::Char('q') => break,

                _ => {}
            }
        }

        data.refresh();
    }

    Ok(())
}

// --------------------------------------------------
// Root layout
// --------------------------------------------------

fn render(frame: &mut Frame, selected: usize, page: Page, data: &collector::SystemData) {
    let area = frame.area();

    if area.width == 0 || area.height == 0 {
        return;
    }

    frame.render_widget(Block::default().style(theme::background()), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let (Some(header), Some(body), Some(footer)) = (
        chunks.first().copied(),
        chunks.get(1).copied(),
        chunks.get(2).copied(),
    ) else {
        return;
    };

    layout::render_header(frame, header, page);

    if page == Page::Welcome {
        dashboard::view::render_welcome(frame, body, selected);
    } else if area.width < layout::MIN_TERMINAL_WIDTH || area.height < layout::MIN_TERMINAL_HEIGHT {
        render_compact(frame, body, selected, page, data);
    } else {
        render_body(frame, body, selected, page, data);
    }

    layout::render_footer(frame, footer, page);
}

// --------------------------------------------------
// Main body
// --------------------------------------------------

fn render_body(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    page: Page,
    data: &collector::SystemData,
) {
    if area.width <= 2 || area.height <= 2 {
        return;
    }

    let chunks = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(area);

    let Some(area) = chunks.first().copied() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(layout::SIDEBAR_WIDTH),
            Constraint::Min(0),
        ])
        .split(area);

    let (Some(sidebar), Some(main)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    navigation::render_sidebar(frame, sidebar, selected);
    render_page(frame, main, page, data);
}

// --------------------------------------------------
// Page rendering
// --------------------------------------------------

fn render_page(frame: &mut Frame, area: Rect, page: Page, data: &collector::SystemData) {
    match page {
        Page::Welcome => dashboard::view::render_welcome(frame, area, 0),
        Page::Dashboard => dashboard::view::render_dashboard(frame, area),
        Page::System => system::view::render_system(frame, area, data),
        Page::Commands => dashboard::view::render_commands_page(frame, area),
        Page::About => about::view::render_about_page(frame, area),
    }
}

// --------------------------------------------------
// Compact layout
// --------------------------------------------------

fn render_compact(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    page: Page,
    data: &collector::SystemData,
) {
    if area.width <= 2 || area.height <= 2 {
        return;
    }

    let chunks = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(area);

    let Some(area) = chunks.first().copied() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(0)])
        .split(area);

    let (Some(navigation_area), Some(content)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    navigation::render_navigation(frame, navigation_area, selected);
    render_page(frame, content, page, data);
}
