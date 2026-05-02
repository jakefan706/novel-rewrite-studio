import { useEffect, useMemo, useState } from 'react'

import { EmptyState } from '../components/EmptyState'
import { Field } from '../components/forms'
import { SectionCard } from '../components/SectionCard'
import { usePromptTemplateMutation, useWorkspaceQuery } from '../hooks/useWorkspaceData'
import { AGENT_LABELS, STEP_LABELS } from '../lib/constants'
import type { AgentType, StepType } from '../types'

const agentOptions = Object.entries(AGENT_LABELS) as [AgentType, string][]
const stepOptions = Object.entries(STEP_LABELS) as [StepType, string][]

export function PromptsPage() {
  const { data, isLoading } = useWorkspaceQuery()
  const templateMutation = usePromptTemplateMutation()
  const [selectedTemplateId, setSelectedTemplateId] = useState<string | undefined>()

  const selectedTemplate = useMemo(
    () => data?.promptTemplates.find((item) => item.id === selectedTemplateId) ?? data?.promptTemplates[0],
    [data?.promptTemplates, selectedTemplateId],
  )

  const [draft, setDraft] = useState({
    agentType: selectedTemplate?.agentType ?? 'charisma_director',
    stepType: selectedTemplate?.stepType ?? 'brief_charisma',
    label: selectedTemplate?.label ?? '',
    systemPrompt: selectedTemplate?.systemPrompt ?? '',
    userPromptTemplate: selectedTemplate?.userPromptTemplate ?? '',
    variables: selectedTemplate?.variables.join(', ') ?? '',
    modelProfileId: selectedTemplate?.modelProfileId ?? '',
  })

  useEffect(() => {
    if (selectedTemplate) {
      setDraft({
        agentType: selectedTemplate.agentType,
        stepType: selectedTemplate.stepType,
        label: selectedTemplate.label,
        systemPrompt: selectedTemplate.systemPrompt,
        userPromptTemplate: selectedTemplate.userPromptTemplate,
        variables: selectedTemplate.variables.join(', '),
        modelProfileId: selectedTemplate.modelProfileId ?? '',
      })
      setSelectedTemplateId(selectedTemplate.id)
    }
  }, [selectedTemplate])

  if (isLoading || !data) {
    return <EmptyState title="Prompt 模板" body="正在加载内置流程模板..." />
  }

  return (
    <div className="page-grid">
      <SectionCard title="模板库" subtitle="每一步都支持独立的系统提示、用户模板、变量和模型绑定。">
        <div className="split-grid">
          <div className="stack-list">
            {data.promptTemplates.map((template) => (
              <button
                type="button"
                key={template.id}
                className={`list-item selectable ${selectedTemplateId === template.id ? 'selected' : ''}`}
                onClick={() => setSelectedTemplateId(template.id)}
              >
                <div>
                  <strong>{template.label}</strong>
                  <p>
                    {AGENT_LABELS[template.agentType]} · {STEP_LABELS[template.stepType]}
                  </p>
                </div>
                <span className="tag">{template.variables.length} 变量</span>
              </button>
            ))}
          </div>

          <div className="form-grid">
            <Field label="模板名称">
              <input
                value={draft.label}
                onChange={(event) => setDraft((prev) => ({ ...prev, label: event.target.value }))}
              />
            </Field>
            <Field label="角色">
              <select
                value={draft.agentType}
                onChange={(event) =>
                  setDraft((prev) => ({
                    ...prev,
                    agentType: event.target.value as AgentType,
                  }))
                }
              >
                {agentOptions.map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="步骤">
              <select
                value={draft.stepType}
                onChange={(event) =>
                  setDraft((prev) => ({
                    ...prev,
                    stepType: event.target.value as StepType,
                  }))
                }
              >
                {stepOptions.map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="绑定模型">
              <select
                value={draft.modelProfileId}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, modelProfileId: event.target.value }))
                }
              >
                <option value="">不绑定，运行时选择</option>
                {data.modelProfiles.map((profile) => (
                  <option key={profile.id} value={profile.id}>
                    {profile.label}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="系统 Prompt">
              <textarea
                rows={7}
                value={draft.systemPrompt}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, systemPrompt: event.target.value }))
                }
              />
            </Field>
            <Field label="用户 Prompt 模板">
              <textarea
                rows={9}
                value={draft.userPromptTemplate}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, userPromptTemplate: event.target.value }))
                }
              />
            </Field>
            <Field label="变量列表">
              <input
                placeholder="chapter_text, character_cards, previous_summary"
                value={draft.variables}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, variables: event.target.value }))
                }
              />
            </Field>

            <div className="button-row">
              <button
                className="primary"
                onClick={() =>
                  templateMutation.mutate({
                    id: selectedTemplateId,
                    agentType: draft.agentType,
                    stepType: draft.stepType,
                    label: draft.label,
                    systemPrompt: draft.systemPrompt,
                    userPromptTemplate: draft.userPromptTemplate,
                    variables: draft.variables
                      .split(',')
                      .map((item) => item.trim())
                      .filter(Boolean),
                    modelProfileId: draft.modelProfileId || null,
                  })
                }
              >
                保存模板
              </button>
            </div>
          </div>
        </div>
      </SectionCard>
    </div>
  )
}
