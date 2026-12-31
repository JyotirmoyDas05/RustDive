//! T3-style frosted-glass Ctrl+K Command Palette with ↑/↓/Enter navigation and click-outside dismiss.

use super::*;
use rune_kit::ScrollBar;

pub(super) struct PaletteAction {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub icon: &'static Icon,
    pub run: Box<dyn Fn(&mut CompanionState) + 'static>,
}

pub(super) fn filtered_actions(s: &CompanionState) -> Vec<PaletteAction> {
    let query = s.palette_filter.text.trim().to_ascii_lowercase();
    let mut actions: Vec<PaletteAction> = vec![
        PaletteAction {
            key: "cmd-new-session".into(),
            title: "New session".into(),
            subtitle: "Start a fresh task thread (memory stays available)".into(),
            icon: &ICON_NEW,
            run: Box::new(|s| {
                s.palette_open = false;
                s.tab = ActiveTab::Timeline;
                if let Some(d) = &s.deps {
                    d.new_session_signal.store(true, Ordering::SeqCst);
                }
                s.fresh_session = true;
                s.details = false;
                s.toast = Some("Ready for a new session.".into());
            }),
        },
        PaletteAction {
            key: "cmd-switch-model".into(),
            title: "Switch model & account".into(),
            subtitle: format!(
                "Current: {} ({})",
                s.cfg_snapshot.model_effort_label(),
                s.cfg_snapshot.provider.short_name()
            ),
            icon: &ICON_MODELS,
            run: Box::new(|s| {
                s.palette_open = false;
                s.quick_picker_open = true;
                s.quick_picker_filter = TextEdit::new("");
                s.quick_picker_filter.focused = true;
            }),
        },
        PaletteAction {
            key: "cmd-toggle-ultra".into(),
            title: if s.cfg_snapshot.ultra_fast_mode {
                "Disable Ultra-fast mode".into()
            } else {
                "Enable Ultra-fast mode".into()
            },
            subtitle: "Zero-think instant routing + local reflex".into(),
            icon: &ICON_BOLT,
            run: Box::new(|s| {
                s.palette_open = false;
                s.toggle_ultra_fast();
            }),
        },
        PaletteAction {
            key: "cmd-toggle-voice".into(),
            title: if s.voice_ui.listening {
                "Stop voice microphone".into()
            } else {
                "Start voice microphone".into()
            },
            subtitle: "Toggle live speech steering".into(),
            icon: &ICON_MIC,
            run: Box::new(|s| {
                s.palette_open = false;
                s.toggle_voice();
            }),
        },
        PaletteAction {
            key: "cmd-open-providers".into(),
            title: "Open Providers & Accounts".into(),
            subtitle: "Connect subscriptions, add accounts, check quotas".into(),
            icon: &ui::ICON_USER,
            run: Box::new(|s| {
                s.palette_open = false;
                s.tab = ActiveTab::Models;
                s.settings_page = 3;
            }),
        },
        PaletteAction {
            key: "cmd-open-voice".into(),
            title: "Open Voice Settings".into(),
            subtitle: "Switch speech model or input microphone".into(),
            icon: &ICON_MIC,
            run: Box::new(|s| {
                s.palette_open = false;
                s.tab = ActiveTab::Models;
                s.settings_page = 1;
            }),
        },
        PaletteAction {
            key: "cmd-replay-setup".into(),
            title: "Replay onboarding setup".into(),
            subtitle: "Walk through voice input and subscription checklist".into(),
            icon: &ui::ICON_RERUN,
            run: Box::new(|s| {
                s.palette_open = false;
                s.intro_seconds = 0.;
                s.setup_page = Some(0);
            }),
        },
        PaletteAction {
            key: "cmd-refresh-models".into(),
            title: "Refresh live provider models".into(),
            subtitle: "Re-probe installed CLIs, accounts, and quotas".into(),
            icon: &ui::ICON_RERUN,
            run: Box::new(|s| {
                s.palette_open = false;
                s.trigger_provider_discovery(true);
            }),
        },
    ];
    #[cfg(windows)]
    actions.push(PaletteAction {
        key: "cmd-toggle-demo-mode".into(),
        title: if s.cfg_snapshot.demo_mode {
            "Disable Demo mode".into()
        } else {
            "Enable Demo mode".into()
        },
        subtitle: "Show notch, cursor and annotations in screen recordings".into(),
        icon: &ICON_MODELS,
        run: Box::new(|s| {
            s.palette_open = false;
            s.cfg_snapshot.demo_mode = !s.cfg_snapshot.demo_mode;
            s.commit_config(true);
            if s.toast.is_none() {
                s.toast = Some(if s.cfg_snapshot.demo_mode {
                    "Demo mode enabled — overlays visible in screen recordings".into()
                } else {
                    "Demo mode disabled — overlays hidden from screen captures".into()
                });
            }
        }),
    });

    if !s.runs.is_empty() {
        actions.push(PaletteAction {
            key: "cmd-clear-history".into(),
            title: "Clear task history".into(),
            subtitle: format!("Remove {} saved runs from Recent activity", s.runs.len()),
            icon: &ui::ICON_CLOSE,
            run: Box::new(|s| {
                s.palette_open = false;
                s.clear_history();
            }),
        });
    }

    for run in s.runs.iter().rev().take(6) {
        let id = run.run_id.clone();
        let goal = run.goal.clone();
        actions.push(PaletteAction {
            key: format!("cmd-run-{id}"),
            title: truncate(&goal, 60),
            subtitle: format!("Open task · {}", short_model(&run.model)),
            icon: &ICON_TIMELINE,
            run: Box::new(move |s| {
                s.palette_open = false;
                s.fresh_session = false;
                s.selected_run_id = Some(id.clone());
                s.tab = ActiveTab::Timeline;
            }),
        });
    }

    if query.is_empty() {
        actions
    } else {
        actions
            .into_iter()
            .filter(|a| {
                a.title.to_ascii_lowercase().contains(&query)
                    || a.subtitle.to_ascii_lowercase().contains(&query)
            })
            .collect()
    }
}

pub(super) fn move_selection(s: &mut CompanionState, delta: isize) {
    let count = filtered_actions(s).len();
    if count == 0 {
        s.palette_selected = 0;
        return;
    }
    let cur = s.palette_selected.min(count - 1) as isize;
    s.palette_selected = (cur + delta).rem_euclid(count as isize) as usize;
}

pub(super) fn run_selected(s: &mut CompanionState) {
    let actions = filtered_actions(s);
    if actions.is_empty() {
        return;
    }
    let idx = s.palette_selected.min(actions.len() - 1);
    let action = &actions[idx];
    s.palette_filter = TextEdit::new("");
    s.palette_selected = 0;
    (action.run)(s);
}

pub(super) fn overlay(s: &CompanionState, k: &Kit) -> Option<El> {
    if !s.palette_open {
        return None;
    }

    let actions = filtered_actions(s);
    let selected_idx = if actions.is_empty() {
        0
    } else {
        s.palette_selected.min(actions.len() - 1)
    };

    let search = row()
        .w_full()
        .px(14.)
        .h(46.)
        .gap(10.)
        .items_center()
        .border_sides([0., 0., 1., 0.], Color::srgb(0xFFFFFF).alpha(0.08))
        .child(icon(&ui::ICON_SEARCH, 15.).color(text_dim()))
        .child(
            el().grow(1.).shrink().min_w(0.).child(
                TextInput::new(&s.palette_filter)
                    .width(None)
                    .height(34.)
                    .plain()
                    .placeholder("Type a command, model, or recent task…")
                    .on_edit(|s: &mut CompanionState| &mut s.palette_filter)
                    .on_change(|s: &mut CompanionState, _| s.palette_selected = 0)
                    .on_submit(|s: &mut CompanionState, _| run_selected(s))
                    .label("Command palette search")
                    .build(k),
            ),
        )
        .child(
            row()
                .px(6.)
                .py(2.5)
                .radius(5.)
                .fill(Color::srgb(0xFFFFFF).alpha(0.07))
                .border(1., Color::srgb(0xFFFFFF).alpha(0.10))
                .child(
                    text("Esc")
                        .font(inter_style(10.5, 520.).lh(13.))
                        .color(text_muted()),
                ),
        );

    let mut list = col().w_full().px(8.).py(8.).gap(2.);
    if actions.is_empty() {
        list = list.child(
            text("No matching commands.")
                .font(inter_style(12.5, 440.).lh(18.))
                .color(text_dim())
                .px(10.)
                .py(14.),
        );
    } else {
        for (idx, act) in actions.into_iter().enumerate() {
            let active = idx == selected_idx;
            let run_fn = act.run;
            let item = row()
                .key(act.key)
                .role("button")
                .label(act.title.clone())
                .w_full()
                .px(10.)
                .py(8.)
                .gap(10.)
                .radius(9.)
                .items_center()
                .fill(if active {
                    Color::srgb(0xFFFFFF).alpha(0.10)
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    1.,
                    if active {
                        Color::srgb(0xFFFFFF).alpha(0.12)
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .hover(Color::srgb(0xFFFFFF).alpha(0.09))
                .on_press(move |s: &mut CompanionState| {
                    s.palette_filter = TextEdit::new("");
                    s.palette_selected = 0;
                    run_fn(s);
                })
                .child(icon(act.icon, 14.5).color(if active { text_primary() } else { text_muted() }))
                .child(
                    col()
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .gap(1.5)
                        .child(
                            text(act.title)
                                .truncate()
                                .font(inter_style(13., if active { 560. } else { 510. }).lh(17.))
                                .color(text_primary()),
                        )
                        .child(
                            text(act.subtitle)
                                .truncate()
                                .font(inter_style(11.5, 420.).lh(15.))
                                .color(if active { text_muted() } else { text_dim() }),
                        ),
                )
                .children(active.then(|| {
                    row()
                        .px(6.)
                        .py(2.)
                        .radius(5.)
                        .fill(Color::srgb(0xFFFFFF).alpha(0.09))
                        .child(
                            text("↵")
                                .font(inter_style(11., 540.).lh(14.))
                                .color(text_primary()),
                        )
                }));
            list = list.child(item);
        }
    }

    let hint_bar = row()
        .w_full()
        .px(14.)
        .py(8.)
        .gap(14.)
        .items_center()
        .border_sides([1., 0., 0., 0.], Color::srgb(0xFFFFFF).alpha(0.07))
        .child(
            text("↑↓ Navigate")
                .font(inter_style(11., 460.).lh(14.))
                .color(text_dim()),
        )
        .child(
            text("↵ Select")
                .font(inter_style(11., 460.).lh(14.))
                .color(text_dim()),
        )
        .child(
            text("Esc Close")
                .font(inter_style(11., 460.).lh(14.))
                .color(text_dim()),
        );

    let card = ui::glass_modal(
        col()
            .key("command-palette-card")
            .w_full()
            .max_w(490.)
            .h(430.)
            .child(search)
            .child(
                list.key("command-palette-scroll")
                    .grow(1.)
                    .shrink()
                    .min_h(0.)
                    .scroll(ScrollSpec::default())
                    .clip_rounded(0.)
                    .scroll_bar_styled(ui::t3_scrollbar()),
            )
            .child(hint_bar),
        16.,
    );

    // Sibling full-screen dismiss scrim behind the centered glass card so outside clicks always close cleanly.
    let scrim = el()
        .key("command-palette-scrim")
        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
        .fill(Color::srgb(0x000000).alpha(0.45))
        .backdrop_blur(rune::BackdropBlur::new(5.0))
        .on_press(|s: &mut CompanionState| {
            s.palette_open = false;
            s.palette_filter = TextEdit::new("");
            s.palette_selected = 0;
        });

    Some(
        row()
            .key("command-palette-backdrop")
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .center()
            .px(20.)
            .py(20.)
            .child(scrim)
            .child(card),
    )
}
