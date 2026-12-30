//! T3 Code + Aceternity Pixel Prompt + Nucleo-style native `rune` UI primitives.

use super::*;

// --- Nucleo-style crisp system icons (16x16 balanced 1.5px geometry) ---

pub(super) static ICON_CHECK: Icon = Icon {
    name: "nucleo-check",
    view: 16.,
    body: r#"<path d="M3 8.5 6.3 11.8 13 4.5" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_ALERT: Icon = Icon {
    name: "nucleo-alert",
    view: 16.,
    body: r#"<circle cx="8" cy="8" r="6" stroke="currentColor" stroke-width="1.45" fill="none"/><path d="M8 4.8v3.6" stroke="currentColor" stroke-width="1.55" stroke-linecap="round"/><circle cx="8" cy="11.1" r="0.85" fill="currentColor"/>"#,
};

pub(super) static ICON_CHEVRON_DOWN: Icon = Icon {
    name: "nucleo-chevron-down",
    view: 16.,
    body: r#"<path d="m4.2 6.2 3.8 3.8 3.8-3.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_ARROW_LEFT: Icon = Icon {
    name: "nucleo-arrow-left",
    view: 16.,
    body: r#"<path d="M12.5 8H3.8M7.2 4.4 3.6 8l3.6 3.6" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_ARROW_RIGHT: Icon = Icon {
    name: "nucleo-arrow-right",
    view: 16.,
    body: r#"<path d="M3.5 8h8.7M8.8 4.4 12.4 8l-3.6 3.6" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_USER: Icon = Icon {
    name: "nucleo-user",
    view: 16.,
    body: r#"<circle cx="8" cy="5.2" r="2.5" stroke="currentColor" stroke-width="1.4" fill="none"/><path d="M3.2 13.4c.5-2.3 2.4-3.7 4.8-3.7s4.3 1.4 4.8 3.7" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" fill="none"/>"#,
};

pub(super) static ICON_CLOSE: Icon = Icon {
    name: "nucleo-close",
    view: 16.,
    body: r#"<path d="M4.2 4.2 11.8 11.8M11.8 4.2 4.2 11.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub(super) static ICON_CHEVRON_RIGHT: Icon = Icon {
    name: "nucleo-chevron-right",
    view: 16.,
    body: r#"<path d="m6.2 4.2 3.8 3.8-3.8 3.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_ARROW_DOWN: Icon = Icon {
    name: "nucleo-arrow-down",
    view: 16.,
    body: r#"<path d="M8 3.4v9M4.5 9.2 8 12.6l3.5-3.4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_SEARCH: Icon = Icon {
    name: "nucleo-search",
    view: 16.,
    body: r#"<circle cx="7.2" cy="7.2" r="4.4" stroke="currentColor" stroke-width="1.4" fill="none"/><path d="m10.6 10.6 2.8 2.8" stroke="currentColor" stroke-width="1.45" stroke-linecap="round"/>"#,
};

pub(super) static ICON_RERUN: Icon = Icon {
    name: "nucleo-rerun",
    view: 16.,
    body: r#"<path d="M12.6 8a4.6 4.6 0 1 1-1.2-3.1M12.6 3v2.6H10" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub(super) static ICON_CMD: Icon = Icon {
    name: "nucleo-cmd",
    view: 16.,
    body: r#"<path d="M5.5 6.5h5v3h-5v-3ZM5.5 6.5V4.8a1.6 1.6 0 1 0-1.6 1.7h1.6Zm5 0V4.8a1.6 1.6 0 1 1 1.6 1.7h-1.6Zm-5 3v1.7a1.6 1.6 0 1 1-1.6-1.7h1.6Zm5 0v1.7a1.6 1.6 0 1 0 1.6-1.7h-1.6Z" stroke="currentColor" stroke-width="1.25" fill="none"/>"#,
};

/// T3 Code-style thin overlay scrollbar: hidden at rest, fades in only while scrolling
/// (or hovering/dragging the thumb) and fades out smoothly after 800ms with zero layout shift.
pub(super) fn t3_scrollbar() -> rune_kit::ScrollBarStyle {
    rune_kit::ScrollBarStyle::menu_scroll(
        Color::srgb(0x52525E).alpha(0.55),
        Color::srgb(0x88889A).alpha(0.88),
    )
}

/// T3 Code-style GPU frosted glass treatment (`backdrop_blur` + vibrancy + top-lit specular rim + shadow).
pub(super) fn glass_modal(card: El, radius: f32) -> El {
    card.radius(radius)
        .continuous_corners()
        .fill(Color::srgb(0x121218).alpha(0.76))
        .backdrop_blur(rune::BackdropBlur::new(24.0).saturate(1.65))
        .border_gradient(
            1.0,
            Color::srgb(0xFFFFFF).alpha(0.18),
            Color::srgb(0xFFFFFF).alpha(0.05),
        )
        .shadow(16.0, 42.0, Color::srgb(0x000000).alpha(0.62))
}

/// Lighter GPU frosted glass treatment for floating pills, composer dock, and notices.
pub(super) fn glass_surface(node: El, radius: f32, focused: bool) -> El {
    let top_rim = if focused {
        Color::srgb(0xFFFFFF).alpha(0.32)
    } else {
        Color::srgb(0xFFFFFF).alpha(0.15)
    };
    let bot_rim = if focused {
        Color::srgb(0xFFFFFF).alpha(0.12)
    } else {
        Color::srgb(0xFFFFFF).alpha(0.04)
    };
    node.radius(radius)
        .continuous_corners()
        .fill(Color::srgb(0x15151C).alpha(0.72))
        .backdrop_blur(rune::BackdropBlur::new(18.0).saturate(1.55))
        .border_gradient(1.0, top_rim, bot_rim)
        .shadow(8.0, 24.0, Color::srgb(0x000000).alpha(0.45))
}

// --- Official T3 Code Provider SVG Icons ---

// OpenAI / Codex official logo (from T3 Code logoPaths.ts, viewBox 100 100 411 411)
static ICON_PROV_OPENAI: Icon = Icon {
    name: "t3-prov-openai",
    view: 411.,
    body: r#"<g transform="translate(-100 -100)"><path fill="currentColor" fill-rule="evenodd" clip-rule="evenodd" d="M252.794 108.802C289.191 99.0484 326.265 110.305 351.148 135.135C385.113 126.072 422.85 134.862 449.492 161.505C476.136 188.149 484.925 225.888 475.862 259.85V259.854C500.696 284.735 511.95 321.81 502.198 358.207C492.447 394.602 464.161 421.084 430.215 430.217C421.083 464.162 394.603 492.448 358.206 502.199C321.812 511.951 284.734 500.693 259.852 475.864C225.887 484.927 188.15 476.137 161.507 449.495C134.864 422.851 126.073 385.111 135.136 351.149C110.304 326.266 99.0496 289.192 108.801 252.795C118.552 216.4 146.84 189.918 180.784 180.785C189.917 146.841 216.396 118.553 252.794 108.802ZM374.292 407.145C374.292 411.271 372.092 415.086 368.517 417.148L283.723 466.102C302.487 480.585 327.555 486.459 352.217 479.852C386.997 470.532 410.068 439.312 410.555 405.006V317.717C410.555 315.08 409.125 312.621 406.843 311.303L374.292 292.509V407.145ZM251.868 415.897C248.296 417.959 243.893 417.959 240.317 415.897L155.526 366.942C152.366 390.436 159.811 415.08 177.866 433.136H177.863C203.325 458.594 241.896 462.962 271.85 446.232L347.449 402.586C349.735 401.268 351.148 398.8 351.148 396.163V358.579L251.868 415.897ZM368.602 220.628C366.319 219.309 363.474 219.318 361.191 220.637L328.641 239.431L427.921 296.749C431.496 298.811 433.697 302.627 433.697 306.752V404.661C455.622 395.654 473.244 376.881 479.851 352.218C489.169 317.442 473.668 281.85 444.201 264.274L368.602 220.628ZM177.303 206.34C155.377 215.348 137.756 234.122 131.148 258.783C121.832 293.561 137.331 329.153 166.799 346.727L242.398 390.373C244.68 391.692 247.525 391.684 249.807 390.366L282.357 371.572L183.078 314.253C179.504 312.189 177.303 308.375 177.303 304.251V206.34ZM259.849 279.145V331.858L305.5 358.213L351.15 331.858V279.145L305.5 252.789L259.849 279.145ZM327.276 144.9C308.512 130.418 283.445 124.543 258.782 131.15C224.002 140.471 200.931 171.691 200.445 205.995V293.286C200.445 295.923 201.875 298.381 204.158 299.7L236.707 318.493V203.856C236.707 199.731 238.909 195.916 242.483 193.853L327.276 144.9ZM433.137 177.867C407.675 152.407 369.103 148.038 339.149 164.769L263.55 208.415C261.265 209.734 259.852 212.202 259.852 214.838V252.423L359.132 195.105C362.703 193.041 367.108 193.041 370.682 195.105L455.473 244.06C458.635 220.567 451.189 195.922 433.135 177.867H433.137Z"/></g>"#,
};

// Claude AI official starburst logo (from T3 Code logoPaths.ts, 256x257)
static ICON_PROV_CLAUDE: Icon = Icon {
    name: "t3-prov-claude",
    view: 257.,
    body: r#"<path fill="currentColor" d="m50.228 170.321 50.357-28.257.843-2.463-.843-1.361h-2.462l-8.426-.518-28.775-.778-24.952-1.037-24.175-1.296-6.092-1.297L0 125.796l.583-3.759 5.12-3.434 7.324.648 16.202 1.101 24.304 1.685 17.629 1.037 26.118 2.722h4.148l.583-1.685-1.426-1.037-1.101-1.037-25.147-17.045-27.22-18.017-14.258-10.37-7.713-5.25-3.888-4.925-1.685-10.758 7-7.713 9.397.649 2.398.648 9.527 7.323 20.35 15.75L94.817 91.9l3.889 3.24 1.555-1.102.195-.777-1.75-2.917-14.453-26.118-15.425-26.572-6.87-11.018-1.814-6.61c-.648-2.723-1.102-4.991-1.102-7.778l7.972-10.823L71.42 0 82.05 1.426l4.472 3.888 6.61 15.101 10.694 23.786 16.591 32.34 4.861 9.592 2.592 8.879.973 2.722h1.685v-1.556l1.36-18.211 2.528-22.36 2.463-28.776.843-8.1 4.018-9.722 7.971-5.25 6.222 2.981 5.12 7.324-.713 4.73-3.046 19.768-5.962 30.98-3.889 20.739h2.268l2.593-2.593 10.499-13.934 17.628-22.036 7.778-8.749 9.073-9.657 5.833-4.601h11.018l8.1 12.055-3.628 12.443-11.342 14.388-9.398 12.184-13.48 18.147-8.426 14.518.778 1.166 2.01-.194 30.46-6.481 16.462-2.982 19.637-3.37 8.88 4.148.971 4.213-3.5 8.62-20.998 5.184-24.628 4.926-36.682 8.685-.454.324.519.648 16.526 1.555 7.065.389h17.304l32.21 2.398 8.426 5.574 5.055 6.805-.843 5.184-12.962 6.611-17.498-4.148-40.83-9.721-14-3.5h-1.944v1.167l11.666 11.406 21.387 19.314 26.767 24.887 1.36 6.157-3.434 4.86-3.63-.518-23.526-17.693-9.073-7.972-20.545-17.304h-1.36v1.814l4.73 6.935 25.017 37.59 1.296 11.536-1.814 3.76-6.481 2.268-7.13-1.297-14.647-20.544-15.1-23.138-12.185-20.739-1.49.843-7.194 77.448-3.37 3.953-7.778 2.981-6.48-4.925-3.436-7.972 3.435-15.749 4.148-20.544 3.37-16.333 3.046-20.285 1.815-6.74-.13-.454-1.49.194-15.295 20.999-23.267 31.433-18.406 19.702-4.407 1.75-7.648-3.954.713-7.064 4.277-6.286 25.47-32.405 15.36-20.092 9.917-11.6-.065-1.686h-.583L44.07 198.125l-12.055 1.555-5.185-4.86.648-7.972 2.463-2.593 20.35-13.999-.064.065Z"/>"#,
};

// Anthropic API official A mark (from T3 Code Icons.tsx, 24x24)
static ICON_PROV_ANTHROPIC: Icon = Icon {
    name: "t3-prov-anthropic",
    view: 24.,
    body: r#"<path fill="currentColor" d="M17.3041 3.541h-3.6718l6.696 16.918H24Zm-10.6082 0L0 20.459h3.7442l1.3693-3.5527h7.0052l1.3693 3.5528h3.7442L10.5363 3.5409Zm-.3712 10.2232 2.2914-5.9456 2.2914 5.9456Z"/>"#,
};

// Cursor official cube logo (from T3 Code Icons.tsx, centered in 532x532)
static ICON_PROV_CURSOR: Icon = Icon {
    name: "t3-prov-cursor",
    view: 532.,
    body: r#"<g transform="translate(32.6 0)"><path fill="currentColor" d="M457.43,125.94L244.42,2.96c-6.84-3.95-15.28-3.95-22.12,0L9.3,125.94c-5.75,3.32-9.3,9.46-9.3,16.11v247.99c0,6.65,3.55,12.79,9.3,16.11l213.01,122.98c6.84,3.95,15.28,3.95,22.12,0l213.01-122.98c5.75-3.32,9.3-9.46,9.3-16.11v-247.99c0-6.65-3.55-12.79-9.3-16.11h-.01ZM444.05,151.99l-205.63,356.16c-1.39,2.4-5.06,1.42-5.06-1.36v-233.21c0-4.66-2.49-8.97-6.53-11.31L24.87,145.67c-2.4-1.39-1.42-5.06,1.36-5.06h411.26c5.84,0,9.49,6.33,6.57,11.39h-.01Z"/></g>"#,
};

// OpenCode official nested-square logo (from T3 Code provider-opencode/client.ts, centered in 40x40)
static ICON_PROV_OPENCODE: Icon = Icon {
    name: "t3-prov-opencode",
    view: 40.,
    body: r#"<g transform="translate(4 0)"><path fill="currentColor" opacity="0.35" d="M24 32H8V16H24V32Z"/><path fill="currentColor" d="M24 8H8V32H24V8ZM32 40H0V0H32V40Z"/></g>"#,
};

// Kiro official ghost logo (from T3 Code Icons.tsx, 1200x1200)
static ICON_PROV_KIRO: Icon = Icon {
    name: "t3-prov-kiro",
    view: 1200.,
    body: r#"<path fill="currentColor" d="M398.554 818.914C316.315 1001.03 491.477 1046.74 620.672 940.156C658.687 1059.66 801.052 970.473 852.234 877.795C964.787 673.567 919.318 465.357 907.64 422.374C827.637 129.443 427.623 128.946 358.8 423.865C342.651 475.544 342.402 534.18 333.458 595.051C328.986 625.86 325.507 645.488 313.83 677.785C306.873 696.424 297.68 712.819 282.773 740.645C259.915 783.881 269.604 867.113 387.87 823.883L399.051 818.914H398.554Z"/>"#,
};

// Pi official geometric logo (from T3 Code provider-pi/client.ts, normalized to 470x470)
static ICON_PROV_PI: Icon = Icon {
    name: "t3-prov-pi",
    view: 470.,
    body: r#"<g transform="translate(-165.29 -165.29)"><path fill="currentColor" fill-rule="evenodd" d="M165.29 165.29H517.36V400H400V517.36H282.65V634.72H165.29ZM282.65 282.65V400H400V282.65Z"/><path fill="currentColor" d="M517.36 400H634.72V634.72H517.36Z"/></g>"#,
};

// Grok official orbital slash logo (24x24)
static ICON_PROV_GROK: Icon = Icon {
    name: "t3-prov-grok",
    view: 24.,
    body: r#"<path fill="currentColor" d="M18.9 3.6 9.3 13.2a4.6 4.6 0 1 0 6.5 6.5l4.6-4.6-1.5-1.5-4.6 4.6a2.5 2.5 0 1 1-3.5-3.5l9.6-9.6-1.5-1.5ZM7.2 6.8a5.8 5.8 0 0 0-.8 7.4l1.6-1.6a3.6 3.6 0 0 1 5-5l1.6-1.6a5.8 5.8 0 0 0-7.4.8Z"/>"#,
};

// Google Gemini 4-point star (24x24)
static ICON_PROV_GEMINI: Icon = Icon {
    name: "t3-prov-gemini",
    view: 24.,
    body: r#"<path fill="currentColor" d="M12 2c1.1 5.1 4.9 8.9 10 10-5.1 1.1-8.9 4.9-10 10-1.1-5.1-4.9-8.9-10-10 5.1-1.1 8.9-4.9 10-10Z"/>"#,
};

// Freebuff / Codebuff spark glyph (24x24)
static ICON_PROV_FREEBUFF: Icon = Icon {
    name: "t3-prov-freebuff",
    view: 24.,
    body: r#"<path fill="currentColor" d="M13 2 4.5 13.2h6.3L9.8 22l9.7-11.8h-6.4L13 2Z"/>"#,
};

fn antigravity_pixels() -> &'static rune::Pixels {
    static AGY: std::sync::OnceLock<rune::Pixels> = std::sync::OnceLock::new();
    AGY.get_or_init(|| {
        let img = tiny_skia::Pixmap::decode_png(include_bytes!("../../../../assets/antigravity.png"))
            .expect("bundled official antigravity logo");
        let rgba = img
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect();
        rune::Pixels::from_rgba(img.width(), img.height(), rgba)
    })
}

/// Renders the official provider glyph (full-color official PNG for Antigravity, T3 SVGs for others).
pub(super) fn provider_glyph(kind: &ProviderKind, size: f32) -> El {
    if matches!(kind, ProviderKind::Antigravity) {
        return el().size(size, size).pixels(antigravity_pixels());
    }
    icon(provider_icon(kind), size).color(provider_brand_color(kind))
}

pub(super) fn provider_icon(kind: &ProviderKind) -> &'static Icon {
    match kind {
        ProviderKind::Codex | ProviderKind::OpenAiByok => &ICON_PROV_OPENAI,
        ProviderKind::Claude => &ICON_PROV_CLAUDE,
        ProviderKind::AnthropicByok => &ICON_PROV_ANTHROPIC,
        ProviderKind::Antigravity => &ICON_PROV_GEMINI,
        ProviderKind::Cursor => &ICON_PROV_CURSOR,
        ProviderKind::OpenCode => &ICON_PROV_OPENCODE,
        ProviderKind::Kiro => &ICON_PROV_KIRO,
        ProviderKind::Pi => &ICON_PROV_PI,
        ProviderKind::Grok => &ICON_PROV_GROK,
        ProviderKind::GeminiByok => &ICON_PROV_GEMINI,
        ProviderKind::FreebuffByok => &ICON_PROV_FREEBUFF,
    }
}

/// Official T3 Code brand tint per provider.
pub(super) fn provider_brand_color(kind: &ProviderKind) -> Color {
    match kind {
        ProviderKind::Claude => Color::srgb(0xD97757),
        ProviderKind::Antigravity => Color::srgb(0x5B87BF),
        ProviderKind::Kiro => Color::srgb(0x9046FF),
        ProviderKind::GeminiByok => Color::srgb(0x60A5FA),
        ProviderKind::FreebuffByok => Color::srgb(0x34D399),
        _ => Color::srgb(0xEDECEC),
    }
}

// --- T3 Code + Aceternity semantic tokens ---
pub(super) fn surface_card() -> Color { Color::srgb(0x0C0C0F) }
pub(super) fn surface_tile() -> Color { Color::srgb(0x16161B) }
pub(super) fn hairline() -> Color { Color::srgb(0x222229) }
pub(super) fn hairline_strong() -> Color { Color::srgb(0x32323C) }
pub(super) fn emerald() -> Color { Color::srgb(0x34D399) }
pub(super) fn amber() -> Color { Color::srgb(0xF59E0B) }
pub(super) fn rose() -> Color { Color::srgb(0xF87171) }
pub(super) fn pixel_blue_top() -> Color { Color::srgb(0x4678FF) }
pub(super) fn pixel_blue() -> Color { Color::srgb(0x2B5CFD) }
pub(super) fn pixel_blue_deep() -> Color { Color::srgb(0x1D44CC) }

/// T3-style elevated outline button skin.
pub(super) fn outline_skin(k: &Kit) -> ButtonSkin {
    ButtonSkin::for_variant(k, ButtonVariant::Neutral)
        .fill(surface_tile())
        .ink(text_primary())
        .icon(text_muted())
}

/// T3-style amber warning outline skin.
pub(super) fn warning_skin(k: &Kit) -> ButtonSkin {
    ButtonSkin::for_variant(k, ButtonVariant::Neutral)
        .fill(amber().alpha(0.11))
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

/// Aceternity UI "Pixel Prompt Button" inspired primary CTA with royal-blue gradient + soft outer halo.
pub(super) fn pixel_glow_btn(
    label: impl Into<String>,
    trailing_icon: Option<&'static Icon>,
    disabled: bool,
    on_press: impl Fn(&mut CompanionState) + 'static,
    key: impl Into<String>,
) -> El {
    let label = label.into();
    let mut inner = row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .h(38.)
        .px(20.)
        .gap(8.)
        .items_center()
        .justify_center()
        .radius(999.)
        .gradient(pixel_blue_top(), pixel_blue_deep())
        .border(1., Color::srgb(0x93B4FF).alpha(0.42))
        .hover(pixel_blue_top())
        .press_scale(0.97)
        .child(
            text(label)
                .font(inter_style(13.5, 580.).lh(17.))
                .color(Color::srgb(0xFFFFFF)),
        );
    if let Some(ic) = trailing_icon {
        inner = inner.child(icon(ic, 14.).color(Color::srgb(0xFFFFFF).alpha(0.92)));
    }
    if !disabled {
        inner = inner.on_press(on_press);
    } else {
        inner = inner.opacity(0.5);
    }
    // Layered outer luminous blue halo mimicking Pixel Prompt Button's soft bloom
    row()
        .px(3.)
        .py(3.)
        .radius(999.)
        .fill(pixel_blue().alpha(0.24))
        .border(1., pixel_blue().alpha(0.18))
        .child(inner)
}

/// Sleek dark-glass gradient pill button for secondary onboarding actions (`Back`, `Skip setup`).
pub(super) fn glass_pill_btn(
    label: impl Into<String>,
    leading_icon: Option<&'static Icon>,
    trailing_icon: Option<&'static Icon>,
    disabled: bool,
    on_press: impl Fn(&mut CompanionState) + 'static,
    key: impl Into<String>,
) -> El {
    let label = label.into();
    let mut btn = row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .h(32.)
        .px(14.)
        .gap(6.)
        .items_center()
        .justify_center()
        .radius(999.)
        .gradient(Color::srgb(0x1D1D24), Color::srgb(0x121217))
        .border(1., hairline_strong())
        .hover(Color::srgb(0x25252F))
        .press_scale(0.97);
    if let Some(ic) = leading_icon {
        btn = btn.child(icon(ic, 13.).color(text_muted()));
    }
    btn = btn.child(
        text(label)
            .font(inter_style(12.5, 530.).lh(16.))
            .color(text_primary()),
    );
    if let Some(ic) = trailing_icon {
        btn = btn.child(icon(ic, 13.).color(text_muted()));
    }
    if !disabled {
        btn = btn.on_press(on_press);
    } else {
        btn = btn.opacity(0.0);
    }
    row()
        .px(2.)
        .py(2.)
        .radius(999.)
        .fill(pixel_blue().alpha(if disabled { 0.0 } else { 0.08 }))
        .child(btn)
}

/// Uniform T3 Code 30px outline row button (matches T3 `Button` `size="sm"` `variant="outline"`).
pub(super) fn t3_outline_btn(
    label: impl Into<String>,
    _k: &Kit,
    disabled: bool,
    on_press: impl Fn(&mut CompanionState) + 'static,
    key: impl Into<String>,
) -> El {
    let label = label.into();
    let mut btn = row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .h(30.)
        .px(12.)
        .items_center()
        .justify_center()
        .radius(8.)
        .gradient(Color::srgb(0x1B1B21), Color::srgb(0x141419))
        .border(1., hairline_strong())
        .hover(Color::srgb(0x23232B))
        .press_scale(0.97)
        .child(
            text(label)
                .font(inter_style(12.5, 520.).lh(15.))
                .color(text_primary()),
        );
    if !disabled {
        btn = btn.on_press(on_press);
    } else {
        btn = btn.opacity(0.5);
    }
    btn
}

/// Uniform T3 Code 30px high-contrast primary row button.
pub(super) fn t3_primary_btn(
    label: impl Into<String>,
    _k: &Kit,
    disabled: bool,
    on_press: impl Fn(&mut CompanionState) + 'static,
    key: impl Into<String>,
) -> El {
    let label = label.into();
    let mut btn = row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .h(30.)
        .px(13.)
        .items_center()
        .justify_center()
        .radius(8.)
        .fill(Color::srgb(0xF4F4F5))
        .hover(Color::srgb(0xE4E4E7))
        .press_scale(0.97)
        .child(
            text(label)
                .font(inter_style(12.5, 580.).lh(15.))
                .color(Color::srgb(0x09090B)),
        );
    if !disabled {
        btn = btn.on_press(on_press);
    } else {
        btn = btn.opacity(0.5);
    }
    btn
}

/// T3-style crisp `✓ Ready` mark (inline, clean, no heavy border bloat).
pub(super) fn ready_mark(label: &str) -> El {
    row()
        .h(26.)
        .px(9.)
        .gap(5.)
        .radius(999.)
        .items_center()
        .fill(emerald().alpha(0.11))
        .border(1., emerald().alpha(0.24))
        .child(icon(&ICON_CHECK, 12.).color(emerald()))
        .child(
            text(label.to_owned())
                .font(inter_style(12., 550.).lh(15.))
                .color(emerald()),
        )
}

/// Subtle T3-style status pill.
pub(super) fn status_pill(label: &str, color: Color) -> El {
    row()
        .h(24.)
        .px(8.)
        .radius(999.)
        .items_center()
        .fill(color.alpha(0.10))
        .border(1., color.alpha(0.22))
        .child(
            text(label.to_owned())
                .font(inter_style(11.5, 540.).lh(14.))
                .color(color),
        )
}

/// 32x32 rounded provider icon tile with official T3 Code brand color.
pub(super) fn provider_badge(kind: &ProviderKind, active: bool) -> El {
    let is_kiro = matches!(kind, ProviderKind::Kiro);
    row()
        .size(32., 32.)
        .radius(8.)
        .center()
        .fill(if is_kiro {
            Color::srgb(0x9046FF).alpha(0.16)
        } else if active {
            text_primary().alpha(0.08)
        } else {
            surface_tile()
        })
        .border(
            1.,
            if active {
                hairline_strong()
            } else {
                hairline()
            },
        )
        .child(provider_glyph(kind, 18.))
}

/// T3 `AgentRowLayout`: official icon tile · clean title + muted detail · crisp right-aligned actions.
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
        .gap(8.)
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
        .px(13.)
        .py(11.)
        .gap(12.)
        .items_center()
        .radius(10.)
        .fill(if active {
            text_primary().alpha(0.045)
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.,
            if active {
                hairline_strong()
            } else {
                Color::TRANSPARENT
            },
        )
        .child(provider_badge(kind, active))
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .gap(2.5)
                .child(title_line)
                .child(
                    text(detail.into())
                        .truncate()
                        .font(inter_style(12., 430.).lh(16.))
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
                .font(inter_style(13., 560.).lh(18.))
                .color(text_primary()),
        );
    if let Some(d) = detail {
        text_col = text_col.child(
            text(d)
                .wrap()
                .font(inter_style(12., 430.).lh(16.))
                .color(text_muted()),
        );
    }
    let mut bar = row()
        .key(key.into())
        .w_full()
        .px(14.)
        .py(11.)
        .gap(11.)
        .items_center()
        .radius(10.)
        .fill(tone.alpha(0.075))
        .border(1., tone.alpha(0.26))
        .child(icon(&ICON_ALERT, 16.).color(tone))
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
    let meta = row()
        .w(width)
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
