//! T3-style Quick-Switch Unified Model, Provider, Account & Effort Popover.

use super::*;
use rune_kit::ScrollBar;

pub(super) fn overlay(s: &CompanionState, k: &Kit) -> Option<El> {
    if !s.quick_picker_open {
        return None;
    }

    let query = s.quick_picker_filter.text.trim().to_ascii_lowercase();

    let search = TextInput::new(&s.quick_picker_filter)
        .width(None)
        .height(34.)
        .placeholder("Search models, providers, or accounts…")
        .on_edit(|s: &mut CompanionState| &mut s.quick_picker_filter)
        .label("Filter models")
        .build(k);

    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.)
        .child(
            text("Switch model & account")
                .font(inter_style(14., 600.).lh(19.))
                .color(text_primary()),
        )
        .child(
            IconButton::new(&ui::ICON_CLOSE)
                .control_size(ControlSize::Small)
                .label("Close model switcher")
                .on_press(|s: &mut CompanionState| {
                    s.quick_picker_open = false;
                    s.quick_picker_filter = TextEdit::new("");
                })
                .build(k)
                .key("quick-picker-close"),
        );

    // Effort bar for the currently selected model
    let active_provider = s.providers.iter().find(|p| p.kind == s.cfg_snapshot.provider);
    let active_models = active_provider
        .map(|p| p.models.clone())
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| fallback_models(&s.cfg_snapshot.provider));
    let mut efforts: Vec<ReasoningEffort> = active_models
        .iter()
        .find(|m| m.id == s.cfg_snapshot.model)
        .map(|m| {
            m.supported_efforts
                .iter()
                .filter_map(|e| ReasoningEffort::from_str_loose(e))
                .collect()
        })
        .unwrap_or_default();
    if !efforts.is_empty() && !efforts.contains(&ReasoningEffort::None) {
        efforts.insert(0, ReasoningEffort::None);
    }

    let effort_row = if !efforts.is_empty() {
        let mut pills = row().w_full().flex_wrap().gap(5.).items_center();
        pills = pills.child(
            text("Effort")
                .font(inter_style(11.5, 520.).lh(15.))
                .color(text_dim())
                .mr(4.),
        );
        for eff in efforts {
            let active = eff == s.cfg_snapshot.reasoning_effort;
            pills = pills.child(
                row()
                    .key(format!("qp-effort-{}", eff.as_str()))
                    .role("button")
                    .label(format!("Reasoning effort {}", eff.label()))
                    .px(8.)
                    .py(4.)
                    .radius(6.)
                    .fill(if active { text_primary() } else { ui::surface_tile() })
                    .border(1., if active { text_primary() } else { ui::hairline() })
                    .hover(if active { text_primary() } else { bg_hover() })
                    .press_scale(0.97)
                    .on_press(move |s: &mut CompanionState| {
                        s.cfg_snapshot.reasoning_effort = eff;
                        s.commit_config(true);
                        s.prewarm_selected_provider();
                    })
                    .child(
                        text(eff.label())
                            .font(inter_style(11.5, if active { 600. } else { 480. }).lh(14.))
                            .color(if active { Color::srgb(0x0A0A0A) } else { text_muted() }),
                    ),
            );
        }
        Some(pills)
    } else {
        None
    };

    // Group ready / installed providers first, then BYOK / others
    let mut ordered: Vec<&ProviderStatus> = s.providers.iter().collect();
    ordered.sort_by_key(|p| {
        let is_current = p.kind == s.cfg_snapshot.provider;
        let ready = !p.kind.is_byok() && p.signed_in == Some(true);
        let installed = !p.kind.is_byok() && p.installed;
        (!is_current, !ready, !installed, p.kind.is_byok())
    });

    let mut list = col().w_full().gap(10.);
    let mut matched_any = false;

    for p in ordered {
        // Hide uninstalled optional CLIs unless the user explicitly searches for them
        if !p.kind.is_byok() && !p.installed && query.is_empty() && p.kind != s.cfg_snapshot.provider {
            continue;
        }
        let p_match = query.is_empty()
            || p.short_label.to_ascii_lowercase().contains(&query)
            || p.label.to_ascii_lowercase().contains(&query)
            || p.account_email
                .as_deref()
                .is_some_and(|e| e.to_ascii_lowercase().contains(&query));

        let models: Vec<&ModelInfo> = p
            .models
            .iter()
            .filter(|m| {
                p_match
                    || m.name.to_ascii_lowercase().contains(&query)
                    || m.id.to_ascii_lowercase().contains(&query)
            })
            .take(8)
            .collect();

        if models.is_empty() && !p_match {
            continue;
        }
        matched_any = true;

        let is_selected_provider = p.kind == s.cfg_snapshot.provider;
        let mut group_header = row()
            .w_full()
            .items_center()
            .gap(7.)
            .px(4.)
            .child(ui::provider_glyph(&p.kind, 15.))
            .child(
                text(p.short_label.clone())
                    .font(inter_style(12., 600.).lh(15.))
                    .color(text_primary()),
            );

        if let Some(email) = &p.account_email {
            group_header = group_header.child(
                text(email.clone())
                    .truncate()
                    .font(inter_style(11., 450.).lh(14.))
                    .color(text_dim()),
            );
        }
        group_header = group_header.child(el().grow(1.));
        if p.signed_in == Some(true) {
            group_header = group_header.child(ui::ready_mark("Ready"));
        } else if p.needs_update().is_some() {
            group_header = group_header.child(ui::status_pill("Update", ui::amber()));
        } else if p.kind.is_byok() {
            group_header = group_header.child(ui::status_pill("API", text_muted()));
        } else if p.installed {
            group_header = group_header.child(ui::status_pill("Sign in", ui::amber()));
        }

        let mut group = col().w_full().gap(4.).child(group_header);

        // Inline account profile pills if this provider has multiple accounts
        if s.cfg_snapshot.accounts.iter().any(|a| a.kind == p.kind) {
            let current_acc = s.cfg_snapshot.account_id(&p.kind);
            let mut acc_row = row().w_full().flex_wrap().gap(5.).px(4.).pb(2.);
            for (acc_id, acc_name) in std::iter::once((None, "Default")).chain(
                s.cfg_snapshot
                    .accounts
                    .iter()
                    .filter(|a| a.kind == p.kind)
                    .map(|a| (Some(a.id), a.name.as_str())),
            ) {
                let active_acc = is_selected_provider && current_acc == acc_id;
                let pk = p.kind.clone();
                acc_row = acc_row.child(
                    row()
                        .key(format!("qp-acc-{}-{acc_id:?}", p.id))
                        .role("button")
                        .label(format!("Switch {} account to {acc_name}", p.short_label))
                        .px(7.)
                        .py(3.)
                        .gap(4.)
                        .radius(999.)
                        .items_center()
                        .fill(if active_acc {
                            ui::emerald().alpha(0.14)
                        } else {
                            ui::surface_tile()
                        })
                        .border(
                            1.,
                            if active_acc {
                                ui::emerald().alpha(0.4)
                            } else {
                                ui::hairline()
                            },
                        )
                        .hover(bg_hover())
                        .on_press(move |s: &mut CompanionState| {
                            s.choose_account(pk.clone(), acc_id);
                        })
                        .child(icon(&ui::ICON_USER, 10.5).color(if active_acc {
                            ui::emerald()
                        } else {
                            text_dim()
                        }))
                        .child(
                            text(acc_name.to_owned())
                                .font(inter_style(11., if active_acc { 580. } else { 460. }).lh(14.))
                                .color(if active_acc { ui::emerald() } else { text_muted() }),
                        ),
                );
            }
            group = group.child(acc_row);
        }

        // Compact quota strip when available
        if let Some(limits) = &p.usage_limits {
            if let Some(primary) = limits.windows.first() {
                group = group.child(
                    row().w_full().px(4.).pb(2.).child(ui::usage_meter(
                        &primary.label,
                        primary.used_percent,
                        primary.resets_in.as_deref(),
                        240.,
                    )),
                );
            }
        }

        for m in models {
            let active = is_selected_provider && s.cfg_snapshot.model == m.id;
            let pk = p.kind.clone();
            let mid = m.id.clone();
            let m_efforts = m.supported_efforts.clone();
            group = group.child(
                row()
                    .key(format!("qp-model-{}-{}", p.id, m.id))
                    .role("button")
                    .label(format!("{} {}", p.short_label, m.name))
                    .w_full()
                    .px(10.)
                    .py(7.)
                    .gap(8.)
                    .radius(7.)
                    .items_center()
                    .fill(if active {
                        text_primary().alpha(0.09)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(text_primary().alpha(0.06))
                    .on_press(move |s: &mut CompanionState| {
                        let acc = s.cfg_snapshot.account_id(&pk);
                        if s.cfg_snapshot.provider != pk {
                            s.choose_account(pk.clone(), acc);
                        }
                        s.cfg_snapshot.model = mid.clone();
                        s.model_edit = TextEdit::new(&mid);
                        let eff = s.cfg_snapshot.reasoning_effort;
                        if eff != ReasoningEffort::None
                            && !m_efforts.is_empty()
                            && !m_efforts.iter().any(|e| e.eq_ignore_ascii_case(eff.as_str()))
                        {
                            if let Some(first) = m_efforts
                                .iter()
                                .find_map(|e| ReasoningEffort::from_str_loose(e))
                            {
                                s.cfg_snapshot.reasoning_effort = first;
                            }
                        }
                        s.commit_config(true);
                        s.prewarm_selected_provider();
                        s.quick_picker_open = false;
                        s.quick_picker_filter = TextEdit::new("");
                    })
                    .child(
                        col()
                            .grow(1.)
                            .shrink()
                            .min_w(0.)
                            .gap(1.)
                            .child(
                                text(m.name.clone())
                                    .truncate()
                                    .font(inter_style(13., if active { 580. } else { 470. }).lh(17.))
                                    .color(if active { text_primary() } else { text_muted() }),
                            )
                            .children((!m.description.is_empty()).then(|| {
                                text(m.description.clone())
                                    .truncate()
                                    .font(inter_style(11.5, 420.).lh(15.))
                                    .color(text_dim())
                            })),
                    )
                    .children(active.then(|| icon(&ui::ICON_CHECK, 13.5).color(ui::emerald()))),
            );
        }

        list = list.child(
            group
                .pb(8.)
                .border_sides([0., 0., 1., 0.], ui::hairline()),
        );
    }

    if !matched_any {
        list = list.child(
            text("No matching models. Open Settings → Providers to connect more.")
                .font(inter_style(12.5, 440.).lh(18.))
                .color(text_dim())
                .wrap()
                .py(12.),
        );
    }

    let footer = row()
        .w_full()
        .pt(8.)
        .items_center()
        .justify_between()
        .border_sides([1., 0., 0., 0.], ui::hairline())
        .child(
            Button::new("Manage providers & accounts")
                .variant(ButtonVariant::GhostMuted)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut CompanionState| {
                    s.quick_picker_open = false;
                    s.quick_picker_filter = TextEdit::new("");
                    s.tab = ActiveTab::Models;
                    s.settings_page = 3;
                })
                .build(k)
                .key("qp-manage-providers"),
        )
        .child(
            ui::t3_outline_btn(
                if s.discovering_providers { "Refreshing…" } else { "Refresh" },
                k,
                s.discovering_providers,
                |s: &mut CompanionState| s.trigger_provider_discovery(true),
                "qp-refresh",
            ),
        );

    let card = ui::glass_modal(
        col()
            .key("quick-picker-card")
            .w_full()
            .max_w(440.)
            .h(500.)
            .max_h(540.)
            .px(16.)
            .py(16.)
            .gap(10.)
            .child(header)
            .child(search)
            .children(effort_row)
            .child(
                list.key("quick-picker-scroll")
                    .grow(1.)
                    .shrink()
                    .min_h(0.)
                    .scroll(ScrollSpec::default())
                    .clip_rounded(0.)
                    .scroll_bar_styled(ui::t3_scrollbar()),
            )
            .child(footer),
        16.,
    );

    let scrim = el()
        .key("quick-picker-scrim")
        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
        .fill(Color::srgb(0x000000).alpha(0.45))
        .backdrop_blur(rune::BackdropBlur::new(5.0))
        .on_press(|s: &mut CompanionState| {
            s.quick_picker_open = false;
            s.quick_picker_filter = TextEdit::new("");
        });

    Some(
        row()
            .key("quick-picker-backdrop")
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .center()
            .px(20.)
            .py(20.)
            .child(scrim)
            .child(card),
    )
}
