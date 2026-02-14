# Phase 3 — 文件展示与操作 报告

| 字段     | 内容                    |
| -------- | ----------------------- |
| 阶段     | Phase 3                 |
| 状态     | 已完成                  |
| 日期     | 2026-02-12              |

---

## 完成任务

| ID     | 任务                     | 状态 | 备注                                           |
| ------ | ------------------------ | ---- | ---------------------------------------------- |
| T-3.1  | 文件扫描与入库           | Done | scan_folder + list_files 方法                  |
| T-3.2  | 缩略图生成服务           | Done | 图片缩放 (image crate) + 视频/音频占位图      |
| T-3.3  | 文件操作服务             | Done | rename/move/copy/delete + 批量操作             |
| T-3.4  | 文件/缩略图 Tauri Commands| Done | 9 个命令注册                                   |
| T-3.5  | fileStore 状态管理       | Done | 完整 CRUD + 选择逻辑 + viewMode 持久化        |
| T-3.6  | ContentArea 容器组件     | Done | 视图切换 + 空状态 + 右键菜单                   |
| T-3.7  | GridView 组件            | Done | CSS Grid auto-fill + @tanstack/react-virtual   |
| T-3.8  | ListView 组件            | Done | 列表布局 + 虚拟滚动                            |
| T-3.9  | MediaItem 组件           | Done | 缩略图占位 + 选中态 + 拖拽源                   |
| T-3.10 | ViewSwitcher 组件        | Done | 4 种模式切换 + Memphis 金色高亮                |
| T-3.11 | useSelection Hook        | Done | 单选/Ctrl 多选/Shift 范围选/全选/清除          |
| T-3.12 | useDragAndDrop Hook      | Done | HTML5 DnD + application/mora-files 数据格式    |
| T-3.13 | 文件右键菜单             | Done | 复用 ContextMenu 组件                          |
| T-3.14 | ConfirmDialog 组件       | Done | Phase 2 已完成                                 |
| T-3.15 | 虚拟滚动集成             | Done | @tanstack/react-virtual 网格 + 列表模式        |

## 验证结果

| 检查项              | 结果                                       |
| ------------------- | ------------------------------------------ |
| `cargo check`       | 通过，1 warning (dead_code scan_folder)    |
| `npx tsc --noEmit`  | 通过，0 errors                             |
| `npx vite build`    | 通过，200KB JS + 15.5KB CSS               |

## 后端新增

### 文件操作方法 (FolderManager)
- `list_files` / `scan_folder` — 查询 DB 返回文件列表
- `rename_file` — 路径更新 + 扩展名保留
- `move_files` / `copy_files` — 批量操作，新路径计算
- `delete_files` — 批量删除 (DB CASCADE)
- `get_file_info` — 单文件详情

### 缩略图服务 (ThumbnailGenerator)
- 缓存路径: `{app_data}/thumbnails/{content_hash}/{size}.webp`
- 图片: image crate Lanczos3 缩放
- 视频/音频: 占位图（ffmpeg 集成延后）

### 新增 Tauri Commands (9 个)
```
list_files, rename_file, move_files, copy_files, delete_files,
get_file_info, get_thumbnail, batch_get_thumbnails, clear_thumbnail_cache
```

## 前端新增

### 视图模式
| 模式 | 缩略图尺寸 | 网格列宽  | 布局               |
| ---- | ---------- | --------- | ------------------ |
| xl   | 256px      | 280px     | CSS Grid auto-fill |
| lg   | 128px      | 160px     | CSS Grid auto-fill |
| md   | 64px       | 96px      | CSS Grid auto-fill |
| sm   | 32px       | 全宽      | 列表 (每行一项)    |

### 多选行为
- 单击: 清除已有选择，选中当前
- Ctrl/Cmd+Click: 追加/取消
- Shift+Click: 范围选择
- Ctrl/Cmd+A: 全选

### 拖放
- 数据格式: `application/mora-files` + JSON file ID 数组
- 拖拽源: MediaItem (选中项)
- 拖放目标: FolderTree 节点

### Memphis UI 风格
- 选中项: `border-2 border-[#ffd700] shadow-[4px_4px_0_#ffd700]`
- 媒体类型色: image=#ff6b6b, video=#4ecdc4, audio=#a855f7
- 空状态: 大图标 + 引导文案 + Memphis 卡片
