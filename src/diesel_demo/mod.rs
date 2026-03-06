// Diesel ORM 学习模块
// 提供数据库操作的学习示例和工具函数
//
// 模块结构:
// - schema: 数据库表结构定义
// - models: 数据模型定义
// - crud: 基本的增删改查操作
// - query: 复杂查询示例

pub mod crud;
pub mod models;
pub mod query;
pub mod schema;

/// 初始化测试数据库连接（内存数据库）
#[cfg(test)]
pub mod tests {
    use diesel::{Connection, RunQueryDsl};
    use diesel::sqlite::SqliteConnection;
    use std::path::PathBuf;

    pub fn test_connection() -> SqliteConnection {
        let db_path = PathBuf::from(":memory:");
        let mut conn = SqliteConnection::establish(&db_path.to_string_lossy()).unwrap();

        // 创建表
        diesel::sql_query(
            "CREATE TABLE users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                email TEXT NOT NULL,
                created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
            )",
        )
        .execute(&mut conn)
        .unwrap();

        diesel::sql_query(
            "CREATE TABLE posts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                published INTEGER NOT NULL DEFAULT 0,
                created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (user_id) REFERENCES users(id)
            )",
        )
        .execute(&mut conn)
        .unwrap();

        conn
    }
}
