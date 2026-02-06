-- 用户表
CREATE TABLE users (
                     id        UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                     email     TEXT UNIQUE NOT NULL,
                     username  TEXT NOT NULL,
                     password_hash TEXT NOT NULL,
                     created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
                 );

-- 笔记表（外键关联用户）
CREATE TABLE todos (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title      TEXT NOT NULL,
    completed  BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 为常见查询创建索引
CREATE INDEX idx_todos_user_id ON todos(user_id);