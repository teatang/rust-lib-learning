// Diesel CRUD 操作示例
// 展示基本的增删改查操作

use crate::diesel_demo::models::{NewPost, NewUser, Post, User};
use crate::diesel_demo::schema::{posts, users};
use diesel::prelude::*;

/// 插入新用户 - 返回 ID
pub fn create_user(conn: &mut SqliteConnection, name: &str, email: &str) -> QueryResult<i32> {
    let new_user = NewUser {
        name: name.to_string(),
        email: email.to_string(),
    };

    diesel::insert_into(users::table)
        .values(&new_user)
        .execute(conn)?;

    // 获取最后插入的 ID
    diesel::select(diesel::dsl::sql::<diesel::sql_types::Integer>("last_insert_rowid()"))
        .get_result(conn)
}

/// 根据 ID 查询用户
pub fn get_user_by_id(conn: &mut SqliteConnection, user_id: i32) -> QueryResult<User> {
    users::table.find(user_id).get_result(conn)
}

/// 查询所有用户
pub fn get_all_users(conn: &mut SqliteConnection) -> QueryResult<Vec<User>> {
    users::table.order(users::created_at.desc()).get_results(conn)
}

/// 更新用户信息
pub fn update_user(
    conn: &mut SqliteConnection,
    user_id: i32,
    new_name: &str,
    new_email: &str,
) -> QueryResult<usize> {
    diesel::update(users::table.find(user_id))
        .set((users::name.eq(new_name), users::email.eq(new_email)))
        .execute(conn)
}

/// 删除用户
pub fn delete_user(conn: &mut SqliteConnection, user_id: i32) -> QueryResult<usize> {
    diesel::delete(users::table.find(user_id)).execute(conn)
}

/// 插入新文章 - 返回 ID
pub fn create_post(
    conn: &mut SqliteConnection,
    user_id: i32,
    title: &str,
    body: &str,
    published: bool,
) -> QueryResult<i32> {
    let new_post = NewPost {
        user_id,
        title: title.to_string(),
        body: body.to_string(),
        published,
    };

    diesel::insert_into(posts::table)
        .values(&new_post)
        .execute(conn)?;

    diesel::select(diesel::dsl::sql::<diesel::sql_types::Integer>("last_insert_rowid()"))
        .get_result(conn)
}

/// 根据 ID 查询文章
pub fn get_post_by_id(conn: &mut SqliteConnection, post_id: i32) -> QueryResult<Post> {
    posts::table.find(post_id).get_result(conn)
}

/// 查询用户的所有文章
pub fn get_posts_by_user(conn: &mut SqliteConnection, user_id: i32) -> QueryResult<Vec<Post>> {
    posts::table
        .filter(posts::user_id.eq(user_id))
        .order(posts::created_at.desc())
        .get_results(conn)
}

/// 查询所有已发布的文章
pub fn get_published_posts(conn: &mut SqliteConnection) -> QueryResult<Vec<Post>> {
    posts::table
        .filter(posts::published.eq(true))
        .order(posts::created_at.desc())
        .get_results(conn)
}

/// 更新文章
pub fn update_post(
    conn: &mut SqliteConnection,
    post_id: i32,
    new_title: &str,
    new_body: &str,
) -> QueryResult<usize> {
    diesel::update(posts::table.find(post_id))
        .set((posts::title.eq(new_title), posts::body.eq(new_body)))
        .execute(conn)
}

/// 删除文章
pub fn delete_post(conn: &mut SqliteConnection, post_id: i32) -> QueryResult<usize> {
    diesel::delete(posts::table.find(post_id)).execute(conn)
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

        conn
    }

    #[test]
    fn test_create_and_get_user() {
        let mut conn = test_connection();

        let user_id = create_user(&mut conn, "Alice", "alice@example.com").unwrap();
        assert!(user_id > 0);

        let found = get_user_by_id(&mut conn, user_id).unwrap();
        assert_eq!(found.name, "Alice");
    }

    #[test]
    fn test_create_and_get_post() {
        let mut conn = test_connection();

        let user_id = create_user(&mut conn, "Bob", "bob@example.com").unwrap();
        let post_id = create_post(&mut conn, user_id, "Hello", "World", false).unwrap();

        let found = get_post_by_id(&mut conn, post_id).unwrap();
        assert_eq!(found.title, "Hello");
    }

    #[test]
    fn test_update_user() {
        let mut conn = test_connection();

        let user_id = create_user(&mut conn, "Charlie", "charlie@example.com").unwrap();
        let updated = update_user(&mut conn, user_id, "Charlie Updated", "new@example.com").unwrap();

        assert_eq!(updated, 1);

        let found = get_user_by_id(&mut conn, user_id).unwrap();
        assert_eq!(found.name, "Charlie Updated");
    }

    #[test]
    fn test_delete() {
        let mut conn = test_connection();

        let user_id = create_user(&mut conn, "David", "david@example.com").unwrap();
        let deleted = delete_user(&mut conn, user_id).unwrap();
        assert_eq!(deleted, 1);

        let result = get_user_by_id(&mut conn, user_id);
        assert!(result.is_err());
    }
}
