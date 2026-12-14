import { Button } from "../atoms";

interface ConfirmBarProps {
  message: string;
  /** Optional explanation shown under the message. */
  description?: string;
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
  description,
  confirmLabel,
  cancelLabel,
  onConfirm,
  onCancel,
}: ConfirmBarProps) {
  return (
    <div
      role="alertdialog"
      aria-label={message}
      className="flex shrink-0 items-center justify-between gap-3 bg-current/10 px-3 py-2 text-sm motion-safe:animate-in motion-safe:duration-200 motion-safe:fade-in motion-safe:slide-in-from-bottom-2"
      onKeyDown={(event) => {
        if (event.key === "Escape") onCancel();
      }}
    >
      <div className="min-w-0">
        <p className="font-medium">{message}</p>
        {description ? (
          <p className="text-xs leading-snug opacity-70">{description}</p>
        ) : null}
      </div>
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
