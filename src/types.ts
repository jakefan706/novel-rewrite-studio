export type AgentType =
  | 'charisma_director'
  | 'relationship_editor'
  | 'scene_writer'
  | 'intimacy_refiner'
  | 'consistency_qa'

export type StepType =
  | 'brief_charisma'
  | 'brief_relationship'
  | 'scene_rewrite'
  | 'scene_refine'
  | 'chapter_qa'
  | 'chapter_summary'

export type ChapterStatus = 'draft' | 'in_progress' | 'ready_for_qa' | 'approved'

export type QaStatus = 'pass' | 'revise'

export interface ProjectSummary {
  id: string
  name: string
  description: string
  defaultWorkflow: string
  defaultModelProfileIds: string[]
  exportFormat: 'md' | 'docx'
  createdAt: string
  updatedAt: string
}

export interface VolumeSummary {
  id: string
  projectId: string
  title: string
  sortOrder: number
}

export interface ChapterSummary {
  id: string
  volumeId: string
  title: string
  chapterNumber: number
  status: ChapterStatus
  sourceText: string
  summary: string
  activeVersionId?: string | null
  updatedAt: string
}

export interface CharacterSummary {
  id: string
  projectId: string
  name: string
  roleLabel: string
  archetype: string
  summary: string
  notes: string
  createdAt: string
  updatedAt: string
}

export interface RelationshipCard {
  id: string
  characterId: string
  chapterScope?: string | null
  stage: string
  attractionTriggers: string
  boundaries: string
  initiativeStyle: string
  lossControlTriggers: string
  nextHook: string
  updatedAt: string
}

export interface SceneUnit {
  id: string
  chapterId: string
  sortOrder: number
  title: string
  summary: string
  brief: string
  needsRefine: boolean
  outputText: string
  latestVersionId?: string | null
  updatedAt: string
}

export interface ChapterVersion {
  id: string
  chapterId: string
  sceneId?: string | null
  sourceStep: StepType
  title: string
  content: string
  notes: string
  createdAt: string
}

export interface PromptTemplate {
  id: string
  agentType: AgentType
  stepType: StepType
  label: string
  systemPrompt: string
  userPromptTemplate: string
  variables: string[]
  modelProfileId?: string | null
  updatedAt: string
}

export interface ModelProfile {
  id: string
  providerName: string
  label: string
  baseUrl: string
  modelId: string
  temperature: number
  topP: number
  maxTokens: number
  extraParamsJson: string
  updatedAt: string
}

export interface RunLog {
  id: string
  chapterId?: string | null
  sceneId?: string | null
  agentType: AgentType
  stepType: StepType
  inputSummary: string
  outputSummary: string
  latencyMs: number
  status: 'success' | 'error'
  errorMessage?: string | null
  createdAt: string
}

export interface QaReport {
  id: string
  chapterId: string
  versionId?: string | null
  status: QaStatus
  blockingIssues: string[]
  risks: string[]
  suggestions: string[]
  rawText: string
  createdAt: string
}

export interface ChapterBrief {
  id: string
  chapterId: string
  charismaBrief: string
  relationshipBrief: string
  mergedBrief: string
  updatedAt: string
}

export interface ProjectSettings {
  defaultWorkflow: string
  defaultModelProfiles: string[]
  exportFormat: 'md' | 'docx'
}

export interface WorkspaceData {
  project: ProjectSummary
  volumes: VolumeSummary[]
  chapters: ChapterSummary[]
  characters: CharacterSummary[]
  relationshipCards: RelationshipCard[]
  scenes: SceneUnit[]
  versions: ChapterVersion[]
  promptTemplates: PromptTemplate[]
  modelProfiles: ModelProfile[]
  runLogs: RunLog[]
  qaReports: QaReport[]
  briefs: ChapterBrief[]
}

export interface UpsertProjectInput {
  id?: string
  name: string
  description: string
  exportFormat: 'md' | 'docx'
}

export interface UpsertVolumeInput {
  id?: string
  projectId: string
  title: string
  sortOrder: number
}

export interface UpsertChapterInput {
  id?: string
  volumeId: string
  title: string
  chapterNumber: number
  sourceText: string
  summary: string
  status: ChapterStatus
}

export interface UpsertCharacterInput {
  id?: string
  projectId: string
  name: string
  roleLabel: string
  archetype: string
  summary: string
  notes: string
}

export interface UpsertRelationshipCardInput {
  id?: string
  characterId: string
  chapterScope?: string | null
  stage: string
  attractionTriggers: string
  boundaries: string
  initiativeStyle: string
  lossControlTriggers: string
  nextHook: string
}

export interface UpsertSceneInput {
  id?: string
  chapterId: string
  sortOrder: number
  title: string
  summary: string
  brief: string
  needsRefine: boolean
  outputText: string
}

export interface UpsertPromptTemplateInput {
  id?: string
  agentType: AgentType
  stepType: StepType
  label: string
  systemPrompt: string
  userPromptTemplate: string
  variables: string[]
  modelProfileId?: string | null
}

export interface UpsertModelProfileInput {
  id?: string
  providerName: string
  label: string
  baseUrl: string
  modelId: string
  temperature: number
  topP: number
  maxTokens: number
  extraParamsJson: string
}

export interface SaveChapterVersionInput {
  chapterId: string
  sceneId?: string | null
  sourceStep: StepType
  title: string
  content: string
  notes: string
}

export interface SaveQaReportInput {
  chapterId: string
  versionId?: string | null
  status: QaStatus
  blockingIssues: string[]
  risks: string[]
  suggestions: string[]
  rawText: string
}

export interface SaveBriefInput {
  chapterId: string
  charismaBrief: string
  relationshipBrief: string
  mergedBrief: string
}

export interface RunRequest {
  projectId: string
  chapterId: string
  sceneId?: string | null
  agentType: AgentType
  stepType: StepType
  templateId: string
  modelProfileId: string
  inputBundle: Record<string, string>
  persistOutput: boolean
  outputTitle?: string | null
}

export interface UsageInfo {
  promptTokens?: number
  completionTokens?: number
  totalTokens?: number
}

export interface RunResult {
  outputText: string
  versionId?: string | null
  usageInfo?: UsageInfo | null
  latencyMs: number
  error?: string | null
}

export interface ImportChapterResult {
  title: string
  content: string
}

export interface ExportChapterRequest {
  chapterId: string
  format: 'md' | 'docx'
}

export interface WorkspaceRouteState {
  chapterId?: string
}
