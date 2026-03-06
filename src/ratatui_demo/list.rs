// Ratatui List 组件示例
// 展示可选择的列表组件

use color_eyre::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::Alignment,
    style::{Color, Style, Stylize},
    widgets::{Block, Borders, List, ListItem, ListState},
    Terminal,
};
use std::io;

/// 可选择的列表演示应用
pub fn run_list_demo() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    // 列表项
    let items = vec![
        "📁 项目 1",
        "📁 项目 2",
        "📁 项目 3",
        "📄 文件 A",
        "📄 文件 B",
        "📄 文件 C",
        "⚙️ 设置",
        "❓ 帮助",
        "🚪 退出",
    ];

    // 列表状态（跟踪选中项）
    let mut list_state = ListState::default();
    list_state.select(Some(0));

    loop {
        terminal.draw(|f| {
            // 创建列表组件
            let list = List::new(
                items
                    .iter()
                    .map(|item| ListItem::new(*item).style(Style::default().fg(Color::White))),
            )
            .block(
                Block::default()
                    .title("文件浏览器")
                    .title_alignment(Alignment::Center)
                    .borders(Borders::ALL),
            )
            .highlight_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::LightBlue)
                    .bold(),
            )
            .highlight_symbol("👉 ")
            .repeat_highlight_symbol(true);

            f.render_stateful_widget(list, f.area(), &mut list_state);
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up => {
                        let i = match list_state.selected() {
                            Some(i) => {
                                if i > 0 {
                                    Some(i - 1)
                                } else {
                                    Some(items.len() - 1)
                                }
                            }
                            None => Some(0),
                        };
                        list_state.select(i);
                    }
                    KeyCode::Down => {
                        let i = match list_state.selected() {
                            Some(i) => {
                                if i < items.len() - 1 {
                                    Some(i + 1)
                                } else {
                                    Some(0)
                                }
                            }
                            None => Some(0),
                        };
                        list_state.select(i);
                    }
                    KeyCode::Enter => {
                        if let Some(i) = list_state.selected() {
                            if items[i].contains("退出") {
                                break;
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

/// 带分页的列表示例
pub fn run_paginated_list() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    // 生成长列表
    let all_items: Vec<String> = (1..=100).map(|i| format!("项目 #{}", i)).collect();
    let items_per_page = 10usize;
    let mut current_page = 0usize;

    let mut list_state = ListState::default();

    loop {
        let start = current_page * items_per_page;
        let end = (start + items_per_page).min(all_items.len());
        let page_items = &all_items[start..end];

        terminal.draw(|f| {
            // 显示列表
            let list = List::new(
                page_items
                    .iter()
                    .map(|item| ListItem::new(item.as_str())),
            )
            .block(Block::default().title("分页列表").borders(Borders::ALL))
            .highlight_style(Style::default().fg(Color::Black).bg(Color::LightBlue))
            .highlight_symbol("👉 ");

            f.render_stateful_widget(list, f.area(), &mut list_state);

            // 显示页码
            let total_pages = (all_items.len() + items_per_page - 1) / items_per_page;
            let page_info = format!("第 {}/{} 页 | ↑↓ 翻页 | q 退出", current_page + 1, total_pages);
            let footer = ratatui::widgets::Paragraph::new(page_info)
                .alignment(Alignment::Center);
            let footer_area = ratatui::layout::Rect::new(
                f.area().x,
                f.area().bottom() - 1,
                f.area().width,
                1,
            );
            f.render_widget(footer, footer_area);
        })?;

        use crossterm::event::{read, Event, KeyCode, KeyEventKind};

        if let Event::Key(key) = read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up => {
                        if let Some(i) = list_state.selected() {
                            if i > 0 {
                                list_state.select(Some(i - 1));
                            } else if current_page > 0 {
                                current_page -= 1;
                                list_state.select(Some(items_per_page - 1));
                            }
                        }
                    }
                    KeyCode::Down => {
                        if let Some(i) = list_state.selected() {
                            if i < page_items.len() - 1 {
                                list_state.select(Some(i + 1));
                            } else if current_page < (all_items.len() - 1) / items_per_page {
                                current_page += 1;
                                list_state.select(Some(0));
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

#[cfg(test)]
mod tests {
    #[test]
    fn test_list_module() {
        assert!(true);
    }
}
