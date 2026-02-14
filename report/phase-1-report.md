# Phase 1 — Rust 基础设施层 报告

| 字段     | 内容                    |
| -------- | ----------------------- |
| 阶段     | Phase 1                 |
| 状态     | 已完成                  |
| 日期     | 2026-02-12              |

---

## 完成任务

| ID    | 任务                     | 状态 | 备注                                         |
| ----- | ------------------------ | ---- | -------------------------------------------- |
| T-1.1 | 统一错误类型             | Done | MoraError 9 个变体 + Serialize               |
| T-1.2 | 公共类型定义             | Done | 全部类型（Sync/File/Folder/Storage/Conflict）|
| T-1.3 | 数据库初始化与迁移       | Done | SQLite WAL 模式 + 连接池 + 自动迁移          |
| T-1.4 | Repository CRUD 方法     | Done | 7 张表全部 CRUD 方法                          |
| T-1.5 | 加密服务                 | Done | PBKDF2 + AES-256-GCM，含 8 个单元测试        |
| T-1.6 | Tauri State 注册         | Done | AppState (db + crypto) 注入 setup 钩子        |

## 验证结果

| 检查项              | 结果                                       |
| ------------------- | ------------------------------------------ |
| `cargo check`       | 通过，0 warnings                           |
| `cargo test`        | 8 passed, 0 failed                         |
| 加密往返测试        | 通过                                       |
| 不同明文不同密文    | 通过                                       |
| 相同明文不同 nonce  | 通过，解密后仍一致                         |
| 无效密文解密失败    | 通过                                       |

## 实现细节

### 错误体系 (`errors.rs`)
- 9 个错误变体：FileSystem, Database, Storage, Sync, Thumbnail, Crypto, Validation, NotFound, Conflict, Pool
- 实现 `thiserror::Error` 自动派生 Display
- 实现 `serde::Serialize` 以支持 Tauri command 返回

### 类型系统 (`types.rs`)
- SyncStatus, SyncMode, SyncState, SyncProgress
- ThumbnailSize (含 pixels() 和 as_str())
- MediaType (含 from_extension() 支持 18 种格式)
- FolderNode, FileItem, FavoriteItem, RecentFolderItem
- StorageConfig, StorageConfigInput, ConnectionTestResult
- ConflictResolution, ConflictItem, SyncAction
- SUPPORTED_EXTENSIONS 常量

### 数据库 (`db/`)
- **连接池**: r2d2 max_size=8
- **迁移**: 版本号追踪 (app_settings.db_version)，include_str! 嵌入 SQL
- **DDL**: 7 张表 + 7 个索引 + 6 个默认设置
- **Repository**: ~30 个方法覆盖全部表的增删改查

### 加密服务 (`services/crypto.rs`)
- **密钥派生**: PBKDF2-HMAC-SHA256, 100,000 次迭代
- **机器 ID**: Windows 读 MachineGuid, macOS 读 IOPlatformSerialNumber
- **加密**: AES-256-GCM, 随机 96-bit nonce
- **存储格式**: Base64(nonce[12] + ciphertext)

### Tauri State (`lib.rs`)
- setup 钩子中初始化 Database + CryptoService
- AppState { db: Arc<Database>, crypto: Arc<CryptoService> }
- 通过 `app.manage(state)` 注册到 Tauri 管理状态
