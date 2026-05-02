import type { ReactNode } from 'react'

export function Field({
  label,
  children,
  hint,
}: {
  label: string
  children: ReactNode
  hint?: string
}) {
  return (
    <label className="field">
      <span className="field-label">{label}</span>
      {children}
      {hint ? <span className="field-hint">{hint}</span> : null}
    </label>
  )
}

export function InlineStat({
  label,
  value,
}: {
  label: string
  value: string | number
}) {
  return (
    <div className="inline-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  )
}
