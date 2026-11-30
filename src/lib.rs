mod double_click;
mod from_palette;
mod layout;
mod line;
mod tab_drag;
mod tab_ribbon;

pub use double_click::{
    target_at, ClickTarget, ClickTrack, DoubleClick, FollowUp, Outcome, Step, Zone,
};
pub use from_palette::{chrome_from, Theme};
pub use layout::Click;
pub use line::{
    prefix_columns, render_hits, render_line, render_row, strip_ansi, visible_width, Action,
    BarHit, BarState, Row,
};
pub use tab_drag::{
    apply_release, is_tab_move_completion, request_tab_move, segments_from_spans, settle_pending,
    switch_outcome, PendingSwitch, Settle, TabDrag, TabSegment,
};
pub use tab_ribbon::{TabAction, TabSpec};
