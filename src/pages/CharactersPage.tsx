import { useEffect, useState } from 'react'

import { EmptyState } from '../components/EmptyState'
import { Field } from '../components/forms'
import { SectionCard } from '../components/SectionCard'
import {
  useCharacterMutation,
  useRelationshipCardMutation,
  useWorkspaceQuery,
} from '../hooks/useWorkspaceData'

export function CharactersPage() {
  const { data, isLoading } = useWorkspaceQuery()
  const characterMutation = useCharacterMutation()
  const relationshipMutation = useRelationshipCardMutation()

  const firstCharacterId = data?.characters[0]?.id ?? ''
  const [characterDraft, setCharacterDraft] = useState({
    projectId: data?.project.id ?? '',
    name: '',
    roleLabel: '女主',
    archetype: '',
    summary: '',
    notes: '',
  })
  const [cardDraft, setCardDraft] = useState({
    characterId: '',
    chapterScope: '',
    stage: '',
    attractionTriggers: '',
    boundaries: '',
    initiativeStyle: '',
    lossControlTriggers: '',
    nextHook: '',
  })

  useEffect(() => {
    if (data?.project.id) {
      setCharacterDraft((prev) => ({ ...prev, projectId: data.project.id }))
    }
    if (firstCharacterId) {
      setCardDraft((prev) => ({ ...prev, characterId: prev.characterId || firstCharacterId }))
    }
  }, [data?.project.id, firstCharacterId])

  if (isLoading || !data) {
    return <EmptyState title="角色库" body="正在读取角色卡和关系状态..." />
  }

  return (
    <div className="page-grid">
      <SectionCard title="角色卡" subtitle="维护男主设定和多位女角色的区分标签。">
        <div className="split-grid">
          <div className="stack-list">
            {data.characters.map((character) => (
              <div key={character.id} className="list-item">
                <div>
                  <strong>{character.name}</strong>
                  <p>
                    {character.roleLabel} · {character.archetype || '未设定 archetype'}
                  </p>
                </div>
                <span className="muted">{character.summary || '暂无摘要'}</span>
              </div>
            ))}
          </div>

          <div className="form-grid">
            <Field label="角色名">
              <input
                value={characterDraft.name}
                onChange={(event) =>
                  setCharacterDraft((prev) => ({ ...prev, name: event.target.value }))
                }
              />
            </Field>
            <Field label="角色定位">
              <input
                value={characterDraft.roleLabel}
                onChange={(event) =>
                  setCharacterDraft((prev) => ({ ...prev, roleLabel: event.target.value }))
                }
              />
            </Field>
            <Field label="人物原型">
              <input
                value={characterDraft.archetype}
                onChange={(event) =>
                  setCharacterDraft((prev) => ({ ...prev, archetype: event.target.value }))
                }
              />
            </Field>
            <Field label="角色摘要">
              <textarea
                rows={3}
                value={characterDraft.summary}
                onChange={(event) =>
                  setCharacterDraft((prev) => ({ ...prev, summary: event.target.value }))
                }
              />
            </Field>
            <Field label="补充备注">
              <textarea
                rows={4}
                value={characterDraft.notes}
                onChange={(event) =>
                  setCharacterDraft((prev) => ({ ...prev, notes: event.target.value }))
                }
              />
            </Field>
            <div className="button-row">
              <button
                className="primary"
                onClick={() => {
                  if (!characterDraft.name.trim()) return
                  characterMutation.mutate(characterDraft)
                  setCharacterDraft((prev) => ({
                    ...prev,
                    name: '',
                    archetype: '',
                    summary: '',
                    notes: '',
                  }))
                }}
              >
                保存角色卡
              </button>
            </div>
          </div>
        </div>
      </SectionCard>

      <SectionCard title="关系状态卡" subtitle="把推进逻辑、软肋和钩子外置，减少后期崩线。">
        <div className="form-grid">
          <Field label="角色">
            <select
              value={cardDraft.characterId}
              onChange={(event) =>
                setCardDraft((prev) => ({ ...prev, characterId: event.target.value }))
              }
            >
              {data.characters.map((character) => (
                <option key={character.id} value={character.id}>
                  {character.name}
                </option>
              ))}
            </select>
          </Field>
          <Field label="章节范围">
            <input
              placeholder="例如 卷1-章03"
              value={cardDraft.chapterScope}
              onChange={(event) =>
                setCardDraft((prev) => ({ ...prev, chapterScope: event.target.value }))
              }
            />
          </Field>
          <Field label="当前阶段">
            <input
              value={cardDraft.stage}
              onChange={(event) =>
                setCardDraft((prev) => ({ ...prev, stage: event.target.value }))
              }
            />
          </Field>
          <Field label="吸引触发点">
            <textarea
              rows={3}
              value={cardDraft.attractionTriggers}
              onChange={(event) =>
                setCardDraft((prev) => ({
                  ...prev,
                  attractionTriggers: event.target.value,
                }))
              }
            />
          </Field>
          <Field label="边界与防备">
            <textarea
              rows={3}
              value={cardDraft.boundaries}
              onChange={(event) =>
                setCardDraft((prev) => ({ ...prev, boundaries: event.target.value }))
              }
            />
          </Field>
          <Field label="主动方式">
            <textarea
              rows={3}
              value={cardDraft.initiativeStyle}
              onChange={(event) =>
                setCardDraft((prev) => ({ ...prev, initiativeStyle: event.target.value }))
              }
            />
          </Field>
          <Field label="失控触发点">
            <textarea
              rows={3}
              value={cardDraft.lossControlTriggers}
              onChange={(event) =>
                setCardDraft((prev) => ({
                  ...prev,
                  lossControlTriggers: event.target.value,
                }))
              }
            />
          </Field>
          <Field label="下一章钩子">
            <textarea
              rows={3}
              value={cardDraft.nextHook}
              onChange={(event) =>
                setCardDraft((prev) => ({ ...prev, nextHook: event.target.value }))
              }
            />
          </Field>
        </div>

        <div className="button-row">
          <button
            className="primary"
            onClick={() =>
              relationshipMutation.mutate({
                characterId: cardDraft.characterId,
                chapterScope: cardDraft.chapterScope || null,
                stage: cardDraft.stage,
                attractionTriggers: cardDraft.attractionTriggers,
                boundaries: cardDraft.boundaries,
                initiativeStyle: cardDraft.initiativeStyle,
                lossControlTriggers: cardDraft.lossControlTriggers,
                nextHook: cardDraft.nextHook,
              })
            }
          >
            保存关系卡
          </button>
        </div>

        <div className="stack-list">
          {data.relationshipCards.map((card) => {
            const character = data.characters.find((item) => item.id === card.characterId)
            return (
              <div key={card.id} className="list-item">
                <div>
                  <strong>{character?.name ?? '未知角色'}</strong>
                  <p>{card.stage || '未设置阶段'}</p>
                </div>
                <span className="muted">{card.chapterScope || '全局关系卡'}</span>
              </div>
            )
          })}
        </div>
      </SectionCard>
    </div>
  )
}
