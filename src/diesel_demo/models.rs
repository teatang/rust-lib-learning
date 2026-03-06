// Diesel 数据模型定义
// 使用 derive 宏实现 Serialize, Deserialize, Queryable, Insertable 等 trait

use diesel::prelude::*;
use serde::{Deserialize, Serialize};

/// 用户模型（用于查询）
#[derive(Queryable, Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub created_at: String,
}

/// 用于插入的新用户数据
#[derive(Insertable, Debug, Clone, Serialize, Deserialize)]
#[diesel(table_name = crate::diesel_demo::schema::users)]
pub struct NewUser {
    pub name: String,
    pub email: String,
}

/// 博客文章模型（用于查询）
#[derive(Queryable, Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: i32,
    pub user_id: i32,
    pub title: String,
    pub body: String,
    pub published: bool,
    pub created_at: String,
}

/// 用于插入的新文章数据
#[derive(Insertable, Debug, Clone, Serialize, Deserialize)]
#[diesel(table_name = crate::diesel_demo::schema::posts)]
pub struct NewPost {
    pub user_id: i32,
    pub title: String,
    pub body: String,
    pub published: bool,
}
