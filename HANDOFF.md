# Novel Rewrite Studio Handoff (Updated 2026-05-02)

## Project Location

- Root: `/Users/abcd/Vibecoding/Novel/novel-rewrite-studio`

## Goal

Build a local-first macOS app for long-form novel rewriting with:

- project / volume / chapter management
- character cards and relationship cards
- prompt template management
- chapter workspace with scene-level workflow
- model profile management
- version snapshots and QA reports
- OpenAI-compatible model execution

Stack: `React + TypeScript + Vite + Tauri v2 + SQLite + Zustand + React Query + TipTap`

## Current Reality

**后端部分已实现，还差 2 个关键文件。**

已完成：
- `src-tauri/src/models.rs` — 所有 Rust struct 定义（匹配 TypeScript 类型）
- `src-tauri/src/db.rs` — SQLite 建表 + 种子数据
- `src-tauri/src/error.rs` — 统一错误类型 + 辅助函数
- `Cargo.toml` 已添加 `thiserror = "2"` 和 `tokio`

未完成：
- `src-tauri/src/commands.rs` — 所有 Tauri 命令实现（**最关键**）
- `src-tauri/src/lib.rs` — Tauri builder + 命令注册

## What Exists

### Frontend (完整)

- [src/pages/ProjectPage.tsx](src/pages/ProjectPage.tsx)
- [src/pages/WorkspacePage.tsx](src/pages/WorkspacePage.tsx)
- [src/pages/CharactersPage.tsx](src/pages/CharactersPage.tsx)
- [src/pages/PromptsPage.tsx](src/pages/PromptsPage.tsx)
- [src/pages/ModelsPage.tsx](src/pages/ModelsPage.tsx)
- [src/App.tsx](src/App.tsx)
- [src/types.ts](src/types.ts)
- [src/lib/tauri.ts](src/lib/tauri.ts)
- [src/hooks/useWorkspaceData.ts](src/hooks/useWorkspaceData.ts)
- [src/store/workspaceStore.ts](src/store/workspaceStore.ts)
- [src/components/AppShell.tsx](src/components/AppShell.tsx)
- [src/components/RichTextEditor.tsx](src/components/RichTextEditor.tsx)

### Backend (部分完成)

- [src-tauri/src/models.rs](src-tauri/src/models.rs) — **已完成**，331 行
- [src-tauri/src/db.rs](src-tauri/src/db.rs) — **已完成**，建表 + 种子数据，246 行
- [src-tauri/src/error.rs](src-tauri/src/error.rs) — **已完成**，AppError + 辅助函数，47 行
- [src-tauri/src/main.rs](src-tauri/src/main.rs) — 已存在，调用 `app_lib::run()`
- [src-tauri/Cargo.toml](src-tauri/Cargo.toml) — 已更新，添加了 `thiserror` 和 `tokio`

### 未创建的文件

- `src-tauri/src/commands.rs` — **需要创建**
- `src-tauri/src/lib.rs` — **需要创建**

## 已完成的 Rust 模块详情

### models.rs

所有 Rust struct 定义，使用 `#[derive(Serialize, Deserialize)]`，字段用 `#[serde(rename = "camelCase")]` 匹配前端。

包含的类型：
- 域对象：`ProjectSummary`, `VolumeSummary`, `ChapterSummary`, `CharacterSummary`, `RelationshipCard`, `SceneUnit`, `ChapterVersion`, `PromptTemplate`, `ModelProfile`, `RunLog`, `QaReport`, `ChapterBrief`, `WorkspaceData`
- 输入类型：`UpsertProjectInput`, `UpsertVolumeInput`, `UpsertChapterInput`, `UpsertCharacterInput`, `UpsertRelationshipCardInput`, `UpsertSceneInput`, `UpsertPromptTemplateInput`, `UpsertModelProfileInput`, `SaveChapterVersionInput`, `SaveQaReportInput`, `SaveBriefInput`
- 运行类型：`RunRequest`, `RunResult`, `UsageInfo`
- 导入导出：`ImportChapterResult`, `ExportChapterRequest`

### db.rs

- `init_db(db_path: &Path) -> AppResult<Connection>` — 打开数据库，建表，种子数据
- 12 个表的 CREATE TABLE 语句
- 种子数据：1 个默认项目（"我的小说项目"）、1 个默认卷（"第一卷"）、2 个模型配置（DeepSeek V4 Pro/Flash）、5 个默认提示模板
- 用 `SELECT COUNT(*) FROM projects` 判断是否需要种子

### error.rs

- `AppError` 枚举：`Db`, `Io`, `Reqwest`, `Json`, `Keyring`, `General`
- 实现了 `Serialize`（Tauri 需要）和 `From` 转换
- 辅助函数：`parse_json_string_array`, `to_json_string_array`, `truncate`

## 需要创建的文件

### 1. `src-tauri/src/commands.rs` (最关键)

需要实现 18 个 Tauri 命令。以下是每个命令的详细规格：

#### `load_workspace` — 加载所有数据

```rust
#[tauri::command]
pub fn load_workspace(state: State<AppState>) -> Result<WorkspaceData, AppError>
```

- 从 SQLite 读取所有 12 个表
- 组装 `WorkspaceData` 返回
- `projects` 表只取第一行作为 `project`（单项目应用）
- JSON TEXT 列需要解析：`default_model_profile_ids` -> `Vec<String>`, `variables` -> `Vec<String>`, `blocking_issues`/`risks`/`suggestions` -> `Vec<String>`
- `needs_refine` 从 INTEGER 转为 bool

#### Upsert 命令 (8 个)

统一模式：`id` 为 None 或空 -> INSERT（生成 UUID），否则 UPDATE。

- `upsert_project(payload: UpsertProjectInput)` -> `ProjectSummary`
  - INSERT/UPDATE projects 表
  - `default_model_profile_ids` 序列化为 JSON TEXT
  - 返回完整的 ProjectSummary

- `upsert_volume(payload: UpsertVolumeInput)` -> `()`
- `upsert_chapter(payload: UpsertChapterInput)` -> `()`
- `upsert_character(payload: UpsertCharacterInput)` -> `()`
- `upsert_relationship_card(payload: UpsertRelationshipCardInput)` -> `RelationshipCard`
- `upsert_scene(payload: UpsertSceneInput)` -> `SceneUnit`
  - `needs_refine` bool -> INTEGER (0/1)
- `upsert_prompt_template(payload: UpsertPromptTemplateInput)` -> `PromptTemplate`
  - `variables` 序列化为 JSON TEXT
- `upsert_model_profile(payload: UpsertModelProfileInput)` -> `ModelProfile`

#### Save 命令 (3 个)

- `save_chapter_version(payload: SaveChapterVersionInput)` -> `()`
  - 总是 INSERT 新版本行

- `save_brief(payload: SaveBriefInput)` -> `()`
  - 如果该 chapterId 已有 brief，UPDATE；否则 INSERT

- `save_qa_report(payload: SaveQaReportInput)` -> `QaReport`
  - 总是 INSERT 新报告
  - `blocking_issues`, `risks`, `suggestions` 序列化为 JSON TEXT

#### `list_run_logs` -> `Vec<RunLog>`

```rust
#[tauri::command]
pub fn list_run_logs(state: State<AppState>) -> Result<Vec<RunLog>, AppError>
```

#### `run_prompt` — 模型执行

```rust
#[tauri::command]
pub async fn run_prompt(payload: RunRequest, state: State<'_, AppState>) -> Result<RunResult, AppError>
```

实现步骤：
1. 从 `model_profiles` 表读取配置（用 `model_profile_id`）
2. 从 keyring 读取 API key：`keyring::Entry::new("novel-rewrite-studio", &model_profile_id).get_password()`
3. 从 `prompt_templates` 表读取模板（用 `template_id`）
4. 渲染 user prompt：用 `input_bundle` 中的值替换 `user_prompt_template` 中的 `{{key}}` 占位符
5. 发送 POST 请求到 `{base_url}/chat/completions`：
   ```json
   {
     "model": model_id,
     "messages": [
       {"role": "system", "content": system_prompt},
       {"role": "user", "content": rendered_user_prompt}
     ],
     "temperature": temperature,
     "top_p": top_p,
     "max_tokens": max_tokens
   }
   ```
6. 解析响应：提取 `choices[0].message.content` 和 `usage`
7. 记录 `run_logs`（input_summary 截断前 200 字，output_summary 截断前 200 字）
8. 如果 `persist_output` 为 true，INSERT `chapter_versions` 并返回 `version_id`
9. 返回 `RunResult { output_text, version_id, usage_info, latency_ms, error: None }`

错误处理：API 调用失败时仍记录 run_log（status: "error"），返回 RunResult 带 error 字段。

#### API Key 命令 (3 个)

- `save_api_key(model_profile_id: String, api_key: String)` -> `()`
  - `keyring::Entry::new("novel-rewrite-studio", &model_profile_id).set_password(&api_key)?`

- `delete_api_key(model_profile_id: String)` -> `()`
  - `entry.delete_credential()?`（注意 keyring v4 API）

- `get_api_key_status(model_profile_id: String)` -> `bool`
  - `entry.get_password().is_ok()`

#### Import/Export 命令 (2 个)

- `import_chapter_file()` -> `ImportChapterResult`
  - 使用 `rfd::AsyncFileDialog` 打开文件选择器（.txt, .md, .docx）
  - 读取文件内容
  - 对于 .docx：用 `zip` crate 解压，从 `word/document.xml` 中用 `regex` 提取纯文本
  - 返回 `{ title: 文件名去扩展名, content: 文本 }`

- `export_chapter(payload: ExportChapterRequest)` -> `String`
  - 从 DB 读取 chapter 的所有 scene_units，拼接 output_text
  - 如果 format = "md"，写入 .md 文件
  - 如果 format = "docx"，用 `docx-rs` 生成 .docx
  - 使用 `rfd::AsyncFileDialog` 保存文件对话框
  - 返回保存路径

#### AppState 定义

```rust
pub struct AppState {
    pub db: Mutex<Connection>,
}
```

### 2. `src-tauri/src/lib.rs`

```rust
mod models;
mod db;
mod error;
mod commands;

use std::sync::Mutex;
use rusqlite::Connection;
use commands::AppState;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir().expect("no app data dir");
            std::fs::create_dir_all(&app_dir).expect("cannot create app dir");
            let db_path = app_dir.join("novel-rewrite.db");
            let conn = db::init_db(&db_path).expect("db init failed");
            app.manage(AppState { db: Mutex::new(conn) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_workspace,
            commands::upsert_project,
            commands::upsert_volume,
            commands::upsert_chapter,
            commands::upsert_character,
            commands::upsert_relationship_card,
            commands::upsert_scene,
            commands::upsert_prompt_template,
            commands::upsert_model_profile,
            commands::save_chapter_version,
            commands::save_brief,
            commands::save_qa_report,
            commands::run_prompt,
            commands::import_chapter_file,
            commands::export_chapter,
            commands::save_api_key,
            commands::delete_api_key,
            commands::get_api_key_status,
            commands::list_run_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### 3. 更新 `src-tauri/capabilities/default.json`

需要添加 `dialog:default` 和 `fs:default` 权限：

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "enables the default permissions",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "dialog:default",
    "fs:default"
  ]
}
```

## 前端契约参考

前端调用方式（来自 `src/lib/tauri.ts`）：

| Tauri 命令 | 前端传参方式 | 返回类型 |
|---|---|---|
| `load_workspace` | 无参 | `WorkspaceData` |
| `upsert_project` | `{ payload }` | `ProjectSummary` |
| `upsert_volume` | `{ payload }` | void |
| `upsert_chapter` | `{ payload }` | void |
| `upsert_character` | `{ payload }` | void |
| `upsert_relationship_card` | `{ payload }` | `RelationshipCard` |
| `upsert_scene` | `{ payload }` | `SceneUnit` |
| `upsert_prompt_template` | `{ payload }` | `PromptTemplate` |
| `upsert_model_profile` | `{ payload }` | `ModelProfile` |
| `save_chapter_version` | `{ payload }` | void |
| `save_brief` | `{ payload }` | void |
| `save_qa_report` | `{ payload }` | `QaReport` |
| `run_prompt` | `{ payload }` | `RunResult` |
| `import_chapter_file` | 无参 | `ImportChapterResult` |
| `export_chapter` | `{ payload }` | `string` |
| `save_api_key` | `{ modelProfileId, apiKey }` | void |
| `delete_api_key` | `{ modelProfileId }` | void |
| `get_api_key_status` | `{ modelProfileId }` | `boolean` |
| `list_run_logs` | 无参 | `RunLog[]` |

**重要**：前端传参用 camelCase（`modelProfileId`），Tauri v2 会自动转为 snake_case（`model_profile_id`）。Rust 命令参数名必须用 snake_case。

## Cargo.toml 当前依赖

```toml
[dependencies]
serde_json = "1.0"
serde = { version = "1.0", features = ["derive"] }
log = "0.4"
tauri = { version = "2.10.3" }
tauri-plugin-log = "2"
tauri-plugin-dialog = "2.7.0"
tauri-plugin-fs = "2.5.0"
rusqlite = { version = "0.39.0", features = ["bundled"] }
reqwest = { version = "0.13.3", features = ["json", "rustls-tls"] }
uuid = { version = "1.23.1", features = ["v4", "serde"] }
chrono = { version = "0.4.42", features = ["serde"] }
keyring = "4.0.0"
base64 = "0.22.1"
rfd = "0.17.2"
docx-rs = "0.4.20"
zip = "2.4.2"
regex = "1.12.2"
thiserror = "2"
tokio = { version = "1", features = ["full"] }
```

## 实现顺序

1. **创建 `commands.rs`** — 最关键，约 600-800 行
2. **创建 `lib.rs`** — 约 40 行
3. **更新 `capabilities/default.json`** — 添加权限
4. **运行 `cargo check`** — 验证编译
5. **运行 `pnpm build`** — 验证前端构建
6. **运行 `cargo tauri dev`** — 验证应用启动

## 前端已知问题（后端完成后修复）

- `useMemo` 误用：ProjectPage, CharactersPage, PromptsPage, ModelsPage 中用 `useMemo` 做状态同步，应改为 `useEffect`

## 验证清单

- [ ] `cargo check --manifest-path src-tauri/Cargo.toml` 通过
- [ ] `pnpm build` 通过
- [ ] `cargo tauri dev` 启动应用
- [ ] UI 无 invoke 错误
- [ ] `load_workspace` 返回种子数据
- [ ] 可以创建/编辑项目、章节、角色、模板、模型配置
- [ ] 可以执行模型调用
- [ ] 可以导入/导出文件
