interface EmptyStateProps {
  title: string
  body: string
}

export function EmptyState({ title, body }: EmptyStateProps) {
  return (
    <div className="empty-state">
      <p className="section-label">{title}</p>
      <p>{body}</p>
    </div>
  )
}
