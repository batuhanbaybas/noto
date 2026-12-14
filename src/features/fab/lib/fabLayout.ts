/**
 * Sizes shared with the Rust side (`src-tauri/src/fab/layout.rs`): the window
 * is COLLAPSED_SIZE square when closed and EXPANDED_SIZE square when the fan
 * is open. The button's centre is ANCHOR px from the corner that is farthest
 * from the fan, so it does not move on screen when the window grows.
 */
export const COLLAPSED_SIZE = 64;
export const EXPANDED_SIZE = 192;
export const ANCHOR = 32;
export const FAN_RADIUS = 132;
/** Time for the fan to fold back before the window shrinks. */
export const FOLD_MS = 260;
/** How long the pointer rests on the button before the hint appears. */
export const TIP_DELAY_MS = 500;
