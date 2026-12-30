//! T3 Code-inspired native `rune` UI primitives, icons, button skins, and meters.

use super::*;

pub(super) static ICON_CHECK: Icon = Icon {
    name: "t3-check",
    view: 16.,
    body: r#"<path d="M3.2 8.4 6.4 11.6 12.8 4.8" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_ALERT: Icon = Icon {
    name: "t3-alert",
    view: 16.,
    body: r#"<path d="M8 2.4 13.8 12.8H2.2L8 2.4Z" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round" fill="none"/><path d="M8 6.4v2.9M8 11.1v.3" stroke="currentColor" stroke-width="1.45" stroke-linecap="round"/>"#,
};

pub(super) static ICON_CHEVRON_DOWN: Icon = Icon {
    name: "t3-chevron-down",
    view: 16.,
    body: r#"<path d="m4.5 6.2 3.5 3.6 3.5-3.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_USER: Icon = Icon {
    name: "t3-user",
    view: 16.,
    body: r#"<circle cx="8" cy="5.4" r="2.4" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M3.4 13.2a4.6 4.6 0 0 1 9.2 0" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};

pub(super) static ICON_CLOSE: Icon = Icon {
    name: "t3-close",
    view: 16.,
    body: r#"<path d="M4.2 4.2 11.8 11.8M11.8 4.2 4.2 11.8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};

// Minimal crisp provider glyphs (16x16)
static ICON_PROV_CODEX: Icon = Icon {
    name: "prov-codex",
    view: 16.,
    body: r#"<circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M5.5 8h5M8 5.5v5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#,
};
static ICON_PROV_CLAUDE: Icon = Icon {
    name: "prov-claude",
    view: 16.,
    body: r#"<path d="M8 2.2v11.6M2.2 8h11.6M3.9 3.9l8.2 8.2M12.1 3.9l-8.2 8.2" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/>"#,
};
static ICON_PROV_ANTIGRAVITY: Icon = Icon {
    name: "prov-agy",
    view: 16.,
    body: r#"<path d="M8 2.4 13 13.2H9.9L8 9l-1.9 4.2H3L8 2.4Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};
static ICON_PROV_CURSOR: Icon = Icon {
    name: "prov-cursor",
    view: 16.,
    body: r#"<path d="M3.5 2.5 12.8 7.5 8.2 9.1 6.6 13.5 3.5 2.5Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};
static ICON_PROV_OPENCODE: Icon = Icon {
    name: "prov-opencode",
    view: 16.,
    body: r#"<rect x="2.6" y="3.2" width="10.8" height="9.6" rx="2.2" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M5.2 6.8 7.1 8 5.2 9.2M8.4 9.5h2.4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
static ICON_PROV_GEMINI: Icon = Icon {
    name: "prov-gemini",
    view: 16.,
    body: r#"<path d="M8 2c.6 3.4 2.6 5.4 6 6-3.4.6-5.4 2.6-6 6-.6-3.4-2.6-5.4-6-6 3.4-.6 5.4-2.6 6-6Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};
static ICON_PROV_GENERIC: Icon = Icon {
    name: "prov-generic",
    view: 16.,
    body: r#"<rect x="3" y="3" width="10" height="10" rx="2.5" stroke="currentColor" stroke-width="1.3" fill="none"/><circle cx="8" cy="8" r="1.7" fill="currentColor"/>"#,
};

pub(super) fn provider_icon(kind: &ProviderKind) -> &'static Icon {
    match kind {
        ProviderKind::Codex | ProviderKind::OpenAiByok => &ICON_PROV_CODEX,
        ProviderKind::Claude | ProviderKind::AnthropicByok => &ICON_PROV_CLAUDE,
        ProviderKind::Antigravity => &ICON_PROV_ANTIGRAVITY,
        ProviderKind::Cursor => &ICON_PROV_CURSOR,
        ProviderKind::OpenCode => &ICON_PROV_OPENCODE,
        ProviderKind::GeminiByok => &ICON_PROV_GEMINI,
        ProviderKind::Grok | ProviderKind::Kiro | ProviderKind::Pi | ProviderKind::FreebuffByok => {
            &ICON_PROV_GENERIC
        }
    }
}

// T3 Code semantic tokens
pub(super) fn surface_card() -> Color { Color::srgb(0x0D0D10) }
pub(super) fn surface_popover() -> Color { Color::srgb(0x111115) }
pub(super) fn surface_tile() -> Color { Color::srgb(0x17171B) }
pub(super) fn hairline() -> Color { Color::srgb(0x232328) }
pub(super) fn hairline_strong() -> Color { Color::srgb(0x34343C) }
pub(super) fn emerald() -> Color { Color::srgb(0x34D399) }
pub(super) fn amber() -> Color { Color::srgb(0xF59E0B) }
pub(super) fn rose() -> Color { Color::srgb(0xF87171) }

/// T3-style elevated outline button skin (crisp hairline + subtle surface).
pub(super) fn outline_skin(k: &Kit) -> ButtonSkin {
    ButtonSkin::for_variant(k, ButtonVariant::Neutral)
        .fill(surface_tile())
        .ink(text_primary())
        .icon(text_muted())
}

/// T3-style amber warning outline skin.
pub(super) fn warning_skin(k: &Kit) -> ButtonSkin {
    ButtonSkin::for_variant(k, ButtonVariant::Neutral)
        .fill(amber().alpha(0.12))
        .ink(amber())
        .icon(amber())
}

/// T3-style destructive outline skin.
pub(super) fn destructive_skin(k: &Kit) -> ButtonSkin {
    ButtonSkin::for_variant(k, ButtonVariant::Neutral)
        .fill(rose().alpha(0.11))
        .ink(rose())
        .icon(rose())
}

/// T3-style compact action button with subtle press scale and hairline border.
pub(super) fn t3_outline_btn(
    label: impl Into<String>,
    k: &Kit,
    disabled: bool,
    on_press: impl Fn(&mut CompanionState) + 'static,
    key: impl Into<String>,
) -> El {
    Button::new(label.into())
        .control_size(ControlSize::Small)
        .skin(outline_skin(k))
        .disabled(disabled)
        .on_press(on_press)
        .build(k)
        .radius(7.)
        .border(1., hairline_strong())
        .press_scale(0.97)
        .key(key.into())
}

/// T3-style primary contrast button with subtle press scale.
pub(super) fn t3_primary_btn(
    label: impl Into<String>,
    k: &Kit,
    disabled: bool,
    on_press: impl Fn(&mut CompanionState) + 'static,
    key: impl Into<String>,
) -> El {
    Button::new(label.into())
        .control_size(ControlSize::Small)
        .variant(ButtonVariant::Contrast)
        .disabled(disabled)
        .on_press(on_press)
        .build(k)
        .radius(7.)
        .press_scale(0.97)
        .key(key.into())
}

/// T3-style `Ready ✓` status mark.
pub(super) fn ready_mark(label: &str) -> El {
    row()
        .px(8.)
        .py(3.5)
        .gap(5.)
        .radius(999.)
        .items_center()
        .fill(emerald().alpha(0.11))
        .border(1., emerald().alpha(0.28))
        .child(icon(&ICON_CHECK, 11.5).color(emerald()))
        .child(
            text(label.to_owned())
                .font(inter_style(11.5, 560.).lh(14.))
                .color(emerald()),
        )
}

/// Subtle T3-style status pill with 1px tinted border.
pub(super) fn status_pill(label: &str, color: Color) -> El {
    row()
        .px(8.)
        .py(3.5)
        .radius(999.)
        .items_center()
        .fill(color.alpha(0.10))
        .border(1., color.alpha(0.24))
        .child(
            text(label.to_owned())
                .font(inter_style(11.5, 540.).lh(14.))
                .color(color),
        )
}

/// 28x28 rounded provider icon badge.
pub(super) fn provider_badge(kind: &ProviderKind, active: bool) -> El {
    row()
        .size(28., 28.)
        .radius(7.)
        .center()
        .fill(if active { text_primary().alpha(0.10) } else { surface_tile() })
        .border(1., if active { hairline_strong() } else { hairline() })
        .child(
            icon(provider_icon(kind), 14.5)
                .color(if active { text_primary() } else { text_muted() }),
        )
}

/// T3 `AgentRowLayout`: icon tile · title (+ optional badge) / detail · trailing control.
pub(super) fn agent_row(
    kind: &ProviderKind,
    title: impl Into<String>,
    badge: Option<El>,
    detail: impl Into<String>,
    trailing: El,
    active: bool,
    key: impl Into<String>,
) -> El {
    let mut title_line = row()
        .w_full()
        .gap(7.)
        .items_center()
        .child(
            text(title.into())
                .truncate()
                .font(inter_style(13.5, 560.).lh(18.))
                .color(text_primary()),
        );
    if let Some(b) = badge {
        title_line = title_line.child(b);
    }
    row()
        .key(key.into())
        .w_full()
        .px(12.)
        .py(10.)
        .gap(12.)
        .items_center()
        .radius(10.)
        .fill(if active { text_primary().alpha(0.045) } else { Color::TRANSPARENT })
        .border(1., if active { hairline_strong() } else { Color::TRANSPARENT })
        .child(provider_badge(kind, active))
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .gap(2.)
                .child(title_line)
                .child(
                    text(detail.into())
                        .truncate()
                        .font(inter_style(12., 420.).lh(16.))
                        .color(text_dim()),
                ),
        )
        .child(trailing)
}

/// Compact T3-style inline banner (auth guidance, update notice, or quota warning).
pub(super) fn status_banner(
    tone: Color,
    title: impl Into<String>,
    detail: Option<String>,
    trailing: Option<El>,
    key: impl Into<String>,
) -> El {
    let mut text_col = col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .gap(2.)
        .child(
            text(title.into())
                .wrap()
                .font(inter_style(12.5, 560.).lh(17.))
                .color(text_primary()),
        );
    if let Some(d) = detail {
        text_col = text_col.child(
            text(d)
                .wrap()
                .font(inter_style(12., 420.).lh(16.))
                .color(text_muted()),
        );
    }
    let mut bar = row()
        .key(key.into())
        .w_full()
        .px(12.)
        .py(10.)
        .gap(10.)
        .items_center()
        .radius(9.)
        .fill(tone.alpha(0.08))
        .border(1., tone.alpha(0.28))
        .child(icon(&ICON_ALERT, 15.).color(tone))
        .child(text_col);
    if let Some(t) = trailing {
        bar = bar.child(t);
    }
    bar
}

/// Subtle T3-style subscription usage / quota meter bar.
pub(super) fn usage_meter(label: &str, used_pct: u8, reset_hint: Option<&str>, width: f32) -> El {
    let pct = used_pct.min(100);
    let tone = if pct >= 90 {
        rose()
    } else if pct >= 75 {
        amber()
    } else {
        emerald()
    };
    let fill_w = (width * (pct as f32 / 100.0)).max(if pct > 0 { 4. } else { 0. });
    let mut meta = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.)
        .child(
            text(label.to_owned())
                .font(inter_style(11.5, 500.).lh(15.))
                .color(text_muted()),
        )
        .child(
            text(match reset_hint {
                Some(r) if !r.is_empty() => format!("{pct}% · resets {r}"),
                _ => format!("{pct}%"),
            })
            .font(inter_style(11.5, 540.).lh(15.))
            .color(if pct >= 75 { tone } else { text_primary() }),
        );
    meta = meta.w(width);
    col()
        .gap(5.)
        .child(meta)
        .child(
            row()
                .w(width)
                .h(5.)
                .radius(2.5)
                .fill(hairline())
                .child(el().w(fill_w).h(5.).radius(2.5).fill(tone)),
        )
}
