use rusqlite::Connection;
use std::path::Path;

use crate::error::AppResult;

pub fn init_db(db_path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    create_tables(&conn)?;
    seed_if_empty(&conn)?;
    Ok(conn)
}

fn create_tables(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
CREATE TABLE IF NOT EXISTS projects (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  default_workflow TEXT NOT NULL DEFAULT 'default',
  default_model_profile_ids TEXT NOT NULL DEFAULT '[]',
  export_format TEXT NOT NULL DEFAULT 'md',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS volumes (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL,
  title TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS chapters (
  id TEXT PRIMARY KEY,
  volume_id TEXT NOT NULL,
  title TEXT NOT NULL,
  chapter_number INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'draft',
  source_text TEXT NOT NULL DEFAULT '',
  summary TEXT NOT NULL DEFAULT '',
  active_version_id TEXT,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS characters (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL,
  name TEXT NOT NULL,
  role_label TEXT NOT NULL DEFAULT '',
  archetype TEXT NOT NULL DEFAULT '',
  summary TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS relationship_cards (
  id TEXT PRIMARY KEY,
  character_id TEXT NOT NULL,
  chapter_scope TEXT,
  stage TEXT NOT NULL DEFAULT '',
  attraction_triggers TEXT NOT NULL DEFAULT '',
  boundaries TEXT NOT NULL DEFAULT '',
  initiative_style TEXT NOT NULL DEFAULT '',
  loss_control_triggers TEXT NOT NULL DEFAULT '',
  next_hook TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS scene_units (
  id TEXT PRIMARY KEY,
  chapter_id TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  title TEXT NOT NULL DEFAULT '',
  summary TEXT NOT NULL DEFAULT '',
  brief TEXT NOT NULL DEFAULT '',
  needs_refine INTEGER NOT NULL DEFAULT 0,
  output_text TEXT NOT NULL DEFAULT '',
  latest_version_id TEXT,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS chapter_versions (
  id TEXT PRIMARY KEY,
  chapter_id TEXT NOT NULL,
  scene_id TEXT,
  source_step TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  content TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS chapter_briefs (
  id TEXT PRIMARY KEY,
  chapter_id TEXT NOT NULL,
  charisma_brief TEXT NOT NULL DEFAULT '',
  relationship_brief TEXT NOT NULL DEFAULT '',
  merged_brief TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS prompt_templates (
  id TEXT PRIMARY KEY,
  agent_type TEXT NOT NULL,
  step_type TEXT NOT NULL,
  label TEXT NOT NULL,
  system_prompt TEXT NOT NULL DEFAULT '',
  user_prompt_template TEXT NOT NULL DEFAULT '',
  variables TEXT NOT NULL DEFAULT '[]',
  model_profile_id TEXT,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS model_profiles (
  id TEXT PRIMARY KEY,
  provider_name TEXT NOT NULL,
  label TEXT NOT NULL,
  base_url TEXT NOT NULL,
  model_id TEXT NOT NULL,
  temperature REAL NOT NULL DEFAULT 0.7,
  top_p REAL NOT NULL DEFAULT 0.9,
  max_tokens INTEGER NOT NULL DEFAULT 4096,
  extra_params_json TEXT NOT NULL DEFAULT '{}',
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS run_logs (
  id TEXT PRIMARY KEY,
  chapter_id TEXT,
  scene_id TEXT,
  agent_type TEXT NOT NULL,
  step_type TEXT NOT NULL,
  input_summary TEXT NOT NULL DEFAULT '',
  output_summary TEXT NOT NULL DEFAULT '',
  latency_ms INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'success',
  error_message TEXT,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS qa_reports (
  id TEXT PRIMARY KEY,
  chapter_id TEXT NOT NULL,
  version_id TEXT,
  status TEXT NOT NULL,
  blocking_issues TEXT NOT NULL DEFAULT '[]',
  risks TEXT NOT NULL DEFAULT '[]',
  suggestions TEXT NOT NULL DEFAULT '[]',
  raw_text TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
",
    )?;
    Ok(())
}

fn seed_if_empty(conn: &Connection) -> AppResult<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }

    let now = chrono::Utc::now().to_rfc3339();
    let project_id = uuid::Uuid::new_v4().to_string();
    let volume_id = uuid::Uuid::new_v4().to_string();
    let mp_pro_id = uuid::Uuid::new_v4().to_string();
    let mp_flash_id = uuid::Uuid::new_v4().to_string();

    // 默认项目
    conn.execute(
        "INSERT INTO projects (id, name, description, default_workflow, default_model_profile_ids, export_format, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            project_id,
            "我的小说项目",
            "",
            "default",
            format!("[\"{}\",\"{}\"]", mp_pro_id, mp_flash_id),
            "md",
            now,
            now,
        ],
    )?;

    // 默认卷
    conn.execute(
        "INSERT INTO volumes (id, project_id, title, sort_order) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![volume_id, project_id, "第一卷", 0],
    )?;

    // 模型配置
    conn.execute(
        "INSERT INTO model_profiles (id, provider_name, label, base_url, model_id, temperature, top_p, max_tokens, extra_params_json, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![mp_pro_id, "deepseek", "DeepSeek V4 Pro", "https://api.deepseek.com", "deepseek-chat", 0.7, 0.9, 8192, "{}", now],
    )?;
    conn.execute(
        "INSERT INTO model_profiles (id, provider_name, label, base_url, model_id, temperature, top_p, max_tokens, extra_params_json, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![mp_flash_id, "deepseek", "DeepSeek V4 Flash", "https://api.deepseek.com", "deepseek-reasoner", 0.5, 0.9, 8192, "{}", now],
    )?;

    // 默认提示模板
    let templates = [
        (
            "charisma_director",
            "brief_charisma",
            "魅力简报",
            "你是一位资深小说魅力指导。你的任务是分析章节内容，提炼角色魅力要素和情感张力。",
            "章节标题：{{chapter_title}}\n章节摘要：{{chapter_summary}}\n原文：{{chapter_text}}\n角色卡：{{character_cards}}\n\n请生成魅力简报，重点分析：\n1. 角色魅力要素\n2. 情感张力点\n3. 读者吸引力钩子",
            "[\"chapter_title\",\"chapter_summary\",\"chapter_text\",\"character_cards\"]",
        ),
        (
            "relationship_editor",
            "brief_relationship",
            "关系简报",
            "你是一位关系编辑专家。你的任务是分析角色间的关系动态，提炼关系推进要素。",
            "章节标题：{{chapter_title}}\n章节摘要：{{chapter_summary}}\n原文：{{chapter_text}}\n角色卡：{{character_cards}}\n\n请生成关系简报，重点分析：\n1. 角色关系动态\n2. 关系推进要素\n3. 情感边界与突破点",
            "[\"chapter_title\",\"chapter_summary\",\"chapter_text\",\"character_cards\"]",
        ),
        (
            "scene_writer",
            "scene_rewrite",
            "场景改写",
            "你是一位专业的小说场景改写作者。根据简报和原文，改写场景使其更具吸引力和张力。",
            "场景标题：{{scene_title}}\n场景摘要：{{scene_summary}}\n合并简报：{{merged_brief}}\n原文：{{scene_text}}\n\n请改写这个场景，保持原文核心情节，增强表现力。",
            "[\"scene_title\",\"scene_summary\",\"merged_brief\",\"scene_text\"]",
        ),
        (
            "intimacy_refiner",
            "scene_refine",
            "场景精修",
            "你是一位精细的文字打磨专家。对改写后的场景进行精修，优化语言节奏和情感表达。",
            "场景标题：{{scene_title}}\n场景摘要：{{scene_summary}}\n场景简报：{{scene_brief}}\n当前文本：{{scene_text}}\n\n请精修这个场景，优化语言节奏，增强情感深度。",
            "[\"scene_title\",\"scene_summary\",\"scene_brief\",\"scene_text\"]",
        ),
        (
            "consistency_qa",
            "chapter_qa",
            "章节质检",
            "你是一位小说质量审核员。检查章节的一致性、逻辑性和表现力，给出通过或修改建议。",
            "章节标题：{{chapter_title}}\n章节摘要：{{chapter_summary}}\n章节文本：{{chapter_text}}\n\n请进行质量检查，评估：\n1. 情节一致性\n2. 角色行为合理性\n3. 语言表现力\n4. 节奏感\n\n如果质量达标，回复\"通过\"；否则列出需要修改的问题。",
            "[\"chapter_title\",\"chapter_summary\",\"chapter_text\"]",
        ),
    ];

    for (agent_type, step_type, label, sys, user, vars) in &templates {
        let id = uuid::Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO prompt_templates (id, agent_type, step_type, label, system_prompt, user_prompt_template, variables, model_profile_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8)",
            rusqlite::params![id, agent_type, step_type, label, sys, user, vars, now],
        )?;
    }

    Ok(())
}
