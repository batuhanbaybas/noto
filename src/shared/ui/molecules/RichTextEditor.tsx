import { useState } from "react";
import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import { TaskItem, TaskList } from "@tiptap/extension-list";
import { Placeholder } from "@tiptap/extensions";

import { cn } from "@/shared/lib/utils";
import { ContentLimits, countCharacters } from "@/shared/lib/contentLimits";

interface RichTextEditorProps {
  /** Initial markdown. The editor owns the document after mount. */
  initialMarkdown: string;
  onChange: (markdown: string) => void;
  /** Called when the editor loses focus so callers can save at once. */
  onCommit?: () => void;
  /** Ctrl/Cmd + click on a link. Plain clicks only place the caret. */
  onLinkClick?: (href: string) => void;
  placeholder?: string;
  maxCharacters: number;
  maxBlocks: number;
}

/**
 * WYSIWYG editor that reads and writes markdown. Changes that would exceed the
 * limits are refused (never truncated) and reported next to the counter.
 */
export function RichTextEditor({
  initialMarkdown,
  onChange,
  onCommit,
  onLinkClick,
  placeholder,
  maxCharacters,
  maxBlocks,
}: RichTextEditorProps) {
  const [rejected, setRejected] = useState(false);
  const [characters, setCharacters] = useState(
    () => Array.from(initialMarkdown).length,
  );

  const editor = useEditor({
    extensions: [
      StarterKit.configure({ link: { openOnClick: false } }),
      TaskList,
      TaskItem.configure({ nested: false }),
      Markdown,
      Placeholder.configure({ placeholder }),
      ContentLimits.configure({
        maxCharacters,
        maxBlocks,
        onReject: () => setRejected(true),
      }),
    ],
    content: initialMarkdown,
    contentType: "markdown",
    autofocus: initialMarkdown === "" ? "end" : false,
    // Re-rendering on every transaction is only needed for toolbars.
    shouldRerenderOnTransaction: false,
    editorProps: {
      attributes: {
        "aria-label": "Note",
        class: "note-editor h-full outline-none",
      },
      handleDOMEvents: {
        click: (_view, event) => {
          const link = (event.target as HTMLElement).closest("a");
          const href = link?.getAttribute("href");
          if (!href) return false;
          // The webview must never navigate away from the app.
          event.preventDefault();
          if ((event.metaKey || event.ctrlKey) && onLinkClick)
            onLinkClick(href);
          return true;
        },
      },
    },
    onUpdate: ({ editor: current }) => {
      setRejected(false);
      setCharacters(countCharacters(current.state.doc));
      onChange(current.getMarkdown());
    },
    onBlur: () => onCommit?.(),
  });

  const nearLimit = characters >= maxCharacters * 0.9;

  return (
    <div className="group/editor flex h-full flex-col">
      <EditorContent editor={editor} className="min-h-0 flex-1" />
      <p
        role={rejected ? "alert" : undefined}
        className={cn(
          "shrink-0 pt-1 text-right text-xs transition-opacity",
          rejected
            ? "font-medium text-destructive"
            : "opacity-0 group-focus-within/editor:opacity-50",
          nearLimit && !rejected && "opacity-60",
        )}
      >
        {rejected
          ? `Note is full (${maxCharacters} characters, ${maxBlocks} lines)`
          : `${characters}/${maxCharacters}`}
      </p>
    </div>
  );
}
