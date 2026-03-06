// Ratatui Widgets 示例
// 展示各种 UI 组件的使用

use color_eyre::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::Alignment,
    style::{Color, Style, Stylize},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
    Terminal,
};
use std::io;

/// 展示各种 Widgets 的演示应用
pub fn run_widgets_demo() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut progress = 75u16;

    loop {
        terminal.draw(|f| {
            // 将屏幕分成上下两部分
            let chunks = ratatui::layout::Layout::default()
                .direction(ratatui::layout::Direction::Vertical)
                .constraints([
                    ratatui::layout::Constraint::Percentage(50),
                    ratatui::layout::Constraint::Percentage(50),
                ])
                .split(f.area());

            // 上半部分：Gauge 和标题
            let top_chunks = ratatui::layout::Layout::default()
                .direction(ratatui::layout::Direction::Horizontal)
                .constraints([
                    ratatui::layout::Constraint::Percentage(50),
                    ratatui::layout::Constraint::Percentage(50),
                ])
                .split(chunks[0]);

            // Gauge 示例
            let gauge = Gauge::default()
                .block(Block::default().title("进度条").borders(Borders::ALL))
                .gauge_style(Style::default().fg(Color::Cyan))
                .percent(progress);
            f.render_widget(gauge, top_chunks[0]);

            // 欢迎文本
            let welcome = Paragraph::new("Ratatui Widgets 示例\n\n按 ↑/+ 增加进度\n按 ↓/- 减少进度\n按 q 退出")
                .block(Block::default().title("欢迎").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(welcome, top_chunks[1]);

            // 下半部分：List
            let bottom_chunks = ratatui::layout::Layout::default()
                .direction(ratatui::layout::Direction::Horizontal)
                .constraints([
                    ratatui::layout::Constraint::Percentage(50),
                    ratatui::layout::Constraint::Percentage(50),
                ])
                .split(chunks[1]);

            // List 示例
            let items = [
                ListItem::new("第一项"),
                ListItem::new("第二项"),
                ListItem::new("第三项"),
                ListItem::new("第四项"),
                ListItem::new("第五项"),
            ];
            let list = List::new(items)
                .block(Block::default().title("列表").borders(Borders::ALL))
                .highlight_style(Style::default().fg(Color::LightBlue).bold())
                .highlight_symbol(">> ");
            f.render_widget(list, bottom_chunks[0]);

            // 说明
            let info = Paragraph::new("这是列表组件的演示")
                .block(Block::default().title("说明").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(info, bottom_chunks[1]);
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up | KeyCode::Char('+') => progress = progress.saturating_add(5).min(100),
                    KeyCode::Down | KeyCode::Char('-') => progress = progress.saturating_sub(5),
                    _ => {}
                }
            }
        }
    }

    terminal.show_cursor()?;
    Ok(())
}

/// Gauge 组件详细示例
pub fn run_gauge_demo() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut progress = 0u16;

    loop {
        terminal.draw(|f| {
            let block = Block::default()
                .title("文件下载")
                .borders(Borders::ALL)
                .title_alignment(Alignment::Center);

            let gauge = Gauge::default()
                .block(block)
                .gauge_style(Style::default().fg(Color::Cyan))
                .label(format!("{}%", progress))
                .percent(progress);

            f.render_widget(gauge, f.area());
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up | KeyCode::Right => progress = progress.saturating_add(5).min(100),
                    KeyCode::Down | KeyCode::Left => progress = progress.saturating_sub(5),
                    KeyCode::Char('r') => progress = 0,
                    _ => {}
                }
            }
        }
    }

    terminal.show_cursor()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_widgets_module() {
        assert!(true);
    }
}
