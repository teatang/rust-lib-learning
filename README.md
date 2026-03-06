# Rust 第三方库学习项目

这是一个用于学习 Rust 第三方库的示例项目，主要包含两个库的学习内容：

- **Diesel** - Rust 流行的 ORM 库
- **Ratatui** - Rust 终端用户界面（TUI）库

## 项目结构

```
rust-lib-learning/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs              # 主入口
│   ├── lib.rs               # 库入口
│   ├── diesel_demo/         # Diesel 学习模块
│   │   ├── mod.rs
│   │   ├── models.rs        # 数据模型
│   │   ├── schema.rs        # 表结构
│   │   ├── crud.rs          # CRUD 操作
│   │   ├── query.rs         # 复杂查询
│   │   └── tests.rs         # 单元测试
│   └── ratatui_demo/        # Ratatui 学习模块
│       ├── mod.rs
│       ├── hello_world.rs   # Hello World
│       ├── widgets.rs       # UI 组件
│       ├── layout.rs        # 布局系统
│       ├── list.rs          # 列表
│       ├── table.rs         # 表格
│       └── tests.rs         # 单元测试
```

## 依赖安装

本项目依赖以下 Rust 库：

- `diesel` (with sqlite) - ORM 框架
- `ratatui` - TUI 库
- `crossterm` - 跨平台终端库
- `serde` / `serde_derive` - 序列化
- `color_eyre` - 错误处理

运行以下命令安装依赖：

```bash
cargo build
```

## Diesel 模块

Diesel 是 Rust 最流行的 ORM 库之一，提供类型安全的数据库操作。

### 主要功能

- **models.rs**: 定义 User、Post 等数据结构，实现 Queryable、Insertable 等 trait
- **schema.rs**: 使用 `table!` 宏定义数据库表结构
- **crud.rs**: 基本的增删改查操作示例
- **query.rs**: 复杂查询，包括关联查询、原始 SQL、分页等

### 使用示例

```rust
use diesel_demo::{crud, models::*, schema::*};

// 创建用户
let user = create_user(&mut conn, "Alice", "alice@example.com")?;

// 查询用户
let found_user = get_user_by_id(&mut conn, user.id)?;

// 更新用户
let updated = update_user(&mut conn, user.id, "Alice New", "new@example.com")?;

// 删除用户
delete_user(&mut conn, user.id)?;
```

## Ratatui 模块

Ratatui 是一个用于构建终端用户界面的库，基于 tui-rs 的分支。

### 主要功能

- **hello_world.rs**: 基础的 TUI 应用框架，包含主循环和事件处理
- **widgets.rs**: 各种 UI 组件：Gauge、Sparkline、BarChart、List 等
- **layout.rs**: 布局系统，使用 Constraint、Direction 进行界面分区
- **list.rs**: 可选择的列表组件，支持键盘导航
- **table.rs**: 表格组件，支持排序、样式自定义

### 运行 TUI 示例

```bash
# 需要使用 Crossterm 后端运行交互式应用
cargo run --example ratatui_hello
```

### 基础示例

```rust
use ratatui::{Terminal, backend::CrosstermBackend};

// 创建终端
let backend = CrosstermBackend::new(std::io::stdout());
let mut terminal = Terminal::new(backend)?;

// 渲染界面
terminal.draw(|f| {
    let block = Block::default()
        .title("Hello")
        .borders(Borders::ALL);
    f.render_widget(block, f.area());
})?;
```

## 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test diesel_demo
cargo test ratatui_demo
```

## 生成文档

```bash
cargo doc --open
```

## 许可证

MIT License
