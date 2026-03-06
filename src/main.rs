// Rust 第三方库学习项目
// 主入口文件，展示各个学习模块
mod ratatui_demo;

use color_eyre::Result;
// use ratatui_demo::layout::run_layout_demo;

fn main() -> Result<()> {
    println!("=== Rust 第三方库学习项目 ===\n");

    println!("可用模块:");
    println!("  1. diesel_demo - Diesel ORM 学习模块");
    println!("  2. ratatui_demo - Ratatui TUI 库学习模块");
    println!();

    println!("Diesel 模块包含:");
    println!("  - models.rs: 数据模型定义");
    println!("  - schema.rs: 表结构定义");
    println!("  - crud.rs: 增删改查操作");
    println!("  - query.rs: 复杂查询示例");
    println!("  - tests.rs: 单元测试");
    println!();

    println!("Ratatui 模块包含:");
    println!("  - hello_world.rs: 基础 TUI 应用");
    println!("  - widgets.rs: 各种 UI 组件");
    println!("  - layout.rs: 布局系统");
    println!("  - list.rs: 列表组件");
    println!("  - table.rs: 表格组件");
    println!("  - tests.rs: 单元测试");
    println!();

    println!("运行示例:");
    println!("  cargo run --example diesel_crud");
    println!("  cargo run --example ratatui_hello");
    println!();

    println!("运行测试:");
    println!("  cargo test");
    println!();

    // 简单的测试输出
    println!("模块加载成功！");

    // 运行 Ratatui 示例
    // run_hello_world()?;
    // run_layout_demo()?;

    Ok(())
}
