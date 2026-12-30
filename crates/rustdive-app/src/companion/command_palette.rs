//! T3-style Ctrl+K Command Palette for instant keyboard-first navigation and actions.

use super::*;
use rune_kit::ScrollBar;

struct PaletteAction {
    key: String,
    title: String,
    subtitle: String,
    shortcut: Option<&'static str>,
    icon: &'static Icon,
    run: Box<dyn Fn(&mut CompanionState) + 'static>,
}

pub(super) fn overlay(s: &CompanionState, k: &Kit) -> Option<El> {
    if !s.palette_open {
        return None;
    }

    let query = s.palette_filter.text.trim().to_ascii_lowercase();

    let search = row()
        .w_full()
        .px(12.)
        .h(42.)
        .gap(10.)
        .items_center()
        .border_sides([0., 0., 1., 0.], ui::hairline())
        .child(icon(&ui::ICON_SEARCH, 15.).color(text_dim()))
        .child(
            el().grow(1.).shrink().min_w(0.).child(
                TextInput::new(&s.palette_filter)
                    .width(None)
                    .height(34.)
                    .plain()
                    .placeholder("Type a command, model, or recent task…")
                    .on_edit(|s: &mut CompanionState| &mut s.palette_filter)
                    .label("Command palette search")
                    .build(k),
            ),
        )
        .child(
            row()
                .px(6.)
                .py(2.5)
                .radius(5.)
                .fill(ui::surface_tile())
                .border(1., ui::hairline())
                .child(
                    text("Esc")
                        .font(inter_style(10.5, 520.).lh(13.))
                        .color(text_dim()),
                ),
        );

    let mut actions: Vec<PaletteAction> = vec![
        PaletteAction {
            key: "cmd-new-session".into(),
            title: "New session".into(),
            subtitle: "Start a fresh task thread (memory stays available)".into(),
            shortcut: None,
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
            subtitle: format!("Current: {} ({})", s.cfg_snapshot.model_effort_label(), s.cfg_snapshot.provider.short_name()),
            shortcut: None,
            icon: &ICON_MODELS,
            run: Box::new(|s| {
                s.palette_open = false;
                s.quick_picker_open = true;
                s.quick_picker_filter = TextEdit::new("");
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
            shortcut: None,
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
            shortcut: None,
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
            shortcut: None,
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
            shortcut: None,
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
            shortcut: None,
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
            shortcut: None,
            icon: &ui::ICON_RERUN,
            run: Box::new(|s| {
                s.palette_open = false;
                s.trigger_provider_discovery(true);
            }),
        },
    ];

    if !s.runs.is_empty() {
        actions.push(PaletteAction {
            key: "cmd-clear-history".into(),
            title: "Clear task history".into(),
            subtitle: format!("Remove {} saved runs from Recent activity", s.runs.len()),
            shortcut: None,
            icon: &ui::ICON_CLOSE,
            run: Box::new(|s| {
                s.palette_open = false;
                s.clear_history();
            }),
        });
    }

    // Add recent tasks for 1-click jump
    for run in s.runs.iter().rev().take(6) {
        let id = run.run_id.clone();
        let goal = run.goal.clone();
        actions.push(PaletteAction {
            key: format!("cmd-run-{id}"),
            title: truncate(&goal, 60),
            subtitle: format!("Open task · {}", short_model(&run.model)),
            shortcut: None,
            icon: &ICON_TIMELINE,
            run: Box::new(move |s| {
                s.palette_open = false;
                s.fresh_session = false;
                s.selected_run_id = Some(id.clone());
                s.tab = ActiveTab::Timeline;
            }),
        });
    }

    let mut list = col().w_full().px(8.).py(8.).gap(2.);
    let mut shown = 0usize;
    for act in actions {
        let matches = query.is_empty()
            || act.title.to_ascii_lowercase().contains(&query)
            || act.subtitle.to_ascii_lowercase().contains(&query);
        if !matches {
            continue;
        }
        shown += 1;
        let run_fn = act.run;
        let mut item = row()
            .key(act.key)
            .role("button")
            .label(act.title.clone())
            .w_full()
            .px(10.)
            .py(8.)
            .gap(10.)
            .radius(8.)
            .items_center()
            .hover(text_primary().alpha(0.07))
            .on_press(move |s: &mut CompanionState| {
                s.palette_filter = TextEdit::new("");
                run_fn(s);
            })
            .child(icon(act.icon, 14.5).color(text_muted()))
            .child(
                col()
                    .grow(1.)
                    .shrink()
                    .min_w(0.)
                    .gap(1.5)
                    .child(
                        text(act.title)
                            .truncate()
                            .font(inter_style(13., 530.).lh(17.))
                            .color(text_primary()),
                    )
                    .child(
                        text(act.subtitle)
                            .truncate()
                            .font(inter_style(11.5, 420.).lh(15.))
                            .color(text_dim()),
                    ),
            );
        if let Some(sc) = act.shortcut {
            item = item.child(
                text(sc)
                    .font(inter_style(11., 500.).lh(14.))
                    .color(text_dim()),
            );
        }
        list = list.child(item);
    }

    if shown == 0 {
        list = list.child(
            text("No matching commands.")
                .font(inter_style(12.5, 440.).lh(18.))
                .color(text_dim())
                .px(10.)
                .py(14.),
        );
    }

    let card = col()
        .key("command-palette-card")
        .w_full()
        .max_w(480.)
        .h(420.)
        .radius(14.)
        .fill(ui::surface_popover())
        .border(1., ui::hairline_strong())
        .child(search)
        .child(
            list.key("command-palette-scroll")
                .grow(1.)
                .shrink()
                .min_h(0.)
                .scroll(ScrollSpec::default())
                .clip_rounded(0.)
                .scroll_bar_styled(ui::t3_scrollbar()),
        );

    Some(
        row()
            .key("command-palette-backdrop")
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .fill(Color::srgb(0x000000).alpha(0.55))
            .center()
            .px(20.)
            .py(20.)
            .child(card),
    )
}
