import { invoke } from '@tauri-apps/api/core'

import type {
  ExportChapterRequest,
  ImportChapterResult,
  ModelProfile,
  ProjectSummary,
  PromptTemplate,
  QaReport,
  RelationshipCard,
  RunLog,
  RunRequest,
  RunResult,
  SaveBriefInput,
  SaveChapterVersionInput,
  SaveQaReportInput,
  SceneUnit,
  UpsertChapterInput,
  UpsertCharacterInput,
  UpsertModelProfileInput,
  UpsertProjectInput,
  UpsertPromptTemplateInput,
  UpsertRelationshipCardInput,
  UpsertSceneInput,
  UpsertVolumeInput,
  WorkspaceData,
} from '../types'

export async function loadWorkspace(): Promise<WorkspaceData> {
  return invoke('load_workspace')
}

export async function upsertProject(payload: UpsertProjectInput): Promise<ProjectSummary> {
  return invoke('upsert_project', { payload })
}

export async function upsertVolume(payload: UpsertVolumeInput) {
  return invoke('upsert_volume', { payload })
}

export async function upsertChapter(payload: UpsertChapterInput) {
  return invoke('upsert_chapter', { payload })
}

export async function upsertCharacter(payload: UpsertCharacterInput) {
  return invoke('upsert_character', { payload })
}

export async function upsertRelationshipCard(payload: UpsertRelationshipCardInput): Promise<RelationshipCard> {
  return invoke('upsert_relationship_card', { payload })
}

export async function upsertScene(payload: UpsertSceneInput): Promise<SceneUnit> {
  return invoke('upsert_scene', { payload })
}

export async function upsertPromptTemplate(payload: UpsertPromptTemplateInput): Promise<PromptTemplate> {
  return invoke('upsert_prompt_template', { payload })
}

export async function upsertModelProfile(payload: UpsertModelProfileInput): Promise<ModelProfile> {
  return invoke('upsert_model_profile', { payload })
}

export async function saveChapterVersion(payload: SaveChapterVersionInput) {
  return invoke('save_chapter_version', { payload })
}

export async function saveBrief(payload: SaveBriefInput) {
  return invoke('save_brief', { payload })
}

export async function saveQaReport(payload: SaveQaReportInput): Promise<QaReport> {
  return invoke('save_qa_report', { payload })
}

export async function runPrompt(payload: RunRequest): Promise<RunResult> {
  return invoke('run_prompt', { payload })
}

export async function importChapterFile(): Promise<ImportChapterResult> {
  return invoke('import_chapter_file')
}

export async function exportChapter(payload: ExportChapterRequest): Promise<string> {
  return invoke('export_chapter', { payload })
}

export async function saveApiKey(modelProfileId: string, apiKey: string): Promise<void> {
  return invoke('save_api_key', { modelProfileId, apiKey })
}

export async function deleteApiKey(modelProfileId: string): Promise<void> {
  return invoke('delete_api_key', { modelProfileId })
}

export async function getApiKeyStatus(modelProfileId: string): Promise<boolean> {
  return invoke('get_api_key_status', { modelProfileId })
}

export async function listRunLogs(): Promise<RunLog[]> {
  return invoke('list_run_logs')
}
