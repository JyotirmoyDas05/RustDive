//! Provider UI: the provider roster and the BYOK credentials card.
//!
//! Each BYOK provider owns one small module (`openai`, `anthropic`, `gemini`,
//! `freebuff`) describing its labels, text fields and provider-only extras. The
//! shared card layout, presets row and connection test stay here.

use super::*;

mod anthropic;
mod freebuff;
mod gemini;
pub(super) mod openai;

/// Everything that differs between BYOK provider cards.
struct ByokUi {
    key_label: &'static str,
    key_placeholder: &'static str,
    key_edit: fn(&CompanionState) -> &TextEdit,
    key_edit_mut: fn(&mut CompanionState) -> &mut TextEdit,
    endpoint_label: &'static str,
    url_placeholder: &'static str,
    url_edit: Option<fn(&CompanionState) -> &TextEdit>,
    url_edit_mut: Option<fn(&mut CompanionState) -> &mut TextEdit>,
    url_note: Option<&'static str>,
    presets: &'static [(&'static str, &'static str)],
    extras: fn(&CompanionState, &Kit) -> El,
}

fn provider_ui(kind: &ProviderKind) -> Option<&'static ByokUi> {
    let ui = match kind {
        ProviderKind::OpenAiByok => &openai::UI,
        ProviderKind::AnthropicByok => &anthropic::UI,
        ProviderKind::GeminiByok => &gemini::UI,
        ProviderKind::FreebuffByok => &freebuff::UI,
        _ => return None,
    };
    Some(ui)
}

fn no_extras(_: &CompanionState, _: &Kit) -> El {
    row()
}

/// 1-click endpoint chips for the OpenAI-compatible provider card.
fn presets_row(spec: &'static ByokUi, s: &CompanionState) -> El {
    let url_edit = (spec.url_edit.expect("provider with presets has an endpoint field"))(s);
    let mut presets = row().w_full().flex_wrap().gap(6.0).items_center();
    presets = presets.child(field_label("Presets"));
    for &(label, url) in spec.presets {
        let active = url_edit.text.trim().eq_ignore_ascii_case(url);
        let target_url = url.to_string();
        let url_edit_mut = spec.url_edit_mut.expect("provider with presets has an endpoint field");
        presets = presets.child(
            row()
                .key(format!("byok-preset-{label}"))
                .px(8.0)
                .py(4.0)
                .radius(5.0)
                .fill(if active { bg_hover() } else { bg_elevated() })
                .border(1.0, if active { text_primary().alpha(0.55) } else { border_subtle() })
                .hover(bg_hover())
                .on_press(move |s: &mut CompanionState| {
                    *url_edit_mut(s) = TextEdit::new(&target_url);
                    s.commit_config(true);
                })
                .child(
                    text(label)
                        .font(inter_style(11.0, if active { 600.0 } else { 400.0 }).lh(14.0))
                        .color(if active { text_primary() } else { text_muted() }),
                ),
        );
    }
    presets
}

/// Inline BYOK API Key + Custom endpoint + live "Test API" card rendered right inside
/// the provider area in Settings → Model.
pub(super) fn build_byok_config_section(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let spec = provider_ui(&s.cfg_snapshot.provider).unwrap_or(&gemini::UI);

    let key_edit = (spec.key_edit)(s);
    let key_edit_mut = spec.key_edit_mut;
    let key_input = TextInput::new(key_edit)
        .secure()
        .width(None)
        .placeholder(spec.key_placeholder)
        .on_edit(move |s: &mut CompanionState| key_edit_mut(s))
        .on_blur(|s: &mut CompanionState, _| s.commit_config(true))
        .label(spec.key_label)
        .build(k);

    let url_input = if let Some(note) = spec.url_note {
        field_label(note)
    } else {
        let url_edit = (spec.url_edit.expect("BYOK provider needs an endpoint field"))(s);
        let url_edit_mut = spec.url_edit_mut.expect("BYOK provider needs an endpoint field");
        TextInput::new(url_edit)
            .width(None)
            .placeholder(spec.url_placeholder)
            .on_edit(move |s: &mut CompanionState| url_edit_mut(s))
            .on_blur(|s: &mut CompanionState, _| s.commit_config(true))
            .label("Custom endpoint")
            .build(k)
    };

    let status_el = if let Some((ok, ref msg)) = s.byok_test_status {
        text(msg.clone())
            .font(inter_style(12.5, 500.).lh(17.))
            .color(if ok { success_color() } else { warning_color() })
            .truncate()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
    } else {
        field_label("Changes save when you leave a field or click Save.")
    };

    col().w_full().pt(14.).gap(12.)
        .border_sides([1., 0., 0., 0.], border_subtle())
        .child(
            (if stack { col() } else { row() }).w_full().gap(12.)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(4.0)
                        .child(field_label(spec.key_label))
                        .child(key_input),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .gap(4.0)
                        .child(field_label(spec.endpoint_label))
                        .child(url_input),
                ),
        )
        .child((spec.extras)(s, k))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    Button::new(if s.byok_testing { "Testing…" } else { "Test connection" })
                        .disabled(s.byok_testing)
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut CompanionState| s.test_current_byok())
                        .build(k)
                        .key("btn-test-byok"),
                )
                .child(status_el.shrink().min_w(0.).grow(1.)),
        )
}

pub(super) fn provider_button(s: &CompanionState, p: &ProviderStatus, k: &Kit, prefix: &str) -> El {
    let kind = p.kind.clone();
    if kind.is_byok() {
        let pk = kind.clone();
        return ui::t3_outline_btn(
            "Configure API",
            k,
            false,
            move |s: &mut CompanionState| {
                let id = s.cfg_snapshot.account_id(&pk);
                s.choose_account(pk.clone(), id);
                s.settings_page = 0;
            },
            format!("{prefix}-{}", p.id),
        );
    }
    if let Some(old) = p.needs_update() {
        let label = if prefix == "welcome" {
            format!("Update {}", kind.short_name())
        } else {
            "Copy update".to_string()
        };
        let command = old.update_command.clone();
        return Button::new(label)
            .control_size(ControlSize::Small)
            .skin(ui::warning_skin(k))
            .on_press(move |s: &mut CompanionState| {
                s.copy_text(&command, "update command");
                s.connection_note = s.toast.as_ref().map(|t| format!("{t}. Run it in a terminal: {command}"));
            })
            .build(k)
            .h(30.)
            .radius(8.)
            .press_scale(0.97)
            .key(format!("{prefix}-update-{}", p.id));
    }
    let installed = p.installed;
    let is_signed_in = p.signed_in == Some(true);
    let verb = if s.connecting.as_ref() == Some(&kind) {
        if s.logging_out { "Signing out…" } else if installed { "Signing in…" } else { "Installing…" }
    } else if is_signed_in {
        "Ready"
    } else if installed {
        "Sign in"
    } else if crate::dependencies::package(&kind).is_some() {
        "Install"
    } else {
        "Setup guide"
    };
    let disabled = is_signed_in || s.connecting.is_some() || s.discovering_providers || s.live_status.running;
    if installed && !is_signed_in {
        ui::t3_primary_btn(
            verb,
            k,
            disabled,
            move |s: &mut CompanionState| s.connect_provider(kind.clone(), installed, false),
            format!("{prefix}-{}", p.id),
        )
    } else {
        ui::t3_outline_btn(
            verb,
            k,
            disabled,
            move |s: &mut CompanionState| s.connect_provider(kind.clone(), installed, false),
            format!("{prefix}-{}", p.id),
        )
    }
}

/// T3-style guided auth state banner (used on both Welcome and Settings → Providers).
pub(super) fn auth_flow_banner(s: &CompanionState, k: &Kit) -> Option<El> {
    let flow = s.auth_flow.as_ref()?;
    let base_name = flow.kind.short_name();
    let name = flow
        .account_id
        .and_then(|id| s.cfg_snapshot.accounts.iter().find(|a| a.id == id))
        .map(|a| format!("{base_name} ({})", a.name))
        .unwrap_or_else(|| base_name.to_string());
    let kind = flow.kind.clone();
    let cmd = flow.command_hint.clone();
    match &flow.phase {
        AuthFlowPhase::Installing => Some(ui::status_banner(
            accent(),
            format!("Installing {name} CLI…"),
            Some("RustDive will launch sign-in automatically as soon as installation completes.".into()),
            None,
            "auth-flow-installing",
        )),
        AuthFlowPhase::WaitingForBrowser => Some(ui::status_banner(
            accent(),
            format!("Complete {name} sign-in in your browser"),
            Some(format!("If a browser didn't open, copy and run `{cmd}` in a terminal.")),
            Some(ui::t3_outline_btn(
                "Copy command",
                k,
                false,
                move |s: &mut CompanionState| s.copy_text(&cmd, "login command"),
                "auth-flow-copy-cmd",
            )),
            "auth-flow-waiting",
        )),
        AuthFlowPhase::Verifying => Some(ui::status_banner(
            accent(),
            format!("Verifying {name} subscription…"),
            Some("Checking account status and discovering available models.".into()),
            None,
            "auth-flow-verifying",
        )),
        AuthFlowPhase::Ready => {
            let email = s
                .providers
                .iter()
                .find(|p| p.kind == kind)
                .and_then(|p| p.account_email.as_deref());
            let detail = match email {
                Some(e) => format!("Signed in as {e}. Live models are ready to use."),
                None => "Signed in and ready to use.".into(),
            };
            Some(ui::status_banner(
                ui::emerald(),
                format!("{name} is ready"),
                Some(detail),
                Some(
                    Button::new("Dismiss")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut CompanionState| s.auth_flow = None)
                        .build(k)
                        .key("auth-flow-dismiss"),
                ),
                "auth-flow-ready",
            ))
        }
        AuthFlowPhase::Failed(err) => {
            let retry_installed = s.providers.iter().any(|p| p.kind == kind && p.installed);
            let retry_kind = kind.clone();
            let actions = row()
                .gap(6.)
                .items_center()
                .child(ui::t3_outline_btn(
                    "Copy command",
                    k,
                    false,
                    move |s: &mut CompanionState| s.copy_text(&cmd, "login command"),
                    "auth-flow-fail-copy",
                ))
                .child(ui::t3_primary_btn(
                    "Retry",
                    k,
                    s.connecting.is_some(),
                    move |s: &mut CompanionState| s.connect_provider(retry_kind.clone(), retry_installed, false),
                    "auth-flow-fail-retry",
                ));
            Some(ui::status_banner(
                ui::rose(),
                format!("{name} sign-in didn't finish"),
                Some(err.clone()),
                Some(actions),
                "auth-flow-failed",
            ))
        }
    }
}

pub(super) fn provider_settings(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let mut roster = col().w_full().gap(4.);
    let mut quota_warning: Option<El> = None;

    for p in &s.providers {
        let is_active = p.kind == s.cfg_snapshot.provider;
        let name = s
            .cfg_snapshot
            .account(&p.kind)
            .map(|a| format!("{} · {}", p.short_label, a.name))
            .unwrap_or_else(|| p.label.clone());
        let base_detail = format!(
            "{}  ·  {} model{}{}",
            p.protocol,
            p.models.len(),
            if p.models.len() == 1 { "" } else { "s" },
            if p.source != "presets" {
                format!(" ({})", p.source)
            } else {
                String::new()
            }
        );
        let detail = match p.account_email.as_deref() {
            Some(email) => format!("{email}  ·  {base_detail}"),
            None if !p.kind.is_byok() && !p.installed => format!("Not installed  ·  {base_detail}"),
            None => base_detail,
        };

        // T3-style: only show status pill when it adds real information (no redundant "Sign in" or "Optional" chips!)
        let mut trailing = row().items_center().gap(8.);
        if p.signed_in == Some(true) {
            trailing = trailing.child(ui::ready_mark("Ready"));
        } else if p.needs_update().is_some() {
            trailing = trailing.child(ui::status_pill("Outdated", ui::amber()));
        } else if p.kind.is_byok() {
            trailing = trailing.child(ui::status_pill("API Key", text_dim()));
        }
        trailing = trailing.child(accounts::controls(s, p, k, "roster"));

        let mut item = col().w_full().child(ui::agent_row(
            &p.kind,
            name,
            None,
            detail,
            trailing,
            is_active,
            format!("roster-{}", p.id),
        ));

        // Live subscription quota & usage bars when available (Codex / Claude)
        if let Some(limits) = &p.usage_limits {
            if !limits.windows.is_empty() {
                let mut meters = row().w_full().flex_wrap().gap(16.).px(52.).pb(8.);
                for w in &limits.windows {
                    meters = meters.child(ui::usage_meter(
                        &w.label,
                        w.used_percent,
                        w.resets_in.as_deref(),
                        if stack { 200. } else { 220. },
                    ));
                    if is_active && w.used_percent >= 85 && quota_warning.is_none() {
                        quota_warning = Some(ui::status_banner(
                            ui::amber(),
                            format!("{} {} limit is at {}%", p.short_label, w.label, w.used_percent),
                            Some("Switch to another account or provider from the quick switcher to avoid interruptions.".into()),
                            Some(ui::t3_outline_btn(
                                "Switch account",
                                k,
                                false,
                                |s: &mut CompanionState| s.quick_picker_open = true,
                                "quota-warn-switch",
                            )),
                            "quota-warning-banner",
                        ));
                    }
                }
                item = item.child(meters);
            }
        }

        roster = roster.child(item);
    }

    let roster_card = col()
        .w_full()
        .gap(14.)
        .children(auth_flow_banner(s, k))
        .children(quota_warning)
        .child(accounts::panel(s, k));
    #[cfg(target_os = "linux")]
    let roster_card = roster_card.child(super::jev::panel(s, k, stack));
    roster_card
        .child(section_card("Provider availability", col().w_full().gap(10.)
            .child(field_label(s.connection_note.as_deref().unwrap_or("Each provider uses its selected account.")))
            .child(roster)))
}
