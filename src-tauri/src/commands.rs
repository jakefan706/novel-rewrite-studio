use std::{
    io::{Cursor, Read},
    sync::Mutex,
    time::Instant,
};

use chrono::Utc;
use docx_rs::{Docx, Paragraph, Run};
use keyring_core::Entry;
use regex::Regex;
use reqwest::Client;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use tauri::State;
use uuid::Uuid;
use zip::ZipArchive;

use crate::{
    error::{parse_json_string_array, to_json_string_array, truncate, AppError, AppResult},
    models::*,
};

pub struct AppState {
    pub db: Mutex<Connection>,
}

fn now() -> String {
    Utc::now().to_rfc3339()
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

fn lock_db<'a>(state: &'a State<'_, AppState>) -> AppResult<std::sync::MutexGuard<'a, Connection>> {
    state
        .db
        .lock()
        .map_err(|e| AppError::General(format!("数据库锁定失败: {e}")))
}

fn keyring_entry(model_profile_id: &str) -> AppResult<Entry> {
    keyring::use_native_store(false)?;
    Entry::new("novel-rewrite-studio", model_profile_id).map_err(AppError::from)
}

fn project_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectSummary> {
    let default_model_profile_ids: String = row.get(4)?;
    Ok(ProjectSummary {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        default_workflow: row.get(3)?,
        default_model_profile_ids: parse_json_string_array(&default_model_profile_ids),
        export_format: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn relationship_card_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RelationshipCard> {
    Ok(RelationshipCard {
        id: row.get(0)?,
        character_id: row.get(1)?,
        chapter_scope: row.get(2)?,
        stage: row.get(3)?,
        attraction_triggers: row.get(4)?,
        boundaries: row.get(5)?,
        initiative_style: row.get(6)?,
        loss_control_triggers: row.get(7)?,
        next_hook: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn scene_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SceneUnit> {
    let needs_refine: i64 = row.get(6)?;
    Ok(SceneUnit {
        id: row.get(0)?,
        chapter_id: row.get(1)?,
        sort_order: row.get(2)?,
        title: row.get(3)?,
        summary: row.get(4)?,
        brief: row.get(5)?,
        needs_refine: needs_refine != 0,
        output_text: row.get(7)?,
        latest_version_id: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn prompt_template_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PromptTemplate> {
    let variables: String = row.get(6)?;
    Ok(PromptTemplate {
        id: row.get(0)?,
        agent_type: row.get(1)?,
        step_type: row.get(2)?,
        label: row.get(3)?,
        system_prompt: row.get(4)?,
        user_prompt_template: row.get(5)?,
        variables: parse_json_string_array(&variables),
        model_profile_id: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

fn model_profile_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ModelProfile> {
    Ok(ModelProfile {
        id: row.get(0)?,
        provider_name: row.get(1)?,
        label: row.get(2)?,
        base_url: row.get(3)?,
        model_id: row.get(4)?,
        temperature: row.get(5)?,
        top_p: row.get(6)?,
        max_tokens: row.get(7)?,
        extra_params_json: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn qa_report_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<QaReport> {
    let blocking_issues: String = row.get(4)?;
    let risks: String = row.get(5)?;
    let suggestions: String = row.get(6)?;
    Ok(QaReport {
        id: row.get(0)?,
        chapter_id: row.get(1)?,
        version_id: row.get(2)?,
        status: row.get(3)?,
        blocking_issues: parse_json_string_array(&blocking_issues),
        risks: parse_json_string_array(&risks),
        suggestions: parse_json_string_array(&suggestions),
        raw_text: row.get(7)?,
        created_at: row.get(8)?,
    })
}

fn choose_id(id: Option<String>) -> String {
    id.and_then(|v| {
        let trimmed = v.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
    .unwrap_or_else(new_id)
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn extract_docx_text(bytes: &[u8]) -> AppResult<String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| AppError::General(format!("解析 docx 失败: {e}")))?;

    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .map_err(|e| AppError::General(format!("docx 缺少 document.xml: {e}")))?
        .read_to_string(&mut xml)?;

    let re_line = Regex::new(r"</w:p>|<w:br\s*/?>")
        .map_err(|e| AppError::General(format!("正则错误: {e}")))?;
    let re_tag = Regex::new(r"<[^>]+>").map_err(|e| AppError::General(format!("正则错误: {e}")))?;

    let with_break = re_line.replace_all(&xml, "\n");
    let without_tags = re_tag.replace_all(&with_break, "");
    let decoded = decode_xml_entities(&without_tags);
    Ok(decoded
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n"))
}

fn insert_run_log(
    conn: &Connection,
    payload: &RunRequest,
    input_summary: &str,
    output_summary: &str,
    latency_ms: i64,
    status: &str,
    error_message: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO run_logs (id, chapter_id, scene_id, agent_type, step_type, input_summary, output_summary, latency_ms, status, error_message, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            new_id(),
            payload.chapter_id,
            payload.scene_id,
            payload.agent_type,
            payload.step_type,
            input_summary,
            output_summary,
            latency_ms,
            status,
            error_message,
            now(),
        ],
    )?;
    Ok(())
}

#[tauri::command]
pub fn load_workspace(state: State<'_, AppState>) -> Result<WorkspaceData, AppError> {
    let conn = lock_db(&state)?;

    let project = conn
        .query_row(
            "SELECT id, name, description, default_workflow, default_model_profile_ids, export_format, created_at, updated_at
             FROM projects
             ORDER BY created_at ASC
             LIMIT 1",
            [],
            project_from_row,
        )
        .optional()?
        .ok_or_else(|| AppError::General("项目不存在，请先初始化".to_string()))?;

    let mut stmt = conn
        .prepare("SELECT id, project_id, title, sort_order FROM volumes ORDER BY sort_order ASC")?;
    let volumes = stmt
        .query_map([], |row| {
            Ok(VolumeSummary {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                sort_order: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, volume_id, title, chapter_number, status, source_text, summary, active_version_id, updated_at
         FROM chapters
         ORDER BY chapter_number ASC",
    )?;
    let chapters = stmt
        .query_map([], |row| {
            Ok(ChapterSummary {
                id: row.get(0)?,
                volume_id: row.get(1)?,
                title: row.get(2)?,
                chapter_number: row.get(3)?,
                status: row.get(4)?,
                source_text: row.get(5)?,
                summary: row.get(6)?,
                active_version_id: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, project_id, name, role_label, archetype, summary, notes, created_at, updated_at
         FROM characters
         ORDER BY created_at ASC",
    )?;
    let characters = stmt
        .query_map([], |row| {
            Ok(CharacterSummary {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                role_label: row.get(3)?,
                archetype: row.get(4)?,
                summary: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, character_id, chapter_scope, stage, attraction_triggers, boundaries, initiative_style, loss_control_triggers, next_hook, updated_at
         FROM relationship_cards
         ORDER BY updated_at DESC",
    )?;
    let relationship_cards = stmt
        .query_map([], relationship_card_from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, chapter_id, sort_order, title, summary, brief, needs_refine, output_text, latest_version_id, updated_at
         FROM scene_units
         ORDER BY chapter_id ASC, sort_order ASC",
    )?;
    let scenes = stmt
        .query_map([], scene_from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, chapter_id, scene_id, source_step, title, content, notes, created_at
         FROM chapter_versions
         ORDER BY created_at DESC",
    )?;
    let versions = stmt
        .query_map([], |row| {
            Ok(ChapterVersion {
                id: row.get(0)?,
                chapter_id: row.get(1)?,
                scene_id: row.get(2)?,
                source_step: row.get(3)?,
                title: row.get(4)?,
                content: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, agent_type, step_type, label, system_prompt, user_prompt_template, variables, model_profile_id, updated_at
         FROM prompt_templates
         ORDER BY updated_at DESC",
    )?;
    let prompt_templates = stmt
        .query_map([], prompt_template_from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, provider_name, label, base_url, model_id, temperature, top_p, max_tokens, extra_params_json, updated_at
         FROM model_profiles
         ORDER BY updated_at DESC",
    )?;
    let model_profiles = stmt
        .query_map([], model_profile_from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let run_logs = list_run_logs_impl(&conn)?;

    let mut stmt = conn.prepare(
        "SELECT id, chapter_id, version_id, status, blocking_issues, risks, suggestions, raw_text, created_at
         FROM qa_reports
         ORDER BY created_at DESC",
    )?;
    let qa_reports = stmt
        .query_map([], qa_report_from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, chapter_id, charisma_brief, relationship_brief, merged_brief, updated_at
         FROM chapter_briefs
         ORDER BY updated_at DESC",
    )?;
    let briefs = stmt
        .query_map([], |row| {
            Ok(ChapterBrief {
                id: row.get(0)?,
                chapter_id: row.get(1)?,
                charisma_brief: row.get(2)?,
                relationship_brief: row.get(3)?,
                merged_brief: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(WorkspaceData {
        project,
        volumes,
        chapters,
        characters,
        relationship_cards,
        scenes,
        versions,
        prompt_templates,
        model_profiles,
        run_logs,
        qa_reports,
        briefs,
    })
}

#[tauri::command]
pub fn upsert_project(
    payload: UpsertProjectInput,
    state: State<'_, AppState>,
) -> Result<ProjectSummary, AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);

    let exists: bool = conn
        .query_row(
            "SELECT 1 FROM projects WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE projects SET name = ?1, description = ?2, export_format = ?3, updated_at = ?4 WHERE id = ?5",
            params![payload.name, payload.description, payload.export_format, timestamp, id],
        )?;
    } else {
        conn.execute(
            "INSERT INTO projects (id, name, description, default_workflow, default_model_profile_ids, export_format, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                payload.name,
                payload.description,
                "default",
                "[]",
                payload.export_format,
                timestamp,
                timestamp
            ],
        )?;
    }

    conn.query_row(
        "SELECT id, name, description, default_workflow, default_model_profile_ids, export_format, created_at, updated_at
         FROM projects WHERE id = ?1",
        params![id],
        project_from_row,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn upsert_volume(
    payload: UpsertVolumeInput,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let id = choose_id(payload.id);
    let exists = conn
        .query_row(
            "SELECT 1 FROM volumes WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE volumes SET project_id = ?1, title = ?2, sort_order = ?3 WHERE id = ?4",
            params![payload.project_id, payload.title, payload.sort_order, id],
        )?;
    } else {
        conn.execute(
            "INSERT INTO volumes (id, project_id, title, sort_order) VALUES (?1, ?2, ?3, ?4)",
            params![id, payload.project_id, payload.title, payload.sort_order],
        )?;
    }
    Ok(())
}

#[tauri::command]
pub fn upsert_chapter(
    payload: UpsertChapterInput,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);
    let exists = conn
        .query_row(
            "SELECT 1 FROM chapters WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE chapters
             SET volume_id = ?1, title = ?2, chapter_number = ?3, status = ?4, source_text = ?5, summary = ?6, updated_at = ?7
             WHERE id = ?8",
            params![
                payload.volume_id,
                payload.title,
                payload.chapter_number,
                payload.status,
                payload.source_text,
                payload.summary,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO chapters (id, volume_id, title, chapter_number, status, source_text, summary, active_version_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8)",
            params![
                id,
                payload.volume_id,
                payload.title,
                payload.chapter_number,
                payload.status,
                payload.source_text,
                payload.summary,
                timestamp
            ],
        )?;
    }
    Ok(())
}

#[tauri::command]
pub fn upsert_character(
    payload: UpsertCharacterInput,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);
    let exists = conn
        .query_row(
            "SELECT 1 FROM characters WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE characters
             SET project_id = ?1, name = ?2, role_label = ?3, archetype = ?4, summary = ?5, notes = ?6, updated_at = ?7
             WHERE id = ?8",
            params![
                payload.project_id,
                payload.name,
                payload.role_label,
                payload.archetype,
                payload.summary,
                payload.notes,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO characters (id, project_id, name, role_label, archetype, summary, notes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                payload.project_id,
                payload.name,
                payload.role_label,
                payload.archetype,
                payload.summary,
                payload.notes,
                timestamp,
                timestamp
            ],
        )?;
    }
    Ok(())
}

#[tauri::command]
pub fn upsert_relationship_card(
    payload: UpsertRelationshipCardInput,
    state: State<'_, AppState>,
) -> Result<RelationshipCard, AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);
    let exists = conn
        .query_row(
            "SELECT 1 FROM relationship_cards WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE relationship_cards
             SET character_id = ?1, chapter_scope = ?2, stage = ?3, attraction_triggers = ?4, boundaries = ?5,
                 initiative_style = ?6, loss_control_triggers = ?7, next_hook = ?8, updated_at = ?9
             WHERE id = ?10",
            params![
                payload.character_id,
                payload.chapter_scope,
                payload.stage,
                payload.attraction_triggers,
                payload.boundaries,
                payload.initiative_style,
                payload.loss_control_triggers,
                payload.next_hook,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO relationship_cards (id, character_id, chapter_scope, stage, attraction_triggers, boundaries, initiative_style, loss_control_triggers, next_hook, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                id,
                payload.character_id,
                payload.chapter_scope,
                payload.stage,
                payload.attraction_triggers,
                payload.boundaries,
                payload.initiative_style,
                payload.loss_control_triggers,
                payload.next_hook,
                timestamp
            ],
        )?;
    }

    conn.query_row(
        "SELECT id, character_id, chapter_scope, stage, attraction_triggers, boundaries, initiative_style, loss_control_triggers, next_hook, updated_at
         FROM relationship_cards
         WHERE id = ?1",
        params![id],
        relationship_card_from_row,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn upsert_scene(
    payload: UpsertSceneInput,
    state: State<'_, AppState>,
) -> Result<SceneUnit, AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);
    let needs_refine = if payload.needs_refine { 1 } else { 0 };

    let exists = conn
        .query_row(
            "SELECT 1 FROM scene_units WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE scene_units
             SET chapter_id = ?1, sort_order = ?2, title = ?3, summary = ?4, brief = ?5,
                 needs_refine = ?6, output_text = ?7, updated_at = ?8
             WHERE id = ?9",
            params![
                payload.chapter_id,
                payload.sort_order,
                payload.title,
                payload.summary,
                payload.brief,
                needs_refine,
                payload.output_text,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO scene_units (id, chapter_id, sort_order, title, summary, brief, needs_refine, output_text, latest_version_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, ?9)",
            params![
                id,
                payload.chapter_id,
                payload.sort_order,
                payload.title,
                payload.summary,
                payload.brief,
                needs_refine,
                payload.output_text,
                timestamp
            ],
        )?;
    }

    conn.query_row(
        "SELECT id, chapter_id, sort_order, title, summary, brief, needs_refine, output_text, latest_version_id, updated_at
         FROM scene_units
         WHERE id = ?1",
        params![id],
        scene_from_row,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn upsert_prompt_template(
    payload: UpsertPromptTemplateInput,
    state: State<'_, AppState>,
) -> Result<PromptTemplate, AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);
    let variables = to_json_string_array(&payload.variables);

    let exists = conn
        .query_row(
            "SELECT 1 FROM prompt_templates WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE prompt_templates
             SET agent_type = ?1, step_type = ?2, label = ?3, system_prompt = ?4, user_prompt_template = ?5,
                 variables = ?6, model_profile_id = ?7, updated_at = ?8
             WHERE id = ?9",
            params![
                payload.agent_type,
                payload.step_type,
                payload.label,
                payload.system_prompt,
                payload.user_prompt_template,
                variables,
                payload.model_profile_id,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO prompt_templates (id, agent_type, step_type, label, system_prompt, user_prompt_template, variables, model_profile_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                payload.agent_type,
                payload.step_type,
                payload.label,
                payload.system_prompt,
                payload.user_prompt_template,
                variables,
                payload.model_profile_id,
                timestamp
            ],
        )?;
    }

    conn.query_row(
        "SELECT id, agent_type, step_type, label, system_prompt, user_prompt_template, variables, model_profile_id, updated_at
         FROM prompt_templates
         WHERE id = ?1",
        params![id],
        prompt_template_from_row,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn upsert_model_profile(
    payload: UpsertModelProfileInput,
    state: State<'_, AppState>,
) -> Result<ModelProfile, AppError> {
    let conn = lock_db(&state)?;
    let timestamp = now();
    let id = choose_id(payload.id);

    let exists = conn
        .query_row(
            "SELECT 1 FROM model_profiles WHERE id = ?1 LIMIT 1",
            params![&id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();

    if exists {
        conn.execute(
            "UPDATE model_profiles
             SET provider_name = ?1, label = ?2, base_url = ?3, model_id = ?4, temperature = ?5, top_p = ?6,
                 max_tokens = ?7, extra_params_json = ?8, updated_at = ?9
             WHERE id = ?10",
            params![
                payload.provider_name,
                payload.label,
                payload.base_url,
                payload.model_id,
                payload.temperature,
                payload.top_p,
                payload.max_tokens,
                payload.extra_params_json,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO model_profiles (id, provider_name, label, base_url, model_id, temperature, top_p, max_tokens, extra_params_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                id,
                payload.provider_name,
                payload.label,
                payload.base_url,
                payload.model_id,
                payload.temperature,
                payload.top_p,
                payload.max_tokens,
                payload.extra_params_json,
                timestamp
            ],
        )?;
    }

    conn.query_row(
        "SELECT id, provider_name, label, base_url, model_id, temperature, top_p, max_tokens, extra_params_json, updated_at
         FROM model_profiles
         WHERE id = ?1",
        params![id],
        model_profile_from_row,
    )
    .map_err(AppError::from)
}

#[tauri::command]
pub fn save_chapter_version(
    payload: SaveChapterVersionInput,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let id = new_id();
    let created_at = now();

    conn.execute(
        "INSERT INTO chapter_versions (id, chapter_id, scene_id, source_step, title, content, notes, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            payload.chapter_id,
            payload.scene_id,
            payload.source_step,
            payload.title,
            payload.content,
            payload.notes,
            created_at
        ],
    )?;

    Ok(())
}

#[tauri::command]
pub fn save_brief(payload: SaveBriefInput, state: State<'_, AppState>) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let existing_id: Option<String> = conn
        .query_row(
            "SELECT id FROM chapter_briefs WHERE chapter_id = ?1 LIMIT 1",
            params![&payload.chapter_id],
            |row| row.get(0),
        )
        .optional()?;

    let timestamp = now();
    if let Some(id) = existing_id {
        conn.execute(
            "UPDATE chapter_briefs
             SET charisma_brief = ?1, relationship_brief = ?2, merged_brief = ?3, updated_at = ?4
             WHERE id = ?5",
            params![
                payload.charisma_brief,
                payload.relationship_brief,
                payload.merged_brief,
                timestamp,
                id
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO chapter_briefs (id, chapter_id, charisma_brief, relationship_brief, merged_brief, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                new_id(),
                payload.chapter_id,
                payload.charisma_brief,
                payload.relationship_brief,
                payload.merged_brief,
                timestamp
            ],
        )?;
    }
    Ok(())
}

#[tauri::command]
pub fn save_qa_report(
    payload: SaveQaReportInput,
    state: State<'_, AppState>,
) -> Result<QaReport, AppError> {
    let conn = lock_db(&state)?;
    let id = new_id();
    let created_at = now();
    let blocking_issues = to_json_string_array(&payload.blocking_issues);
    let risks = to_json_string_array(&payload.risks);
    let suggestions = to_json_string_array(&payload.suggestions);

    conn.execute(
        "INSERT INTO qa_reports (id, chapter_id, version_id, status, blocking_issues, risks, suggestions, raw_text, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            payload.chapter_id,
            payload.version_id,
            payload.status,
            blocking_issues,
            risks,
            suggestions,
            payload.raw_text,
            created_at
        ],
    )?;

    conn.query_row(
        "SELECT id, chapter_id, version_id, status, blocking_issues, risks, suggestions, raw_text, created_at
         FROM qa_reports
         WHERE id = ?1",
        params![id],
        qa_report_from_row,
    )
    .map_err(AppError::from)
}

fn list_run_logs_impl(conn: &Connection) -> AppResult<Vec<RunLog>> {
    let mut stmt = conn.prepare(
        "SELECT id, chapter_id, scene_id, agent_type, step_type, input_summary, output_summary, latency_ms, status, error_message, created_at
         FROM run_logs
         ORDER BY created_at DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(RunLog {
                id: row.get(0)?,
                chapter_id: row.get(1)?,
                scene_id: row.get(2)?,
                agent_type: row.get(3)?,
                step_type: row.get(4)?,
                input_summary: row.get(5)?,
                output_summary: row.get(6)?,
                latency_ms: row.get(7)?,
                status: row.get(8)?,
                error_message: row.get(9)?,
                created_at: row.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

#[tauri::command]
pub fn list_run_logs(state: State<'_, AppState>) -> Result<Vec<RunLog>, AppError> {
    let conn = lock_db(&state)?;
    list_run_logs_impl(&conn)
}

#[tauri::command]
pub async fn run_prompt(
    payload: RunRequest,
    state: State<'_, AppState>,
) -> Result<RunResult, AppError> {
    let started = Instant::now();

    let (profile, template, api_key) = {
        let conn = lock_db(&state)?;
        let profile = conn.query_row(
            "SELECT id, provider_name, label, base_url, model_id, temperature, top_p, max_tokens, extra_params_json, updated_at
             FROM model_profiles
             WHERE id = ?1",
            params![&payload.model_profile_id],
            model_profile_from_row,
        )?;

        let template = conn.query_row(
            "SELECT id, agent_type, step_type, label, system_prompt, user_prompt_template, variables, model_profile_id, updated_at
             FROM prompt_templates
             WHERE id = ?1",
            params![&payload.template_id],
            prompt_template_from_row,
        )?;

        let api_key = keyring_entry(&payload.model_profile_id)?.get_password()?;
        (profile, template, api_key)
    };

    let mut rendered_user_prompt = template.user_prompt_template.clone();
    for (key, value) in &payload.input_bundle {
        let placeholder = format!("{{{{{key}}}}}");
        rendered_user_prompt = rendered_user_prompt.replace(&placeholder, value);
    }

    let mut req_body = json!({
      "model": profile.model_id,
      "messages": [
        {"role": "system", "content": template.system_prompt},
        {"role": "user", "content": rendered_user_prompt}
      ],
      "temperature": profile.temperature,
      "top_p": profile.top_p,
      "max_tokens": profile.max_tokens
    });

    if let Ok(extra) = serde_json::from_str::<Value>(&profile.extra_params_json) {
        if let (Some(extra_obj), Some(req_obj)) = (extra.as_object(), req_body.as_object_mut()) {
            for (k, v) in extra_obj {
                req_obj.insert(k.clone(), v.clone());
            }
        }
    }

    let input_summary = truncate(
        &serde_json::to_string(&payload.input_bundle).unwrap_or_default(),
        200,
    );
    let url = format!(
        "{}/chat/completions",
        profile.base_url.trim_end_matches('/')
    );
    let client = Client::new();

    let response_result = client
        .post(url)
        .bearer_auth(api_key)
        .header("Content-Type", "application/json")
        .json(&req_body)
        .send()
        .await;

    match response_result {
        Ok(response) => {
            let latency_ms = started.elapsed().as_millis() as i64;
            let status_code = response.status();
            let body_text = response.text().await.unwrap_or_default();

            if !status_code.is_success() {
                let err_msg = truncate(&body_text, 400);
                {
                    let conn = lock_db(&state)?;
                    insert_run_log(
                        &conn,
                        &payload,
                        &input_summary,
                        "",
                        latency_ms,
                        "error",
                        Some(&err_msg),
                    )?;
                }
                return Ok(RunResult {
                    output_text: String::new(),
                    version_id: None,
                    usage_info: None,
                    latency_ms,
                    error: Some(format!("模型请求失败（{}）: {}", status_code, err_msg)),
                });
            }

            let body_json: Value = serde_json::from_str(&body_text)?;
            let output_text = body_json["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string();

            let usage_info = UsageInfo {
                prompt_tokens: body_json["usage"]["prompt_tokens"].as_i64(),
                completion_tokens: body_json["usage"]["completion_tokens"].as_i64(),
                total_tokens: body_json["usage"]["total_tokens"].as_i64(),
            };

            let mut version_id: Option<String> = None;
            let output_summary = truncate(&output_text, 200);

            {
                let conn = lock_db(&state)?;
                insert_run_log(
                    &conn,
                    &payload,
                    &input_summary,
                    &output_summary,
                    latency_ms,
                    "success",
                    None,
                )?;

                if payload.persist_output {
                    let new_version_id = new_id();
                    let created_at = now();
                    let title = payload
                        .output_title
                        .clone()
                        .filter(|v| !v.trim().is_empty())
                        .unwrap_or_else(|| "模型输出".to_string());
                    conn.execute(
                        "INSERT INTO chapter_versions (id, chapter_id, scene_id, source_step, title, content, notes, created_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                        params![
                            new_version_id,
                            payload.chapter_id,
                            payload.scene_id,
                            payload.step_type,
                            title,
                            output_text,
                            "",
                            created_at
                        ],
                    )?;
                    version_id = Some(new_version_id);
                }
            }

            Ok(RunResult {
                output_text,
                version_id,
                usage_info: Some(usage_info),
                latency_ms,
                error: None,
            })
        }
        Err(error) => {
            let latency_ms = started.elapsed().as_millis() as i64;
            let err_msg = truncate(&error.to_string(), 400);
            {
                let conn = lock_db(&state)?;
                insert_run_log(
                    &conn,
                    &payload,
                    &input_summary,
                    "",
                    latency_ms,
                    "error",
                    Some(&err_msg),
                )?;
            }
            Ok(RunResult {
                output_text: String::new(),
                version_id: None,
                usage_info: None,
                latency_ms,
                error: Some(err_msg),
            })
        }
    }
}

#[tauri::command]
pub fn save_api_key(model_profile_id: String, api_key: String) -> Result<(), AppError> {
    keyring_entry(&model_profile_id)?.set_password(&api_key)?;
    Ok(())
}

#[tauri::command]
pub fn delete_api_key(model_profile_id: String) -> Result<(), AppError> {
    let entry = keyring_entry(&model_profile_id)?;
    entry.delete_credential()?;
    Ok(())
}

#[tauri::command]
pub fn get_api_key_status(model_profile_id: String) -> Result<bool, AppError> {
    let entry = keyring_entry(&model_profile_id)?;
    Ok(entry.get_password().is_ok())
}

#[tauri::command]
pub async fn import_chapter_file() -> Result<ImportChapterResult, AppError> {
    let file_handle = rfd::AsyncFileDialog::new()
        .add_filter("Chapter files", &["txt", "md", "docx"])
        .pick_file()
        .await
        .ok_or_else(|| AppError::General("已取消导入".to_string()))?;

    let path = file_handle.path().to_path_buf();
    let file_stem = path
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("未命名章节")
        .to_string();
    let extension = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let bytes = file_handle.read().await;
    let content = if extension == "docx" {
        extract_docx_text(&bytes)?
    } else {
        String::from_utf8_lossy(&bytes).to_string()
    };

    Ok(ImportChapterResult {
        title: file_stem,
        content,
    })
}

#[tauri::command]
pub async fn export_chapter(
    payload: ExportChapterRequest,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let (chapter_title, chapter_text) = {
        let conn = lock_db(&state)?;
        let chapter_title: String = conn.query_row(
            "SELECT title FROM chapters WHERE id = ?1 LIMIT 1",
            params![&payload.chapter_id],
            |row| row.get(0),
        )?;

        let mut stmt = conn.prepare(
            "SELECT output_text, summary
             FROM scene_units
             WHERE chapter_id = ?1
             ORDER BY sort_order ASC",
        )?;
        let segments = stmt
            .query_map(params![&payload.chapter_id], |row| {
                let output_text: String = row.get(0)?;
                let summary: String = row.get(1)?;
                Ok(if output_text.trim().is_empty() {
                    summary
                } else {
                    output_text
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        (chapter_title, segments.join("\n\n"))
    };

    let normalized_name = if chapter_title.trim().is_empty() {
        "chapter".to_string()
    } else {
        chapter_title
            .chars()
            .map(|c| {
                if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                    '_'
                } else {
                    c
                }
            })
            .collect::<String>()
    };

    let fmt = payload.format.to_ascii_lowercase();
    if fmt == "docx" {
        let save_file = rfd::AsyncFileDialog::new()
            .add_filter("Word", &["docx"])
            .set_file_name(&format!("{normalized_name}.docx"))
            .save_file()
            .await
            .ok_or_else(|| AppError::General("已取消导出".to_string()))?;
        let save_path = save_file.path().to_path_buf();

        let mut doc = Docx::new();
        for paragraph in chapter_text.split('\n') {
            doc = doc.add_paragraph(Paragraph::new().add_run(Run::new().add_text(paragraph)));
        }
        let file = std::fs::File::create(&save_path)?;
        doc.build()
            .pack(file)
            .map_err(|e| AppError::General(format!("写入 docx 失败: {e}")))?;
        Ok(save_path.to_string_lossy().to_string())
    } else {
        let save_file = rfd::AsyncFileDialog::new()
            .add_filter("Markdown", &["md"])
            .set_file_name(&format!("{normalized_name}.md"))
            .save_file()
            .await
            .ok_or_else(|| AppError::General("已取消导出".to_string()))?;
        let save_path = save_file.path().to_path_buf();
        std::fs::write(&save_path, chapter_text)?;
        Ok(save_path.to_string_lossy().to_string())
    }
}
