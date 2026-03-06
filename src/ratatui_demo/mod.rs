// Ratatui TUI 库学习模块
// 提供终端用户界面开发的学习示例
//
// 模块结构:
// - hello_world: 基础 TUI 应用框架
// - widgets: 各种 UI 组件（Gauge, Sparkline, BarChart, List 等）
// - layout: 布局系统使用（Layout, Constraint, Rect）
// - list: 可选择列表组件
// - table: 表格组件

pub mod hello_world;
pub mod layout;
pub mod list;
pub mod table;
pub mod widgets;

#[cfg(test)]
mod tests {
    #[test]
    fn test_module_loads() {
        assert!(true);
    }
}
