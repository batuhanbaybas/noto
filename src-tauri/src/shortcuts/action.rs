//! The actions that can have a global shortcut.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    NewNote,
    ToggleNotes,
    AlwaysOnTop,
    ToggleFab,
}

impl Action {
    pub const ALL: [Action; 4] = [
        Action::NewNote,
        Action::ToggleNotes,
        Action::AlwaysOnTop,
        Action::ToggleFab,
    ];

    /// Stable identifier stored in the database and used by the frontend.
    pub fn id(self) -> &'static str {
        match self {
            Action::NewNote => "new_note",
            Action::ToggleNotes => "toggle_notes",
            Action::AlwaysOnTop => "always_on_top",
            Action::ToggleFab => "toggle_fab",
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|action| action.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Action::NewNote => "New Note",
            Action::ToggleNotes => "Show / Hide Notes",
            Action::AlwaysOnTop => "Always on Top",
            Action::ToggleFab => "Show / Hide Floating Button",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Action::NewNote => "Create a note and open it, from any app.",
            Action::ToggleNotes => "Hide all notes, or bring them back.",
            Action::AlwaysOnTop => "Keep all open notes above other windows, or release them.",
            Action::ToggleFab => "Tuck the floating button away, or bring it back.",
        }
    }

    /// Uses `CommandOrControl`, so it is Cmd on macOS and Ctrl on Windows.
    pub fn default_accelerator(self) -> &'static str {
        match self {
            Action::NewNote => "CommandOrControl+Alt+N",
            Action::ToggleNotes => "CommandOrControl+Alt+S",
            Action::AlwaysOnTop => "CommandOrControl+Alt+T",
            Action::ToggleFab => "CommandOrControl+Alt+B",
        }
    }
}
