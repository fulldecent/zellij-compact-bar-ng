use std::collections::BTreeMap;

use zellij_tile::prelude::actions::{Action, SearchDirection, SearchOption};
use zellij_tile::prelude::*;
use zellij_utils::input::layout::{PluginAlias, RunPluginOrAlias};

use plugin::{
    apply_release, is_tab_move_completion, render_row, request_tab_move, segments_from_spans,
    settle_pending, target_at, Action as BarAction, BarHit, BarState, Click, ClickTarget,
    ClickTrack, FollowUp, PendingSwitch, Settle, Step, TabAction, TabDrag, TabSegment, TabSpec,
    Zone,
};

/// A control action captured at the press, so a later replay does not hit-test again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Switch(u64),
    NewTab,
    Status(Click),
}

struct State {
    tabs: Vec<TabSpec>,
    tab_ids: BTreeMap<u32, u64>,
    host_tabs: Vec<TabInfo>,
    session_name: Option<String>,
    hide_session_name: bool,
    mode: InputMode,
    dimmed: bool,
    theme: plugin::Theme,
    hover_col: Option<usize>,
    hits: Vec<BarHit>,
    segments: Vec<TabSegment>,
    prefix_cols: usize,
    zones: Vec<(usize, usize, Zone)>,
    clicks: ClickTrack<Held>,
    drag: Option<TabDrag>,
    switch_when_settled: Option<PendingSwitch>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            tab_ids: BTreeMap::new(),
            session_name: None,
            hide_session_name: false,
            mode: InputMode::Normal,
            dimmed: false,
            theme: plugin::Theme::default(),
            hover_col: None,
            hits: Vec::new(),
            segments: Vec::new(),
            prefix_cols: 0,
            zones: Vec::new(),
            clicks: ClickTrack::default(),
            drag: None,
            switch_when_settled: None,
            host_tabs: Vec::new(),
        }
    }
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        self.clicks = ClickTrack::from_configuration(&configuration);
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
            PermissionType::RunActionsAsUser,
        ]);
        subscribe(&[
            EventType::ModeUpdate,
            EventType::TabUpdate,
            EventType::Mouse,
            EventType::Timer,
            EventType::PermissionRequestResult,
            EventType::ActionComplete,
        ]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                if status == PermissionStatus::Granted {
                    // Chrome, not a pane. Stay selectable until this event so
                    // the y/n permission prompt can receive a key.
                    set_selectable(false);
                }
                true
            }
            Event::ModeUpdate(info) => {
                self.mode = info.mode;
                self.session_name = info.session_name;
                self.hide_session_name = info.style.hide_session_name;
                self.dimmed =
                    info.session_dimmed == Some(true) || info.session_ascended == Some(true);
                self.theme = plugin::chrome_from(&info.style);
                true
            }
            Event::TabUpdate(tabs) => {
                if let Some(drag) = self.drag.as_mut() {
                    drag.tabs_updated(&tabs);
                }
                self.consider_pending(&tabs);
                self.host_tabs = tabs.clone();
                let active = tabs
                    .iter()
                    .find(|tab| tab.active)
                    .map(|tab| tab.tab_id as u64);
                self.clicks.active_changed(active);
                let tab_ids = tabs
                    .iter()
                    .map(|tab| ((tab.position + 1) as u32, tab.tab_id as u64))
                    .collect();
                self.clicks.tabs_changed(&tab_ids);
                self.tab_ids = tab_ids;
                self.tabs = tabs
                    .into_iter()
                    .map(|tab| TabSpec {
                        index: (tab.position + 1) as u32,
                        name: tab.name,
                        active: tab.active,
                        fullscreen: tab.is_fullscreen_active,
                        sync: tab.is_sync_panes_active,
                    })
                    .collect();
                true
            }
            // Zellij 0.46.1 delivers Hold and Release while this pane stays
            // unselectable. Mouse selection would paint a grid and swallow them.
            // https://github.com/zellij-org/zellij/blob/v0.46.1/zellij-server/src/panes/plugin_pane.rs
            // https://github.com/zellij-org/zellij/blob/v0.46.1/default-plugins/bars/src/tab_drag.rs
            Event::Mouse(Mouse::Hover(_, col)) => {
                if self.hover_col == Some(col) {
                    false
                } else {
                    self.hover_col = Some(col);
                    true
                }
            }
            Event::Mouse(Mouse::LeftClick(_, col)) => self.left_click(col),
            Event::Mouse(Mouse::Hold(_, col)) => self.hold(col),
            Event::Mouse(Mouse::Release(_, col)) => self.release(col),
            Event::Mouse(Mouse::DoubleClick(_, col)) => self.double_click(col),
            Event::Mouse(Mouse::RightClick(_, _)) => {
                self.drag.take();
                self.clicks.host_reset();
                false
            }
            ref event @ Event::ActionComplete(..) if is_tab_move_completion(event) => {
                self.finish_move()
            }
            Event::Timer(_) => self.on_timer(),
            _ => false,
        }
    }

    fn render(&mut self, _rows: usize, cols: usize) {
        let state = BarState {
            tabs: &self.tabs,
            session_name: self.session_name.as_deref(),
            hide_session_name: self.hide_session_name,
            mode: self.mode,
            dimmed: self.dimmed,
            theme: self.theme,
            hover_col: self.hover_col,
        };
        let row = render_row(cols, &state);
        self.prefix_cols = row.prefix_cols;
        self.hits = row.hits;
        self.zones = row.zones;
        self.segments = switch_segments(&self.hits);
        if let Some(drag) = self.drag.as_mut() {
            drag.laid_out();
        }
        print!("{}", row.line);
    }
}

fn switch_segments(hits: &[BarHit]) -> Vec<TabSegment> {
    let spans: Vec<(usize, usize, usize)> = hits
        .iter()
        .filter_map(|hit| match hit.action {
            BarAction::Tab(TabAction::Switch(index)) if index > 0 => {
                Some((hit.start, hit.end, (index - 1) as usize))
            }
            _ => None,
        })
        .collect();
    segments_from_spans(&spans)
}

fn action_navigates(action: BarAction) -> bool {
    match action {
        BarAction::Tab(_) => true,
        BarAction::Status(
            Click::NewTab
            | Click::TabPrev
            | Click::TabNext
            | Click::ToggleTab
            | Click::CloseTab
            | Click::BreakPane
            | Click::BreakPaneLeft
            | Click::BreakPaneRight,
        ) => true,
        BarAction::Status(_) => false,
    }
}

impl State {
    fn apply(&mut self, steps: Vec<Step<Held>>) -> bool {
        for step in steps {
            match step {
                Step::Act(held) => self.run(held),
                Step::Switch(id) => self.switch_to_id(id),
                Step::Arm(secs) => set_timeout(secs),
            }
        }
        false
    }

    fn on_timer(&mut self) -> bool {
        let steps = self.clicks.timer();
        self.apply(steps)
    }

    fn switch_unless_active(&self, index: u32) {
        let active = self.tabs.iter().any(|tab| tab.active && tab.index == index);
        if !active {
            switch_tab_to(index);
        }
    }

    fn switch_to_id(&self, id: u64) {
        let Some((&index, _)) = self.tab_ids.iter().find(|(_, tab_id)| **tab_id == id) else {
            return;
        };
        self.switch_unless_active(index);
    }

    fn id_at(&self, target: ClickTarget) -> Option<u64> {
        match target {
            ClickTarget::Tab(index) => self.tab_ids.get(&index).copied(),
            ClickTarget::Empty | ClickTarget::Other => None,
        }
    }

    fn held_at(&self, col: usize) -> Option<Held> {
        let hit = self
            .hits
            .iter()
            .find(|hit| col >= hit.start && col < hit.end)?;
        match hit.action {
            BarAction::Tab(TabAction::Switch(index) | TabAction::Reveal(index)) => {
                self.tab_ids.get(&index).copied().map(Held::Switch)
            }
            BarAction::Tab(TabAction::NewTab) => Some(Held::NewTab),
            BarAction::Status(click) => Some(Held::Status(click)),
        }
    }

    fn hit_navigates(&self, col: usize) -> bool {
        self.hits
            .iter()
            .any(|hit| col >= hit.start && col < hit.end && action_navigates(hit.action))
    }

    fn run(&mut self, held: Held) {
        match held {
            Held::Switch(id) => self.switch_to_id(id),
            Held::NewTab => {
                new_tab::<&str>(None, None);
            }
            Held::Status(click) => run_click(click),
        }
    }

    fn click_target(&self, col: usize) -> ClickTarget {
        target_at(col, self.prefix_cols, &self.zones)
    }

    fn left_click(&mut self, col: usize) -> bool {
        self.drag = self.switch_tab_at(col).map(TabDrag::new);
        let target = self.click_target(col);
        let id = self.id_at(target);
        let held = self.held_at(col);
        let navigates = self.hit_navigates(col);
        let steps = self.clicks.press(col, target, id, held, navigates);
        self.apply(steps)
    }

    fn hold(&mut self, col: usize) -> bool {
        let hover_changed = self.hover_col != Some(col);
        self.hover_col = Some(col);
        let moved = if let Some(drag) = self.drag.as_mut() {
            drag.hold(&self.host_tabs, &self.segments, col)
        } else {
            None
        };
        if let Some((tab_id, target)) = moved {
            request_tab_move(tab_id, target);
            self.clicks.drop_deferred_switch();
        }
        hover_changed || moved.is_some()
    }

    fn release(&mut self, col: usize) -> bool {
        let hover_changed = self.hover_col != Some(col);
        self.hover_col = Some(col);
        let Some(drag) = self.drag.take() else {
            return hover_changed;
        };
        self.switch_when_settled = apply_release(drag.release(&self.host_tabs));
        true
    }

    fn finish_move(&mut self) -> bool {
        let rendered = self.drag.as_mut().is_some_and(|drag| drag.move_completed());
        let tabs = self.host_tabs.clone();
        self.consider_pending(&tabs);
        rendered
    }

    /// Switch only after the released tab is at the position this drag requested.
    fn consider_pending(&mut self, tabs: &[TabInfo]) {
        let Some(pending) = self.switch_when_settled else {
            return;
        };
        match settle_pending(tabs, pending) {
            Settle::Wait => {}
            Settle::Drop => self.switch_when_settled = None,
            Settle::Switch(outcome) => {
                self.switch_when_settled = None;
                apply_release(outcome);
            }
        }
    }

    /// Host tab id under a ribbon. An overflow chip and a key hint are not drag handles.
    fn switch_tab_at(&self, col: usize) -> Option<usize> {
        let hit = self
            .hits
            .iter()
            .find(|hit| col >= hit.start && col < hit.end)?;
        match hit.action {
            BarAction::Tab(TabAction::Switch(index)) => {
                self.tab_ids.get(&index).copied().map(|id| id as usize)
            }
            _ => None,
        }
    }

    fn double_click(&mut self, col: usize) -> bool {
        self.drag.take();
        let target = self.click_target(col);
        let id = self.id_at(target);
        let follow = self.clicks.double_click(target, id);
        if let Some(held) = self.clicks.released_action() {
            self.run(held);
        }
        match follow {
            FollowUp::Rename(id) => self.rename_id(id),
            FollowUp::Switch(id) => self.switch_to_id(id),
            FollowUp::NewTab => {
                new_tab::<&str>(None, None);
            }
            FollowUp::Nothing => {}
        }
        false
    }

    fn rename_id(&self, id: u64) {
        if let Some((&index, _)) = self.tab_ids.iter().find(|(_, tab_id)| **tab_id == id) {
            self.switch_unless_active(index);
        } else {
            return;
        }
        run_action(Action::StartRenameTabByTabId { id }, BTreeMap::new());
    }
}

fn input_mode(name: &str) -> Option<InputMode> {
    Some(match name {
        "normal" => InputMode::Normal,
        "locked" => InputMode::Locked,
        "pane" => InputMode::Pane,
        "tab" => InputMode::Tab,
        "resize" => InputMode::Resize,
        "move" => InputMode::Move,
        "scroll" => InputMode::Scroll,
        "enter_search" => InputMode::EnterSearch,
        "search" => InputMode::Search,
        "rename_tab" => InputMode::RenameTab,
        "rename_pane" => InputMode::RenamePane,
        "session" => InputMode::Session,
        "tmux" => InputMode::Tmux,
        "rename_session" => InputMode::RenameSession,
        _ => return None,
    })
}

fn launch(url: &str) {
    let plugin = RunPluginOrAlias::from_url(url, &None, None, None)
        .unwrap_or_else(|_| RunPluginOrAlias::Alias(PluginAlias::new(url, &None, None)));
    run_action(
        Action::LaunchOrFocusPlugin {
            plugin,
            should_float: true,
            move_to_focused_tab: true,
            should_open_in_place: false,
            close_replaced_pane: false,
            skip_cache: false,
            tab_id: None,
        },
        BTreeMap::new(),
    );
    switch_to_input_mode(&InputMode::Normal);
}

fn run_click(click: plugin::Click) {
    match click {
        plugin::Click::Mode(name) => {
            if let Some(mode) = input_mode(name) {
                switch_to_input_mode(&mode);
            }
        }
        plugin::Click::ReturnToNormal => switch_to_input_mode(&InputMode::Normal),
        plugin::Click::Quit => quit_zellij(),
        plugin::Click::NewPane => {
            new_pane();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::NewPaneDown => {
            run_action(
                Action::NewTiledPane {
                    direction: Some(Direction::Down),
                    command: None,
                    pane_name: None,
                    near_current_pane: false,
                    no_focus: false,
                    borderless: None,
                    border_style: None,
                    tab_id: None,
                },
                BTreeMap::new(),
            );
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::NewPaneRight => {
            run_action(
                Action::NewTiledPane {
                    direction: Some(Direction::Right),
                    command: None,
                    pane_name: None,
                    near_current_pane: false,
                    no_focus: false,
                    borderless: None,
                    border_style: None,
                    tab_id: None,
                },
                BTreeMap::new(),
            );
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::NewStacked => {
            run_action(
                Action::NewStackedPane {
                    command: None,
                    pane_name: None,
                    near_current_pane: false,
                    no_focus: false,
                    tab_id: None,
                },
                BTreeMap::new(),
            );
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::FocusLeft => move_focus(Direction::Left),
        plugin::Click::FocusDown => move_focus(Direction::Down),
        plugin::Click::FocusUp => move_focus(Direction::Up),
        plugin::Click::FocusRight => move_focus(Direction::Right),
        plugin::Click::ResizeIncrease => resize_focused_pane(Resize::Increase),
        plugin::Click::ResizeDecrease => resize_focused_pane(Resize::Decrease),
        plugin::Click::ResizeIncreaseLeft => {
            resize_focused_pane_with_direction(Resize::Increase, Direction::Left)
        }
        plugin::Click::ResizeIncreaseDown => {
            resize_focused_pane_with_direction(Resize::Increase, Direction::Down)
        }
        plugin::Click::ResizeIncreaseUp => {
            resize_focused_pane_with_direction(Resize::Increase, Direction::Up)
        }
        plugin::Click::ResizeIncreaseRight => {
            resize_focused_pane_with_direction(Resize::Increase, Direction::Right)
        }
        plugin::Click::ResizeDecreaseLeft => {
            resize_focused_pane_with_direction(Resize::Decrease, Direction::Left)
        }
        plugin::Click::ResizeDecreaseDown => {
            resize_focused_pane_with_direction(Resize::Decrease, Direction::Down)
        }
        plugin::Click::ResizeDecreaseUp => {
            resize_focused_pane_with_direction(Resize::Decrease, Direction::Up)
        }
        plugin::Click::ResizeDecreaseRight => {
            resize_focused_pane_with_direction(Resize::Decrease, Direction::Right)
        }
        plugin::Click::MovePaneLeft => move_pane_with_direction(Direction::Left),
        plugin::Click::MovePaneDown => move_pane_with_direction(Direction::Down),
        plugin::Click::MovePaneUp => move_pane_with_direction(Direction::Up),
        plugin::Click::MovePaneRight => move_pane_with_direction(Direction::Right),
        plugin::Click::ToggleFloating => {
            toggle_floating_panes(None);
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::ToggleEmbed => {
            toggle_pane_embed_or_eject();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::ToggleFullscreen => {
            toggle_focus_fullscreen();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::ClosePane => {
            close_focus();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::CloseTab => {
            close_focused_tab();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::NewTab => {
            new_tab::<&str>(None, None);
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::RenamePane => switch_to_input_mode(&InputMode::RenamePane),
        plugin::Click::RenameTab => switch_to_input_mode(&InputMode::RenameTab),
        plugin::Click::SyncTab => {
            toggle_active_tab_sync();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::BreakPane => {
            run_action(Action::BreakPane, BTreeMap::new());
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::BreakPaneLeft => {
            run_action(Action::BreakPaneLeft, BTreeMap::new());
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::BreakPaneRight => {
            run_action(Action::BreakPaneRight, BTreeMap::new());
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::ToggleTab => toggle_tab(),
        plugin::Click::SelectPane => switch_to_input_mode(&InputMode::Normal),
        plugin::Click::Detach => detach(),
        plugin::Click::SessionManager => launch("session-manager"),
        plugin::Click::Configuration => launch("configuration"),
        plugin::Click::PluginManager => launch("plugin-manager"),
        plugin::Click::About => launch("zellij:about"),
        plugin::Click::Share => launch("zellij:share"),
        plugin::Click::LayoutManager => launch("zellij:layout-manager"),
        plugin::Click::EditScrollback => {
            edit_scrollback();
            switch_to_input_mode(&InputMode::Normal);
        }
        plugin::Click::ScrollUp => scroll_up(),
        plugin::Click::ScrollDown => scroll_down(),
        plugin::Click::PageScrollUp => page_scroll_up(),
        plugin::Click::PageScrollDown => page_scroll_down(),
        plugin::Click::EnterSearch => switch_to_input_mode(&InputMode::EnterSearch),
        plugin::Click::CancelSearch => switch_to_input_mode(&InputMode::Scroll),
        plugin::Click::ConfirmSearch => switch_to_input_mode(&InputMode::Search),
        plugin::Click::SearchDown => run_action(
            Action::Search {
                direction: SearchDirection::Down,
            },
            BTreeMap::new(),
        ),
        plugin::Click::SearchUp => run_action(
            Action::Search {
                direction: SearchDirection::Up,
            },
            BTreeMap::new(),
        ),
        plugin::Click::SearchCase => run_action(
            Action::SearchToggleOption {
                option: SearchOption::CaseSensitivity,
            },
            BTreeMap::new(),
        ),
        plugin::Click::SearchWrap => run_action(
            Action::SearchToggleOption {
                option: SearchOption::Wrap,
            },
            BTreeMap::new(),
        ),
        plugin::Click::SearchWhole => run_action(
            Action::SearchToggleOption {
                option: SearchOption::WholeWord,
            },
            BTreeMap::new(),
        ),
        plugin::Click::TabPrev => go_to_previous_tab(),
        plugin::Click::TabNext => go_to_next_tab(),
        plugin::Click::DoneRenamePane => {
            undo_rename_pane();
            switch_to_input_mode(&InputMode::Pane);
        }
        plugin::Click::DoneRenameTab => {
            undo_rename_tab();
            switch_to_input_mode(&InputMode::Tab);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn break_pane_cancels_a_deferred_tab_switch() {
        assert!(action_navigates(BarAction::Status(Click::BreakPane)));
        assert!(action_navigates(BarAction::Status(Click::BreakPaneLeft)));
        assert!(action_navigates(BarAction::Status(Click::BreakPaneRight)));
        assert!(!action_navigates(BarAction::Status(Click::ResizeIncrease)));
    }
}
