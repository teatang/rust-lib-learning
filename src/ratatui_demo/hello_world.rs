// Ratatui Hello World 示例
// 展示基础的 TUI 应用框架

use color_eyre::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::Alignment,
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Paragraph},
    Frame, Terminal,
};
use std::io;

/// 初始化终端并运行 Hello World 应用
pub fn run_hello_world() -> Result<()> {
    // 创建后端
    let backend = CrosstermBackend::new(io::stdout());

    // 创建终端
    let mut terminal = Terminal::new(backend)?;

    // 清屏并隐藏光标
    terminal.clear()?;
    terminal.hide_cursor()?;

    // 主循环
    loop {
        // 渲染界面
        terminal.draw(|f| ui(f))?;

        // 处理输入事件
        if handle_input()? {
            break;
        }
    }

    // 恢复终端状态
    terminal.show_cursor()?;
    terminal.clear()?;

    Ok(())
}

/// 处理输入事件
/// 按 q 退出
fn handle_input() -> Result<bool> {
    use crossterm::event::{read, Event, KeyCode, KeyEventKind};

    if let Event::Key(key) = read()? {
        if key.kind == KeyEventKind::Press {
            match key.code {
                KeyCode::Char('q') => return Ok(true),
                _ => {}
            }
        }
    }
    Ok(false)
}

/// 渲染 UI
fn ui(frame: &mut Frame) {
    // 创建主区块
    let block = Block::default()
        .title("Hello World - Ratatui")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::White));

    // 创建文本内容
    let text = vec![
        Line::from("欢迎使用 Ratatui!"),
        Line::from(""),
        Line::from("这是一个简单的 TUI 应用示例"),
        Line::from(""),
        Line::from(vec![
            ratatui::text::Span::raw("按 "),
            ratatui::text::Span::styled("q", Style::default().fg(Color::Yellow).bold()),
            ratatui::text::Span::raw(" 退出"),
        ]),
    ];

    // 创建段落组件
    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    // 将组件添加到帧
    frame.render_widget(paragraph, frame.area());
}

/// 简单的计数器应用示例
pub fn run_counter() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut counter = 0i32;

    loop {
        terminal.draw(|f| {
            let block = Block::default()
                .title("Counter App")
                .borders(Borders::ALL);

            let text = vec![Line::from(format!("计数器: {}", counter))];
            let paragraph = Paragraph::new(text)
                .block(block)
                .alignment(Alignment::Center);

            f.render_widget(paragraph, f.area());
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up | KeyCode::Char('+') => counter += 1,
                    KeyCode::Down | KeyCode::Char('-') => counter -= 1,
                    KeyCode::Char('r') => counter = 0,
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
    fn test_module_loads() {
        assert!(true);
    }
}
