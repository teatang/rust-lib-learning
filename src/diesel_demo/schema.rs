// Diesel 表结构定义
// 使用 diesel::table! 宏定义数据库表结构

use diesel::prelude::*;

/// 用户表定义
table! {
    users (id) {
        id -> Integer,
        name -> Text,
        email -> Text,
        created_at -> Timestamp,
    }
}

/// 博客文章表定义
table! {
    posts (id) {
        id -> Integer,
        user_id -> Integer,
        title -> Text,
        body -> Text,
        published -> Bool,
        created_at -> Timestamp,
    }
}

// 定义表之间的关联关系
joinable!(posts -> users (user_id));
allow_tables_to_appear_in_same_query!(users, posts);
