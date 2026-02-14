-- Enable WAL mode for better concurrent access
PRAGMA journal_mode=WAL;
PRAGMA foreign_keys=ON;

-- Folders table
CREATE TABLE IF NOT EXISTS folders (
    id            TEXT PRIMARY KEY,
    parent_id     TEXT REFERENCES folders(id) ON DELETE CASCADE,
    name          TEXT NOT NULL,
    path          TEXT NOT NULL UNIQUE,
    created_at    INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000),
    updated_at    INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000),
    remote_path   TEXT,
    sync_status   TEXT NOT NULL DEFAULT 'pending'
        CHECK (sync_status IN ('synced', 'pending', 'conflict'))
);
CREATE INDEX IF NOT EXISTS idx_folders_parent ON folders(parent_id);
CREATE INDEX IF NOT EXISTS idx_folders_path ON folders(path);

-- Files table
CREATE TABLE IF NOT EXISTS files (
    id              TEXT PRIMARY KEY,
    folder_id       TEXT NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    extension       TEXT NOT NULL,
    media_type      TEXT NOT NULL CHECK (media_type IN ('image', 'video', 'audio')),
    size            INTEGER NOT NULL DEFAULT 0,
    local_path      TEXT NOT NULL UNIQUE,
    remote_path     TEXT,
    content_hash    TEXT,
    thumbnail_path  TEXT,
    sync_status     TEXT NOT NULL DEFAULT 'pending'
        CHECK (sync_status IN ('synced', 'pending', 'conflict')),
    created_at      INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000),
    updated_at      INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
);
CREATE INDEX IF NOT EXISTS idx_files_folder ON files(folder_id);
CREATE INDEX IF NOT EXISTS idx_files_media_type ON files(media_type);
CREATE INDEX IF NOT EXISTS idx_files_hash ON files(content_hash);

-- Favorites table
CREATE TABLE IF NOT EXISTS favorites (
    id          TEXT PRIMARY KEY,
    folder_id   TEXT NOT NULL UNIQUE REFERENCES folders(id) ON DELETE CASCADE,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
);

-- Recent folders table
CREATE TABLE IF NOT EXISTS recent_folders (
    id          TEXT PRIMARY KEY,
    folder_id   TEXT NOT NULL UNIQUE REFERENCES folders(id) ON DELETE CASCADE,
    accessed_at INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
);

-- Storage configs table
CREATE TABLE IF NOT EXISTS storage_configs (
    id          TEXT PRIMARY KEY,
    provider    TEXT NOT NULL CHECK (provider IN ('aws_s3', 'tencent_cos', 'aliyun_oss', 'custom_s3')),
    endpoint    TEXT NOT NULL,
    access_key  TEXT NOT NULL,
    secret_key  TEXT NOT NULL,
    bucket      TEXT NOT NULL,
    region      TEXT NOT NULL DEFAULT '',
    is_active   INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000),
    updated_at  INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
);

-- Sync records table
CREATE TABLE IF NOT EXISTS sync_records (
    id                TEXT PRIMARY KEY,
    file_id           TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    storage_config_id TEXT NOT NULL REFERENCES storage_configs(id) ON DELETE CASCADE,
    action            TEXT NOT NULL CHECK (action IN ('upload', 'download', 'delete')),
    status            TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'in_progress', 'completed', 'failed')),
    error_message     TEXT,
    started_at        INTEGER,
    completed_at      INTEGER
);
CREATE INDEX IF NOT EXISTS idx_sync_records_file ON sync_records(file_id);
CREATE INDEX IF NOT EXISTS idx_sync_records_status ON sync_records(status);

-- App settings table
CREATE TABLE IF NOT EXISTS app_settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Default settings
INSERT OR IGNORE INTO app_settings (key, value) VALUES
    ('sync_mode', '"auto"'),
    ('sync_interval_seconds', '30'),
    ('view_mode', '"lg"'),
    ('language', '"zh-CN"'),
    ('thumbnail_cache_max_mb', '500'),
    ('db_version', '1');
