import type { AgentType, StepType } from '../types'

export const NAV_ITEMS = [
  { to: '/', label: '项目' },
  { to: '/workspace', label: '章节工作台' },
  { to: '/characters', label: '角色' },
  { to: '/prompts', label: 'Prompt 模板' },
  { to: '/models', label: '模型与运行' },
] as const

export const AGENT_LABELS: Record<AgentType, string> = {
  charisma_director: '人物魅力总控',
  relationship_editor: '关系线编辑',
  scene_writer: '场景改写师',
  intimacy_refiner: '亲密场景专修',
  consistency_qa: '一致性质检官',
}

export const STEP_LABELS: Record<StepType, string> = {
  brief_charisma: '魅力 Brief',
  brief_relationship: '关系 Brief',
  scene_rewrite: '场景改写',
  scene_refine: '亲密专修',
  chapter_qa: '章节 QA',
  chapter_summary: '章节摘要',
}

export const STEP_SEQUENCE: StepType[] = [
  'brief_charisma',
  'brief_relationship',
  'scene_rewrite',
  'scene_refine',
  'chapter_qa',
]

export const AGENT_BY_STEP: Record<StepType, AgentType> = {
  brief_charisma: 'charisma_director',
  brief_relationship: 'relationship_editor',
  scene_rewrite: 'scene_writer',
  scene_refine: 'intimacy_refiner',
  chapter_qa: 'consistency_qa',
  chapter_summary: 'consistency_qa',
}

export const DEFAULT_SCENE_TITLE_PREFIX = '场景'
