// Diesel 复杂查询示例
// 展示过滤、聚合等高级查询

use crate::diesel_demo::models::Post;
use crate::diesel_demo::schema::posts;
use diesel::prelude::*;

/// 统计文章数量
pub fn count_posts(conn: &mut SqliteConnection) -> QueryResult<i64> {
    use diesel::dsl::count;

    posts::table.select(count(posts::id)).get_result(conn)
}

/// 模糊搜索文章标题
pub fn search_posts_by_title(conn: &mut SqliteConnection, keyword: &str) -> QueryResult<Vec<Post>> {
    let pattern = format!("%{}%", keyword);

    posts::table
        .filter(posts::title.like(&pattern))
        .order(posts::created_at.desc())
        .get_results(conn)
}

/// 分页查询文章
pub fn get_posts_paginated(
    conn: &mut SqliteConnection,
    page: i64,
    per_page: i64,
) -> QueryResult<Vec<Post>> {
    let offset = (page - 1) * per_page;

    posts::table
        .order(posts::created_at.desc())
        .limit(per_page)
        .offset(offset)
        .get_results(conn)
}

/// 统计已发布文章数量
pub fn count_published_posts(conn: &mut SqliteConnection) -> QueryResult<i64> {
    use diesel::dsl::count;

    posts::table
        .filter(posts::published.eq(true))
        .select(count(posts::id))
        .get_result(conn)
}

/// 多条件过滤
pub fn get_filtered_posts(
    conn: &mut SqliteConnection,
    user_id: Option<i32>,
    published: Option<bool>,
    search: Option<&str>,
) -> QueryResult<Vec<Post>> {
    let mut query = posts::table.into_boxed();

    if let Some(uid) = user_id {
        query = query.filter(posts::user_id.eq(uid));
    }

    if let Some(pub_status) = published {
        query = query.filter(posts::published.eq(pub_status));
    }

    if let Some(search_term) = search {
        let pattern = format!("%{}%", search_term);
        let pattern_clone = pattern.clone();
        query = query.filter(posts::title.like(pattern).or(posts::body.like(pattern_clone)));
    }

    query.order(posts::created_at.desc()).get_results(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use diesel::sqlite::SqliteConnection;
    use std::path::PathBuf;

    fn test_connection() -> SqliteConnection {
        let db_path = PathBuf::from(":memory:");
        let mut conn = SqliteConnection::establish(&db_path.to_string_lossy()).unwrap();

        // 创建表
        diesel::sql_query(
            "CREATE TABLE users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                email TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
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
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (user_id) REFERENCES users(id)
            )",
        )
        .execute(&mut conn)
        .unwrap();

        // 插入测试数据
        diesel::sql_query(
            "INSERT INTO users (name, email) VALUES ('Alice', 'alice@test.com'), ('Bob', 'bob@test.com')",
        )
        .execute(&mut conn)
        .unwrap();

        conn
    }

    #[test]
    fn test_search_posts() {
        let mut conn = test_connection();

        // 插入测试数据
        let user_id = crate::diesel_demo::crud::create_user(&mut conn, "Test", "test@test.com").unwrap();
        crate::diesel_demo::crud::create_post(&mut conn, user_id, "Rust Programming", "Content 1", true).unwrap();
        crate::diesel_demo::crud::create_post(&mut conn, user_id, "Diesel ORM", "Content 2", true).unwrap();
        crate::diesel_demo::crud::create_post(&mut conn, user_id, "Other Topic", "Content 3", false).unwrap();

        let results = search_posts_by_title(&mut conn, "Rust").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Rust Programming");
    }

    #[test]
    fn test_pagination() {
        let mut conn = test_connection();

        let user_id = crate::diesel_demo::crud::create_user(&mut conn, "Page", "page@test.com").unwrap();

        for i in 1..=10 {
            crate::diesel_demo::crud::create_post(&mut conn, user_id, &format!("Post {}", i), "Content", true).unwrap();
        }

        let page1 = get_posts_paginated(&mut conn, 1, 3).unwrap();
        assert_eq!(page1.len(), 3);

        let page2 = get_posts_paginated(&mut conn, 2, 3).unwrap();
        assert_eq!(page2.len(), 3);
    }

    #[test]
    fn test_filtered_posts() {
        let mut conn = test_connection();

        let user_id = crate::diesel_demo::crud::create_user(&mut conn, "Filter", "filter@test.com").unwrap();
        crate::diesel_demo::crud::create_post(&mut conn, user_id, "Post 1", "Body 1", true).unwrap();
        crate::diesel_demo::crud::create_post(&mut conn, user_id, "Post 2", "Body 2", false).unwrap();

        // 只查询已发布
        let published = get_filtered_posts(&mut conn, Some(user_id), Some(true), None).unwrap();
        assert_eq!(published.len(), 1);

        // 查询所有
        let all = get_filtered_posts(&mut conn, Some(user_id), None, None).unwrap();
        assert_eq!(all.len(), 2);
    }
}
