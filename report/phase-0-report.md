# Phase 0 — 项目初始化 报告

| 字段     | 内容                    |
| -------- | ----------------------- |
| 阶段     | Phase 0                 |
| 状态     | 已完成                  |
| 日期     | 2026-02-12              |

---

## 完成任务

| ID    | 任务                       | 状态 | 备注                                       |
| ----- | -------------------------- | ---- | ------------------------------------------ |
| T-0.1 | 初始化 Tauri 2 项目        | Done | 手动搭建（CLI 非交互模式不可用）           |
| T-0.2 | 配置前端工具链             | Done | Vite 6 + React 18 + TypeScript 5           |
| T-0.3 | 创建项目目录结构           | Done | 与 Spec §2 完全一致                        |
| T-0.4 | 配置 Rust 依赖             | Done | 全部 crate 已声明，cargo check 通过        |
| T-0.5 | 配置前端依赖               | Done | npm install 成功，0 vulnerabilities        |
| T-0.6 | 配置 Tauri 2 Capabilities  | Done | default.json 含全部所需权限                |
| T-0.9 | 窗口图标生成               | Done | 使用 Memphis 风格 "M" logo                 |

## 验证结果

| 检查项              | 结果                                       |
| ------------------- | ------------------------------------------ |
| `cargo check`       | 通过，0 warnings                           |
| `npx tsc --noEmit`  | 通过，0 errors                             |
| `npx vite build`    | 通过，产出 dist/ (165KB JS + 14KB CSS)     |
| `npm install`       | 154 packages, 0 vulnerabilities            |

## 产出文件清单

```
mora/
├── package.json                    # 前端依赖配置
├── tsconfig.json                   # TypeScript 配置
├── tsconfig.node.json              # Vite TS 配置
├── vite.config.ts                  # Vite 构建配置
├── tailwind.config.js              # TailwindCSS (Memphis 主题)
├── postcss.config.js               # PostCSS 配置
├── index.html                      # HTML 入口
├── app-icon.svg                    # 源图标
├── src-tauri/
│   ├── Cargo.toml                  # Rust 依赖 (17 crates)
│   ├── build.rs                    # Tauri build script
│   ├── tauri.conf.json             # Tauri 配置 (1200x800 窗口)
│   ├── capabilities/default.json   # 权限声明
│   ├── icons/                      # 全平台图标
│   └── src/
│       ├── main.rs                 # 入口
│       ├── lib.rs                  # 库入口 + AppState
│       ├── errors.rs               # 占位
│       ├── types.rs                # 占位
│       ├── commands/               # 5 个命令模块占位
│       ├── services/               # 5 个服务模块占位
│       └── db/                     # DB 模块 + migrations 占位
├── src/
│   ├── main.tsx                    # React 入口
│   ├── App.tsx                     # 根组件 (三栏布局)
│   ├── vite-env.d.ts
│   ├── styles/globals.css          # Memphis 全局样式
│   ├── types/index.ts              # 全部 TS 类型定义
│   ├── stores/                     # 4 个 Zustand store
│   │   ├── folderStore.ts
│   │   ├── fileStore.ts
│   │   ├── syncStore.ts
│   │   └── settingsStore.ts
│   ├── hooks/                      # 3 个自定义 Hook
│   │   ├── useTauriCommand.ts
│   │   ├── useSelection.ts
│   │   └── useDragAndDrop.ts
│   ├── i18n/                       # 国际化
│   │   ├── index.ts
│   │   ├── zh-CN.json
│   │   └── en-US.json
│   └── components/                 # 17 个 UI 组件
│       ├── Sidebar/                # 4 组件
│       ├── Content/                # 4 组件
│       ├── Toolbar/                # 4 组件
│       ├── StatusBar/              # 1 组件
│       ├── Dialogs/                # 3 组件
│       └── ContextMenu/            # 1 组件
```

## Memphis UI 风格说明

参考 `example/ui.html`，提取了以下设计 Token：

| 元素          | 样式                                                  |
| ------------- | ----------------------------------------------------- |
| 卡片          | `bg-white border-2 border-black shadow-[6px_6px_0_#ffd700]` |
| 主按钮        | `bg-[#ff6b6b] text-white font-bold border-2 border-black shadow-[4px_4px_0_black] rounded-full` |
| 次按钮        | `border-2 border-black bg-white shadow-[4px_4px_0_#ffd700] rounded-full` |
| 输入框        | `border-2 border-black shadow-[3px_3px_0_#ffd700]`   |
| 圆角          | 仅按钮使用 rounded-full，其余元素 sharp corners       |
| 强调色        | `#ff6b6b` (红), `#ffd700` (金), `#4ecdc4` (青)       |

这些已封装为 TailwindCSS 组件类：`memphis-card`, `memphis-btn-primary`, `memphis-btn-secondary`, `memphis-input`。
