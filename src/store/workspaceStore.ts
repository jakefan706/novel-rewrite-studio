import { create } from 'zustand'

interface WorkspaceUiState {
  selectedChapterId?: string
  selectedSceneId?: string
  setSelectedChapter: (chapterId?: string) => void
  setSelectedScene: (sceneId?: string) => void
}

export const useWorkspaceStore = create<WorkspaceUiState>((set) => ({
  selectedChapterId: undefined,
  selectedSceneId: undefined,
  setSelectedChapter: (chapterId) =>
    set({
      selectedChapterId: chapterId,
      selectedSceneId: undefined,
    }),
  setSelectedScene: (sceneId) => set({ selectedSceneId: sceneId }),
}))
