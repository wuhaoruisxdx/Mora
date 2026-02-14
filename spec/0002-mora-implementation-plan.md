# Mora 实施计划 (Implementation Plan)

| 字段       | 内容                              |
| ---------- | --------------------------------- |
| 产品名称   | Mora                              |
| 版本       | 1.0                               |
| 日期       | 2026-02-12                        |
| 关联 Spec  | spec/0001-mora-spec.md            |
| 关联 PRD   | spec/0001-mora-prd.md             |

---

## 目录

1. [实施总览](#1-实施总览)
2. [Phase 0 — 项目初始化](#2-phase-0--项目初始化)
3. [Phase 1 — Rust 基础设施层](#3-phase-1--rust-基础设施层)
4. [Phase 2 — 文件夹管理（后端 + 前端）](#4-phase-2--文件夹管理后端--前端)
5. [Phase 3 — 文件展示与操作](#5-phase-3--文件展示与操作)
6. [Phase 4 — 对象存储与同步引擎](#6-phase-4--对象存储与同步引擎)
7. [Phase 5 — 高级功能与打磨](#7-phase-5--高级功能与打磨)
8. [Phase 6 — 测试、优化与发布](#8-phase-6--测试优化与发布)
9. [依赖关系总览](#9-依赖关系总览)
10. [风险与缓解](#10-风险与缓解)

---

## 1. 实施总览

### 1.1 Phase 全景

```mermaid
graph LR
    P0["Phase 0<br/>项目初始化"]
    P1["Phase 1<br/>Rust 基础设施层"]
    P2["Phase 2<br/>文件夹管理"]
    P3["Phase 3<br/>文件展示与操作"]
    P4["Phase 4<br/>对象存储与同步"]
    P5["Phase 5<br/>高级功能与打磨"]
    P6["Phase 6<br/>测试、优化与发布"]

    P0 --> P1 --> P2 --> P3
    P1 --> P4
    P3 --> P5
    P4 --> P5
    P5 --> P6
```

### 1.2 任务编号约定

`T-{Phase}.{序号}` — 例如 `T-1.3` 表示 Phase 1 第 3 个任务。

### 1.3 优先级定义

| 标记 | 含义                                       |
| ---- | ------------------------------------------ |
| P0   | 阻塞后续任务，必须按序完成                 |
| P1   | 同 Phase 内可并行，但须在 Phase 结束前完成 |
| P2   | 可延迟到下一 Phase 补充，不影响主线        |

---

## 2. Phase 0 — 项目初始化

> 目标：搭建可编译运行的 Tauri 2 + React + TypeScript 项目骨架，配置 CI 与代码规范。

### 任务清单

| ID    | 任务                            | 优先级 | 产出物                                                        | 验收标准                                                    |
| ----- | ------------------------------- | ------ | ------------------------------------------------------------- | ----------------------------------------------------------- |
| T-0.1 | 初始化 Tauri 2 项目             | P0     | `mora/` 根目录，含 `src-tauri/` 与 `src/`                    | `cargo tauri dev` 可启动空窗口                              |
| T-0.2 | 配置前端工具链                  | P0     | `vite.config.ts`, `tsconfig.json`, `tailwind.config.js`       | `npm run dev` 可启动前端 dev server                         |
| T-0.3 | 创建项目目录结构                | P0     | 按 Spec §2 创建全部空目录与 `mod.rs` 占位文件                | 目录结构与 Spec §2 一致                                     |
| T-0.4 | 配置 Rust 依赖                  | P0     | `Cargo.toml` 添加所有 Spec §1.3 列出的 crate                 | `cargo check` 通过                                          |
| T-0.5 | 配置前端依赖                    | P0     | `package.json` 添加 React, Zustand, i18next, TailwindCSS 等  | `npm install && npm run build` 通过                         |
| T-0.6 | 配置 Tauri 2 Capabilities       | P1     | `src-tauri/capabilities/default.json`                         | 按 Spec §14.4 声明全部权限                                  |
| T-0.7 | 配置 ESLint + Prettier          | P2     | `.eslintrc.js`, `.prettierrc`                                 | `npm run lint` 无报错                                       |
| T-0.8 | 配置 Rust clippy + rustfmt      | P2     | `rustfmt.toml`, CI clippy step                                | `cargo clippy` 无 warning                                   |
| T-0.9 | 配置 GitHub Actions CI          | P2     | `.github/workflows/ci.yml`                                    | Push 触发：cargo check + clippy + npm build                 |

### T-0.1 详细步骤

```bash
# 1. 使用 Tauri CLI 创建项目
npm create tauri-app@latest mora -- --template react-ts

# 2. 进入项目目录
cd mora

# 3. 验证
cargo tauri dev
```

### T-0.4 Cargo.toml 依赖清单

```toml
[dependencies]
tauri = { version = "2", features = ["devtools"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
uuid = { version = "1", features = ["v4"] }
rust-s3 = "0.34"
notify = "6"
image = "0.25"
sha2 = "0.10"
aes-gcm = "0.10"
ring = "0.17"
base64 = "0.22"
thiserror = "1"
tokio = { version = "1", features = ["full"] }
async-trait = "0.1"
chrono = "0.4"
log = "0.4"
env_logger = "0.11"
```

---

## 3. Phase 1 — Rust 基础设施层

> 目标：完成数据库、错误体系、加密服务、公共类型 — 为后续所有模块提供底层支撑。

### 依赖关系

```mermaid
graph TD
    T1_1["T-1.1 统一错误类型"]
    T1_2["T-1.2 公共类型定义"]
    T1_3["T-1.3 数据库初始化与迁移"]
    T1_4["T-1.4 Repository 层"]
    T1_5["T-1.5 加密服务"]
    T1_6["T-1.6 Tauri State 注册"]

    T1_1 --> T1_3
    T1_1 --> T1_4
    T1_1 --> T1_5
    T1_2 --> T1_4
    T1_3 --> T1_4
    T1_4 --> T1_6
    T1_5 --> T1_6
```

### 任务清单

| ID    | 任务                        | 优先级 | 文件                                   | 验收标准                                                   |
| ----- | --------------------------- | ------ | -------------------------------------- | ---------------------------------------------------------- |
| T-1.1 | 实现统一错误类型            | P0     | `src-tauri/src/errors.rs`              | 按 Spec §10.1 定义 `MoraError` 枚举，实现 Serialize       |
| T-1.2 | 定义公共类型                | P0     | `src-tauri/src/types.rs`               | 包含 SyncStatus, SyncMode, SyncState, ThumbnailSize 等    |
| T-1.3 | 数据库初始化与迁移          | P0     | `src-tauri/src/db/mod.rs`, `migrations/001_init.sql` | 启动时创建 `mora.db`，执行 DDL，所有表创建成功    |
| T-1.4 | Repository CRUD 方法        | P0     | `src-tauri/src/db/repository.rs`       | folders/files/favorites/recent_folders/storage_configs/sync_records/app_settings 全部表的增删改查 |
| T-1.5 | 加密服务                    | P0     | `src-tauri/src/services/crypto.rs`     | PBKDF2 密钥派生 + AES-256-GCM 加解密，按 Spec §9.1 实现   |
| T-1.6 | Tauri State 注册            | P0     | `src-tauri/src/main.rs`, `lib.rs`      | DB 连接池和 AppState 注册到 Tauri managed state            |

### T-1.1 实现细节

```rust
// src-tauri/src/errors.rs
// 按 Spec §10.1 完整实现 MoraError 枚举
// 变体: FileSystem, Database, Storage, Sync, Thumbnail, Crypto, Validation, NotFound, Conflict
// 实现 thiserror::Error + serde::Serialize
```

### T-1.3 实现细节

```rust
// src-tauri/src/db/mod.rs

pub struct Database {
    pool: Pool<SqliteConnectionManager>,
}

impl Database {
    /// 初始化数据库连接池，执行迁移
    pub fn init(app_data_dir: &Path) -> Result<Self, MoraError> {
        // 1. 创建/打开 {app_data_dir}/mora.db
        // 2. 启用 WAL 模式: PRAGMA journal_mode=WAL
        // 3. 启用外键约束: PRAGMA foreign_keys=ON
        // 4. 读取 app_settings.db_version (不存在则为 0)
        // 5. 按版本号顺序执行 migrations/ 下的 .sql 文件
        // 6. 更新 db_version
    }
}
```

**迁移脚本 `001_init.sql`：** 完整内容来自 Spec §3.2 DDL + §3.3 初始化数据。

### T-1.4 实现细节

Repository 为每张表提供一组方法，示例：

```rust
// src-tauri/src/db/repository.rs

impl Database {
    // ---- folders ----
    pub fn insert_folder(&self, folder: &FolderRow) -> Result<(), MoraError>;
    pub fn get_folder_by_id(&self, id: &str) -> Result<Option<FolderRow>, MoraError>;
    pub fn get_children(&self, parent_id: Option<&str>) -> Result<Vec<FolderRow>, MoraError>;
    pub fn get_all_folders(&self) -> Result<Vec<FolderRow>, MoraError>;
    pub fn update_folder(&self, folder: &FolderRow) -> Result<(), MoraError>;
    pub fn update_folder_paths_prefix(&self, old_prefix: &str, new_prefix: &str) -> Result<u64, MoraError>;
    pub fn delete_folder(&self, id: &str) -> Result<(), MoraError>;

    // ---- files ----
    pub fn insert_file(&self, file: &FileRow) -> Result<(), MoraError>;
    pub fn get_files_by_folder(&self, folder_id: &str) -> Result<Vec<FileRow>, MoraError>;
    pub fn get_file_by_id(&self, id: &str) -> Result<Option<FileRow>, MoraError>;
    pub fn get_file_by_hash(&self, hash: &str) -> Result<Option<FileRow>, MoraError>;
    pub fn get_all_files(&self) -> Result<Vec<FileRow>, MoraError>;
    pub fn update_file(&self, file: &FileRow) -> Result<(), MoraError>;
    pub fn update_file_paths_prefix(&self, old_prefix: &str, new_prefix: &str) -> Result<u64, MoraError>;
    pub fn delete_file(&self, id: &str) -> Result<(), MoraError>;
    pub fn delete_files_by_ids(&self, ids: &[String]) -> Result<u64, MoraError>;

    // ---- favorites ----
    pub fn insert_favorite(&self, fav: &FavoriteRow) -> Result<(), MoraError>;
    pub fn get_all_favorites(&self) -> Result<Vec<FavoriteRow>, MoraError>;
    pub fn delete_favorite_by_folder(&self, folder_id: &str) -> Result<(), MoraError>;

    // ---- recent_folders ----
    pub fn upsert_recent_folder(&self, folder_id: &str) -> Result<(), MoraError>;
    pub fn get_recent_folders(&self, limit: u32) -> Result<Vec<RecentFolderRow>, MoraError>;

    // ---- storage_configs ----
    pub fn insert_storage_config(&self, config: &StorageConfigRow) -> Result<(), MoraError>;
    pub fn get_all_storage_configs(&self) -> Result<Vec<StorageConfigRow>, MoraError>;
    pub fn get_active_storage_config(&self) -> Result<Option<StorageConfigRow>, MoraError>;
    pub fn set_active_config(&self, id: &str) -> Result<(), MoraError>;
    pub fn delete_storage_config(&self, id: &str) -> Result<(), MoraError>;

    // ---- sync_records ----
    pub fn insert_sync_record(&self, record: &SyncRecordRow) -> Result<(), MoraError>;
    pub fn get_pending_sync_records(&self) -> Result<Vec<SyncRecordRow>, MoraError>;
    pub fn update_sync_record_status(&self, id: &str, status: &str, error: Option<&str>) -> Result<(), MoraError>;

    // ---- app_settings ----
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, MoraError>;
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), MoraError>;
}
```

### T-1.5 实现细节

```rust
// src-tauri/src/services/crypto.rs

pub struct CryptoService {
    key: [u8; 32], // 派生的 AES-256 密钥
}

impl CryptoService {
    /// 初始化：读取机器 ID → 拼接 salt → PBKDF2 派生密钥
    pub fn init() -> Result<Self, MoraError>;

    /// 加密：生成随机 96-bit nonce → AES-256-GCM 加密 → nonce + ciphertext → Base64 编码
    pub fn encrypt(&self, plaintext: &str) -> Result<String, MoraError>;

    /// 解密：Base64 解码 → 分离 nonce + ciphertext → AES-256-GCM 解密
    pub fn decrypt(&self, ciphertext_b64: &str) -> Result<String, MoraError>;
}
```

### 单元测试检查点

| 测试                              | 验证内容                                               |
| --------------------------------- | ------------------------------------------------------ |
| `test_db_migration`               | 迁移后所有表存在，`db_version = 1`                     |
| `test_folder_crud`                | 插入→查询→更新→删除 均成功，级联删除验证               |
| `test_file_crud`                  | 同上                                                   |
| `test_crypto_roundtrip`           | 加密后解密还原，密文不等于明文                         |
| `test_crypto_different_plaintext` | 不同明文产生不同密文                                   |
| `test_settings_default`           | 初始化后读取所有默认设置值正确                         |

---

## 4. Phase 2 — 文件夹管理（后端 + 前端）

> 目标：完整实现文件夹树展示、CRUD 操作、收藏夹、最近使用功能，打通前后端 IPC 链路。

### 依赖关系

```mermaid
graph TD
    T2_1["T-2.1 FolderManager 服务"]
    T2_2["T-2.2 文件夹 Tauri Commands"]
    T2_3["T-2.3 前端 App 布局骨架"]
    T2_4["T-2.4 folderStore 状态管理"]
    T2_5["T-2.5 Sidebar 组件"]
    T2_6["T-2.6 FolderTree 组件"]
    T2_7["T-2.7 收藏夹组件"]
    T2_8["T-2.8 最近使用组件"]
    T2_9["T-2.9 右键菜单（文件夹）"]
    T2_10["T-2.10 面包屑导航"]
    T2_11["T-2.11 StatusBar 组件"]

    T2_1 --> T2_2
    T2_2 --> T2_4
    T2_3 --> T2_5
    T2_4 --> T2_5
    T2_5 --> T2_6
    T2_5 --> T2_7
    T2_5 --> T2_8
    T2_6 --> T2_9
    T2_4 --> T2_10
    T2_3 --> T2_11
```

### 任务清单

| ID     | 任务                          | 优先级 | 文件                                              | 验收标准                                                                 |
| ------ | ----------------------------- | ------ | ------------------------------------------------- | ------------------------------------------------------------------------ |
| T-2.1  | FolderManager 服务            | P0     | `services/folder_manager.rs`                      | 实现创建、重命名、复制、移动、删除文件夹，含循环引用检测与路径批量更新   |
| T-2.2  | 文件夹 Tauri Commands         | P0     | `commands/folder.rs`                              | 注册 Spec §5.1 全部 12 个命令，前端可通过 `invoke` 调用                  |
| T-2.3  | 前端 App 布局骨架             | P0     | `App.tsx`, `globals.css`                          | 三栏布局（Toolbar + Sidebar + Content + StatusBar），响应式适配           |
| T-2.4  | folderStore 状态管理          | P0     | `stores/folderStore.ts`                           | 按 Spec §6.2.2 定义全部 state 与 action，调用 Tauri commands             |
| T-2.5  | Sidebar 组件                  | P0     | `components/Sidebar/Sidebar.tsx`                  | 三个区域（收藏夹 / 最近使用 / 文件夹树）+ 底部设置入口                   |
| T-2.6  | FolderTree 组件               | P0     | `components/Sidebar/FolderTree.tsx`               | 递归渲染树节点，支持展开/折叠，点击选中文件夹                            |
| T-2.7  | Favorites 组件                | P1     | `components/Sidebar/Favorites.tsx`                | 展示收藏列表，点击跳转                                                   |
| T-2.8  | RecentFolders 组件            | P1     | `components/Sidebar/RecentFolders.tsx`            | 展示最近 5 个文件夹，按时间倒序                                          |
| T-2.9  | 文件夹右键菜单                | P1     | `components/ContextMenu/ContextMenu.tsx`          | 按 Spec §6.3.3 实现文件夹右键菜单全部项                                  |
| T-2.10 | Breadcrumb 面包屑导航         | P1     | `components/Toolbar/Breadcrumb.tsx`               | 显示当前路径层级，可点击任意层级跳转                                     |
| T-2.11 | StatusBar 组件                | P1     | `components/StatusBar/StatusBar.tsx`              | 显示当前文件夹文件数量占位                                               |

### T-2.1 实现细节

```rust
// src-tauri/src/services/folder_manager.rs

pub struct FolderManager {
    db: Arc<Database>,
}

impl FolderManager {
    /// 获取完整文件夹树
    pub fn get_folder_tree(&self) -> Result<Vec<FolderNode>, MoraError> {
        // 1. db.get_all_folders()
        // 2. 在内存中构建 HashMap<id, FolderRow>
        // 3. 递归构建树结构 (parent_id = None 为根节点)
    }

    /// 创建文件夹
    pub fn create_folder(&self, parent_id: Option<&str>, name: &str) -> Result<FolderNode, MoraError> {
        // 1. 校验 name (不含 / \ : * ? " < > |)
        // 2. 若 parent_id 存在，查询 parent 获取 parent_path
        // 3. 拼接 new_path = parent_path + "/" + name (根级别使用 root_dir + "/" + name)
        // 4. 检查 path 是否已存在 (UNIQUE 约束)
        // 5. std::fs::create_dir_all(new_path)
        // 6. db.insert_folder(FolderRow { id: uuid, parent_id, name, path, ... })
        // 7. 返回 FolderNode
    }

    /// 移动文件夹
    pub fn move_folder(&self, folder_id: &str, new_parent_id: &str) -> Result<FolderNode, MoraError> {
        // 1. 查询 folder 和 new_parent
        // 2. 循环引用检测：遍历 new_parent 祖先链，确保不包含 folder_id
        // 3. 计算 new_path
        // 4. std::fs::rename(old_path, new_path)
        // 5. db.update_folder (更新 parent_id, path)
        // 6. db.update_folder_paths_prefix(old_path, new_path) 递归更新所有子项路径
        // 7. db.update_file_paths_prefix(old_path, new_path) 递归更新所有文件路径
    }

    /// 复制文件夹（深拷贝）
    pub fn copy_folder(&self, folder_id: &str, target_parent_id: &str) -> Result<FolderNode, MoraError> {
        // 1. 查询源文件夹及其全部后代 (文件夹 + 文件)
        // 2. 递归复制本地目录 (fs::copy)
        // 3. 为每个复制的文件夹/文件生成新 UUID
        // 4. 批量 INSERT 到数据库
        // 5. 标记所有新项 sync_status = pending
    }

    /// 删除文件夹
    pub fn delete_folder(&self, folder_id: &str) -> Result<(), MoraError> {
        // 1. 查询 folder path
        // 2. std::fs::remove_dir_all(path)
        // 3. db.delete_folder(folder_id) — CASCADE 自动删除子项、收藏、最近记录
    }

    /// 重命名文件夹
    pub fn rename_folder(&self, folder_id: &str, new_name: &str) -> Result<FolderNode, MoraError> {
        // 1. 校验 new_name
        // 2. 查询 folder，计算 new_path = parent_path + "/" + new_name
        // 3. std::fs::rename(old_path, new_path)
        // 4. 更新 folder 记录 (name, path)
        // 5. 批量更新子项路径前缀
    }

    // --- 收藏 ---
    pub fn add_favorite(&self, folder_id: &str) -> Result<FavoriteItem, MoraError>;
    pub fn remove_favorite(&self, folder_id: &str) -> Result<(), MoraError>;
    pub fn get_favorites(&self) -> Result<Vec<FavoriteItem>, MoraError>;

    // --- 最近使用 ---
    pub fn record_access(&self, folder_id: &str) -> Result<(), MoraError> {
        // upsert recent_folders, 保持总数 <= 5 (删除最旧)
    }
    pub fn get_recent_folders(&self) -> Result<Vec<RecentFolderItem>, MoraError>;
}
```

### T-2.6 FolderTree 组件关键逻辑

```typescript
// components/Sidebar/FolderTree.tsx

interface FolderTreeNodeProps {
  node: FolderNode;
  depth: number;
}

function FolderTreeNode({ node, depth }: FolderTreeNodeProps) {
  // 1. 缩进 = depth * 16px (padding-left)
  // 2. 展开/折叠图标：有 children 时显示三角箭头，点击 toggleExpand(node.id)
  // 3. 文件夹图标 + 名称
  // 4. 点击行：selectFolder(node.id) → 加载内容区文件列表
  // 5. 右键：打开 ContextMenu
  // 6. 拖放目标：onDragOver 高亮，onDrop 触发 moveFiles
  // 7. 递归渲染 node.children
}
```

### 验收测试场景

| #  | 场景                         | 步骤                                                     | 预期结果                                 |
| -- | ---------------------------- | -------------------------------------------------------- | ---------------------------------------- |
| 1  | 创建文件夹                   | 右键根目录 → 新建 → 输入名称                            | 侧边栏树刷新，本地目录已创建            |
| 2  | 重命名文件夹                 | 右键 → 重命名 → 输入新名称 → 回车                       | 树节点更新，本地目录已重命名            |
| 3  | 移动文件夹                   | 右键 → 移动到... → 选择目标 → 确认                      | 树结构更新，本地目录已移动              |
| 4  | 删除文件夹                   | 右键 → 删除 → 二次确认                                  | 节点消失，本地目录删除，子文件同步清理  |
| 5  | 收藏/取消收藏                | 右键 → 添加到收藏 → 侧边栏收藏夹出现                    | 收藏列表更新                            |
| 6  | 最近使用                     | 依次点击 6 个文件夹                                      | 最近列表显示最近 5 个，最早的被淘汰     |
| 7  | 循环引用阻止                 | 尝试将父文件夹移动到其子文件夹下                         | 弹出错误提示，操作未执行                |

---

## 5. Phase 3 — 文件展示与操作

> 目标：实现媒体文件列表展示（4 种视图模式）、文件 CRUD、多选、拖放、缩略图生成。

### 依赖关系

```mermaid
graph TD
    T3_1["T-3.1 文件扫描与入库"]
    T3_2["T-3.2 缩略图生成服务"]
    T3_3["T-3.3 文件操作服务"]
    T3_4["T-3.4 文件/缩略图 Tauri Commands"]
    T3_5["T-3.5 fileStore 状态管理"]
    T3_6["T-3.6 ContentArea 组件"]
    T3_7["T-3.7 GridView 组件"]
    T3_8["T-3.8 ListView 组件"]
    T3_9["T-3.9 MediaItem 组件"]
    T3_10["T-3.10 ViewSwitcher 组件"]
    T3_11["T-3.11 多选交互 Hook"]
    T3_12["T-3.12 拖放交互 Hook"]
    T3_13["T-3.13 文件右键菜单"]
    T3_14["T-3.14 确认对话框"]
    T3_15["T-3.15 虚拟滚动集成"]

    T3_1 --> T3_4
    T3_2 --> T3_4
    T3_3 --> T3_4
    T3_4 --> T3_5
    T3_5 --> T3_6
    T3_6 --> T3_7
    T3_6 --> T3_8
    T3_7 --> T3_9
    T3_8 --> T3_9
    T3_5 --> T3_10
    T3_5 --> T3_11
    T3_11 --> T3_9
    T3_12 --> T3_9
    T3_5 --> T3_13
    T3_13 --> T3_14
    T3_7 --> T3_15
```

### 任务清单

| ID     | 任务                            | 优先级 | 文件                                        | 验收标准                                                                |
| ------ | ------------------------------- | ------ | ------------------------------------------- | ----------------------------------------------------------------------- |
| T-3.1  | 文件扫描与入库                  | P0     | `services/folder_manager.rs` (扩展)         | 打开文件夹时扫描本地目录，将媒体文件（按 Spec §14.1 过滤扩展名）插入 DB |
| T-3.2  | 缩略图生成服务                  | P0     | `services/thumbnail_gen.rs`                 | 图片/视频/音频三种策略，4 种尺寸，缓存到 `{app_data}/thumbnails/`       |
| T-3.3  | 文件操作服务                    | P0     | `services/folder_manager.rs` (扩展)         | 文件重命名、复制、移动、批量删除，含文件系统 + DB 联动                   |
| T-3.4  | 文件/缩略图 Tauri Commands      | P0     | `commands/file.rs`, `commands/thumbnail.rs` | 注册 Spec §5.2 + §5.3 全部命令                                         |
| T-3.5  | fileStore 状态管理              | P0     | `stores/fileStore.ts`                       | 按 Spec §6.2.3 定义 state + action                                     |
| T-3.6  | ContentArea 容器组件            | P0     | `components/Content/ContentArea.tsx`        | 根据 viewMode 切换 GridView / ListView                                  |
| T-3.7  | GridView 组件                   | P0     | `components/Content/GridView.tsx`           | CSS Grid 自适应列数，xl/lg/md 三种尺寸                                  |
| T-3.8  | ListView 组件                   | P0     | `components/Content/ListView.tsx`           | sm 模式，每行一项，32x32 缩略图 + 文件名 + 大小 + 日期                  |
| T-3.9  | MediaItem 组件                  | P0     | `components/Content/MediaItem.tsx`          | 缩略图 + 文件名，支持选中态、拖拽源                                     |
| T-3.10 | ViewSwitcher 组件               | P1     | `components/Toolbar/ViewSwitcher.tsx`       | 4 个图标按钮切换视图模式                                                |
| T-3.11 | useSelection Hook               | P0     | `hooks/useSelection.ts`                     | 按 Spec §6.3.1 实现单选/Ctrl 多选/Shift 范围选/全选/点击空白清除       |
| T-3.12 | useDragAndDrop Hook             | P1     | `hooks/useDragAndDrop.ts`                   | 拖拽文件到 FolderTree，触发 moveFiles                                   |
| T-3.13 | 文件右键菜单                    | P1     | `components/ContextMenu/ContextMenu.tsx` (扩展) | 按 Spec §6.3.3 实现文件右键菜单                                    |
| T-3.14 | ConfirmDialog 组件              | P1     | `components/Dialogs/ConfirmDialog.tsx`      | 删除操作的二次确认弹窗                                                  |
| T-3.15 | 虚拟滚动集成                    | P1     | `components/Content/GridView.tsx` (扩展)    | 集成 `@tanstack/react-virtual`，1000 项无卡顿                           |

### T-3.1 实现细节 — 文件扫描

```rust
impl FolderManager {
    /// 扫描指定文件夹，发现新文件则入库，已删除文件则清理
    pub fn scan_folder(&self, folder_id: &str) -> Result<Vec<FileRow>, MoraError> {
        // 1. 获取 folder.path
        // 2. std::fs::read_dir(path) 遍历目录
        // 3. 过滤：仅保留 SUPPORTED_EXTENSIONS 中的文件
        // 4. 对每个文件：
        //    a. 计算 SHA-256 hash
        //    b. 判断 media_type (image/video/audio) 根据扩展名
        //    c. 查询 DB 是否已存在 (by local_path)
        //    d. 若不存在 → INSERT
        //    e. 若存在且 hash 变化 → UPDATE (sync_status = pending)
        // 5. 查询 DB 中属于此文件夹但本地已不存在的文件 → DELETE
        // 6. 返回当前文件列表
    }
}

const SUPPORTED_EXTENSIONS: &[&str] = &[
    // image
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "svg", "heic",
    // video
    "mp4", "mov", "avi", "mkv", "webm",
    // audio
    "mp3", "wav", "flac", "aac", "ogg",
];
```

### T-3.2 实现细节 — 缩略图生成

```rust
// src-tauri/src/services/thumbnail_gen.rs

pub struct ThumbnailGenerator {
    cache_dir: PathBuf,           // {app_data_dir}/thumbnails/
    max_cache_mb: u64,            // 读取 app_settings
}

impl ThumbnailGenerator {
    /// 获取或生成缩略图
    pub async fn get_thumbnail(
        &self,
        file: &FileRow,
        size: ThumbnailSize,
    ) -> Result<PathBuf, MoraError> {
        let cache_path = self.cache_dir
            .join(&file.content_hash)
            .join(format!("{}.webp", size.as_str()));

        if cache_path.exists() {
            return Ok(cache_path);
        }

        match file.media_type.as_str() {
            "image" => self.generate_image_thumbnail(&file.local_path, &cache_path, size),
            "video" => self.generate_video_thumbnail(&file.local_path, &cache_path, size).await,
            "audio" => Ok(self.audio_placeholder_path(size)),
            _ => Err(MoraError::Thumbnail("unsupported media type".into())),
        }
    }

    /// 批量获取（使用 tokio::spawn 并发，最多 4 个）
    pub async fn batch_get_thumbnails(
        &self,
        files: &[FileRow],
        size: ThumbnailSize,
    ) -> HashMap<String, Result<PathBuf, MoraError>>;

    fn generate_image_thumbnail(&self, src: &Path, dst: &Path, size: ThumbnailSize) -> Result<PathBuf, MoraError> {
        // image::open(src) → resize_to_fill(w, h, FilterType::Lanczos3) → save_with_format(dst, WebP)
    }

    async fn generate_video_thumbnail(&self, src: &Path, dst: &Path, size: ThumbnailSize) -> Result<PathBuf, MoraError> {
        // 1. 调用 ffmpeg 提取帧到临时 PNG
        // 2. image::open(tmp_png) → resize → save WebP
        // 3. 删除临时 PNG
        // 4. 若 ffmpeg 不存在，返回预置占位图
    }
}
```

### T-3.11 useSelection Hook 伪代码

```typescript
// hooks/useSelection.ts

function useSelection(files: FileItem[]) {
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [lastClickedId, setLastClickedId] = useState<string | null>(null);

  const handleClick = (fileId: string, event: MouseEvent) => {
    if (event.metaKey || event.ctrlKey) {
      // Ctrl/Cmd+Click: 追加/取消选中
      toggle(fileId);
    } else if (event.shiftKey && lastClickedId) {
      // Shift+Click: 范围选择
      const startIdx = files.findIndex(f => f.id === lastClickedId);
      const endIdx = files.findIndex(f => f.id === fileId);
      const range = files.slice(Math.min(startIdx, endIdx), Math.max(startIdx, endIdx) + 1);
      setSelectedIds(new Set(range.map(f => f.id)));
    } else {
      // 单击: 仅选中当前
      setSelectedIds(new Set([fileId]));
    }
    setLastClickedId(fileId);
  };

  const selectAll = () => setSelectedIds(new Set(files.map(f => f.id)));
  const clearSelection = () => setSelectedIds(new Set());

  return { selectedIds, handleClick, selectAll, clearSelection };
}
```

### 验收测试场景

| #  | 场景                  | 步骤                                            | 预期结果                                          |
| -- | --------------------- | ----------------------------------------------- | ------------------------------------------------- |
| 1  | 文件列表加载          | 点击含有媒体文件的文件夹                        | 内容区显示缩略图网格，非媒体文件不显示            |
| 2  | 视图切换              | 依次点击 xl → lg → md → sm                      | 布局和缩略图尺寸正确切换                          |
| 3  | Ctrl 多选             | Ctrl+Click 选择 3 个文件                         | 3 个文件高亮                                      |
| 4  | Shift 范围选          | 点击第 2 项 → Shift+Click 第 5 项                | 第 2~5 项全部选中                                 |
| 5  | 拖放移动              | 选中 2 个文件 → 拖到侧边栏另一文件夹            | 文件从当前列表消失，目标文件夹内出现              |
| 6  | 删除文件              | 右键 → 删除 → 确认                              | 文件消失，本地文件被删除                          |
| 7  | 1000 文件无卡顿       | 打开含 1000 个图片的文件夹                       | 虚拟滚动生效，滚动流畅，首屏缩略图快速加载       |

---

## 6. Phase 4 — 对象存储与同步引擎

> 目标：实现对象存储配置、连接、自动/手动同步、冲突处理、断网续传。

### 依赖关系

```mermaid
graph TD
    T4_1["T-4.1 StorageConnector<br/>S3 实现"]
    T4_2["T-4.2 存储配置 Commands"]
    T4_3["T-4.3 StorageConfigDialog"]
    T4_4["T-4.4 SyncEngine 核心"]
    T4_5["T-4.5 FS Watch 监听"]
    T4_6["T-4.6 远端轮询"]
    T4_7["T-4.7 变更检测算法"]
    T4_8["T-4.8 上传/下载执行器"]
    T4_9["T-4.9 分片上传"]
    T4_10["T-4.10 同步 Commands"]
    T4_11["T-4.11 syncStore"]
    T4_12["T-4.12 SyncButton 组件"]
    T4_13["T-4.13 冲突处理"]
    T4_14["T-4.14 ConflictDialog"]
    T4_15["T-4.15 断网续传"]
    T4_16["T-4.16 settingsStore"]

    T4_1 --> T4_2
    T4_1 --> T4_4
    T4_2 --> T4_3
    T4_2 --> T4_16
    T4_4 --> T4_5
    T4_4 --> T4_6
    T4_4 --> T4_7
    T4_7 --> T4_8
    T4_8 --> T4_9
    T4_4 --> T4_10
    T4_10 --> T4_11
    T4_11 --> T4_12
    T4_7 --> T4_13
    T4_13 --> T4_14
    T4_8 --> T4_15
```

### 任务清单

| ID     | 任务                                | 优先级 | 文件                                        | 验收标准                                                                |
| ------ | ----------------------------------- | ------ | ------------------------------------------- | ----------------------------------------------------------------------- |
| T-4.1  | StorageConnector S3 实现            | P0     | `services/storage_connector.rs`             | 实现 Spec §4.3.2 全部 trait 方法，通过 MinIO 连接测试                   |
| T-4.2  | 存储配置 Tauri Commands             | P0     | `commands/storage.rs`                       | 注册 Spec §5.4 全部命令，凭证加密存储                                   |
| T-4.3  | StorageConfigDialog 组件            | P0     | `components/Dialogs/StorageConfigDialog.tsx` | 表单：服务商 / Endpoint / AK / SK / Bucket / Region + 测试连接按钮      |
| T-4.4  | SyncEngine 核心框架                 | P0     | `services/sync_engine.rs`                   | 管理同步生命周期，持有 StorageConnector + Database 引用                  |
| T-4.5  | FS Watch 本地监听                   | P0     | `services/sync_engine.rs` (扩展)            | 使用 notify crate 监听管理目录，事件防抖 500ms                          |
| T-4.6  | 远端轮询                            | P0     | `services/sync_engine.rs` (扩展)            | tokio interval 定时 list_objects，可配置间隔                            |
| T-4.7  | 变更检测算法                        | P0     | `services/sync_engine.rs` (扩展)            | 按 Spec §4.2.3 流程图实现差异比对                                       |
| T-4.8  | 上传/下载执行器                     | P0     | `services/sync_engine.rs` (扩展)            | 并发 4 上传 + 4 下载，进度回调通过 tauri::emit 发送到前端               |
| T-4.9  | 分片上传                            | P0     | `services/storage_connector.rs` (扩展)      | >5MB 自动分片，每片 5MB，4 并发，3 次重试，失败 AbortMultipartUpload    |
| T-4.10 | 同步 Tauri Commands                 | P0     | `commands/sync.rs`                          | 注册 Spec §5.5 全部命令                                                 |
| T-4.11 | syncStore 状态管理                  | P0     | `stores/syncStore.ts`                       | syncState / syncMode / conflicts，listen Tauri 事件更新                 |
| T-4.12 | SyncButton 组件                     | P1     | `components/Toolbar/SyncButton.tsx`         | 显示同步状态图标（idle/syncing/error），手动模式可点击触发              |
| T-4.13 | 冲突处理逻辑                        | P1     | `services/sync_engine.rs` (扩展)            | 按 Spec §7.3 实现三种解决方式                                           |
| T-4.14 | ConflictDialog 组件                 | P1     | `components/Dialogs/ConflictDialog.tsx`     | 显示冲突文件信息 + 三个选项按钮                                         |
| T-4.15 | 断网续传                            | P1     | `services/sync_engine.rs` (扩展)            | 按 Spec §7.4 离线队列 → 网络恢复 → 重放                                |
| T-4.16 | settingsStore + 设置 Commands       | P1     | `stores/settingsStore.ts`, `commands/storage.rs` (扩展) | 读写 app_settings，同步模式切换                              |

### T-4.1 实现细节

```rust
// src-tauri/src/services/storage_connector.rs

pub struct S3Connector {
    bucket: s3::Bucket,
}

impl S3Connector {
    pub fn new(config: &DecryptedStorageConfig) -> Result<Self, MoraError> {
        // 1. 根据 provider 构造 Region (custom endpoint 或预定义)
        // 2. 创建 Credentials
        // 3. 创建 Bucket，强制 path_style (兼容国内云)
        // 4. 配置 HTTPS
    }
}

#[async_trait]
impl StorageConnector for S3Connector {
    async fn test_connection(&self) -> Result<(), StorageError> {
        // list_objects("", Some("/"), Some(1)) — 只获取 1 个对象验证连接
    }

    async fn upload_file(&self, local_path: &Path, remote_key: &str,
                         progress: Option<ProgressCallback>) -> Result<(), StorageError> {
        let file_size = std::fs::metadata(local_path)?.len();
        if file_size <= 5 * 1024 * 1024 {
            self.simple_upload(local_path, remote_key).await
        } else {
            self.multipart_upload(local_path, remote_key, progress).await
        }
    }

    // ... 其余方法实现
}
```

### T-4.4 SyncEngine 核心结构

```rust
// src-tauri/src/services/sync_engine.rs

pub struct SyncEngine {
    db: Arc<Database>,
    connector: Arc<dyn StorageConnector>,
    crypto: Arc<CryptoService>,
    mode: RwLock<SyncMode>,
    state: RwLock<SyncState>,
    sync_lock: Mutex<()>,           // 防止并发同步
    app_handle: tauri::AppHandle,   // 用于 emit 事件
}

impl SyncEngine {
    /// 启动同步引擎（应用启动时调用）
    pub async fn start(&self) -> Result<(), MoraError> {
        // 1. 从 app_settings 读取 sync_mode
        // 2. 若 Auto → 启动 fs watch + 远端轮询
        // 3. 若 Manual → 仅注册 trigger_sync 等待调用
    }

    /// 切换同步模式
    pub async fn set_mode(&self, mode: SyncMode) -> Result<(), MoraError>;

    /// 手动触发全量同步
    pub async fn trigger_sync(&self) -> Result<(), MoraError> {
        let _guard = self.sync_lock.lock().await; // 互斥
        *self.state.write().await = SyncState::Syncing { progress: SyncProgress::default() };
        self.app_handle.emit("sync:started", ())?;

        // 1. 收集本地清单
        // 2. 收集远端清单
        // 3. 差异比对
        // 4. 执行同步操作 (upload/download/delete)
        // 5. 处理冲突
        // 6. emit sync:complete
    }

    /// 内部：fs watch 事件回调
    async fn on_local_change(&self, event: notify::Event);

    /// 内部：远端轮询回调
    async fn on_poll_tick(&self);
}
```

### T-4.7 变更检测伪代码

```rust
impl SyncEngine {
    fn compute_diff(
        &self,
        local_files: &[FileRow],
        remote_objects: &[RemoteObject],
    ) -> Vec<SyncAction> {
        let mut local_map: HashMap<String, &FileRow> = HashMap::new(); // key = relative_path
        let mut remote_map: HashMap<String, &RemoteObject> = HashMap::new();
        // ... 填充 map

        let all_keys: HashSet<&String> = local_map.keys().chain(remote_map.keys()).collect();
        let mut actions = Vec::new();

        for key in all_keys {
            match (local_map.get(key), remote_map.get(key)) {
                (Some(local), Some(remote)) => {
                    if local.content_hash == remote.etag.trim_matches('"') {
                        // 已同步，无操作
                    } else if local.updated_at > remote.last_modified + 2000 {
                        actions.push(SyncAction::Upload { .. });
                    } else if remote.last_modified > local.updated_at + 2000 {
                        actions.push(SyncAction::Download { .. });
                    } else {
                        actions.push(SyncAction::Conflict { .. });
                    }
                }
                (Some(_local), None) => {
                    // 仅本地存在 → 检查是否曾被远端删除 → 否则上传
                }
                (None, Some(_remote)) => {
                    // 仅远端存在 → 检查是否曾被本地删除 → 否则下载
                }
                _ => unreachable!(),
            }
        }
        actions
    }
}
```

### 验收测试场景

| #  | 场景                     | 步骤                                                         | 预期结果                                               |
| -- | ------------------------ | ------------------------------------------------------------ | ------------------------------------------------------ |
| 1  | 存储配置                 | 设置入口 → 填写 MinIO 凭证 → 测试连接                       | 显示"连接成功"，配置保存                               |
| 2  | 手动同步上传             | 本地新增 1 张图片 → 点击同步                                 | 图片上传到 MinIO，状态变为 synced                      |
| 3  | 手动同步下载             | MinIO 中新增 1 个文件 → 点击同步                             | 文件下载到本地，列表中出现                             |
| 4  | 自动同步                 | 开启自动同步 → 本地新增文件                                  | 无需手动操作，文件自动上传                             |
| 5  | 冲突处理                 | 本地和 MinIO 同时修改同一文件 → 触发同步                     | 弹出冲突对话框，三种解决方式均可正常工作               |
| 6  | 大文件分片上传           | 上传 20MB 视频文件                                           | 使用分片上传，进度条正常推进，上传后 hash 一致         |
| 7  | 断网续传                 | 上传中断网 → 恢复网络                                        | 自动续传，最终上传成功                                 |

---

## 7. Phase 5 — 高级功能与打磨

> 目标：国际化、同步状态细节 UI、缩略图缓存管理、键盘快捷键、整体交互打磨。

### 任务清单

| ID     | 任务                             | 优先级 | 文件                                        | 验收标准                                                       |
| ------ | -------------------------------- | ------ | ------------------------------------------- | -------------------------------------------------------------- |
| T-5.1  | 国际化框架搭建                   | P0     | `i18n/index.ts`, `zh-CN.json`, `en-US.json` | i18next 初始化，跟随系统语言，手动可切换                       |
| T-5.2  | 全组件文案国际化                 | P0     | 所有 `.tsx` 组件                             | 全部硬编码中文替换为 `t('key')`                                |
| T-5.3  | 同步状态指示优化                 | P1     | `SyncButton.tsx`, `StatusBar.tsx`           | 同步中显示进度 (N/M)，有冲突时显示警告标记                     |
| T-5.4  | 缩略图缓存淘汰                   | P1     | `services/thumbnail_gen.rs`                 | 启动时 LRU 淘汰至 80% 阈值                                    |
| T-5.5  | 键盘快捷键                       | P1     | `App.tsx` (全局监听)                        | F2 重命名，Delete 删除，Ctrl+A 全选，Ctrl+C 复制               |
| T-5.6  | 空状态提示                       | P2     | `ContentArea.tsx`                           | 文件夹为空时显示引导文案                                       |
| T-5.7  | 加载状态 Skeleton                | P2     | `ContentArea.tsx`, `MediaItem.tsx`          | 文件列表加载中显示骨架屏                                       |
| T-5.8  | Toast 通知组件                   | P1     | 新增 `components/Toast.tsx`                 | 统一错误/成功通知，3 秒自动消失                                |
| T-5.9  | 窗口标题与图标                   | P2     | `tauri.conf.json`, `icons/`                 | 应用标题 "Mora"，自定义图标                                    |

### T-5.1 实现细节

```typescript
// src/i18n/index.ts
import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import zhCN from './zh-CN.json';
import enUS from './en-US.json';

i18n.use(initReactI18next).init({
  resources: {
    'zh-CN': { translation: zhCN },
    'en-US': { translation: enUS },
  },
  lng: navigator.language.startsWith('zh') ? 'zh-CN' : 'en-US',
  fallbackLng: 'en-US',
  interpolation: { escapeValue: false },
});
```

---

## 8. Phase 6 — 测试、优化与发布

> 目标：补全测试覆盖、性能调优、跨平台验证、打包发布。

### 任务清单

| ID     | 任务                                | 优先级 | 验收标准                                                                   |
| ------ | ----------------------------------- | ------ | -------------------------------------------------------------------------- |
| T-6.1  | Rust 单元测试补全                   | P0     | 按 Spec §13.2 覆盖全部模块，`cargo test` 全部通过                         |
| T-6.2  | 集成测试 — MinIO                    | P0     | docker-compose 启动 MinIO，运行全部集成测试场景 (Spec §13.2)              |
| T-6.3  | 前端组件测试                        | P1     | 核心组件 (FolderTree, GridView, useSelection) 有 vitest 用例              |
| T-6.4  | E2E 测试                           | P1     | 至少覆盖 Spec §13.2 E2E 的 3 个核心场景                                   |
| T-6.5  | 性能测试 — 1000 文件               | P0     | 打开含 1000 张图片的文件夹，首屏渲染 < 1s，滚动 60fps                     |
| T-6.6  | 性能测试 — 大文件同步              | P1     | 100MB 文件分片上传+下载，进度准确，hash 一致                              |
| T-6.7  | Windows 适配验证                    | P0     | Windows 10/11 上全功能正常，路径分隔符 `\` 处理正确                       |
| T-6.8  | macOS 适配验证                      | P0     | macOS 12+ 上全功能正常，原生菜单/快捷键适配                               |
| T-6.9  | 安装包构建                          | P0     | Windows: `.msi` / macOS: `.dmg`，体积 < 30MB                              |
| T-6.10 | CI/CD 发布流水线                    | P1     | GitHub Actions: tag 触发 → 构建 → 产出 artifacts                          |

### T-6.1 单元测试清单

| 模块               | 测试文件                       | 关键用例                                                              |
| ------------------ | ------------------------------ | --------------------------------------------------------------------- |
| errors             | `errors.rs` (#[cfg(test)])     | 各错误变体序列化输出格式正确                                          |
| db                 | `db/mod.rs` (#[cfg(test)])     | 迁移幂等性，版本号递增                                                |
| repository         | `db/repository.rs` (#[cfg(test)]) | 全表 CRUD，级联删除，UNIQUE 约束                                   |
| folder_manager     | `services/folder_manager.rs`   | 创建/移动/复制/删除/重命名，循环引用阻止，路径批量更新                |
| crypto             | `services/crypto.rs`           | 加解密往返一致，不同明文不同密文，错误密钥解密失败                    |
| thumbnail_gen      | `services/thumbnail_gen.rs`    | 图片缩放尺寸正确，缓存命中不重复生成，缓存淘汰                      |
| storage_connector  | `services/storage_connector.rs`| 请求 URL 构造，分片计算（文件大小/5MB 向上取整），重试次数            |
| sync_engine        | `services/sync_engine.rs`      | 差异比对全路径覆盖（双端存在/仅本地/仅远端/冲突），状态机转换        |

### T-6.2 集成测试环境

```yaml
# docker-compose.test.yml
services:
  minio:
    image: minio/minio:latest
    command: server /data --console-address ":9001"
    ports:
      - "9000:9000"
      - "9001:9001"
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin
```

```bash
# 运行集成测试
docker-compose -f docker-compose.test.yml up -d
MORA_TEST_ENDPOINT=http://localhost:9000 \
MORA_TEST_ACCESS_KEY=minioadmin \
MORA_TEST_SECRET_KEY=minioadmin \
MORA_TEST_BUCKET=mora-test \
cargo test --features integration
```

### T-6.9 打包配置

```jsonc
// src-tauri/tauri.conf.json (关键字段)
{
  "productName": "Mora",
  "version": "1.0.0",
  "identifier": "com.mora.app",
  "bundle": {
    "active": true,
    "targets": ["msi", "dmg"],
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

---

## 9. 依赖关系总览

```mermaid
graph TD
    subgraph "Phase 0"
        T01["T-0.1~0.9<br/>项目初始化"]
    end

    subgraph "Phase 1"
        T11["T-1.1 错误类型"]
        T12["T-1.2 公共类型"]
        T13["T-1.3 DB 初始化"]
        T14["T-1.4 Repository"]
        T15["T-1.5 加密服务"]
        T16["T-1.6 State 注册"]
    end

    subgraph "Phase 2"
        T21["T-2.1 FolderManager"]
        T22["T-2.2 Folder Commands"]
        T23["T-2.3 App 布局"]
        T24["T-2.4 folderStore"]
        T25["T-2.5~2.11 Sidebar + 组件"]
    end

    subgraph "Phase 3"
        T31["T-3.1 文件扫描"]
        T32["T-3.2 缩略图服务"]
        T33["T-3.3 文件操作"]
        T34["T-3.4 File Commands"]
        T35["T-3.5~3.15 前端文件组件"]
    end

    subgraph "Phase 4"
        T41["T-4.1 S3 Connector"]
        T42["T-4.2~4.3 存储配置"]
        T44["T-4.4~4.9 SyncEngine"]
        T410["T-4.10~4.16 同步前端"]
    end

    subgraph "Phase 5"
        T51["T-5.1~5.9<br/>高级功能"]
    end

    subgraph "Phase 6"
        T61["T-6.1~6.10<br/>测试与发布"]
    end

    T01 --> T11
    T01 --> T12
    T11 --> T13
    T12 --> T14
    T13 --> T14
    T14 --> T16
    T15 --> T16

    T16 --> T21
    T21 --> T22
    T01 --> T23
    T22 --> T24
    T24 --> T25

    T21 --> T31
    T16 --> T32
    T21 --> T33
    T31 --> T34
    T32 --> T34
    T33 --> T34
    T34 --> T35

    T16 --> T41
    T15 --> T42
    T41 --> T42
    T41 --> T44
    T44 --> T410

    T35 --> T51
    T410 --> T51
    T51 --> T61
```

### 关键路径

```
T-0.1 → T-1.1 → T-1.3 → T-1.4 → T-1.6 → T-2.1 → T-2.2 → T-2.4 → T-3.1 → T-3.4 → T-3.5 → T-5.1 → T-6.1 → T-6.9
                                         ↘ T-4.1 → T-4.4 → T-4.10 → T-5.3 ↗
```

### 可并行区域

| 并行组                      | 任务                                    | 条件                   |
| --------------------------- | --------------------------------------- | ---------------------- |
| Phase 1 内部                | T-1.1 + T-1.2 可并行                   | 无互相依赖             |
| Phase 2 前后端              | T-2.1~2.2 (后端) ∥ T-2.3 (前端布局)    | 前后端独立开发         |
| Phase 3 前后端              | T-3.1~3.4 (后端) ∥ T-3.6~3.10 (前端壳) | 前端先用 mock 数据     |
| Phase 2+4 后端              | T-2.1 (文件夹) ∥ T-4.1 (S3 连接器)     | 共享 T-1.6 完成即可    |
| Phase 5 内部                | T-5.1~5.9 全部可并行                    | 互不依赖               |
| Phase 6 测试                | T-6.1 ∥ T-6.3 ∥ T-6.7 ∥ T-6.8         | 测试可跨平台并行       |

---

## 10. 风险与缓解

| 风险                                    | 影响   | 缓解措施                                                                  | 涉及任务       |
| --------------------------------------- | ------ | ------------------------------------------------------------------------- | -------------- |
| S3 兼容性差异（不同云厂商行为不一致）   | 高     | Phase 4 优先适配 AWS S3 + MinIO 作为测试基准；腾讯云/阿里云作为 P1 适配  | T-4.1          |
| ffmpeg 缺失导致视频缩略图失败           | 中     | 检测 ffmpeg 可用性，缺失时回退到预置占位图，不阻塞用户操作               | T-3.2          |
| 大文件同步占用网络带宽                  | 中     | 分片上传（T-4.9），可配置并发数，后续可增加限速                           | T-4.8, T-4.9   |
| 多端冲突频繁                            | 中     | 默认 KeepBoth 策略，UI 清晰展示冲突详情，不丢失用户数据                  | T-4.13, T-4.14 |
| Tauri 2 WebView 跨平台渲染差异          | 低     | 使用标准 CSS Grid / Flexbox，避免平台特定 API；Phase 6 做专项验证        | T-6.7, T-6.8   |
| SQLite 并发写入性能瓶颈                 | 低     | WAL 模式 + 连接池，同步写入合并为批量操作                                | T-1.3          |
| 缩略图缓存磁盘占用过大                 | 低     | LRU 淘汰（T-5.4），可配置上限，默认 500MB                                | T-5.4          |
