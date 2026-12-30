use super::*;
use rune_kit::ScrollBar;

pub(super) fn composer(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let mic_skin = if s.voice_ui.listening {
        ButtonSkin::for_variant(k, ButtonVariant::Neutral)
            .fill(success_color().alpha(0.12)).ink(success_color()).icon(success_color())
    } else {
        ButtonSkin::for_variant(k, ButtonVariant::GhostMuted).icon(text_muted()).ink(text_muted())
    };

    let input = TextInput::new(&s.goal_edit)
        .width(None)
        .height(38.).plain().text_style(inter_style(15., 440.).lh(22.))
        .placeholder(if s.live_status.running { "Add a correction…" } else { "Describe a task…" })
        .on_edit(|s: &mut CompanionState| &mut s.goal_edit)
        .on_change(|s: &mut CompanionState, _| s.handle_goal_changed())
        .on_submit(|s: &mut CompanionState, _| s.submit_goal())
        .label("Command prompt")
        .build(k);

    let action = if s.live_status.running { "Send" } else { "Run" };
    let run_btn = IconButton::new(&ICON_RUN)
        .control_size(ControlSize::ExtraLarge)
        .side(38.)
        .skin(ButtonSkin::for_variant(k, ButtonVariant::Contrast).icon(k.c.icon_contrast))
        .label(action)
        .help(action)
        .on_press(|s: &mut CompanionState| s.submit_goal())
        .build(k)
        .radius(19.)
        .key("btn-run");

    let voice = if s.voice_ui.listening { "Listening" } else { "Voice" };
    let mic_btn = if stack {
        IconButton::new(&ICON_MIC)
            .control_size(ControlSize::ExtraLarge)
            .side(38.)
            .skin(mic_skin)
            .label(voice)
            .help(voice)
            .on_press(|s: &mut CompanionState| s.toggle_voice())
            .build(k)
            .radius(19.)
    } else {
        Button::new(voice)
            .icon(&ICON_MIC)
            .control_size(ControlSize::Large)
            .skin(mic_skin)
            .on_press(|s: &mut CompanionState| s.toggle_voice())
            .build(k)
            .radius(14.)
    }.key("btn-voice");

    let (run_btn, mic_btn) = (run_btn.press_scale(0.96), mic_btn.press_scale(0.96));
    let mut top_row = row()
        .w_full()
        .gap(8.0)
        .items_center();
    let field = if stack && s.live_status.running {
        top_row = top_row.child(el().grow(1.));
        Some(input)
    } else {
        top_row = top_row.child(el().grow(1.).shrink().min_w(0.).child(input));
        None
    };
    top_row = top_row.child(mic_btn).child(run_btn);

    if s.live_status.running {
        let stop_btn = Button::new("Stop")
            .icon(&ICON_STOP)
            .skin(ButtonSkin::for_variant(k, ButtonVariant::Neutral)
                .fill(warning_color().alpha(0.12)).ink(warning_color()).icon(warning_color()))
            .control_size(ControlSize::Large)
            .on_press(|s: &mut CompanionState| s.stop_active())
            .build(k)
            .key("btn-stop");
        top_row = top_row.child(stop_btn);
    }

    // The harness may retain its cold-start label after the first token.
    // Only the selected provider's live startup guard owns that notification.
    let message = if s.live_status.running {
        let status = &s.live_status.status_text;
        let startup = ProviderKind::all_byos().iter()
            .filter_map(rustdive_providers::ProviderEngine::cli_startup_label)
            .any(|label| label == status.as_str());
        (!startup).then_some(status)
    }
        else if !s.voice_ui.partial_transcript.is_empty() { Some(&s.voice_ui.partial_transcript) }
        else { s.toast.as_ref() };
    let mut panel = col()
        .w_full()
        .px(28.)
        .pb(20.)
        .pt(14.)
        .gap(9.)
        .gradient(Color::TRANSPARENT, bg_void().alpha(0.72));
    if let Some(ref net_msg) = s.live_status.network_prompt {
        let badge = s
            .live_status
            .network_badge
            .as_deref()
            .unwrap_or("Network notice");
        panel = panel.child(
            row()
                .w_full()
                .px(12.)
                .py(8.)
                .gap(8.)
                .items_center()
                .fill(bg_surface())
                .radius(10.)
                .border(1., border_strong())
                .child(
                    text(badge.to_string())
                        .font(inter_style(11.5, 650.))
                        .color(Color::srgb(0xFBBF24)),
                )
                .child(
                    text(net_msg.clone())
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .font(inter_style(12., 450.))
                        .color(text_muted())
                        .truncate(),
                ),
        );
    }
    if let Some(ref lens_label) = s.active_lens_label {
        panel = panel.child(
            row()
                .w_full()
                .px(12.)
                .py(7.)
                .gap(8.)
                .items_center()
                .justify_between()
                .fill(bg_surface())
                .radius(10.)
                .border(1., border_strong())
                .child(
                    text(lens_label.clone())
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .font(inter_style(11.8, 550.))
                        .color(text_muted())
                        .truncate(),
                )
                .child(
                    Button::new("Clear")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut CompanionState| s.clear_lens())
                        .build(k)
                        .key("btn-clear-lens"),
                ),
        );
    }
    if s.live_status.running && !s.live_status.thinking_text.is_empty()
        && !s.live_status.thinking_text.starts_with("First-time CLI startup · ") {
        panel = panel.child(text(format!("Thinking  ·  {}", s.live_status.thinking_text))
            .font(inter_style(13., 500.)).color(text_primary()).truncate());
    }
    if let Some(msg) = message {
        panel = panel.child(text(msg.clone()).font(inter_style(13., 440.).lh(18.)).color(text_muted()).truncate().help(msg.clone()));
    }
    if stack {
        panel = panel.px(12.).pb(12.);
    }
    if let Some(input) = field {
        top_row = col().w_full().gap(8.).child(input).child(top_row);
    }
    let model_chip_label = match s.cfg_snapshot.account(&s.cfg_snapshot.provider) {
        Some(acc) => format!("{} · {}", s.cfg_snapshot.model_effort_label(), acc.name),
        None => s.cfg_snapshot.model_effort_label(),
    };
    let quick_model_pill = row()
        .key("composer-quick-model")
        .role("button")
        .label("Switch model and account")
        .h(26.)
        .px(9.)
        .gap(6.)
        .radius(999.)
        .items_center()
        .fill(Color::srgb(0x16161E).alpha(0.68))
        .backdrop_blur(rune::BackdropBlur::new(14.0).saturate(1.5))
        .border(1., Color::srgb(0xFFFFFF).alpha(0.11))
        .hover(Color::srgb(0xFFFFFF).alpha(0.10))
        .press_scale(0.97)
        .on_press(|s: &mut CompanionState| {
            s.quick_picker_open = !s.quick_picker_open;
            s.quick_picker_filter = TextEdit::new("");
            if s.quick_picker_open {
                s.quick_picker_filter.focused = true;
                s.palette_open = false;
            }
        })
        .child(ui::provider_glyph(&s.cfg_snapshot.provider, 14.5))
        .child(
            text(model_chip_label)
                .truncate()
                .font(inter_style(11.5, 520.).lh(14.))
                .color(text_muted()),
        )
        .child(icon(&ui::ICON_CHEVRON_DOWN, 11.5).color(text_dim()));

    let effort_pill = row()
        .key("composer-effort-pill")
        .role("button")
        .label("Cycle reasoning effort")
        .h(26.)
        .px(9.)
        .gap(5.)
        .radius(999.)
        .items_center()
        .fill(Color::srgb(0x16161E).alpha(0.68))
        .backdrop_blur(rune::BackdropBlur::new(14.0).saturate(1.5))
        .border(1., Color::srgb(0xFFFFFF).alpha(0.11))
        .hover(Color::srgb(0xFFFFFF).alpha(0.10))
        .press_scale(0.97)
        .on_press(|s: &mut CompanionState| s.cycle_effort())
        .child(
            text(format!("Effort: {}", s.cfg_snapshot.reasoning_effort.label()))
                .font(inter_style(11.5, 500.).lh(14.))
                .color(text_muted()),
        );

    let ultra_on = s.cfg_snapshot.ultra_fast_mode;
    let ultra_pill = row()
        .key("composer-ultra-pill")
        .role("button")
        .label("Toggle Ultra-fast mode")
        .h(26.)
        .px(9.)
        .gap(5.)
        .radius(999.)
        .items_center()
        .fill(if ultra_on { ui::emerald().alpha(0.16) } else { Color::srgb(0x16161E).alpha(0.68) })
        .backdrop_blur(rune::BackdropBlur::new(14.0).saturate(1.5))
        .border(1., if ultra_on { ui::emerald().alpha(0.38) } else { Color::srgb(0xFFFFFF).alpha(0.11) })
        .hover(Color::srgb(0xFFFFFF).alpha(0.10))
        .press_scale(0.97)
        .on_press(|s: &mut CompanionState| s.toggle_ultra_fast())
        .child(icon(&ICON_BOLT, 11.5).color(if ultra_on { ui::emerald() } else { text_dim() }))
        .child(
            text("Ultra-fast")
                .font(inter_style(11.5, if ultra_on { 560. } else { 480. }).lh(14.))
                .color(if ultra_on { ui::emerald() } else { text_muted() }),
        );

    let palette_pill = row()
        .key("composer-cmd-palette")
        .role("button")
        .label("Open command palette")
        .h(26.)
        .px(9.)
        .gap(5.)
        .radius(999.)
        .items_center()
        .fill(Color::srgb(0x16161E).alpha(0.68))
        .backdrop_blur(rune::BackdropBlur::new(14.0).saturate(1.5))
        .border(1., Color::srgb(0xFFFFFF).alpha(0.11))
        .hover(Color::srgb(0xFFFFFF).alpha(0.10))
        .press_scale(0.97)
        .on_press(|s: &mut CompanionState| {
            s.palette_open = !s.palette_open;
            s.palette_filter = TextEdit::new("");
            s.palette_selected = 0;
            if s.palette_open {
                s.palette_filter.focused = true;
                s.quick_picker_open = false;
            }
        })
        .child(icon(&ui::ICON_CMD, 11.5).color(text_dim()))
        .child(
            text(if cfg!(target_os = "macos") { "⌘K" } else { "Ctrl+K" })
                .font(inter_style(11., 520.).lh(14.))
                .color(text_dim()),
        );

    let frame = ui::glass_surface(
        top_row.key("composer-frame").pl(16.).pr(9.).py(9.),
        28.,
        s.goal_edit.focused,
    );
    let footer_bar = if stack {
        row()
            .w_full()
            .px(4.)
            .gap(6.)
            .items_center()
            .justify_between()
            .child(quick_model_pill)
            .child(effort_pill)
    } else {
        row()
            .w_full()
            .px(6.)
            .gap(6.)
            .items_center()
            .justify_between()
            .child(
                row()
                    .gap(6.)
                    .items_center()
                    .child(quick_model_pill)
                    .child(effort_pill)
                    .child(ultra_pill),
            )
            .child(palette_pill)
    };
    panel.child(frame).child(footer_bar)
}

pub(super) fn build_timeline_pane(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let selected = s
        .selected_run_id
        .as_deref()
        .and_then(|id| s.runs.iter().find(|r| r.run_id == id))
        .or_else(|| s.runs.last());

    let Some(run) = selected else { return el() };

    let run_id = run.run_id.clone();
    let json_id = run_id.clone();
    let state = match run.success { Some(true) => "Completed", Some(false) => "Stopped", None => "Running" };
    let is_latest = s.runs.last().is_some_and(|l| l.run_id == run.run_id);
    let shown_model = if is_latest && run.model != s.cfg_snapshot.model {
        format!("{} (next: {})", short_model(&run.model), s.cfg_snapshot.model_display_name())
    } else {
        short_model(&run.model)
    };
    let inset = if stack { 16. } else { 32. };
    let duration = run.total_ms.map(|ms| format!("  ·  {:.2} s", ms as f64 / 1000.)).unwrap_or_default();
    let rerun_goal = run.goal.clone();
    let step_count = run.events.iter().filter(|e| matches!(e.kind, TraceEventKind::ToolCall | TraceEventKind::ToolResult)).count();
    let step_summary = if step_count > 0 {
        format!("  ·  {step_count} action{}", if step_count == 1 { "" } else { "s" })
    } else {
        String::new()
    };
    let description = col().grow(1.).shrink().min_w(0.).gap(8.)
        .child(text(run.goal.clone()).font(inter_style(22., 590.).lh(28.)).color(text_primary())
            .truncate().help(run.goal.clone()))
        .child(row().w_full().gap(8.).items_center()
            .child(el().size(7., 7.).radius(4.).fill(run_color(run.success)))
            .child(text(state).font(inter_style(12.5, 540.)).color(run_color(run.success)))
            .child(text(format!("·  {shown_model}{step_summary}{duration}")).truncate().grow(1.).shrink().min_w(0.)
                .font(inter_style(12.5, 430.)).color(text_dim())));
    let actions = row().gap(6.).items_center().flex_wrap()
        .child(ui::t3_outline_btn(
            if s.details { "Summary" } else { "Details" },
            k,
            false,
            |s: &mut CompanionState| s.details = !s.details,
            "details",
        ))
        .child(ui::t3_outline_btn(
            "Re-run",
            k,
            s.live_status.running,
            move |s: &mut CompanionState| s.rerun_goal(rerun_goal.clone()),
            "rerun-task",
        ))
        .child(Button::new("Copy run").help("Copy run as Markdown").icon(&ICON_COPY).variant(ButtonVariant::GhostMuted)
            .on_press(move |s: &mut CompanionState| {
                if let Some(r) = s.runs.iter().find(|r| r.run_id == run_id) { s.copy_text(&r.to_markdown(), "Markdown"); }
            }).build(k).key("copy-md"))
        .child(Button::new("Copy data").help("Copy run as JSON").variant(ButtonVariant::GhostMuted)
            .on_press(move |s: &mut CompanionState| {
                if let Some(r) = s.runs.iter().find(|r| r.run_id == json_id) { s.copy_text(&r.to_json_pretty(), "run data"); }
            }).build(k).key("copy-json"));

    let header = if stack {
        col().gap(12.).child(description.w_full()).child(actions.w_full())
    } else {
        row().gap(16.).items_center().child(description).child(actions)
    }.w_full().px(inset).pt(14.).pb(16.).border_sides([0., 0., 1., 0.], ui::hairline());

    // Chronological T3-style turn layout (extra bottom padding lets cards glide smoothly behind the frosted composer!)
    let mut feed = col().w_full().px(inset).pt(16.).pb(132.).gap(if s.details { 8. } else { 10. });
    for (idx, ev) in run.events.iter().enumerate() {
        if !s.details {
            match ev.kind {
                TraceEventKind::RunStarted | TraceEventKind::WordSteer => {
                    let body = if ev.kind == TraceEventKind::RunStarted {
                        ev.content.trim_start_matches("Goal: ").to_string()
                    } else {
                        ev.content
                            .split(" | New:")
                            .next()
                            .unwrap_or_default()
                            .trim_start_matches("Full: ")
                            .trim_matches('"')
                            .to_string()
                    };
                    let tag = if ev.kind == TraceEventKind::RunStarted { "You" } else { "Mid-flight steer" };
                    feed = feed.child(
                        col()
                            .key(format!("event-{}", ev.id))
                            .w_full()
                            .px(14.)
                            .py(11.)
                            .gap(4.)
                            .radius(12.)
                            .fill(ui::surface_tile())
                            .border(1., ui::hairline_strong())
                            .child(
                                text(tag)
                                    .font(inter_style(11.5, 560.).lh(15.))
                                    .color(text_dim()),
                            )
                            .child(
                                text(body)
                                    .w_full()
                                    .wrap()
                                    .font(inter_style(14.5, 480.).lh(21.))
                                    .color(text_primary()),
                            ),
                    );
                }
                TraceEventKind::RunCompleted | TraceEventKind::RunCancelled | TraceEventKind::Error => {
                    let (label, tone) = match ev.kind {
                        TraceEventKind::RunCompleted => ("Completed", ui::emerald()),
                        TraceEventKind::Error => ("Error", ui::rose()),
                        _ => ("Stopped", ui::amber()),
                    };
                    let mut meta = row()
                        .w_full()
                        .items_center()
                        .gap(8.)
                        .child(ui::status_pill(label, tone));
                    if let Some(ms) = ev.duration_ms {
                        meta = meta.child(
                            text(format!("{:.2} s", ms as f64 / 1000.))
                                .font(inter_style(11.5, 450.).lh(15.))
                                .color(text_dim()),
                        );
                    }
                    feed = feed.child(
                        col()
                            .key(format!("event-{}", ev.id))
                            .w_full()
                            .px(14.)
                            .py(12.)
                            .gap(7.)
                            .radius(12.)
                            .fill(tone.alpha(0.06))
                            .border(1., tone.alpha(0.24))
                            .child(meta)
                            .child(
                                text(ev.content.trim().to_string())
                                    .w_full()
                                    .wrap()
                                    .font(inter_style(14., 440.).lh(21.))
                                    .color(text_primary()),
                            ),
                    );
                }
                TraceEventKind::ModelThought if ev.title == "Plan Thought" => {
                    let ev_id = ev.id.clone();
                    let expanded = s.expanded_events.contains(&ev_id);
                    let toggle_id = ev_id.clone();
                    let mut box_el = col()
                        .key(format!("event-{ev_id}"))
                        .w_full()
                        .px(12.)
                        .py(8.)
                        .gap(6.)
                        .radius(9.)
                        .fill(ui::surface_card())
                        .border(1., ui::hairline())
                        .child(
                            row()
                                .w_full()
                                .gap(8.)
                                .items_center()
                                .role("button")
                                .label("Toggle thought details")
                                .on_press(move |s: &mut CompanionState| {
                                    if !s.expanded_events.remove(&toggle_id) {
                                        s.expanded_events.insert(toggle_id.clone());
                                    }
                                })
                                .child(
                                    icon(
                                        if expanded { &ui::ICON_CHEVRON_DOWN } else { &ui::ICON_CHEVRON_RIGHT },
                                        12.5,
                                    )
                                    .color(text_dim()),
                                )
                                .child(
                                    text("Thinking")
                                        .font(inter_style(12., 540.).lh(16.))
                                        .color(text_muted()),
                                )
                                .child(
                                    text(ev.content.trim().to_string())
                                        .truncate()
                                        .grow(1.)
                                        .shrink()
                                        .min_w(0.)
                                        .font(inter_style(12., 420.).lh(16.))
                                        .color(text_dim()),
                                )
                                .children(ev.duration_ms.map(|ms| {
                                    text(format!("{ms} ms"))
                                        .font(inter_style(11., 450.).lh(14.))
                                        .color(text_dim())
                                })),
                        );
                    if expanded {
                        box_el = box_el.child(
                            text(ev.content.trim().to_string())
                                .w_full()
                                .wrap()
                                .pl(20.)
                                .font(inter_style(13., 420.).lh(19.))
                                .color(text_muted()),
                        );
                    }
                    feed = feed.child(box_el);
                }
                TraceEventKind::ToolResult | TraceEventKind::ContextHandoff => {
                    let tag = if ev.kind == TraceEventKind::ContextHandoff { "Handoff" } else { "Action" };
                    feed = feed.child(
                        row()
                            .key(format!("event-{}", ev.id))
                            .w_full()
                            .px(12.)
                            .py(7.)
                            .gap(9.)
                            .items_center()
                            .radius(8.)
                            .fill(Color::TRANSPARENT)
                            .child(el().size(6., 6.).radius(3.).fill(ui::emerald().alpha(0.75)))
                            .child(
                                text(tag)
                                    .font(inter_style(12., 540.).lh(16.))
                                    .color(text_muted()),
                            )
                            .child(
                                text(ev.content.trim().to_string())
                                    .truncate()
                                    .grow(1.)
                                    .shrink()
                                    .min_w(0.)
                                    .font(inter_style(13., 440.).lh(18.))
                                    .color(text_primary()),
                            )
                            .children(ev.duration_ms.map(|ms| {
                                text(format!("{ms} ms"))
                                    .font(inter_style(11.5, 440.).lh(15.))
                                    .color(text_dim())
                            })),
                    );
                }
                _ => continue,
            }
            continue;
        }

        // Details mode: T3-style collapsible compact rows (click to expand DOM snapshots & tool JSON!)
        let (tone, tag) = match ev.kind {
            TraceEventKind::ContextHandoff => (text_primary(), "Handoff"),
            TraceEventKind::ReadinessCheck => (text_muted(), "Ready"),
            TraceEventKind::LocalDecision => (ui::emerald(), "Local"),
            TraceEventKind::WordSteer | TraceEventKind::UserUtterance => (accent(), "Voice/Text"),
            TraceEventKind::DomChangeSteer => (text_muted(), "DOM Diff"),
            TraceEventKind::DomSnapshot => (text_dim(), "DOM Snapshot"),
            TraceEventKind::ModelThought => (text_muted(), "Thought"),
            TraceEventKind::StreamAction => (text_primary(), "Stream"),
            TraceEventKind::ToolCall => (accent(), "Tool Call"),
            TraceEventKind::ToolResult => (ui::emerald(), "Result"),
            TraceEventKind::Verification => (ui::emerald(), "Verify"),
            TraceEventKind::LensSelection => (accent(), "Lens"),
            TraceEventKind::Error => (ui::rose(), "Error"),
            TraceEventKind::RunCompleted => (ui::emerald(), "Completed"),
            TraceEventKind::RunCancelled => (ui::amber(), "Cancelled"),
            _ => (text_muted(), "Info"),
        };

        let event_id = ev.id.clone();
        let toggle_id = ev.id.clone();
        let copy_lbl = format!("Step {} {}", ev.step, tag);
        let time_str = ev.timestamp.format("%H:%M:%S%.3f").to_string();
        let has_body = ev.tool_args.is_some() || !ev.content.trim().is_empty();
        // Keep noisy DOM snapshots & raw payloads collapsed by default; expand errors/completions automatically!
        let default_open = matches!(
            ev.kind,
            TraceEventKind::RunStarted
                | TraceEventKind::RunCompleted
                | TraceEventKind::RunCancelled
                | TraceEventKind::Error
        );
        let is_expanded = if default_open {
            !s.expanded_events.contains(&event_id)
        } else {
            s.expanded_events.contains(&event_id)
        };
        let line_count = ev.content.lines().count();
        let summary_hint = if !is_expanded && matches!(ev.kind, TraceEventKind::DomSnapshot | TraceEventKind::DomChangeSteer) {
            format!("{} ({line_count} lines · click to expand)", ev.title)
        } else {
            ev.title.clone()
        };

        let mut header_row = row()
            .w_full()
            .gap(8.)
            .items_center()
            .role("button")
            .label(format!("Toggle {}", ev.title))
            .on_press(move |s: &mut CompanionState| {
                if !s.expanded_events.remove(&toggle_id) {
                    s.expanded_events.insert(toggle_id.clone());
                }
            });

        if has_body {
            header_row = header_row.child(
                icon(
                    if is_expanded { &ui::ICON_CHEVRON_DOWN } else { &ui::ICON_CHEVRON_RIGHT },
                    12.5,
                )
                .color(text_dim()),
            );
        }

        header_row = header_row
            .child(ui::status_pill(&format!("Step {} · {tag}", ev.step), tone))
            .child(
                text(summary_hint)
                    .help(ev.title.clone())
                    .font(inter_style(12.5, 520.).lh(16.))
                    .color(text_primary())
                    .truncate()
                    .grow(1.)
                    .shrink()
                    .min_w(0.),
            )
            .child(
                text(match ev.duration_ms {
                    Some(ms) => format!("{ms} ms · {time_str}"),
                    None => time_str,
                })
                .font(inter_style(11., 420.).lh(14.))
                .color(text_dim()),
            )
            .child(
                Button::new("Copy")
                    .variant(ButtonVariant::GhostMuted)
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut CompanionState| {
                        if let Some(ev) = s.runs.iter().flat_map(|r| &r.events).find(|e| e.id == event_id) {
                            s.copy_text(&ev.to_markdown(), &copy_lbl);
                        }
                    })
                    .build(k)
                    .key(format!("copy-ev-{idx}")),
            );

        let mut card_inner = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .px(13.)
            .py(10.)
            .gap(8.)
            .child(header_row);

        if is_expanded {
            if let Some(ref args) = ev.tool_args {
                let pretty = serde_json::to_string_pretty(args).unwrap_or_default();
                card_inner = card_inner.child(code_block(&pretty, text_primary()));
            }
            if !ev.content.trim().is_empty() {
                let is_code = matches!(
                    ev.kind,
                    TraceEventKind::DomSnapshot | TraceEventKind::DomChangeSteer
                );
                if is_code {
                    card_inner = card_inner.child(code_block(ev.content.trim(), text_muted()));
                } else {
                    card_inner = card_inner.child(
                        text(ev.content.trim().to_string())
                            .font(inter_style(13.5, 420.).lh(20.))
                            .color(text_primary().alpha(0.92))
                            .wrap(),
                    );
                }
            }
        }

        let card = row()
            .key(format!("ev-card-{}", ev.id))
            .w_full()
            .radius(10.)
            .fill(ui::surface_card())
            .border(1., ui::hairline())
            .child(card_inner);

        feed = feed.child(card);
    }

    let scroll_key = format!("feed-{}-{}", run.run_id, s.details);
    let jump_key = scroll_key.clone();
    let jump_pill = s.timeline_scrolled_up.then(|| {
        ui::glass_surface(
            row()
                .key("timeline-jump-bottom")
                .pin(None, None, Some(22.), Some(122.))
                .role("button")
                .label("Jump to latest")
                .h(32.)
                .px(13.)
                .gap(6.)
                .items_center()
                .hover(Color::srgb(0xFFFFFF).alpha(0.12))
                .press_scale(0.97)
                .on_press(move |s: &mut CompanionState, tx: &mut Tx| {
                    s.timeline_scrolled_up = false;
                    tx.scroll_to_bottom(jump_key.as_str());
                })
                .child(icon(&ui::ICON_ARROW_DOWN, 13.).color(text_primary()))
                .child(
                    text("Jump to latest")
                        .font(inter_style(12., 540.).lh(15.))
                        .color(text_primary()),
                ),
            999.,
            false,
        )
    });

    col()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .w_full()
        .child(header)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .w_full()
                .child(
                    feed.key(scroll_key)
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0)
                        .scroll(ScrollSpec::stick_bottom())
                        .on_scroll_tail_gap_if(72., |s: &mut CompanionState, away| {
                            if s.timeline_scrolled_up == away {
                                false
                            } else {
                                s.timeline_scrolled_up = away;
                                true
                            }
                        })
                        .clip_rounded(0.)
                        .scroll_bar_styled(ui::t3_scrollbar()),
                )
                .children(jump_pill),
        )
}
