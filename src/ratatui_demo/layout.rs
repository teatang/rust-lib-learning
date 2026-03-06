// Ratatui 布局系统示例
// 展示如何使用 Layout、Constraint、Rect 进行界面布局

use color_eyre::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;

/// 展示各种布局方式的演示应用
pub fn run_layout_demo() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| {
            // 主布局：垂直分割
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),                    // 顶部标题栏
                    Constraint::Min(0),                       // 中间内容区
                    Constraint::Length(3),                   // 底部状态栏
                ])
                .split(f.area());

            // 顶部标题栏
            let header = Paragraph::new("Ratatui 布局演示")
                .block(Block::default().borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(header, chunks[0]);

            // 中间内容区：水平分割
            let main_content = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(30),  // 左侧边栏
                    Constraint::Percentage(70),  // 主内容区
                ])
                .split(chunks[1]);

            // 左侧边栏
            let sidebar = Paragraph::new("侧边栏\n\n菜单项 1\n菜单项 2\n菜单项 3")
                .block(Block::default().title("导航").borders(Borders::ALL))
                .style(Style::default().fg(Color::LightBlue));
            f.render_widget(sidebar, main_content[0]);

            // 主内容区：进一步分割
            let content_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(50),  // 上半部分
                    Constraint::Percentage(50),  // 下半部分
                ])
                .split(main_content[1]);

            // 上半部分
            let top_content = Paragraph::new("主要功能区域")
                .block(Block::default().title("内容区 1").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(top_content, content_chunks[0]);

            // 下半部分
            let bottom_content = Paragraph::new("详细信息区域")
                .block(Block::default().title("内容区 2").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(bottom_content, content_chunks[1]);

            // 底部状态栏
            let footer = Paragraph::new("按 q 退出 | 状态: 就绪")
                .block(Block::default().borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(footer, chunks[2]);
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

/// 网格布局示例
pub fn run_grid_layout() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| {
            // 创建 2x2 网格布局
            let grid = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(50),
                    Constraint::Percentage(50),
                ])
                .split(f.area());

            // 第一行
            let top_row = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(50),
                    Constraint::Percentage(50),
                ])
                .split(grid[0]);

            let p1 = Paragraph::new("区域 1")
                .block(Block::default().title("区域 1").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(p1, top_row[0]);

            let p2 = Paragraph::new("区域 2")
                .block(Block::default().title("区域 2").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(p2, top_row[1]);

            // 第二行
            let bottom_row = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(50),
                    Constraint::Percentage(50),
                ])
                .split(grid[1]);

            let p3 = Paragraph::new("区域 3")
                .block(Block::default().title("区域 3").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(p3, bottom_row[0]);

            let p4 = Paragraph::new("区域 4")
                .block(Block::default().title("区域 4").borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(p4, bottom_row[1]);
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

/// Flex 布局示例（自适应）
pub fn run_flex_layout() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| {
            // 使用 Min 和 Fill 创建自适应布局
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Length(20),     // 固定宽度
                    Constraint::Min(10),       // 最小宽度
                    Constraint::Length(20),    // 固定宽度
                ])
                .split(f.area());

            let titles = ["固定左侧", "自适应中间", "固定右侧"];

            for (i, chunk) in chunks.iter().enumerate() {
                let paragraph = Paragraph::new(titles[i])
                    .block(Block::default().borders(Borders::ALL))
                    .alignment(Alignment::Center);
                f.render_widget(paragraph, *chunk);
            }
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
    fn test_layout_module() {
        assert!(true);
    }
}
