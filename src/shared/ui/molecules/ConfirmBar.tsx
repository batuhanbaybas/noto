import { Button } from "../atoms";

interface ConfirmBarProps {
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/**
 * Inline confirmation for a destructive action. Focus starts on the safe
 * choice (cancel) and Escape cancels, so Enter alone never destroys anything.
 */
export function ConfirmBar({
  message,
  confirmLabel,
  cancelLabel,
  onConfirm,
  onCancel,
}: ConfirmBarProps) {
  return (
    <div
      role="alertdialog"
      aria-label={message}
      className="flex shrink-0 items-center justify-between gap-2 bg-current/10 px-3 py-1.5 text-sm"
      onKeyDown={(event) => {
        if (event.key === "Escape") onCancel();
      }}
    >
      <span className="min-w-0 truncate font-medium">{message}</span>
      <div className="flex shrink-0 gap-1">
        <Button
          autoFocus
          size="xs"
          variant="ghost"
          className="text-current hover:bg-current/15 hover:text-current"
          onClick={onCancel}
        >
          {cancelLabel}
        </Button>
        <Button size="xs" variant="destructive" onClick={onConfirm}>
          {confirmLabel}
        </Button>
      </div>
    </div>
  );
}
