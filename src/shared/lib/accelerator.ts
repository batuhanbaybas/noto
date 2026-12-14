/**
 * Keyboard shortcut ("accelerator") strings such as `Control+Alt+KeyN`, in the
 * format the Tauri global-shortcut plugin parses: modifiers first, then one key.
 */

const MODIFIER_CODES = new Set([
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "ShiftLeft",
  "ShiftRight",
  "MetaLeft",
  "MetaRight",
]);

const NAMED_KEYS = new Set([
  "Space",
  "Enter",
  "Tab",
  "Backspace",
  "Delete",
  "Insert",
  "Home",
  "End",
  "PageUp",
  "PageDown",
  "ArrowUp",
  "ArrowDown",
  "ArrowLeft",
  "ArrowRight",
  "Minus",
  "Equal",
  "Comma",
  "Period",
  "Slash",
  "Semicolon",
  "Quote",
  "Backquote",
  "BracketLeft",
  "BracketRight",
  "Backslash",
]);

/** The key name the backend understands, or null for keys it does not. */
function keyName(code: string): string | null {
  if (/^Key[A-Z]$/.test(code) || /^Digit[0-9]$/.test(code)) return code;
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
  if (/^Numpad[0-9]$/.test(code)) return code;
  return NAMED_KEYS.has(code) ? code : null;
}

export type Capture =
  | { kind: "waiting" }
  | { kind: "invalid"; reason: string }
  | { kind: "accelerator"; value: string };

/**
 * Turns a key press into an accelerator. Pressing only modifiers keeps
 * waiting; a combination without Ctrl, Alt, or Cmd/Win is refused so a global
 * shortcut can never take over plain typing.
 */
export function captureAccelerator(event: KeyboardEvent): Capture {
  if (MODIFIER_CODES.has(event.code)) return { kind: "waiting" };

  const key = keyName(event.code);
  if (!key)
    return { kind: "invalid", reason: "That key can't be used in a shortcut." };

  if (!event.ctrlKey && !event.altKey && !event.metaKey) {
    return { kind: "invalid", reason: "Include Ctrl, Alt, or Cmd/Win." };
  }

  const modifiers = [
    event.metaKey ? "Super" : null,
    event.ctrlKey ? "Control" : null,
    event.altKey ? "Alt" : null,
    event.shiftKey ? "Shift" : null,
  ].filter((part): part is string => part !== null);

  return { kind: "accelerator", value: [...modifiers, key].join("+") };
}

const isMac = /Mac/i.test(navigator.userAgent);

interface ModifierLabel {
  rank: number;
  label: string;
}

const MODIFIERS: Record<string, ModifierLabel> = {
  commandorcontrol: { rank: 3, label: isMac ? "⌘" : "Ctrl" },
  cmdorctrl: { rank: 3, label: isMac ? "⌘" : "Ctrl" },
  commandorctrl: { rank: 3, label: isMac ? "⌘" : "Ctrl" },
  cmdorcontrol: { rank: 3, label: isMac ? "⌘" : "Ctrl" },
  command: { rank: 3, label: isMac ? "⌘" : "Win" },
  cmd: { rank: 3, label: isMac ? "⌘" : "Win" },
  super: { rank: 3, label: isMac ? "⌘" : "Win" },
  control: { rank: 0, label: isMac ? "⌃" : "Ctrl" },
  ctrl: { rank: 0, label: isMac ? "⌃" : "Ctrl" },
  alt: { rank: 1, label: isMac ? "⌥" : "Alt" },
  option: { rank: 1, label: isMac ? "⌥" : "Alt" },
  shift: { rank: 2, label: isMac ? "⇧" : "Shift" },
};

const KEY_LABELS: Record<string, string> = {
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  Minus: "-",
  Equal: "=",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Semicolon: ";",
  Quote: "'",
  Backquote: "`",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
};

function keyLabel(key: string): string {
  if (KEY_LABELS[key]) return KEY_LABELS[key];
  const letterOrDigit = /^(?:Key|Digit)(.)$/.exec(key);
  if (letterOrDigit) return letterOrDigit[1];
  const numpad = /^Numpad(.)$/.exec(key);
  if (numpad) return `Num ${numpad[1]}`;
  return key;
}

/** Labels for each key cap, in the order the platform writes them. */
export function formatAccelerator(accelerator: string): string[] {
  const parts = accelerator.split("+");
  const key = parts[parts.length - 1] ?? "";
  const modifiers = parts
    .slice(0, -1)
    .map((part) => MODIFIERS[part.toLowerCase()] ?? { rank: 9, label: part })
    .sort((a, b) => a.rank - b.rank)
    .map((modifier) => modifier.label);
  return [...modifiers, keyLabel(key)];
}
