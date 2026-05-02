import { useEffect, useMemo, useState } from 'react'

import { EmptyState } from '../components/EmptyState'
import { Field } from '../components/forms'
import { SectionCard } from '../components/SectionCard'
import {
  useApiKeyStatusQuery,
  useDeleteApiKeyMutation,
  useModelProfileMutation,
  useSaveApiKeyMutation,
  useWorkspaceQuery,
} from '../hooks/useWorkspaceData'
import { formatDateTime } from '../lib/utils'

export function ModelsPage() {
  const { data, isLoading } = useWorkspaceQuery()
  const modelMutation = useModelProfileMutation()
  const saveKeyMutation = useSaveApiKeyMutation()
  const deleteKeyMutation = useDeleteApiKeyMutation()
  const [selectedId, setSelectedId] = useState<string | undefined>()

  const selectedProfile = useMemo(
    () => data?.modelProfiles.find((item) => item.id === selectedId) ?? data?.modelProfiles[0],
    [data?.modelProfiles, selectedId],
  )
  const [draft, setDraft] = useState({
    providerName: selectedProfile?.providerName ?? 'DeepSeek',
    label: selectedProfile?.label ?? '',
    baseUrl: selectedProfile?.baseUrl ?? '',
    modelId: selectedProfile?.modelId ?? '',
    temperature: selectedProfile?.temperature ?? 0.8,
    topP: selectedProfile?.topP ?? 0.9,
    maxTokens: selectedProfile?.maxTokens ?? 12000,
    extraParamsJson: selectedProfile?.extraParamsJson ?? '{}',
  })
  const [apiKeyDraft, setApiKeyDraft] = useState('')

  const keyStatus = useApiKeyStatusQuery(selectedProfile?.id)

  useEffect(() => {
    if (selectedProfile) {
      setDraft({
        providerName: selectedProfile.providerName,
        label: selectedProfile.label,
        baseUrl: selectedProfile.baseUrl,
        modelId: selectedProfile.modelId,
        temperature: selectedProfile.temperature,
        topP: selectedProfile.topP,
        maxTokens: selectedProfile.maxTokens,
        extraParamsJson: selectedProfile.extraParamsJson,
      })
      setSelectedId(selectedProfile.id)
      setApiKeyDraft('')
    }
  }, [selectedProfile])

  if (isLoading || !data) {
    return <EmptyState title="模型中心" body="正在加载模型预设和调用日志..." />
  }

  return (
    <div className="page-grid">
      <SectionCard title="模型配置" subtitle="统一接 OpenAI 兼容接口，DeepSeek 作为默认预设。">
        <div className="split-grid">
          <div className="stack-list">
            {data.modelProfiles.map((profile) => (
              <button
                type="button"
                key={profile.id}
                className={`list-item selectable ${selectedId === profile.id ? 'selected' : ''}`}
                onClick={() => setSelectedId(profile.id)}
              >
                <div>
                  <strong>{profile.label}</strong>
                  <p>
                    {profile.providerName} · {profile.modelId}
                  </p>
                </div>
                <span className="muted">{formatDateTime(profile.updatedAt)}</span>
              </button>
            ))}
          </div>

          <div className="form-grid">
            <Field label="供应商">
              <input
                value={draft.providerName}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, providerName: event.target.value }))
                }
              />
            </Field>
            <Field label="显示名称">
              <input
                value={draft.label}
                onChange={(event) => setDraft((prev) => ({ ...prev, label: event.target.value }))}
              />
            </Field>
            <Field label="Base URL">
              <input
                value={draft.baseUrl}
                onChange={(event) => setDraft((prev) => ({ ...prev, baseUrl: event.target.value }))}
              />
            </Field>
            <Field label="模型 ID">
              <input
                value={draft.modelId}
                onChange={(event) => setDraft((prev) => ({ ...prev, modelId: event.target.value }))}
              />
            </Field>
            <Field label="Temperature">
              <input
                type="number"
                step="0.1"
                value={draft.temperature}
                onChange={(event) =>
                  setDraft((prev) => ({
                    ...prev,
                    temperature: Number(event.target.value),
                  }))
                }
              />
            </Field>
            <Field label="Top P">
              <input
                type="number"
                step="0.05"
                value={draft.topP}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, topP: Number(event.target.value) }))
                }
              />
            </Field>
            <Field label="Max Tokens">
              <input
                type="number"
                value={draft.maxTokens}
                onChange={(event) =>
                  setDraft((prev) => ({
                    ...prev,
                    maxTokens: Number(event.target.value),
                  }))
                }
              />
            </Field>
            <Field label="额外 JSON 参数">
              <textarea
                rows={5}
                value={draft.extraParamsJson}
                onChange={(event) =>
                  setDraft((prev) => ({ ...prev, extraParamsJson: event.target.value }))
                }
              />
            </Field>
            <div className="button-row">
              <button
                className="primary"
                onClick={() =>
                  modelMutation.mutate({
                    id: selectedId,
                    ...draft,
                  })
                }
              >
                保存模型配置
              </button>
            </div>
          </div>
        </div>
      </SectionCard>

      <SectionCard title="API Key 与运行日志" subtitle="Key 存系统钥匙串，运行记录保存在本地数据库。">
        <div className="split-grid">
          <div className="form-grid">
            <Field label="API Key">
              <input
                type="password"
                value={apiKeyDraft}
                placeholder={keyStatus.data ? '已保存到钥匙串，输入可覆盖' : '输入新的 API Key'}
                onChange={(event) => setApiKeyDraft(event.target.value)}
              />
            </Field>
            <div className="button-row">
              <button
                className="primary"
                disabled={!selectedProfile?.id || !apiKeyDraft}
                onClick={() => {
                  if (!selectedProfile?.id || !apiKeyDraft) return
                  saveKeyMutation.mutate({
                    modelProfileId: selectedProfile.id,
                    apiKey: apiKeyDraft,
                  })
                  setApiKeyDraft('')
                }}
              >
                保存到 Keychain
              </button>
              <button
                disabled={!selectedProfile?.id || !keyStatus.data}
                onClick={() => selectedProfile?.id && deleteKeyMutation.mutate(selectedProfile.id)}
              >
                删除 Key
              </button>
              <span className="muted">{keyStatus.data ? '已配置' : '未配置'}</span>
            </div>
          </div>

          <div className="stack-list">
            {data.runLogs.map((log) => (
              <div key={log.id} className="list-item">
                <div>
                  <strong>
                    {log.agentType} · {log.stepType}
                  </strong>
                  <p>{log.outputSummary || log.errorMessage || '无输出摘要'}</p>
                </div>
                <span className={`tag ${log.status === 'error' ? 'tag-danger' : ''}`}>
                  {log.status}
                </span>
              </div>
            ))}
          </div>
        </div>
      </SectionCard>
    </div>
  )
}
