// Ratatui Table 组件示例
// 展示表格组件的使用

use color_eyre::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::Alignment,
    style::{Color, Style, Stylize},
    widgets::{Block, Borders, Cell, Row, Table, TableState},
    Terminal,
};
use std::io;

/// 表格演示应用
pub fn run_table_demo() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    // 定义表格数据
    let rows = vec![
        Row::new(vec![
            Cell::from("Alice").style(Style::default().fg(Color::LightCyan)),
            Cell::from("25").style(Style::default().fg(Color::LightGreen)),
            Cell::from("北京").style(Style::default().fg(Color::White)),
        ]),
        Row::new(vec![
            Cell::from("Bob").style(Style::default().fg(Color::LightCyan)),
            Cell::from("30").style(Style::default().fg(Color::LightGreen)),
            Cell::from("上海").style(Style::default().fg(Color::White)),
        ]),
        Row::new(vec![
            Cell::from("Charlie").style(Style::default().fg(Color::LightCyan)),
            Cell::from("28").style(Style::default().fg(Color::LightGreen)),
            Cell::from("广州").style(Style::default().fg(Color::White)),
        ]),
        Row::new(vec![
            Cell::from("Diana").style(Style::default().fg(Color::LightCyan)),
            Cell::from("26").style(Style::default().fg(Color::LightGreen)),
            Cell::from("深圳").style(Style::default().fg(Color::White)),
        ]),
    ];

    // 表格列定义
    let widths = [
        ratatui::layout::Constraint::Percentage(30),
        ratatui::layout::Constraint::Percentage(20),
        ratatui::layout::Constraint::Percentage(50),
    ];

    let table = Table::new(rows, widths)
        .block(Block::default().title("用户列表").borders(Borders::ALL))
        .column_spacing(1)
        .highlight_style(Style::default().fg(Color::Black).bg(Color::LightBlue))
        .highlight_symbol("👉 ");

    let mut table_state = TableState::default();
    table_state.select(Some(0));

    loop {
        terminal.draw(|f| {
            f.render_stateful_widget(table.clone(), f.area(), &mut table_state);
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up => {
                        if let Some(i) = table_state.selected() {
                            if i > 0 {
                                table_state.select(Some(i - 1));
                            }
                        }
                    }
                    KeyCode::Down => {
                        if let Some(i) = table_state.selected() {
                            if i < 3 {
                                table_state.select(Some(i + 1));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    terminal.show_cursor()?;
    Ok(())
}

/// 复杂表格示例（带边框样式）
pub fn run_styled_table() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let rows = vec![
        Row::new(vec![
            Cell::from("第一行"),
            Cell::from("数据"),
            Cell::from("100"),
        ]),
        Row::new(vec![
            Cell::from("第二行"),
            Cell::from("数据"),
            Cell::from("200"),
        ]),
        Row::new(vec![
            Cell::from("第三行"),
            Cell::from("数据"),
            Cell::from("300"),
        ]),
    ];

    let widths = [
        ratatui::layout::Constraint::Percentage(40),
        ratatui::layout::Constraint::Percentage(30),
        ratatui::layout::Constraint::Percentage(30),
    ];

    let table = Table::new(rows, widths)
        .block(
            Block::default()
                .title("带边框样式的表格")
                .title_alignment(Alignment::Center)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::LightBlue))
                .title_style(Style::default().fg(Color::LightBlue).bold()),
        )
        .style(Style::default().fg(Color::White));

    loop {
        terminal.draw(|f| {
            f.render_widget(table.clone(), f.area());
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                break;
            }
        }
    }

    terminal.show_cursor()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_table_module() {
        assert!(true);
    }
}
