import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { BrowserRouter, Route, Routes } from 'react-router-dom'

import { AppShell } from './components/AppShell'
import { CharactersPage } from './pages/CharactersPage'
import { ModelsPage } from './pages/ModelsPage'
import { ProjectPage } from './pages/ProjectPage'
import { PromptsPage } from './pages/PromptsPage'
import { WorkspacePage } from './pages/WorkspacePage'

const queryClient = new QueryClient()

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <Routes>
          <Route element={<AppShell />}>
            <Route path="/" element={<ProjectPage />} />
            <Route path="/workspace" element={<WorkspacePage />} />
            <Route path="/characters" element={<CharactersPage />} />
            <Route path="/prompts" element={<PromptsPage />} />
            <Route path="/models" element={<ModelsPage />} />
          </Route>
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  )
}

export default App
