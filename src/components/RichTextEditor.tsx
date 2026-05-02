import { useEditor, EditorContent } from '@tiptap/react'
import StarterKit from '@tiptap/starter-kit'
import Placeholder from '@tiptap/extension-placeholder'
import { useEffect } from 'react'

interface RichTextEditorProps {
  value: string
  placeholder?: string
  readOnly?: boolean
  onChange?: (value: string) => void
  className?: string
}

export function RichTextEditor({
  value,
  placeholder,
  readOnly,
  onChange,
  className,
}: RichTextEditorProps) {
  const editor = useEditor({
    extensions: [
      StarterKit,
      Placeholder.configure({
        placeholder: placeholder ?? '',
      }),
    ],
    content: value,
    editable: !readOnly,
    immediatelyRender: false,
    onUpdate: ({ editor }) => {
      onChange?.(editor.getText())
    },
  })

  useEffect(() => {
    if (!editor) return
    const current = editor.getText()
    if (current !== value) {
      editor.commands.setContent(value)
    }
    editor.setEditable(!readOnly)
  }, [editor, readOnly, value])

  return <EditorContent editor={editor} className={className ?? 'rich-editor'} />
}
