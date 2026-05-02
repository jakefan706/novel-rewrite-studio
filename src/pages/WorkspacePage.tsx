import { useEffect, useMemo, useState } from 'react'

import { EmptyState } from '../components/EmptyState'
import { Field } from '../components/forms'
import { RichTextEditor } from '../components/RichTextEditor'
import { SectionCard } from '../components/SectionCard'
import {
  useBriefMutation,
  useChapterMutation,
  useChapterVersionMutation,
  useExportChapterMutation,
  useImportChapterMutation,
  useQaReportMutation,
  useRunPromptMutation,
  useSceneMutation,
  useWorkspaceQuery,
} from '../hooks/useWorkspaceData'
import { AGENT_BY_STEP, STEP_LABELS } from '../lib/constants'
import { formatDateTime, summarizeText } from '../lib/utils'
import { useWorkspaceStore } from '../store/workspaceStore'
import type { ChapterSummary, RunRequest, SceneUnit, StepType } from '../types'

function buildInputBundle({
  chapter,
  scene,
  mergedBrief,
  previousSummary,
  characterCards,
}: {
  chapter: ChapterSummary
  scene?: SceneUnit
  mergedBrief: string
  previousSummary: string
  characterCards: string
}) {
  return {
    chapter_title: chapter.title,
    chapter_summary: chapter.summary,
    chapter_text: chapter.sourceText,
    previous_summary: previousSummary,
    merged_brief: mergedBrief,
    scene_title: scene?.title ?? '',
    scene_summary: scene?.summary ?? '',
    scene_brief: scene?.brief ?? '',
    scene_text: scene?.outputText ?? '',
    character_cards: characterCards,
  }
}

export function WorkspacePage() {
  const { data, isLoading } = useWorkspaceQuery()
  const importMutation = useImportChapterMutation()
  const chapterMutation = useChapterMutation()
  const sceneMutation = useSceneMutation()
  const briefMutation = useBriefMutation()
  const runPromptMutation = useRunPromptMutation()
  const versionMutation = useChapterVersionMutation()
  const qaMutation = useQaReportMutation()
  const exportMutation = useExportChapterMutation()

  const { selectedChapterId, selectedSceneId, setSelectedChapter, setSelectedScene } =
    useWorkspaceStore()

  useEffect(() => {
    if (!selectedChapterId && data?.chapters[0]?.id) {
      setSelectedChapter(data.chapters[0].id)
    }
  }, [data?.chapters, selectedChapterId, setSelectedChapter])

  const chapter = useMemo(
    () => data?.chapters.find((item) => item.id === selectedChapterId),
    [data?.chapters, selectedChapterId],
  )
  const scenes = useMemo(
    () =>
      data?.scenes
        .filter((item) => item.chapterId === selectedChapterId)
        .sort((a, b) => a.sortOrder - b.sortOrder) ?? [],
    [data?.scenes, selectedChapterId],
  )
  const scene = scenes.find((item) => item.id === selectedSceneId) ?? scenes[0]
  const brief = data?.briefs.find((item) => item.chapterId === selectedChapterId)
  const versions =
    data?.versions.filter((item) => item.chapterId === selectedChapterId).slice(0, 12) ?? []
  const qaReports = data?.qaReports.filter((item) => item.chapterId === selectedChapterId) ?? []
  const relationshipCards = data?.relationshipCards ?? []

  const [chapterText, setChapterText] = useState('')
  const [chapterSummary, setChapterSummary] = useState('')
  const [mergedBrief, setMergedBrief] = useState('')
  const [sceneDraft, setSceneDraft] = useState({
    title: '',
    summary: '',
    brief: '',
    needsRefine: true,
    outputText: '',
  })

  useEffect(() => {
    setChapterSummary(chapter?.summary ?? '')
    setChapterText(chapter?.sourceText ?? '')
    setMergedBrief(brief?.mergedBrief ?? '')
  }, [brief?.mergedBrief, chapter?.sourceText, chapter?.summary])

  useEffect(() => {
    if (importMutation.data && chapter) {
      setChapterText(importMutation.data.content)
      if (!chapter.title.trim() && importMutation.data.title) {
        chapterMutation.mutate({
          id: chapter.id,
          volumeId: chapter.volumeId,
          title: importMutation.data.title,
          chapterNumber: chapter.chapterNumber,
          sourceText: importMutation.data.content,
          summary: chapter.summary,
          status: chapter.status,
        })
      }
    }
  }, [chapter, chapterMutation, importMutation.data])

  useEffect(() => {
    if (scene) {
      setSceneDraft({
        title: scene.title,
        summary: scene.summary,
        brief: scene.brief,
        needsRefine: scene.needsRefine,
        outputText: scene.outputText,
      })
      setSelectedScene(scene.id)
    } else {
      setSceneDraft({
        title: '',
        summary: '',
        brief: '',
        needsRefine: true,
        outputText: '',
      })
    }
  }, [scene, setSelectedScene])

  if (isLoading || !data || !chapter) {
    return <EmptyState title="章节工作台" body="先从项目页建好章节，再回到这里开始流水线。" />
  }

  const previousChapter = data.chapters.find(
    (item) => item.chapterNumber === chapter.chapterNumber - 1,
  )
  const previousSummary = previousChapter?.summary ?? ''
  const characterCards = relationshipCards
    .map((card) => {
      const character = data.characters.find((item) => item.id === card.characterId)
      return `${character?.name ?? '未知角色'}｜阶段:${card.stage}｜吸引:${card.attractionTriggers}｜边界:${card.boundaries}｜钩子:${card.nextHook}`
    })
    .join('\n')

  const handleRun = async (stepType: StepType) => {
    const agentType = AGENT_BY_STEP[stepType]
    const template = data.promptTemplates.find((item) => item.stepType === stepType)
    const modelProfileId = template?.modelProfileId ?? data.modelProfiles[0]?.id
    if (!template || !modelProfileId) return

    const payload: RunRequest = {
      projectId: data.project.id,
      chapterId: chapter.id,
      sceneId: stepType.includes('scene') ? scene?.id ?? null : null,
      agentType,
      stepType,
      templateId: template.id,
      modelProfileId,
      persistOutput: true,
      outputTitle: `${STEP_LABELS[stepType]} · ${scene?.title ?? chapter.title}`,
      inputBundle: buildInputBundle({
        chapter,
        scene,
        mergedBrief,
        previousSummary,
        characterCards,
      }),
    }

    const result = await runPromptMutation.mutateAsync(payload)

    if (stepType === 'brief_charisma') {
      await briefMutation.mutateAsync({
        chapterId: chapter.id,
        charismaBrief: result.outputText,
        relationshipBrief: brief?.relationshipBrief ?? '',
        mergedBrief: [result.outputText, brief?.relationshipBrief ?? ''].filter(Boolean).join('\n\n'),
      })
    }

    if (stepType === 'brief_relationship') {
      await briefMutation.mutateAsync({
        chapterId: chapter.id,
        charismaBrief: brief?.charismaBrief ?? '',
        relationshipBrief: result.outputText,
        mergedBrief: [brief?.charismaBrief ?? '', result.outputText].filter(Boolean).join('\n\n'),
      })
    }

    if (stepType === 'scene_rewrite' && scene) {
      await sceneMutation.mutateAsync({
        id: scene.id,
        chapterId: chapter.id,
        sortOrder: scene.sortOrder,
        title: sceneDraft.title,
        summary: sceneDraft.summary,
        brief: sceneDraft.brief,
        needsRefine: sceneDraft.needsRefine,
        outputText: result.outputText,
      })
    }

    if (stepType === 'scene_refine' && scene) {
      await sceneMutation.mutateAsync({
        id: scene.id,
        chapterId: chapter.id,
        sortOrder: scene.sortOrder,
        title: sceneDraft.title,
        summary: sceneDraft.summary,
        brief: sceneDraft.brief,
        needsRefine: sceneDraft.needsRefine,
        outputText: result.outputText,
      })
    }

    if (stepType === 'chapter_qa') {
      await qaMutation.mutateAsync({
        chapterId: chapter.id,
        versionId: result.versionId ?? null,
        status: /通过|pass/i.test(result.outputText) ? 'pass' : 'revise',
        blockingIssues: [],
        risks: [],
        suggestions: [],
        rawText: result.outputText,
      })
    }
  }

  const assembledChapter = scenes.map((item) => item.outputText || item.summary).join('\n\n')

  return (
    <div className="workspace-grid">
      <section className="workspace-sidebar">
        <SectionCard title="章节列表" subtitle="选择当前工作章节。">
          <div className="stack-list">
            {data.chapters.map((item) => (
              <button
                type="button"
                key={item.id}
                className={`list-item selectable ${item.id === chapter.id ? 'selected' : ''}`}
                onClick={() => setSelectedChapter(item.id)}
              >
                <div>
                  <strong>
                    第 {item.chapterNumber} 章 · {item.title}
                  </strong>
                  <p>{summarizeText(item.summary || '暂无摘要', 60)}</p>
                </div>
                <span className="tag">{item.status}</span>
              </button>
            ))}
          </div>
        </SectionCard>

        <SectionCard title="场景拆分" subtitle="逐场景跑写作，再按需专修。">
          <div className="stack-list">
            {scenes.map((item) => (
              <button
                type="button"
                key={item.id}
                className={`list-item selectable ${item.id === scene?.id ? 'selected' : ''}`}
                onClick={() => setSelectedScene(item.id)}
              >
                <div>
                  <strong>
                    {item.sortOrder}. {item.title}
                  </strong>
                  <p>{summarizeText(item.summary || '暂无摘要', 48)}</p>
                </div>
                <span className={`tag ${item.needsRefine ? '' : 'tag-muted'}`}>
                  {item.needsRefine ? '需专修' : '普通'}
                </span>
              </button>
            ))}
          </div>

          <div className="form-grid">
            <Field label="场景标题">
              <input
                value={sceneDraft.title}
                onChange={(event) =>
                  setSceneDraft((prev) => ({ ...prev, title: event.target.value }))
                }
              />
            </Field>
            <Field label="场景摘要">
              <textarea
                rows={3}
                value={sceneDraft.summary}
                onChange={(event) =>
                  setSceneDraft((prev) => ({ ...prev, summary: event.target.value }))
                }
              />
            </Field>
            <Field label="场景 Brief">
              <textarea
                rows={4}
                value={sceneDraft.brief}
                onChange={(event) =>
                  setSceneDraft((prev) => ({ ...prev, brief: event.target.value }))
                }
              />
            </Field>
            <label className="checkbox-field">
              <input
                type="checkbox"
                checked={sceneDraft.needsRefine}
                onChange={(event) =>
                  setSceneDraft((prev) => ({ ...prev, needsRefine: event.target.checked }))
                }
              />
              <span>该场景进入亲密专修队列</span>
            </label>
            <div className="button-row">
              <button
                className="primary"
                onClick={() => {
                  const nextOrder = scenes.length + (scene ? 0 : 1)
                  sceneMutation.mutate({
                    id: scene?.id,
                    chapterId: chapter.id,
                    sortOrder: scene?.sortOrder ?? nextOrder,
                    title: sceneDraft.title || `场景 ${nextOrder}`,
                    summary: sceneDraft.summary,
                    brief: sceneDraft.brief,
                    needsRefine: sceneDraft.needsRefine,
                    outputText: sceneDraft.outputText,
                  })
                }}
              >
                {scene ? '保存场景' : '新增场景'}
              </button>
              {!scene ? null : (
                <button
                  onClick={() =>
                    setSceneDraft({
                      title: '',
                      summary: '',
                      brief: '',
                      needsRefine: true,
                      outputText: '',
                    })
                  }
                >
                  清空表单
                </button>
              )}
            </div>
          </div>
        </SectionCard>
      </section>

      <section className="workspace-main">
        <SectionCard
          title={`${chapter.title}`}
          subtitle={`上一章摘要：${summarizeText(previousSummary || '暂无', 72)}`}
          actions={
            <div className="button-row">
              <button onClick={() => importMutation.mutate()}>导入文本</button>
              <button
                onClick={() =>
                  exportMutation.mutate({
                    chapterId: chapter.id,
                    format: data.project.exportFormat,
                  })
                }
              >
                导出章节
              </button>
            </div>
          }
        >
          <div className="workspace-columns">
            <div>
              <div className="editor-header">
                <strong>原文 / 参考区</strong>
                <span className="muted">
                  可手动粘贴或通过导入动作更新当前章节原文
                </span>
              </div>
              <textarea
                rows={14}
                value={chapterText}
                onChange={(event) => setChapterText(event.target.value)}
                placeholder="粘贴原文或导入 txt / md / docx"
              />
              <div className="button-row">
                <button
                  className="primary"
                  onClick={() =>
                    chapterMutation.mutate({
                      id: chapter.id,
                      volumeId: chapter.volumeId,
                      title: chapter.title,
                      chapterNumber: chapter.chapterNumber,
                      summary: chapterSummary,
                      sourceText: chapterText,
                      status: chapter.status,
                    })
                  }
                >
                  保存原文
                </button>
              </div>
            </div>

            <div>
              <div className="editor-header">
                <strong>改写成稿</strong>
                <span className="muted">
                  当前拼接时间 {formatDateTime(new Date().toISOString())}
                </span>
              </div>
              <RichTextEditor
                value={assembledChapter}
                placeholder="场景改写完成后，这里会自动拼接整章。"
                readOnly
                className="rich-editor chapter-output"
              />
              <div className="button-row">
                <button
                  onClick={() =>
                    versionMutation.mutate({
                      chapterId: chapter.id,
                      sourceStep: 'scene_rewrite',
                      title: `${chapter.title} · 手动快照`,
                      content: assembledChapter,
                      notes: '从章节工作台手动保存',
                    })
                  }
                >
                  保存整章快照
                </button>
              </div>
            </div>
          </div>
        </SectionCard>

        <SectionCard title="流程控制" subtitle="半自动执行，每一步都可单独重跑。">
          <div className="workflow-grid">
            <Field label="章节摘要">
              <textarea
                rows={3}
                value={chapterSummary}
                onChange={(event) => setChapterSummary(event.target.value)}
              />
            </Field>
            <Field label="合并 Brief">
              <textarea
                rows={6}
                value={mergedBrief}
                onChange={(event) => setMergedBrief(event.target.value)}
              />
            </Field>
          </div>

          <div className="button-row wrap">
            <button className="primary" onClick={() => handleRun('brief_charisma')}>
              生成魅力 Brief
            </button>
            <button className="primary" onClick={() => handleRun('brief_relationship')}>
              生成关系 Brief
            </button>
            <button className="primary" disabled={!scene} onClick={() => handleRun('scene_rewrite')}>
              改写当前场景
            </button>
            <button
              className="primary"
              disabled={!scene || !sceneDraft.needsRefine}
              onClick={() => handleRun('scene_refine')}
            >
              亲密专修
            </button>
            <button className="primary" onClick={() => handleRun('chapter_qa')}>
              运行章节 QA
            </button>
          </div>

          <div className="muted">
            运行状态：
            {runPromptMutation.isPending ? '正在调用模型...' : '空闲'}
          </div>
        </SectionCard>

        <SectionCard title="版本与 QA" subtitle="工作台内的关键结果都会自动沉淀。">
          <div className="split-grid">
            <div className="stack-list">
              {versions.map((version) => (
                <div key={version.id} className="list-item">
                  <div>
                    <strong>{version.title}</strong>
                    <p>{summarizeText(version.notes || version.content, 72)}</p>
                  </div>
                  <span className="muted">{formatDateTime(version.createdAt)}</span>
                </div>
              ))}
            </div>

            <div className="stack-list">
              {qaReports.map((report) => (
                <div key={report.id} className="list-item">
                  <div>
                    <strong>{report.status === 'pass' ? '通过' : '退回'}</strong>
                    <p>{summarizeText(report.rawText, 100)}</p>
                  </div>
                  <span className={`tag ${report.status === 'pass' ? '' : 'tag-danger'}`}>
                    {report.status}
                  </span>
                </div>
              ))}
            </div>
          </div>
        </SectionCard>
      </section>
    </div>
  )
}
