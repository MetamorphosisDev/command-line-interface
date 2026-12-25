//! Diagnostics center page.
//!
//! Displays evaluated system findings: CPU, memory, storage, GPU, battery,
//! and network alerts. Each finding includes a severity, explanation, and
//! safe recommendation.

use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    system::{SystemData, diagnostics::Severity},
    ui::theme,
};

/// Renders the diagnostics center page.
pub fn render_diagnostics_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" DIAGNOSTICS CENTER ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let findings = crate::system::diagnostics::evaluate(data);

    if findings.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No active issues detected. All systems nominal.",
                theme::subtitle(),
            ))),
            inner,
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    for finding in &findings {
        let (severity_style, icon) = match finding.severity {
            Severity::Critical => (theme::accent(), "!! "),
            Severity::Warning => (theme::subtitle(), "! "),
            Severity::Info => (theme::title(), "i "),
        };

        lines.push(Line::from(vec![
            Span::styled(icon, severity_style),
            Span::styled(finding.severity.label(), severity_style),
            Span::styled(format!(" — {}", finding.title), theme::title()),
        ]));

        lines.push(Line::from(vec![
            Span::styled("      ", theme::subtitle()),
            Span::styled(&finding.description, theme::subtitle()),
        ]));

        lines.push(Line::from(vec![
            Span::styled("      ", theme::subtitle()),
            Span::styled("Recommendation: ", theme::subtitle()),
            Span::styled(&finding.recommendation, theme::title()),
        ]));

        lines.push(Line::from(""));
    }

    let visible: Vec<Line> = lines.into_iter().take(inner.height as usize).collect();

    frame.render_widget(Paragraph::new(visible), inner);
}
