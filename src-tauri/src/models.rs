use serde::{Deserialize, Serialize};

// ============================================================
// Domain types (matching TypeScript types.ts)
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "defaultWorkflow")]
    pub default_workflow: String,
    #[serde(rename = "defaultModelProfileIds")]
    pub default_model_profile_ids: Vec<String>,
    #[serde(rename = "exportFormat")]
    pub export_format: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeSummary {
    pub id: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub title: String,
    #[serde(rename = "sortOrder")]
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterSummary {
    pub id: String,
    #[serde(rename = "volumeId")]
    pub volume_id: String,
    pub title: String,
    #[serde(rename = "chapterNumber")]
    pub chapter_number: i64,
    pub status: String,
    #[serde(rename = "sourceText")]
    pub source_text: String,
    pub summary: String,
    #[serde(rename = "activeVersionId")]
    pub active_version_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSummary {
    pub id: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub name: String,
    #[serde(rename = "roleLabel")]
    pub role_label: String,
    pub archetype: String,
    pub summary: String,
    pub notes: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipCard {
    pub id: String,
    #[serde(rename = "characterId")]
    pub character_id: String,
    #[serde(rename = "chapterScope")]
    pub chapter_scope: Option<String>,
    pub stage: String,
    #[serde(rename = "attractionTriggers")]
    pub attraction_triggers: String,
    pub boundaries: String,
    #[serde(rename = "initiativeStyle")]
    pub initiative_style: String,
    #[serde(rename = "lossControlTriggers")]
    pub loss_control_triggers: String,
    #[serde(rename = "nextHook")]
    pub next_hook: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneUnit {
    pub id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "sortOrder")]
    pub sort_order: i64,
    pub title: String,
    pub summary: String,
    pub brief: String,
    #[serde(rename = "needsRefine")]
    pub needs_refine: bool,
    #[serde(rename = "outputText")]
    pub output_text: String,
    #[serde(rename = "latestVersionId")]
    pub latest_version_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterVersion {
    pub id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "sceneId")]
    pub scene_id: Option<String>,
    #[serde(rename = "sourceStep")]
    pub source_step: String,
    pub title: String,
    pub content: String,
    pub notes: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[serde(rename = "stepType")]
    pub step_type: String,
    pub label: String,
    #[serde(rename = "systemPrompt")]
    pub system_prompt: String,
    #[serde(rename = "userPromptTemplate")]
    pub user_prompt_template: String,
    pub variables: Vec<String>,
    #[serde(rename = "modelProfileId")]
    pub model_profile_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProfile {
    pub id: String,
    #[serde(rename = "providerName")]
    pub provider_name: String,
    pub label: String,
    #[serde(rename = "baseUrl")]
    pub base_url: String,
    #[serde(rename = "modelId")]
    pub model_id: String,
    pub temperature: f64,
    #[serde(rename = "topP")]
    pub top_p: f64,
    #[serde(rename = "maxTokens")]
    pub max_tokens: i64,
    #[serde(rename = "extraParamsJson")]
    pub extra_params_json: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunLog {
    pub id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: Option<String>,
    #[serde(rename = "sceneId")]
    pub scene_id: Option<String>,
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[serde(rename = "stepType")]
    pub step_type: String,
    #[serde(rename = "inputSummary")]
    pub input_summary: String,
    #[serde(rename = "outputSummary")]
    pub output_summary: String,
    #[serde(rename = "latencyMs")]
    pub latency_ms: i64,
    pub status: String,
    #[serde(rename = "errorMessage")]
    pub error_message: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QaReport {
    pub id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "versionId")]
    pub version_id: Option<String>,
    pub status: String,
    #[serde(rename = "blockingIssues")]
    pub blocking_issues: Vec<String>,
    pub risks: Vec<String>,
    pub suggestions: Vec<String>,
    #[serde(rename = "rawText")]
    pub raw_text: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterBrief {
    pub id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "charismaBrief")]
    pub charisma_brief: String,
    #[serde(rename = "relationshipBrief")]
    pub relationship_brief: String,
    #[serde(rename = "mergedBrief")]
    pub merged_brief: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceData {
    pub project: ProjectSummary,
    pub volumes: Vec<VolumeSummary>,
    pub chapters: Vec<ChapterSummary>,
    pub characters: Vec<CharacterSummary>,
    #[serde(rename = "relationshipCards")]
    pub relationship_cards: Vec<RelationshipCard>,
    pub scenes: Vec<SceneUnit>,
    pub versions: Vec<ChapterVersion>,
    #[serde(rename = "promptTemplates")]
    pub prompt_templates: Vec<PromptTemplate>,
    #[serde(rename = "modelProfiles")]
    pub model_profiles: Vec<ModelProfile>,
    #[serde(rename = "runLogs")]
    pub run_logs: Vec<RunLog>,
    #[serde(rename = "qaReports")]
    pub qa_reports: Vec<QaReport>,
    pub briefs: Vec<ChapterBrief>,
}

// ============================================================
// Input types
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertProjectInput {
    pub id: Option<String>,
    pub name: String,
    pub description: String,
    #[serde(rename = "exportFormat")]
    pub export_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertVolumeInput {
    pub id: Option<String>,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub title: String,
    #[serde(rename = "sortOrder")]
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertChapterInput {
    pub id: Option<String>,
    #[serde(rename = "volumeId")]
    pub volume_id: String,
    pub title: String,
    #[serde(rename = "chapterNumber")]
    pub chapter_number: i64,
    #[serde(rename = "sourceText")]
    pub source_text: String,
    pub summary: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertCharacterInput {
    pub id: Option<String>,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub name: String,
    #[serde(rename = "roleLabel")]
    pub role_label: String,
    pub archetype: String,
    pub summary: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertRelationshipCardInput {
    pub id: Option<String>,
    #[serde(rename = "characterId")]
    pub character_id: String,
    #[serde(rename = "chapterScope")]
    pub chapter_scope: Option<String>,
    pub stage: String,
    #[serde(rename = "attractionTriggers")]
    pub attraction_triggers: String,
    pub boundaries: String,
    #[serde(rename = "initiativeStyle")]
    pub initiative_style: String,
    #[serde(rename = "lossControlTriggers")]
    pub loss_control_triggers: String,
    #[serde(rename = "nextHook")]
    pub next_hook: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertSceneInput {
    pub id: Option<String>,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "sortOrder")]
    pub sort_order: i64,
    pub title: String,
    pub summary: String,
    pub brief: String,
    #[serde(rename = "needsRefine")]
    pub needs_refine: bool,
    #[serde(rename = "outputText")]
    pub output_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertPromptTemplateInput {
    pub id: Option<String>,
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[serde(rename = "stepType")]
    pub step_type: String,
    pub label: String,
    #[serde(rename = "systemPrompt")]
    pub system_prompt: String,
    #[serde(rename = "userPromptTemplate")]
    pub user_prompt_template: String,
    pub variables: Vec<String>,
    #[serde(rename = "modelProfileId")]
    pub model_profile_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertModelProfileInput {
    pub id: Option<String>,
    #[serde(rename = "providerName")]
    pub provider_name: String,
    pub label: String,
    #[serde(rename = "baseUrl")]
    pub base_url: String,
    #[serde(rename = "modelId")]
    pub model_id: String,
    pub temperature: f64,
    #[serde(rename = "topP")]
    pub top_p: f64,
    #[serde(rename = "maxTokens")]
    pub max_tokens: i64,
    #[serde(rename = "extraParamsJson")]
    pub extra_params_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveChapterVersionInput {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "sceneId")]
    pub scene_id: Option<String>,
    #[serde(rename = "sourceStep")]
    pub source_step: String,
    pub title: String,
    pub content: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveQaReportInput {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "versionId")]
    pub version_id: Option<String>,
    pub status: String,
    #[serde(rename = "blockingIssues")]
    pub blocking_issues: Vec<String>,
    pub risks: Vec<String>,
    pub suggestions: Vec<String>,
    #[serde(rename = "rawText")]
    pub raw_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveBriefInput {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "charismaBrief")]
    pub charisma_brief: String,
    #[serde(rename = "relationshipBrief")]
    pub relationship_brief: String,
    #[serde(rename = "mergedBrief")]
    pub merged_brief: String,
}

// ============================================================
// Run types
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRequest {
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    #[serde(rename = "sceneId")]
    pub scene_id: Option<String>,
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[serde(rename = "stepType")]
    pub step_type: String,
    #[serde(rename = "templateId")]
    pub template_id: String,
    #[serde(rename = "modelProfileId")]
    pub model_profile_id: String,
    #[serde(rename = "inputBundle")]
    pub input_bundle: std::collections::HashMap<String, String>,
    #[serde(rename = "persistOutput")]
    pub persist_output: bool,
    #[serde(rename = "outputTitle")]
    pub output_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    #[serde(rename = "outputText")]
    pub output_text: String,
    #[serde(rename = "versionId")]
    pub version_id: Option<String>,
    #[serde(rename = "usageInfo")]
    pub usage_info: Option<UsageInfo>,
    #[serde(rename = "latencyMs")]
    pub latency_ms: i64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageInfo {
    #[serde(rename = "promptTokens")]
    pub prompt_tokens: Option<i64>,
    #[serde(rename = "completionTokens")]
    pub completion_tokens: Option<i64>,
    #[serde(rename = "totalTokens")]
    pub total_tokens: Option<i64>,
}

// ============================================================
// Import/Export types
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportChapterResult {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportChapterRequest {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    pub format: String,
}
