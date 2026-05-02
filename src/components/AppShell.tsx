import { NavLink, Outlet } from 'react-router-dom'
import { BookOpenText, BotMessageSquare, Drama, FolderKanban, Sparkles } from 'lucide-react'

import { NAV_ITEMS } from '../lib/constants'
import { useWorkspaceQuery } from '../hooks/useWorkspaceData'
import { formatDateTime } from '../lib/utils'

const NAV_ICONS = [FolderKanban, BookOpenText, Drama, BotMessageSquare, Sparkles]

export function AppShell() {
  const workspace = useWorkspaceQuery()
  const project = workspace.data?.project

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <p className="eyebrow">Novel Rewrite Studio</p>
          <h1>长篇改写工作台</h1>
          <p className="brand-copy">
            把 prompt、角色卡、章节版本和模型调用都收拢到同一块桌面。
          </p>
        </div>

        <nav className="nav-list" aria-label="主导航">
          {NAV_ITEMS.map((item, index) => {
            const Icon = NAV_ICONS[index]
            return (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.to === '/'}
                className={({ isActive }) => `nav-link ${isActive ? 'active' : ''}`}
              >
                <Icon size={16} />
                <span>{item.label}</span>
              </NavLink>
            )
          })}
        </nav>

        <div className="project-summary">
          <p className="section-label">当前项目</p>
          <strong>{project?.name ?? '初始化中'}</strong>
          <p>{project?.description ?? '正在加载项目数据...'}</p>
          <p className="muted">最近更新 {formatDateTime(project?.updatedAt)}</p>
        </div>
      </aside>

      <main className="main-panel">
        <Outlet />
      </main>
    </div>
  )
}
