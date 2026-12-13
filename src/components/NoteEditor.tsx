import { memo, useEffect } from "react";
import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import TaskList from "@tiptap/extension-task-list";
import TaskItem from "@tiptap/extension-task-item";
import Placeholder from "@tiptap/extension-placeholder";
import { Markdown } from "tiptap-markdown";
import { TaskListFromBullet } from "../lib/taskListShortcut";
import { noteContent, useNoteStore } from "../store";

interface MarkdownStorage {
  markdown: { getMarkdown: () => string };
}

/**
 * Éditeur WYSIWYG Markdown. Il ne lit le store qu'une fois (contenu initial) : la frappe ne provoque
 * aucun re-rendu React, seulement un `contentChanged()` qui arme la sauvegarde différée.
 */
export const NoteEditor = memo(function NoteEditor() {
  const editor = useEditor({
    extensions: [
      StarterKit,
      TaskList,
      TaskItem.configure({ nested: true }),
      TaskListFromBullet,
      Placeholder.configure({ placeholder: "Écris ta note… (- [ ] pour une case à cocher)" }),
      Markdown.configure({ html: false, tightLists: true, bulletListMarker: "-", linkify: true }),
    ],
    content: noteContent.initial(),
    editorProps: { attributes: { class: "selectable", spellcheck: "true" } },
    onUpdate: () => useNoteStore.getState().contentChanged(),
    onBlur: () => void useNoteStore.getState().flush(),
  });

  useEffect(() => {
    if (!editor) return;
    noteContent.register(() => (editor.storage as unknown as MarkdownStorage).markdown.getMarkdown());
    return () => noteContent.register(null);
  }, [editor]);

  return <EditorContent editor={editor} className="scroll-thin min-h-0 flex-1 overflow-y-auto px-3 py-2" />;
});
