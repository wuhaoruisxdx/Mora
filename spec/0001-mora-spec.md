# Mora 技术规格说明书 (Technical Specification)

| 字段       | 内容                         |
| ---------- | ---------------------------- |
| 产品名称   | Mora                         |
| 版本       | 1.0                          |
| 日期       | 2026-02-12                   |
| 状态       | 草稿                         |
| 关联 PRD   | spec/0001-mora-prd.md        |
| 技术栈     | Rust + Tauri 2               |
| 目标平台   | Windows 10+ / macOS 12+      |

---

## 目录

1. [总体架构](#1-总体架构)
2. [项目结构](#2-项目结构)
3. [数据库设计](#3-数据库设计)
4. [核心模块详细设计](#4-核心模块详细设计)
5. [Tauri Command 接口定义](#5-tauri-command-接口定义)
6. [前端设计](#6-前端设计)
7. [同步引擎设计](#7-同步引擎设计)
8. [缩略图生成设计](#8-缩略图生成设计)
9. [安全设计](#9-安全设计)
10. [错误处理](#10-错误处理)
11. [性能设计](#11-性能设计)
12. [国际化设计](#12-国际化设计)
13. [测试策略](#13-测试策略)
14. [附录](#14-附录)

---

## 1. 总体架构

### 1.1 系统分层架构

```mermaid
graph TB
    subgraph 前端层["前端层 (WebView)"]
        direction LR
        UI["UI 组件层<br/>React + TailwindCSS"]
        Store["状态管理层<br/>Zustand"]
        TauriAPI["Tauri API 桥接层<br/>@tauri-apps/api"]
    end

    subgraph Rust核心层["Rust 核心层 (Tauri Backend)"]
        direction LR
        Cmd["Tauri Command 层<br/>命令入口"]
        Service["服务层<br/>业务逻辑"]
        Repo["数据访问层<br/>SQLite ORM"]
    end

    subgraph 基础设施层["基础设施层"]
        direction LR
        SQLite["SQLite 数据库"]
        LocalFS["本地文件系统"]
        S3Client["S3 兼容客户端"]
    end

    subgraph 外部服务["外部服务"]
        direction LR
        COS["腾讯云 COS"]
        OSS["阿里云 OSS"]
        S3["AWS S3"]
    end

    UI --> Store
    Store --> TauriAPI
    TauriAPI -->|"invoke()"| Cmd
    Cmd --> Service
    Service --> Repo
    Repo --> SQLite
    Service --> LocalFS
    Service --> S3Client
    S3Client --> COS
    S3Client --> OSS
    S3Client --> S3
```

### 1.2 数据流概览

```mermaid
flowchart LR
    subgraph 用户操作
        A["用户交互"]
    end
    subgraph 前端
        B["UI Event"]
        C["State Update"]
    end
    subgraph IPC
        D["Tauri Command"]
    end
    subgraph Rust
        E["业务处理"]
        F["DB 读写"]
        G["文件 I/O"]
        H["S3 请求"]
    end

    A --> B --> D --> E
    E --> F
    E --> G
    E --> H
    E -->|"Result<T, Error>"| D -->|"Promise<T>"| C --> B
```

### 1.3 技术选型明细

| 层级       | 技术                        | 版本     | 说明                                           |
| ---------- | --------------------------- | -------- | ---------------------------------------------- |
| 框架       | Tauri                       | 2.x      | 跨平台桌面应用框架                             |
| 后端语言   | Rust                        | 1.75+    | 核心业务逻辑、文件操作、对象存储交互           |
| 前端框架   | React                       | 18.x     | WebView 层 UI 渲染                             |
| 前端语言   | TypeScript                  | 5.x      | 类型安全的前端开发                             |
| 样式       | TailwindCSS                 | 3.x      | 原子化 CSS 框架                                |
| 状态管理   | Zustand                     | 4.x      | 轻量级状态管理                                 |
| 本地数据库 | SQLite (via rusqlite)       | 3.x      | 本地元数据持久化                               |
| S3 客户端  | rust-s3                     | 0.34+    | S3 兼容协议客户端                              |
| 文件监听   | notify                      | 6.x      | 跨平台文件系统事件监听                         |
| 视频处理   | ffmpeg (命令行调用)         | 6.x      | 视频缩略图关键帧提取                           |
| 图片处理   | image                       | 0.25+    | 图片缩略图生成与格式转换                       |
| 加密       | ring / aes-gcm              | -        | 凭证加密存储                                   |
| 序列化     | serde + serde_json          | 1.x      | Rust 结构体序列化/反序列化                     |
| 哈希       | sha2                        | 0.10+    | 文件内容哈希比对                               |
| 国际化     | i18next + react-i18next     | -        | 前端多语言支持                                 |

---

## 2. 项目结构

```
mora/
├── src-tauri/                      # Rust 后端
│   ├── Cargo.toml
│   ├── tauri.conf.json             # Tauri 配置
│   ├── capabilities/               # Tauri 2 权限能力声明
│   ├── icons/                      # 应用图标
│   └── src/
│       ├── main.rs                 # 入口，注册 Tauri commands
│       ├── lib.rs                  # 库入口
│       ├── commands/               # Tauri Command 定义
│       │   ├── mod.rs
│       │   ├── folder.rs           # 文件夹管理命令
│       │   ├── file.rs             # 文件操作命令
│       │   ├── sync.rs             # 同步操作命令
│       │   ├── storage.rs          # 存储配置命令
│       │   └── thumbnail.rs        # 缩略图命令
│       ├── services/               # 业务逻辑层
│       │   ├── mod.rs
│       │   ├── folder_manager.rs   # 文件夹管理服务
│       │   ├── sync_engine.rs      # 同步引擎
│       │   ├── storage_connector.rs# 对象存储连接器
│       │   ├── thumbnail_gen.rs    # 缩略图生成器
│       │   └── crypto.rs           # 加密服务
│       ├── db/                     # 数据库层
│       │   ├── mod.rs
│       │   ├── migrations/         # 数据库迁移脚本
│       │   ├── models.rs           # 数据模型
│       │   └── repository.rs       # 数据访问仓库
│       ├── errors.rs               # 统一错误类型定义
│       └── types.rs                # 公共类型定义
├── src/                            # 前端源码
│   ├── main.tsx                    # React 入口
│   ├── App.tsx                     # 根组件
│   ├── components/                 # UI 组件
│   │   ├── Sidebar/                # 侧边栏组件
│   │   │   ├── Sidebar.tsx
│   │   │   ├── FolderTree.tsx
│   │   │   ├── Favorites.tsx
│   │   │   └── RecentFolders.tsx
│   │   ├── Content/                # 内容区域组件
│   │   │   ├── ContentArea.tsx
│   │   │   ├── GridView.tsx
│   │   │   ├── ListView.tsx
│   │   │   └── MediaItem.tsx
│   │   ├── Toolbar/                # 工具栏组件
│   │   │   ├── Toolbar.tsx
│   │   │   ├── Breadcrumb.tsx
│   │   │   ├── ViewSwitcher.tsx
│   │   │   └── SyncButton.tsx
│   │   ├── StatusBar/              # 状态栏组件
│   │   │   └── StatusBar.tsx
│   │   ├── Dialogs/                # 对话框组件
│   │   │   ├── StorageConfigDialog.tsx
│   │   │   ├── ConflictDialog.tsx
│   │   │   └── ConfirmDialog.tsx
│   │   └── ContextMenu/            # 右键菜单
│   │       └── ContextMenu.tsx
│   ├── stores/                     # Zustand 状态管理
│   │   ├── folderStore.ts
│   │   ├── fileStore.ts
│   │   ├── syncStore.ts
│   │   └── settingsStore.ts
│   ├── hooks/                      # 自定义 Hooks
│   │   ├── useTauriCommand.ts
│   │   ├── useDragAndDrop.ts
│   │   └── useSelection.ts
│   ├── i18n/                       # 国际化资源
│   │   ├── index.ts
│   │   ├── zh-CN.json
│   │   └── en-US.json
│   ├── types/                      # TypeScript 类型定义
│   │   └── index.ts
│   └── styles/                     # 全局样式
│       └── globals.css
├── package.json
├── tsconfig.json
├── tailwind.config.js
└── vite.config.ts
```

---

## 3. 数据库设计

### 3.1 ER 图

```mermaid
erDiagram
    folders ||--o{ folders : "parent_id"
    folders ||--o{ files : "contains"
    folders ||--o{ favorites : "bookmarked"
    folders ||--o{ recent_folders : "visited"
    files ||--o{ sync_records : "tracked"
    storage_configs ||--o{ sync_records : "stored_in"

    folders {
        TEXT id PK "UUID"
        TEXT parent_id FK "父文件夹 ID，根目录为 NULL"
        TEXT name "文件夹名称"
        TEXT path "完整路径"
        INTEGER created_at "创建时间戳 (ms)"
        INTEGER updated_at "更新时间戳 (ms)"
        TEXT remote_path "远端对象存储路径"
        TEXT sync_status "同步状态: synced/pending/conflict"
    }

    files {
        TEXT id PK "UUID"
        TEXT folder_id FK "所属文件夹 ID"
        TEXT name "文件名"
        TEXT extension "扩展名"
        TEXT media_type "媒体类型: image/video/audio"
        INTEGER size "文件大小 (bytes)"
        TEXT local_path "本地绝对路径"
        TEXT remote_path "远端对象存储路径"
        TEXT content_hash "SHA-256 文件哈希"
        TEXT thumbnail_path "本地缩略图路径"
        TEXT sync_status "同步状态: synced/pending/conflict"
        INTEGER created_at "创建时间戳 (ms)"
        INTEGER updated_at "更新时间戳 (ms)"
    }

    favorites {
        TEXT id PK "UUID"
        TEXT folder_id FK "收藏的文件夹 ID"
        INTEGER sort_order "排序权重"
        INTEGER created_at "收藏时间戳 (ms)"
    }

    recent_folders {
        TEXT id PK "UUID"
        TEXT folder_id FK "文件夹 ID"
        INTEGER accessed_at "最近访问时间戳 (ms)"
    }

    storage_configs {
        TEXT id PK "UUID"
        TEXT provider "服务商: aws_s3/tencent_cos/aliyun_oss"
        TEXT endpoint "服务端点 (加密存储)"
        TEXT access_key "AccessKey (加密存储)"
        TEXT secret_key "SecretKey (加密存储)"
        TEXT bucket "Bucket 名称 (加密存储)"
        TEXT region "区域"
        INTEGER is_active "是否当前激活配置"
        INTEGER created_at "创建时间戳 (ms)"
        INTEGER updated_at "更新时间戳 (ms)"
    }

    sync_records {
        TEXT id PK "UUID"
        TEXT file_id FK "文件 ID"
        TEXT storage_config_id FK "存储配置 ID"
        TEXT action "操作: upload/download/delete"
        TEXT status "状态: pending/in_progress/completed/failed"
        TEXT error_message "错误信息"
        INTEGER started_at "开始时间戳 (ms)"
        INTEGER completed_at "完成时间戳 (ms)"
    }

    app_settings {
        TEXT key PK "设置键"
        TEXT value "设置值 (JSON)"
    }
```

### 3.2 DDL 脚本

```sql
-- 文件夹表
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
CREATE INDEX idx_folders_parent ON folders(parent_id);
CREATE INDEX idx_folders_path ON folders(path);

-- 文件表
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
CREATE INDEX idx_files_folder ON files(folder_id);
CREATE INDEX idx_files_media_type ON files(media_type);
CREATE INDEX idx_files_hash ON files(content_hash);

-- 收藏表
CREATE TABLE IF NOT EXISTS favorites (
    id          TEXT PRIMARY KEY,
    folder_id   TEXT NOT NULL UNIQUE REFERENCES folders(id) ON DELETE CASCADE,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
);

-- 最近文件夹表
CREATE TABLE IF NOT EXISTS recent_folders (
    id          TEXT PRIMARY KEY,
    folder_id   TEXT NOT NULL UNIQUE REFERENCES folders(id) ON DELETE CASCADE,
    accessed_at INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
);

-- 存储配置表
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

-- 同步记录表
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
CREATE INDEX idx_sync_records_file ON sync_records(file_id);
CREATE INDEX idx_sync_records_status ON sync_records(status);

-- 应用设置表
CREATE TABLE IF NOT EXISTS app_settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

### 3.3 初始化数据

```sql
-- 默认应用设置
INSERT OR IGNORE INTO app_settings (key, value) VALUES
    ('sync_mode', '"auto"'),
    ('sync_interval_seconds', '30'),
    ('view_mode', '"large"'),
    ('language', '"zh-CN"'),
    ('thumbnail_cache_max_mb', '500');
```

---

## 4. 核心模块详细设计

### 4.1 文件夹管理模块 (folder_manager)

#### 4.1.1 职责

- 文件夹的 CRUD 操作（创建、读取、更新、删除）
- 文件夹树的构建与查询
- 最近使用文件夹的记录与查询（保留最近 5 条）
- 收藏夹管理（添加、移除、排序）

#### 4.1.2 核心数据结构

```rust
/// 文件夹节点（用于前端树形展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderNode {
    pub id: String,
    pub name: String,
    pub path: String,
    pub parent_id: Option<String>,
    pub children: Vec<FolderNode>,
    pub sync_status: SyncStatus,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 同步状态枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    Synced,
    Pending,
    Conflict,
}

/// 收藏项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteItem {
    pub id: String,
    pub folder_id: String,
    pub folder_name: String,
    pub folder_path: String,
    pub sort_order: i32,
}

/// 最近访问项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFolderItem {
    pub id: String,
    pub folder_id: String,
    pub folder_name: String,
    pub folder_path: String,
    pub accessed_at: i64,
}
```

#### 4.1.3 操作流程

**创建子文件夹：**

```mermaid
sequenceDiagram
    participant FE as 前端
    participant Cmd as Tauri Command
    participant FM as FolderManager
    participant DB as SQLite
    participant FS as 本地文件系统

    FE->>Cmd: create_folder(parent_id, name)
    Cmd->>FM: create_folder(parent_id, name)
    FM->>DB: 查询 parent_id 对应的路径
    DB-->>FM: parent_path
    FM->>FM: 拼接完整路径 = parent_path + "/" + name
    FM->>FS: 创建目录 (std::fs::create_dir)
    FS-->>FM: Ok
    FM->>DB: INSERT INTO folders
    DB-->>FM: Ok
    FM-->>Cmd: FolderNode
    Cmd-->>FE: FolderNode (JSON)
```

**删除文件夹（级联）：**

```mermaid
sequenceDiagram
    participant FE as 前端
    participant Cmd as Tauri Command
    participant FM as FolderManager
    participant DB as SQLite
    participant FS as 本地文件系统
    participant SE as SyncEngine

    FE->>Cmd: delete_folder(folder_id)
    Cmd->>FM: delete_folder(folder_id)
    FM->>DB: 查询该文件夹下所有子文件夹和文件
    DB-->>FM: 子项列表
    FM->>SE: 标记远端对应对象为待删除
    FM->>FS: 递归删除本地目录
    FS-->>FM: Ok
    FM->>DB: DELETE FROM folders WHERE id = ? (级联删除 files, favorites, recent)
    DB-->>FM: Ok
    FM-->>Cmd: Ok
    Cmd-->>FE: success
```

**移动文件夹：**

```mermaid
sequenceDiagram
    participant FE as 前端
    participant Cmd as Tauri Command
    participant FM as FolderManager
    participant DB as SQLite
    participant FS as 本地文件系统

    FE->>Cmd: move_folder(folder_id, new_parent_id)
    Cmd->>FM: move_folder(folder_id, new_parent_id)
    FM->>FM: 检查：new_parent 不能是自身或自身的子孙
    FM->>DB: 查询当前路径和目标路径
    DB-->>FM: old_path, new_parent_path
    FM->>FS: std::fs::rename(old_path, new_path)
    FS-->>FM: Ok
    FM->>DB: UPDATE folders SET parent_id, path (递归更新所有子路径)
    FM->>DB: UPDATE files SET local_path (受影响的文件路径)
    DB-->>FM: Ok
    FM-->>Cmd: FolderNode
    Cmd-->>FE: 更新后的 FolderNode
```

### 4.2 同步引擎模块 (sync_engine)

#### 4.2.1 职责

- 管理自动同步与手动同步模式
- 本地文件变更检测（基于 `notify` crate 的 fs watch）
- 远端变更检测（定时轮询对象存储的 ListObjects）
- 同步调度：决定上传/下载/删除操作的顺序
- 冲突检测与处理
- 断点续传管理

#### 4.2.2 同步状态机

```mermaid
stateDiagram-v2
    [*] --> Idle : 初始化完成

    Idle --> Watching : 开启自动同步
    Idle --> Idle : 手动同步模式，等待用户触发

    Watching --> Detecting : 文件系统事件 / 轮询定时器触发
    Detecting --> Comparing : 收集本地与远端文件清单
    Comparing --> Resolving : 发现差异

    Resolving --> Uploading : 本地新增/修改 → 上传
    Resolving --> Downloading : 远端新增/修改 → 下载
    Resolving --> Deleting : 任一端删除 → 同步删除
    Resolving --> ConflictPending : 两端均有修改

    Uploading --> Idle : 上传完成
    Downloading --> Idle : 下载完成
    Deleting --> Idle : 删除完成
    ConflictPending --> Idle : 用户解决冲突

    Idle --> Watching : 回到监听

    state Uploading {
        [*] --> ChunkUpload : 文件 > 5MB
        [*] --> SimpleUpload : 文件 <= 5MB
        ChunkUpload --> UploadDone
        SimpleUpload --> UploadDone
    }
```

#### 4.2.3 变更检测算法

```mermaid
flowchart TD
    Start["开始同步"] --> FetchLocal["获取本地文件清单<br/>(path, hash, mtime)"]
    FetchLocal --> FetchRemote["获取远端文件清单<br/>(key, etag, last_modified)"]
    FetchRemote --> BuildMap["构建合并映射<br/>key = relative_path"]
    BuildMap --> Iterate["遍历所有 key"]

    Iterate --> CheckBoth{"两端都存在?"}

    CheckBoth -->|"是"| CompareHash{"hash 一致?"}
    CompareHash -->|"是"| MarkSynced["标记 synced"]
    CompareHash -->|"否"| CheckTime{"比较修改时间"}
    CheckTime -->|"本地较新"| MarkUpload["标记 upload"]
    CheckTime -->|"远端较新"| MarkDownload["标记 download"]
    CheckTime -->|"时间相近<br/>(差值<2s)"| MarkConflict["标记 conflict"]

    CheckBoth -->|"否"| CheckLocal{"仅本地存在?"}
    CheckLocal -->|"是"| CheckDeleted{"远端是否曾存在<br/>后被删除?"}
    CheckDeleted -->|"是"| MarkLocalDelete["标记本地删除"]
    CheckDeleted -->|"否"| MarkUpload2["标记 upload"]

    CheckLocal -->|"否"| CheckRemote{"仅远端存在?"}
    CheckRemote -->|"是"| CheckLocalDeleted{"本地是否曾存在<br/>后被删除?"}
    CheckLocalDeleted -->|"是"| MarkRemoteDelete["标记远端删除"]
    CheckLocalDeleted -->|"否"| MarkDownload2["标记 download"]

    MarkSynced --> Next["处理下一个 key"]
    MarkUpload --> Next
    MarkDownload --> Next
    MarkConflict --> Next
    MarkLocalDelete --> Next
    MarkUpload2 --> Next
    MarkDownload2 --> Next
    MarkLocalDelete --> Next
    MarkRemoteDelete --> Next
    Next --> Iterate
```

#### 4.2.4 核心数据结构

```rust
/// 同步模式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncMode {
    Auto,
    Manual,
}

/// 同步全局状态
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncState {
    Idle,
    Syncing { progress: SyncProgress },
    Error { message: String },
}

/// 同步进度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncProgress {
    pub total_files: u64,
    pub completed_files: u64,
    pub total_bytes: u64,
    pub transferred_bytes: u64,
    pub current_file: Option<String>,
}

/// 单个文件的同步动作
#[derive(Debug, Clone)]
pub enum SyncAction {
    Upload { local_path: PathBuf, remote_key: String },
    Download { remote_key: String, local_path: PathBuf },
    DeleteLocal { local_path: PathBuf },
    DeleteRemote { remote_key: String },
    Conflict { file_id: String, local_hash: String, remote_hash: String },
}

/// 冲突解决方式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    KeepLocal,
    KeepRemote,
    KeepBoth, // 远端文件重命名为 filename_conflict_timestamp.ext
}
```

### 4.3 对象存储连接器 (storage_connector)

#### 4.3.1 职责

- 封装 S3 兼容协议的统一接口
- 适配不同服务商（AWS S3、腾讯云 COS、阿里云 OSS）
- 提供分片上传/下载能力
- 连接测试

#### 4.3.2 接口抽象

```rust
/// 存储连接器 trait
#[async_trait]
pub trait StorageConnector: Send + Sync {
    /// 测试连接是否可用
    async fn test_connection(&self) -> Result<(), StorageError>;

    /// 列出指定前缀下的所有对象
    async fn list_objects(&self, prefix: &str) -> Result<Vec<RemoteObject>, StorageError>;

    /// 上传文件（自动选择简单上传或分片上传）
    async fn upload_file(&self, local_path: &Path, remote_key: &str,
                         progress: Option<ProgressCallback>) -> Result<(), StorageError>;

    /// 下载文件
    async fn download_file(&self, remote_key: &str, local_path: &Path,
                           progress: Option<ProgressCallback>) -> Result<(), StorageError>;

    /// 删除远端对象
    async fn delete_object(&self, remote_key: &str) -> Result<(), StorageError>;

    /// 获取对象元信息
    async fn head_object(&self, remote_key: &str) -> Result<ObjectMeta, StorageError>;

    /// 批量删除
    async fn delete_objects(&self, remote_keys: &[String]) -> Result<(), StorageError>;
}

/// 远端对象信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteObject {
    pub key: String,
    pub size: u64,
    pub etag: String,
    pub last_modified: i64,
}

/// 对象元信息
#[derive(Debug, Clone)]
pub struct ObjectMeta {
    pub content_length: u64,
    pub content_type: String,
    pub etag: String,
    pub last_modified: i64,
}

/// 进度回调类型
pub type ProgressCallback = Box<dyn Fn(u64, u64) + Send + Sync>; // (transferred, total)
```

#### 4.3.3 分片上传策略

```mermaid
flowchart TD
    Start["开始上传"] --> CheckSize{"文件大小"}
    CheckSize -->|"<= 5MB"| Simple["简单上传<br/>PutObject"]
    CheckSize -->|"> 5MB"| Multi["分片上传"]
    Multi --> Init["CreateMultipartUpload"]
    Init --> CalcParts["计算分片<br/>每片 5MB"]
    CalcParts --> UploadParts["并行上传分片<br/>(最多 4 个并发)"]
    UploadParts --> AllDone{"全部分片完成?"}
    AllDone -->|"是"| Complete["CompleteMultipartUpload"]
    AllDone -->|"否，有失败"| Retry{"重试次数 < 3?"}
    Retry -->|"是"| UploadParts
    Retry -->|"否"| Abort["AbortMultipartUpload"]
    Abort --> Fail["返回错误"]
    Complete --> Success["上传成功"]
    Simple --> Success
```

### 4.4 缩略图生成模块 (thumbnail_gen)

#### 4.4.1 职责

- 为图片文件生成缩略图（4 种尺寸）
- 为视频文件提取关键帧并生成缩略图
- 为音频文件生成默认占位图标
- 缩略图磁盘缓存管理

#### 4.4.2 生成策略

| 媒体类型 | 策略                                                        | 依赖         |
| -------- | ----------------------------------------------------------- | ------------ |
| 图片     | 使用 `image` crate 读取原图，按目标尺寸等比缩放，输出 WebP  | image crate  |
| 视频     | 调用 ffmpeg 提取第 1 秒关键帧为 PNG，再缩放为 WebP          | ffmpeg CLI   |
| 音频     | 返回预置的音频类型占位图路径                                | 内置资源      |

#### 4.4.3 缩略图尺寸规格

| 标识       | 尺寸      | 对应视图模式       |
| ---------- | --------- | ------------------ |
| xs         | 32 x 32   | 小图标视图         |
| sm         | 64 x 64   | 中等图标视图       |
| md         | 128 x 128 | 大图标视图         |
| lg         | 256 x 256 | 超大图标视图       |

#### 4.4.4 缓存目录结构

```
{app_data_dir}/thumbnails/
├── {file_content_hash}/
│   ├── xs.webp       # 32x32
│   ├── sm.webp       # 64x64
│   ├── md.webp       # 128x128
│   └── lg.webp       # 256x256
```

使用文件的 `content_hash` 作为缓存目录名，确保文件内容变更后自动失效旧缩略图。

#### 4.4.5 生成流程

```mermaid
flowchart TD
    Request["请求缩略图<br/>(file_id, size)"] --> QueryDB["查询文件记录<br/>获取 content_hash"]
    QueryDB --> CheckCache{"缓存目录中<br/>存在对应尺寸?"}
    CheckCache -->|"是"| ReturnCached["返回缓存路径"]
    CheckCache -->|"否"| CheckType{"媒体类型?"}
    CheckType -->|"image"| GenImage["image crate 缩放"]
    CheckType -->|"video"| GenVideo["ffmpeg 提取帧 → 缩放"]
    CheckType -->|"audio"| GenAudio["返回预置占位图"]
    GenImage --> Save["保存到缓存目录"]
    GenVideo --> Save
    Save --> UpdateDB["更新 files.thumbnail_path"]
    UpdateDB --> ReturnPath["返回缩略图路径"]
    GenAudio --> ReturnPath
```

### 4.5 数据库模块 (db_manager)

#### 4.5.1 职责

- 管理 SQLite 连接池
- 执行数据库迁移
- 提供类型安全的 Repository 方法

#### 4.5.2 连接管理

- 使用 `rusqlite` 创建连接，配合 `r2d2` 连接池或 `tokio` 异步包装
- 数据库文件位于 `{app_data_dir}/mora.db`
- 启动时自动执行未完成的迁移脚本（`db/migrations/` 目录下按版本号排列）

#### 4.5.3 迁移策略

```
migrations/
├── 001_init.sql          # 初始表结构
├── 002_add_indexes.sql   # 追加索引
└── ...
```

使用 `app_settings` 表中 `db_version` 键追踪当前数据库版本。启动时对比版本号，顺序执行新迁移。

---

## 5. Tauri Command 接口定义

所有 Tauri Command 使用统一的 Result 返回格式：

```rust
#[derive(Serialize)]
pub struct CommandResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}
```

### 5.1 文件夹管理命令

| 命令名                    | 参数                                       | 返回类型                    | 说明               |
| ------------------------- | ------------------------------------------ | --------------------------- | ------------------ |
| `get_folder_tree`         | -                                          | `Vec<FolderNode>`           | 获取完整文件夹树   |
| `get_folder_children`     | `folder_id: String`                        | `Vec<FolderNode>`           | 获取子文件夹列表   |
| `create_folder`           | `parent_id: Option<String>, name: String`  | `FolderNode`                | 创建文件夹         |
| `rename_folder`           | `folder_id: String, new_name: String`      | `FolderNode`                | 重命名文件夹       |
| `move_folder`             | `folder_id: String, new_parent_id: String` | `FolderNode`                | 移动文件夹         |
| `copy_folder`             | `folder_id: String, target_id: String`     | `FolderNode`                | 复制文件夹         |
| `delete_folder`           | `folder_id: String`                        | `()`                        | 删除文件夹（级联） |
| `get_favorites`           | -                                          | `Vec<FavoriteItem>`         | 获取收藏列表       |
| `add_favorite`            | `folder_id: String`                        | `FavoriteItem`              | 添加收藏           |
| `remove_favorite`         | `folder_id: String`                        | `()`                        | 取消收藏           |
| `get_recent_folders`      | -                                          | `Vec<RecentFolderItem>`     | 获取最近使用列表   |
| `record_folder_access`    | `folder_id: String`                        | `()`                        | 记录文件夹访问     |

### 5.2 文件操作命令

| 命令名                    | 参数                                               | 返回类型                    | 说明                |
| ------------------------- | -------------------------------------------------- | --------------------------- | ------------------- |
| `list_files`              | `folder_id: String`                                | `Vec<FileItem>`             | 列出文件夹内的文件  |
| `rename_file`             | `file_id: String, new_name: String`                | `FileItem`                  | 重命名文件          |
| `move_files`              | `file_ids: Vec<String>, target_folder_id: String`  | `Vec<FileItem>`             | 批量移动文件        |
| `copy_files`              | `file_ids: Vec<String>, target_folder_id: String`  | `Vec<FileItem>`             | 批量复制文件        |
| `delete_files`            | `file_ids: Vec<String>`                            | `()`                        | 批量删除文件        |
| `get_file_info`           | `file_id: String`                                  | `FileDetail`                | 获取文件详细信息    |

### 5.3 缩略图命令

| 命令名                    | 参数                                               | 返回类型                    | 说明                     |
| ------------------------- | -------------------------------------------------- | --------------------------- | ------------------------ |
| `get_thumbnail`           | `file_id: String, size: ThumbnailSize`             | `String` (路径)             | 获取缩略图路径           |
| `batch_get_thumbnails`    | `file_ids: Vec<String>, size: ThumbnailSize`       | `HashMap<String, String>`   | 批量获取缩略图路径       |
| `clear_thumbnail_cache`   | -                                                  | `()`                        | 清除缩略图缓存           |

### 5.4 存储配置命令

| 命令名                    | 参数                                                                              | 返回类型               | 说明                |
| ------------------------- | --------------------------------------------------------------------------------- | ---------------------- | ------------------- |
| `get_storage_configs`     | -                                                                                 | `Vec<StorageConfig>`   | 获取所有存储配置    |
| `save_storage_config`     | `config: StorageConfigInput`                                                      | `StorageConfig`        | 保存存储配置        |
| `delete_storage_config`   | `config_id: String`                                                               | `()`                   | 删除存储配置        |
| `test_connection`         | `config: StorageConfigInput`                                                      | `ConnectionTestResult` | 测试连接            |
| `set_active_config`       | `config_id: String`                                                               | `()`                   | 设置活动配置        |

### 5.5 同步命令

| 命令名                    | 参数                                               | 返回类型               | 说明                |
| ------------------------- | -------------------------------------------------- | ---------------------- | ------------------- |
| `get_sync_status`         | -                                                  | `SyncState`            | 获取当前同步状态    |
| `set_sync_mode`           | `mode: SyncMode`                                   | `()`                   | 设置同步模式        |
| `trigger_sync`            | -                                                  | `()`                   | 手动触发同步        |
| `get_sync_progress`       | -                                                  | `SyncProgress`         | 获取同步进度        |
| `resolve_conflict`        | `file_id: String, resolution: ConflictResolution`  | `()`                   | 解决同步冲突        |
| `get_conflicts`           | -                                                  | `Vec<ConflictItem>`    | 获取所有冲突文件    |

### 5.6 设置命令

| 命令名                    | 参数                                    | 返回类型               | 说明                |
| ------------------------- | --------------------------------------- | ---------------------- | ------------------- |
| `get_setting`             | `key: String`                           | `String` (JSON)        | 获取设置项          |
| `set_setting`             | `key: String, value: String`            | `()`                   | 更新设置项          |

---

## 6. 前端设计

### 6.1 页面结构

```mermaid
graph TB
    subgraph App["App 根组件"]
        direction TB

        subgraph Toolbar["Toolbar 工具栏"]
            direction LR
            SyncBtn["SyncButton<br/>同步按钮"]
            Bread["Breadcrumb<br/>路径面包屑"]
            ViewSw["ViewSwitcher<br/>视图切换"]
            Search["SearchInput<br/>搜索框"]
        end

        subgraph MainArea["主体区域 (flex row)"]
            direction LR
            subgraph SB["Sidebar 侧边栏 (240px)"]
                direction TB
                FavSection["Favorites 收藏夹"]
                RecSection["RecentFolders 最近使用"]
                TreeSection["FolderTree 文件夹树"]
                SettingsBtn["设置入口 (齿轮图标)"]
            end
            subgraph CA["ContentArea 内容区域 (flex-1)"]
                direction TB
                GridOrList["GridView / ListView<br/>(根据 viewMode 切换)"]
                subgraph MediaItem["MediaItem 媒体项"]
                    Thumb["缩略图"]
                    FileName["文件名"]
                end
            end
        end

        subgraph StatusBar["StatusBar 状态栏"]
            FileCount["文件数量"]
            SyncProg["同步进度"]
        end
    end
```

### 6.2 状态管理

#### 6.2.1 Store 划分

```mermaid
graph LR
    subgraph Stores
        FS["folderStore<br/>- folderTree<br/>- currentFolder<br/>- favorites<br/>- recentFolders"]
        FIS["fileStore<br/>- files<br/>- selectedIds<br/>- viewMode"]
        SS["syncStore<br/>- syncState<br/>- syncMode<br/>- conflicts"]
        SES["settingsStore<br/>- language<br/>- storageConfig"]
    end
```

#### 6.2.2 folderStore

```typescript
interface FolderStore {
  // 状态
  folderTree: FolderNode[];
  currentFolderId: string | null;
  favorites: FavoriteItem[];
  recentFolders: RecentFolderItem[];
  expandedFolderIds: Set<string>;

  // 动作
  loadFolderTree: () => Promise<void>;
  selectFolder: (folderId: string) => Promise<void>;
  createFolder: (parentId: string | null, name: string) => Promise<void>;
  renameFolder: (folderId: string, newName: string) => Promise<void>;
  moveFolder: (folderId: string, newParentId: string) => Promise<void>;
  copyFolder: (folderId: string, targetId: string) => Promise<void>;
  deleteFolder: (folderId: string) => Promise<void>;
  toggleExpand: (folderId: string) => void;
  addFavorite: (folderId: string) => Promise<void>;
  removeFavorite: (folderId: string) => Promise<void>;
}
```

#### 6.2.3 fileStore

```typescript
interface FileStore {
  // 状态
  files: FileItem[];
  selectedFileIds: Set<string>;
  viewMode: 'xl' | 'lg' | 'md' | 'sm';
  isLoading: boolean;

  // 动作
  loadFiles: (folderId: string) => Promise<void>;
  selectFile: (fileId: string, multi: boolean) => void;
  selectRange: (fileId: string) => void;
  selectAll: () => void;
  clearSelection: () => void;
  renameFile: (fileId: string, newName: string) => Promise<void>;
  moveFiles: (fileIds: string[], targetFolderId: string) => Promise<void>;
  copyFiles: (fileIds: string[], targetFolderId: string) => Promise<void>;
  deleteFiles: (fileIds: string[]) => Promise<void>;
  setViewMode: (mode: 'xl' | 'lg' | 'md' | 'sm') => void;
}
```

### 6.3 交互规格

#### 6.3.1 多选行为

| 操作                          | 行为                                  |
| ----------------------------- | ------------------------------------- |
| 单击                          | 清除已有选择，选中当前项              |
| Ctrl/Cmd + 单击               | 切换当前项的选中状态（追加/取消选中） |
| Shift + 单击                  | 从最后一个选中项到当前项范围全选      |
| Ctrl/Cmd + A                  | 全选当前文件夹内所有文件              |
| 点击空白区域                  | 清除所有选择                          |

#### 6.3.2 拖放行为

```mermaid
sequenceDiagram
    participant User as 用户
    participant Item as MediaItem
    participant Tree as FolderTree

    User->>Item: 开始拖拽（选中项）
    Item->>Item: 设置拖拽数据 (fileIds[])
    Item->>Item: 显示拖拽预览 (N 个文件)
    User->>Tree: 拖拽到目标文件夹上方
    Tree->>Tree: 高亮目标文件夹
    User->>Tree: 释放
    Tree->>Tree: 校验：目标不是文件的当前所在文件夹
    Tree->>Store: moveFiles(fileIds, targetFolderId)
    Store->>Backend: invoke("move_files", ...)
    Backend-->>Store: 操作结果
    Store->>Store: 更新文件列表
```

#### 6.3.3 右键上下文菜单

**文件右键菜单：**

| 菜单项     | 快捷键       | 条件             |
| ---------- | ------------ | ---------------- |
| 重命名     | F2           | 单选时可用       |
| 复制       | Ctrl/Cmd+C   | 始终可用         |
| 移动到...  | -            | 始终可用         |
| 删除       | Delete       | 始终可用         |

**文件夹右键菜单：**

| 菜单项       | 快捷键       | 条件             |
| ------------ | ------------ | ---------------- |
| 新建子文件夹 | -            | 始终可用         |
| 重命名       | F2           | 始终可用         |
| 复制         | Ctrl/Cmd+C   | 始终可用         |
| 移动到...    | -            | 始终可用         |
| 添加到收藏   | -            | 未收藏时显示     |
| 取消收藏     | -            | 已收藏时显示     |
| 删除         | Delete       | 始终可用         |

### 6.4 视图模式规格

| 模式标识 | 缩略图尺寸  | 布局方式                  | 每行显示数量               |
| -------- | ----------- | ------------------------- | -------------------------- |
| xl       | 256 x 256   | CSS Grid, 自适应列数      | 根据容器宽度自动计算       |
| lg       | 128 x 128   | CSS Grid, 自适应列数      | 根据容器宽度自动计算       |
| md       | 64 x 64     | CSS Grid, 自适应列数      | 根据容器宽度自动计算       |
| sm       | 32 x 32     | 列表 (每行一项)           | 1                          |

Grid 列数自适应规则：`grid-template-columns: repeat(auto-fill, minmax({size + gap}px, 1fr))`

---

## 7. 同步引擎设计

### 7.1 自动同步流程

```mermaid
sequenceDiagram
    participant FSWatch as 文件系统监听
    participant Timer as 轮询定时器
    participant Engine as SyncEngine
    participant SC as StorageConnector
    participant DB as SQLite

    Note over FSWatch,Timer: 自动同步模式激活

    par 本地变更监听
        FSWatch->>Engine: 文件创建/修改/删除事件
        Engine->>Engine: 防抖处理 (500ms)
        Engine->>DB: 更新文件记录<br/>sync_status = pending
    and 远端变更轮询
        Timer->>Engine: 定时触发 (默认 30s)
        Engine->>SC: list_objects(prefix)
        SC-->>Engine: 远端文件列表
        Engine->>DB: 查询本地文件列表
        Engine->>Engine: 差异比对
    end

    Engine->>Engine: 合并待同步队列
    Engine->>Engine: 按优先级排序<br/>(删除 > 上传 > 下载)

    loop 处理同步队列
        Engine->>SC: 执行上传/下载/删除
        SC-->>Engine: 操作结果
        Engine->>DB: 更新 sync_status
        Engine-->>UI: 事件通知 (tauri::emit)
    end
```

### 7.2 手动同步流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant FE as 前端
    participant Engine as SyncEngine
    participant SC as StorageConnector
    participant DB as SQLite

    User->>FE: 点击"同步"按钮
    FE->>Engine: trigger_sync()
    Engine->>Engine: 获取锁，防止并发同步
    Engine->>DB: 查询所有本地文件 (path, hash, mtime)
    Engine->>SC: list_objects("") 获取全量远端列表
    SC-->>Engine: 远端文件清单
    Engine->>Engine: 执行差异比对算法
    Engine-->>FE: emit("sync:progress", { total, completed: 0 })

    loop 处理每个差异项
        Engine->>SC: upload/download/delete
        SC-->>Engine: 结果
        Engine->>DB: 更新记录
        Engine-->>FE: emit("sync:progress", { total, completed: N })
    end

    Engine-->>FE: emit("sync:complete")
    FE->>User: 显示同步完成
```

### 7.3 冲突处理流程

```mermaid
sequenceDiagram
    participant Engine as SyncEngine
    participant DB as SQLite
    participant FE as 前端
    participant User as 用户

    Engine->>Engine: 检测到文件冲突<br/>(两端 hash 不同，时间差 < 2s)
    Engine->>DB: INSERT sync_records (status=conflict)
    Engine->>DB: UPDATE files SET sync_status='conflict'
    Engine-->>FE: emit("sync:conflict", conflictInfo)
    FE->>User: 弹出冲突对话框<br/>显示本地 vs 远端信息

    alt 保留本地版本
        User->>FE: 选择"保留本地"
        FE->>Engine: resolve_conflict(file_id, KeepLocal)
        Engine->>SC: upload(local_file) 覆盖远端
    else 保留远端版本
        User->>FE: 选择"保留远端"
        FE->>Engine: resolve_conflict(file_id, KeepRemote)
        Engine->>SC: download(remote_file) 覆盖本地
    else 两者都保留
        User->>FE: 选择"两者都保留"
        FE->>Engine: resolve_conflict(file_id, KeepBoth)
        Engine->>Engine: 远端文件重命名为<br/>name_conflict_{timestamp}.ext
        Engine->>SC: download(remote_renamed)
        Engine->>SC: upload(local_file)
    end

    Engine->>DB: UPDATE files SET sync_status='synced'
    Engine->>DB: UPDATE sync_records SET status='completed'
```

### 7.4 断网续传策略

```mermaid
flowchart TD
    Start["开始同步操作"] --> CheckNet{"网络可用?"}
    CheckNet -->|"是"| Execute["执行同步"]
    CheckNet -->|"否"| Queue["将任务加入离线队列<br/>持久化到 sync_records"]
    Queue --> Wait["进入离线浏览模式"]
    Wait --> NetRestore["网络恢复<br/>(定时检测)"]
    NetRestore --> Replay["按顺序重放离线队列"]
    Replay --> CheckConflict{"有新冲突?"}
    CheckConflict -->|"是"| HandleConflict["触发冲突处理"]
    CheckConflict -->|"否"| Done["队列清空，恢复正常同步"]
    Execute --> Done
```

---

## 8. 缩略图生成设计

### 8.1 异步生成架构

```mermaid
flowchart TD
    subgraph 前端
        UI["ContentArea 请求缩略图"]
    end

    subgraph Rust核心
        Cmd["batch_get_thumbnails command"]
        Queue["缩略图任务队列<br/>(bounded channel)"]
        Pool["工作线程池<br/>(4 threads)"]
        Cache["磁盘缓存查询"]
    end

    UI -->|"invoke batch_get_thumbnails"| Cmd
    Cmd --> Cache
    Cache -->|"缓存命中"| Cmd
    Cache -->|"缓存未命中"| Queue
    Queue --> Pool
    Pool -->|"生成完成"| Cmd
    Cmd -->|"返回路径 Map"| UI
```

### 8.2 缓存淘汰策略

- 缓存上限：默认 500MB（可通过 `thumbnail_cache_max_mb` 配置）
- 淘汰算法：LRU（基于文件访问时间）
- 淘汰触发：每次启动时检查，超限则删除最久未访问的缓存目录，直到低于阈值的 80%
- 对应数据库中已删除文件的缩略图缓存，在同步完成后立即清理

### 8.3 视频缩略图提取

```bash
# ffmpeg 关键帧提取命令模板
ffmpeg -i {input_path} -ss 00:00:01 -vframes 1 -q:v 2 {output_path}
```

- 提取视频第 1 秒的帧作为缩略图原图
- 若视频不足 1 秒，提取第 0 秒（首帧）
- ffmpeg 不存在时，回退到预置的视频占位图

---

## 9. 安全设计

### 9.1 凭证加密方案

```mermaid
flowchart TD
    Input["用户输入凭证<br/>endpoint, access_key,<br/>secret_key, bucket"]
    --> DeriveKey["派生加密密钥<br/>PBKDF2(machine_id + app_salt, 100000 iterations)"]
    --> Encrypt["AES-256-GCM 加密"]
    --> Store["存储到 SQLite<br/>storage_configs 表"]

    Read["读取凭证"] --> Load["从 SQLite 加载密文"]
    --> Decrypt["AES-256-GCM 解密<br/>使用相同派生密钥"]
    --> Use["使用明文凭证创建 S3 客户端"]
```

#### 9.1.1 密钥派生

- 使用 `PBKDF2-HMAC-SHA256`，迭代 100,000 次
- Salt = 机器唯一标识符（Windows: `MachineGuid`，macOS: `IOPlatformSerialNumber`） + 固定应用 salt
- 派生 256-bit 密钥用于 AES-256-GCM

#### 9.1.2 加密存储字段

`storage_configs` 表中以下字段存储密文（Base64 编码）：
- `endpoint`
- `access_key`
- `secret_key`
- `bucket`

每个字段独立加密，包含各自的 nonce（96-bit，随机生成，前缀拼接在密文中）。

### 9.2 安全约束

| 约束项                 | 措施                                                              |
| ---------------------- | ----------------------------------------------------------------- |
| 凭证不落明文磁盘       | 所有敏感字段 AES-256-GCM 加密后才写入 SQLite                     |
| 内存中最小化凭证暴露   | 解密后的凭证仅在 S3 client 初始化时使用，不缓存明文              |
| 传输安全               | 所有对象存储请求强制 HTTPS                                       |
| 文件路径校验           | 所有用户输入的路径做路径遍历（path traversal）检查                |
| WebView CSP            | 配置严格的 Content-Security-Policy，禁止加载外部脚本             |

---

## 10. 错误处理

### 10.1 统一错误类型

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MoraError {
    // 文件系统错误
    #[error("文件系统错误: {0}")]
    FileSystem(#[from] std::io::Error),

    // 数据库错误
    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    // 存储连接错误
    #[error("对象存储错误: {0}")]
    Storage(String),

    // 同步错误
    #[error("同步错误: {0}")]
    Sync(String),

    // 缩略图生成错误
    #[error("缩略图错误: {0}")]
    Thumbnail(String),

    // 加密/解密错误
    #[error("加密错误: {0}")]
    Crypto(String),

    // 参数校验错误
    #[error("参数无效: {0}")]
    Validation(String),

    // 资源不存在
    #[error("资源不存在: {0}")]
    NotFound(String),

    // 冲突
    #[error("操作冲突: {0}")]
    Conflict(String),
}

// 实现 Serialize 以便通过 Tauri command 返回给前端
impl serde::Serialize for MoraError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where S: serde::Serializer {
        serializer.serialize_str(&self.to_string())
    }
}
```

### 10.2 前端错误处理策略

| 错误类型               | 前端处理方式                                           |
| ---------------------- | ------------------------------------------------------ |
| Validation             | 表单字段旁显示行内错误提示                             |
| NotFound               | Toast 通知 + 自动刷新列表                              |
| Storage (连接失败)     | Toast 通知 + 建议检查网络或配置                        |
| Sync (同步失败)        | 状态栏显示错误图标，点击查看详情                       |
| Conflict               | 弹出冲突对话框                                         |
| FileSystem             | Toast 通知 + 日志记录                                  |
| 其他未知错误           | 通用错误 Toast + 日志记录                              |

---

## 11. 性能设计

### 11.1 虚拟滚动

当文件数量超过可视区域容量时，内容区域使用虚拟滚动（Virtual Scrolling）渲染：

- 仅渲染可视区域内的 DOM 节点 + 上下各 2 行缓冲区
- 使用 `react-virtual` 或等价库实现
- 滚动时动态计算可见范围，按需请求缩略图

### 11.2 缩略图懒加载

```mermaid
sequenceDiagram
    participant Viewport as 可视区域
    participant Observer as IntersectionObserver
    participant Component as MediaItem
    participant Backend as Rust Backend

    Viewport->>Observer: 元素进入可视区域
    Observer->>Component: isVisible = true
    Component->>Backend: get_thumbnail(file_id, size)
    Backend-->>Component: 缩略图路径
    Component->>Component: 渲染缩略图<br/>(convertFileSrc)
    Note over Component: 离开可视区域后<br/>保留已加载的缩略图
```

### 11.3 数据库查询优化

| 场景                      | 优化措施                                          |
| ------------------------- | ------------------------------------------------- |
| 文件列表加载              | `files` 表按 `folder_id` 索引，分页查询           |
| 文件夹树构建              | 单次查询所有 folders，在内存中构建树              |
| 同步状态查询              | `sync_status` 索引，快速筛选 pending/conflict     |
| 哈希比对                  | `content_hash` 索引，O(1) 查找                    |

### 11.4 同步性能

| 参数                       | 默认值     | 说明                               |
| -------------------------- | ---------- | ---------------------------------- |
| 并发上传数                 | 4          | 同时上传的文件数                   |
| 并发下载数                 | 4          | 同时下载的文件数                   |
| 分片大小                   | 5 MB       | 分片上传的每片大小                 |
| 分片并发数                 | 4          | 单个大文件的分片并发数             |
| fs watch 防抖间隔          | 500 ms     | 文件系统事件防抖                   |
| 远端轮询间隔               | 30 s       | 自动同步模式下轮询间隔             |
| 重试次数                   | 3          | 上传/下载失败重试次数              |
| 重试退避                   | 指数退避   | 1s → 2s → 4s                      |

---

## 12. 国际化设计

### 12.1 架构

- 前端：`i18next` + `react-i18next`
- 语言文件：`src/i18n/zh-CN.json`、`src/i18n/en-US.json`
- 默认语言：跟随系统语言，可在设置中手动切换
- Rust 侧错误消息使用英文 key，由前端负责翻译展示

### 12.2 语言文件结构

```json
{
  "sidebar": {
    "favorites": "收藏夹",
    "recent": "最近使用",
    "folders": "文件夹"
  },
  "toolbar": {
    "sync": "同步",
    "syncing": "同步中...",
    "synced": "已同步",
    "view_xl": "超大图标",
    "view_lg": "大图标",
    "view_md": "中等图标",
    "view_sm": "小图标"
  },
  "folder": {
    "create": "新建文件夹",
    "rename": "重命名",
    "copy": "复制",
    "move": "移动到...",
    "delete": "删除",
    "add_favorite": "添加到收藏",
    "remove_favorite": "取消收藏"
  },
  "file": {
    "rename": "重命名",
    "copy": "复制",
    "move": "移动到...",
    "delete": "删除"
  },
  "dialog": {
    "confirm_delete": "确定要删除"{name}"吗？此操作不可撤销。",
    "conflict_title": "文件冲突",
    "conflict_message": "文件"{name}"在多个设备上被修改，请选择保留哪个版本：",
    "keep_local": "保留本地版本",
    "keep_remote": "保留远端版本",
    "keep_both": "两者都保留"
  },
  "status": {
    "file_count": "{count} 个文件",
    "sync_progress": "正在同步 {completed}/{total}"
  },
  "storage": {
    "title": "对象存储配置",
    "provider": "服务商",
    "endpoint": "Endpoint",
    "access_key": "Access Key",
    "secret_key": "Secret Key",
    "bucket": "Bucket",
    "region": "区域",
    "test_connection": "测试连接",
    "connection_success": "连接成功",
    "connection_failed": "连接失败：{error}"
  },
  "error": {
    "generic": "操作失败，请重试",
    "network": "网络不可用，已切换到离线模式",
    "storage_auth": "存储凭证无效，请检查配置"
  }
}
```

---

## 13. 测试策略

### 13.1 测试分层

```mermaid
pyramid
    title 测试金字塔
    "E2E 测试" : 10
    "集成测试" : 30
    "单元测试" : 60
```

### 13.2 各层测试计划

#### 单元测试 (Rust)

| 模块               | 测试要点                                                  |
| ------------------ | --------------------------------------------------------- |
| folder_manager     | 路径拼接、循环引用检测、名称合法性校验                    |
| sync_engine        | 差异比对算法、冲突检测逻辑、状态机转换                    |
| storage_connector  | 请求构造、分片计算、重试逻辑                              |
| thumbnail_gen      | 图片缩放比例、缓存命中/未命中、缓存淘汰                  |
| crypto             | 加密/解密一致性、不同密钥产生不同密文                     |
| db/repository      | CRUD 操作、级联删除、约束校验                             |

#### 集成测试

| 场景                    | 测试要点                                                     |
| ----------------------- | ------------------------------------------------------------ |
| 文件夹 CRUD             | 创建 → 重命名 → 移动 → 复制 → 删除 全流程                   |
| 文件同步                | 本地新增 → 上传 → 另一端下载 → 验证一致性                    |
| 冲突处理                | 模拟两端修改同一文件 → 检测冲突 → 三种解决方式均验证         |
| 存储连接                | 使用 MinIO 本地 S3 兼容服务进行端到端测试                    |
| 大文件分片              | 上传 > 5MB 文件 → 验证分片上传 → 下载后 hash 一致           |
| 断网恢复                | 同步中断网 → 任务入离线队列 → 恢复网络 → 续传成功           |

#### E2E 测试

| 场景                    | 工具               | 测试要点                                         |
| ----------------------- | ------------------ | ------------------------------------------------ |
| 主流程                  | Tauri + WebDriver  | 创建文件夹 → 拖入文件 → 切换视图 → 同步 → 验证  |
| 多选拖放                | Tauri + WebDriver  | 多选文件 → 拖到目标文件夹 → 验证文件列表更新     |
| 存储配置                | Tauri + WebDriver  | 输入凭证 → 测试连接 → 保存 → 同步                |

---

## 14. 附录

### 14.1 支持的媒体类型与 MIME 映射

| 扩展名 | MIME Type             | 类别   |
| ------ | --------------------- | ------ |
| .jpg   | image/jpeg            | image  |
| .jpeg  | image/jpeg            | image  |
| .png   | image/png             | image  |
| .gif   | image/gif             | image  |
| .bmp   | image/bmp             | image  |
| .webp  | image/webp            | image  |
| .svg   | image/svg+xml         | image  |
| .heic  | image/heic            | image  |
| .mp4   | video/mp4             | video  |
| .mov   | video/quicktime       | video  |
| .avi   | video/x-msvideo       | video  |
| .mkv   | video/x-matroska      | video  |
| .webm  | video/webm            | video  |
| .mp3   | audio/mpeg            | audio  |
| .wav   | audio/wav             | audio  |
| .flac  | audio/flac            | audio  |
| .aac   | audio/aac             | audio  |
| .ogg   | audio/ogg             | audio  |

### 14.2 应用设置键定义

| Key                        | 类型     | 默认值    | 说明                         |
| -------------------------- | -------- | --------- | ---------------------------- |
| `sync_mode`                | string   | `"auto"`  | 同步模式: auto / manual      |
| `sync_interval_seconds`    | number   | `30`      | 自动同步轮询间隔（秒）      |
| `view_mode`                | string   | `"lg"`    | 视图模式: xl / lg / md / sm  |
| `language`                 | string   | `"zh-CN"` | 界面语言: zh-CN / en-US      |
| `thumbnail_cache_max_mb`   | number   | `500`     | 缩略图缓存上限（MB）        |
| `db_version`               | number   | `1`       | 数据库迁移版本号             |

### 14.3 Tauri 事件列表

前端通过 `listen()` 监听以下 Rust 侧发出的事件：

| 事件名               | Payload 类型         | 说明                       |
| -------------------- | -------------------- | -------------------------- |
| `sync:started`       | `{}`                 | 同步开始                   |
| `sync:progress`      | `SyncProgress`       | 同步进度更新               |
| `sync:complete`      | `{}`                 | 同步完成                   |
| `sync:error`         | `{ message: string }`| 同步出错                   |
| `sync:conflict`      | `ConflictItem`       | 发现同步冲突               |
| `fs:changed`         | `{ path: string }`   | 本地文件系统变更           |

### 14.4 Tauri 权限能力 (Capabilities)

`src-tauri/capabilities/` 下需声明的权限：

| 权限                  | 说明                                    |
| --------------------- | --------------------------------------- |
| `fs:read`             | 读取本地文件系统                        |
| `fs:write`            | 写入本地文件系统                        |
| `path:default`        | 获取应用数据目录等标准路径              |
| `shell:open`          | 调用系统默认程序打开文件                |
| `dialog:open`         | 系统文件选择对话框                      |
| `dialog:message`      | 系统消息对话框                          |
| `http:default`        | HTTP 请求（对象存储 API）               |
| `notification:default`| 系统通知（同步完成等）                  |
