import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'

import {
  deleteApiKey,
  exportChapter,
  getApiKeyStatus,
  importChapterFile,
  loadWorkspace,
  runPrompt,
  saveApiKey,
  saveBrief,
  saveChapterVersion,
  saveQaReport,
  upsertChapter,
  upsertCharacter,
  upsertModelProfile,
  upsertProject,
  upsertPromptTemplate,
  upsertRelationshipCard,
  upsertScene,
  upsertVolume,
} from '../lib/tauri'
import type {
  ExportChapterRequest,
  RunRequest,
  SaveBriefInput,
  SaveChapterVersionInput,
  SaveQaReportInput,
  UpsertChapterInput,
  UpsertCharacterInput,
  UpsertModelProfileInput,
  UpsertProjectInput,
  UpsertPromptTemplateInput,
  UpsertRelationshipCardInput,
  UpsertSceneInput,
  UpsertVolumeInput,
} from '../types'

export const WORKSPACE_QUERY_KEY = ['workspace']

export function useWorkspaceQuery() {
  return useQuery({
    queryKey: WORKSPACE_QUERY_KEY,
    queryFn: loadWorkspace,
  })
}

function useRefreshMutation<TInput, TResult>(
  mutationFn: (payload: TInput) => Promise<TResult>,
) {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn,
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: WORKSPACE_QUERY_KEY })
    },
  })
}

export function useProjectMutation() {
  return useRefreshMutation<UpsertProjectInput, unknown>(upsertProject)
}

export function useVolumeMutation() {
  return useRefreshMutation<UpsertVolumeInput, unknown>(upsertVolume)
}

export function useChapterMutation() {
  return useRefreshMutation<UpsertChapterInput, unknown>(upsertChapter)
}

export function useCharacterMutation() {
  return useRefreshMutation<UpsertCharacterInput, unknown>(upsertCharacter)
}

export function useRelationshipCardMutation() {
  return useRefreshMutation<UpsertRelationshipCardInput, unknown>(upsertRelationshipCard)
}

export function useSceneMutation() {
  return useRefreshMutation<UpsertSceneInput, unknown>(upsertScene)
}

export function usePromptTemplateMutation() {
  return useRefreshMutation<UpsertPromptTemplateInput, unknown>(upsertPromptTemplate)
}

export function useModelProfileMutation() {
  return useRefreshMutation<UpsertModelProfileInput, unknown>(upsertModelProfile)
}

export function useChapterVersionMutation() {
  return useRefreshMutation<SaveChapterVersionInput, unknown>(saveChapterVersion)
}

export function useBriefMutation() {
  return useRefreshMutation<SaveBriefInput, unknown>(saveBrief)
}

export function useQaReportMutation() {
  return useRefreshMutation<SaveQaReportInput, unknown>(saveQaReport)
}

export function useRunPromptMutation() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (payload: RunRequest) => runPrompt(payload),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: WORKSPACE_QUERY_KEY })
    },
  })
}

export function useImportChapterMutation() {
  return useMutation({
    mutationFn: importChapterFile,
  })
}

export function useExportChapterMutation() {
  return useMutation({
    mutationFn: (payload: ExportChapterRequest) => exportChapter(payload),
  })
}

export function useSaveApiKeyMutation() {
  return useMutation({
    mutationFn: ({ modelProfileId, apiKey }: { modelProfileId: string; apiKey: string }) =>
      saveApiKey(modelProfileId, apiKey),
  })
}

export function useDeleteApiKeyMutation() {
  return useMutation({
    mutationFn: (modelProfileId: string) => deleteApiKey(modelProfileId),
  })
}

export function useApiKeyStatusQuery(modelProfileId?: string) {
  return useQuery({
    queryKey: ['api-key-status', modelProfileId],
    queryFn: async () => {
      if (!modelProfileId) return false
      return getApiKeyStatus(modelProfileId)
    },
    enabled: Boolean(modelProfileId),
  })
}
