import { useState } from "react";

import { MarkdownText, Textarea } from "../atoms";

interface MarkdownEditorProps {
  value: string;
  onChange: (value: string) => void;
  /** Called when editing stops (blur or Escape) so callers can save at once. */
  /** Return false to refuse a change; the editor then keeps the old text. */
  canAccept?: (next: string) => boolean;
  onReject?: () => void;
  onCommit?: () => void;
  onLinkClick?: (href: string) => void;
  placeholder?: string;
}

/**
 * Markdown source editor that shows the rendered result while not editing.
 * Click (or Enter) to edit; blur (or Escape) to render.
 */
export function MarkdownEditor({
  value,
  onChange,
  canAccept,
  onReject,
  onCommit,
  onLinkClick,
  placeholder,
}: MarkdownEditorProps) {
  const [editing, setEditing] = useState(value === "");

  if (editing) {
    return (
      <Textarea
        variant="ghost"
        autoFocus
        spellCheck
        value={value}
        placeholder={placeholder}
        aria-label="Note (markdown)"
        onChange={(event) => {
          const next = event.target.value;
          // Refuse (never truncate) input that does not fit, and say so.
          if (canAccept && !canAccept(next)) {
            onReject?.();
            return;
          }
          onChange(next);
        }}
        onFocus={(event) => {
          // Put the caret at the end instead of the start.
          const end = event.currentTarget.value.length;
          event.currentTarget.setSelectionRange(end, end);
        }}
        onBlur={() => {
          onCommit?.();
          // An empty note stays in edit mode so it is never a blank, unclickable area.
          if (value !== "") setEditing(false);
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape" && value !== "") event.currentTarget.blur();
        }}
      />
    );
  }

  return (
    <div
      role="button"
      tabIndex={0}
      aria-label="Edit note"
      className="h-full cursor-text outline-none"
      onClick={() => setEditing(true)}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          setEditing(true);
        }
      }}
    >
      <MarkdownText onLinkClick={onLinkClick}>{value}</MarkdownText>
    </div>
  );
}
