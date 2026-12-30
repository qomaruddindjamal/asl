# V107 Shell Prompt Issue (`V107-SHELL-PROMPT-001`)

**Mission ID:** `ASL-V107-INIT-01`  
**Observed Output:** `ASL-KERNEL>_ _` (or `ASL-KERNEL />_ _`)  
**Expected Output:** `ASL-KERNEL>_` (or `ASL-KERNEL />_`)

## Root Cause (Verified Read-Only)
In `asl-kernel/asl-cockpit-shell/src/lib.rs`:
- **Line 41:** `pub const SHELL_PROMPT_SUFFIX: &str = ">_ ";`
- **Line 50:** `pub const SHELL_PROMPT: &str = "ASL-KERNEL />_ ";`
- **Line 151:** `pub const CURSOR_IDLE_GLYPH: u8 = b'_';`

The prompt suffix **already contains** an underscore (`_`), and the blinking idle cursor **also renders** `CURSOR_IDLE_GLYPH` (`b'_'`) right after it. When the blink phase is visible, two underscores appear simultaneously.

## Planned Minimal Fix (After User Approval)
- Remove the duplicate underscore from `SHELL_PROMPT_SUFFIX` (e.g. `"> "` or `">"`) **or** coordinate the cursor renderer so only one `_` is ever visible while keeping typing, Backspace, Enter, command history, editing, and cursor positioning intact.
- Add unit tests asserting single input indicator rendering across both blink phases.
- **No source code has been modified in `ASL-V107-INIT-01`.**
