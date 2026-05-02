import { useEffect, useState } from 'react'

import { EmptyState } from '../components/EmptyState'
import { Field, InlineStat } from '../components/forms'
import { SectionCard } from '../components/SectionCard'
import {
  useChapterMutation,
  useProjectMutation,
  useVolumeMutation,
  useWorkspaceQuery,
} from '../hooks/useWorkspaceData'
import { formatDateTime } from '../lib/utils'

export function ProjectPage() {
  const { data, isLoading } = useWorkspaceQuery()
  const projectMutation = useProjectMutation()
  const volumeMutation = useVolumeMutation()
  const chapterMutation = useChapterMutation()

  const [projectDraft, setProjectDraft] = useState({
    name: data?.project.name ?? '',
    description: data?.project.description ?? '',
    exportFormat: data?.project.exportFormat ?? 'md',
  })
  const [volumeTitle, setVolumeTitle] = useState('')
  const [chapterDraft, setChapterDraft] = useState({
    volumeId: '',
    title: '',
    chapterNumber: 1,
    sourceText: '',
    summary: '',
    status: 'draft' as const,
  })

  const totalScenes = data?.scenes.length ?? 0
  const currentVolumeId = data?.volumes[0]?.id ?? ''
  const chapterOptions = data?.chapters ?? []

  useEffect(() => {
    if (data?.project) {
      setProjectDraft({
        name: data.project.name,
        description: data.project.description,
        exportFormat: data.project.exportFormat,
      })
    }
    if (currentVolumeId) {
      setChapterDraft((prev) => ({ ...prev, volumeId: prev.volumeId || currentVolumeId }))
    }
  }, [currentVolumeId, data?.project])

  if (isLoading || !data) {
    return <EmptyState title="项目初始化" body="正在加载数据库和默认工作流..." />
  }

  return (
    <div className="page-grid">
      <SectionCard
        title="项目概览"
        subtitle="管理当前改写项目、卷章结构和默认导出格式。"
      >
        <div className="stats-grid">
          <InlineStat label="卷数" value={data.volumes.length} />
          <InlineStat label="章节" value={data.chapters.length} />
          <InlineStat label="角色" value={data.characters.length} />
          <InlineStat label="场景" value={totalScenes} />
        </div>

        <div className="form-grid">
          <Field label="项目名称">
            <input
              value={projectDraft.name}
              onChange={(event) =>
                setProjectDraft((prev) => ({ ...prev, name: event.target.value }))
              }
            />
          </Field>
          <Field label="默认导出格式">
            <select
              value={projectDraft.exportFormat}
              onChange={(event) =>
                setProjectDraft((prev) => ({
                  ...prev,
                  exportFormat: event.target.value as 'md' | 'docx',
                }))
              }
            >
              <option value="md">Markdown</option>
              <option value="docx">DOCX</option>
            </select>
          </Field>
          <Field label="项目说明">
            <textarea
              rows={4}
              value={projectDraft.description}
              onChange={(event) =>
                setProjectDraft((prev) => ({ ...prev, description: event.target.value }))
              }
            />
          </Field>
        </div>

        <div className="button-row">
          <button
            className="primary"
            onClick={() =>
              projectMutation.mutate({
                id: data.project.id,
                name: projectDraft.name,
                description: projectDraft.description,
                exportFormat: projectDraft.exportFormat,
              })
            }
          >
            保存项目设置
          </button>
          <span className="muted">最近更新 {formatDateTime(data.project.updatedAt)}</span>
        </div>
      </SectionCard>

      <SectionCard title="卷与章节" subtitle="先把项目框架立住，后续工作台会自动复用。">
        <div className="split-grid">
          <div>
            <div className="list-header">
              <strong>卷列表</strong>
              <span className="muted">{data.volumes.length} 个</span>
            </div>
            <div className="stack-list compact">
              {data.volumes.map((volume) => (
                <div key={volume.id} className="list-item">
                  <strong>{volume.title}</strong>
                  <span className="muted">顺序 {volume.sortOrder}</span>
                </div>
              ))}
            </div>
            <div className="inline-form">
              <input
                placeholder="新增卷标题"
                value={volumeTitle}
                onChange={(event) => setVolumeTitle(event.target.value)}
              />
              <button
                onClick={() => {
                  if (!volumeTitle.trim()) return
                  volumeMutation.mutate({
                    projectId: data.project.id,
                    title: volumeTitle.trim(),
                    sortOrder: data.volumes.length + 1,
                  })
                  setVolumeTitle('')
                }}
              >
                新增卷
              </button>
            </div>
          </div>

          <div>
            <div className="list-header">
              <strong>章节目录</strong>
              <span className="muted">{data.chapters.length} 章</span>
            </div>
            <div className="stack-list">
              {chapterOptions.map((chapter) => (
                <div key={chapter.id} className="list-item">
                  <div>
                    <strong>
                      第 {chapter.chapterNumber} 章 · {chapter.title}
                    </strong>
                    <p>{chapter.summary || '暂未填写摘要'}</p>
                  </div>
                  <span className="tag">{chapter.status}</span>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="form-grid">
          <Field label="所属卷">
            <select
              value={chapterDraft.volumeId}
              onChange={(event) =>
                setChapterDraft((prev) => ({ ...prev, volumeId: event.target.value }))
              }
            >
              {data.volumes.map((volume) => (
                <option key={volume.id} value={volume.id}>
                  {volume.title}
                </option>
              ))}
            </select>
          </Field>
          <Field label="章节标题">
            <input
              value={chapterDraft.title}
              onChange={(event) =>
                setChapterDraft((prev) => ({ ...prev, title: event.target.value }))
              }
            />
          </Field>
          <Field label="章节号">
            <input
              type="number"
              value={chapterDraft.chapterNumber}
              onChange={(event) =>
                setChapterDraft((prev) => ({
                  ...prev,
                  chapterNumber: Number(event.target.value),
                }))
              }
            />
          </Field>
          <Field label="原文摘要">
            <textarea
              rows={3}
              value={chapterDraft.summary}
              onChange={(event) =>
                setChapterDraft((prev) => ({ ...prev, summary: event.target.value }))
              }
            />
          </Field>
          <Field label="原文内容">
            <textarea
              rows={6}
              value={chapterDraft.sourceText}
              onChange={(event) =>
                setChapterDraft((prev) => ({ ...prev, sourceText: event.target.value }))
              }
            />
          </Field>
        </div>

        <div className="button-row">
          <button
            className="primary"
            onClick={() => {
              if (!chapterDraft.volumeId || !chapterDraft.title.trim()) return
              chapterMutation.mutate(chapterDraft)
              setChapterDraft((prev) => ({
                ...prev,
                title: '',
                sourceText: '',
                summary: '',
                chapterNumber: prev.chapterNumber + 1,
              }))
            }}
          >
            新建章节
          </button>
        </div>
      </SectionCard>
    </div>
  )
}
