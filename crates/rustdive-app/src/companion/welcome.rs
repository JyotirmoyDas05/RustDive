use super::*;
use rune_kit::ScrollBar;

pub(super) fn speech_label(model: SpeechModel) -> &'static str {
    model.display_name()
}

pub(super) fn speech_help(model: SpeechModel) -> &'static str {
    match model {
        SpeechModel::Cohere2Q6 => "Full model, smaller download than Q8",
        SpeechModel::Cohere2Q8 => "Full model, requires more memory",
        SpeechModel::Cohere2Nano => "Recommended main model · 14 languages, runs locally",
        SpeechModel::GigaAm => "Russian + English, runs locally",
        SpeechModel::Qwen3Asr => "Indonesian + English, runs locally",
        SpeechModel::WhisperUrdu => "Urdu (Pakistan), runs locally",
        SpeechModel::IndicFlexBengali => "Built with Indic-Transcribe-Flex from Bodhan AI / AI4Bharat. Bengali, native script.",
        SpeechModel::WhisperBengali => "Bengali (Bangladesh), runs locally",
        SpeechModel::ParakeetUltra => "Romanian + 24 European languages, runs locally",
        SpeechModel::Moonshine => "Legacy English model (retired — Cohere 2 Nano recommended)",
    }
}

pub(super) fn speech_options(s: &CompanionState, k: &Kit, id: &'static str, compact: bool) -> El {
    let mut choices = row().key(id).w_full().flex_wrap().gap(6.);
    if compact || s.setup_page.is_some() {
        choices = choices.justify_center();
    }
    for model in SpeechModel::PRIMARY {
        let skin = if model == s.speech_model { ButtonVariant::Contrast } else { ButtonVariant::Neutral };
        choices = choices.child(Button::new(speech_label(model)).help(speech_help(model))
            .control_size(ControlSize::Regular).variant(skin)
            .on_press(move |s: &mut CompanionState| s.choose_speech_model(model))
            .build(k).key(format!("speech-{}", model.languages())));
    }
    choices
}

pub(super) fn welcome(s: &CompanionState, page: usize, k: &Kit, window: (f32, f32)) -> El {
    let content_width = (window.0 - 40.).max(0.);
    let small = window.0 < 620.;
    let wrap = |label: El| if content_width < 810. {
        label.w(content_width).wrap().align(rune::Align::Center)
    } else { label };
    let mut center = col().w_full().grow(1.).center().gap(if small { 10. } else { 14. });
    let heading = |title: &str| wrap(text(title.to_owned())
        .font(if small { inter_style(24., 600.).lh(29.) } else { inter_style(34., 600.).lh(46.) }).color(text_primary()));
    let note = |line: &str| wrap(text(line.to_owned()).font(inter_style(14., 420.).lh(21.)).color(text_muted()));
    let next = |label: &'static str, id: &'static str, page| {
        ui::pixel_glow_btn(
            label,
            Some(&ui::ICON_ARROW_RIGHT),
            false,
            move |s: &mut CompanionState| s.setup_page = Some(page),
            id,
        )
    };
    match page {
        0 => {
            let t = s.intro_seconds;
            let light = 1. - (1. - (t / 1.25).clamp(0., 1.)).powi(4);
            let write = ((t - 0.16) / 1.18).clamp(0., 1.);
            let fade = ((t - 0.84) / 0.52).clamp(0., 1.);
            center = center.child(crate::art::light_live(content_width.min(600.), light))
                .child(crate::art::signature(write))
                .child(text("RustDive").font(inter_style(if small { 42. } else { 54. }, 610.).lh(62.)).color(text_primary()).opacity(fade))
                .child(note("Speak or type a task. You can step in at any time.").opacity(fade))
                .child(el().h(16.))
                .child(next("Get started", "intro-go", 1));
        }
        1 => {
            center = center.child(crate::art::light_live(content_width.min(500.), 1.))
                .child(heading("Set up voice input"))
                .child(note("Choose a language for local transcription. You can also continue with text."))
                .child(note("Your chosen model receives commands and screen context."))
                .child(el().h(6.))
                .child(
                    speech_options(s, k, "welcome-speech-model", small),
                )
                .child(el().h(6.))
                .child(voice_setup(s, k))
                .child(el().h(8.))
                .child(next(if s.voice_ui.ready { "Continue" } else { "Continue with text" }, "voice-next", 2));
        }
        _ => {
            const PRIMARY_PROVIDERS: [ProviderKind; 5] = [
                ProviderKind::Codex,
                ProviderKind::Claude,
                ProviderKind::Antigravity,
                ProviderKind::Cursor,
                ProviderKind::OpenCode,
            ];
            let mut checklist = col()
                .w_full()
                .max_w(580.)
                .px(10.)
                .py(10.)
                .gap(4.)
                .radius(14.)
                .fill(ui::surface_card())
                .border(1., ui::hairline());

            for kind in &PRIMARY_PROVIDERS {
                if let Some(p) = s.providers.iter().find(|p| &p.kind == kind) {
                    let is_ready = p.signed_in == Some(true);
                    let is_busy = s.connecting.as_ref() == Some(&p.kind);
                    let detail = if let Some(old) = p.needs_update() {
                        old.message(p.kind.short_name())
                    } else if is_busy {
                        if p.installed {
                            "Waiting for sign-in in browser…".into()
                        } else {
                            "Installing CLI…".into()
                        }
                    } else if is_ready {
                        match p.account_email.as_deref() {
                            Some(email) => format!("{email}  ·  {} models ready", p.models.len()),
                            None => format!("{}  ·  {} models ready", p.protocol, p.models.len()),
                        }
                    } else if p.installed {
                        "CLI detected · Sign in with your subscription".into()
                    } else if crate::dependencies::package(&p.kind).is_some() {
                        "Not installed · 1-click install & sign in".into()
                    } else {
                        "Not installed · Open setup guide".into()
                    };
                    let trailing = if is_ready {
                        ui::ready_mark("Ready")
                    } else {
                        providers::provider_button(s, p, k, "welcome")
                    };
                    checklist = checklist.child(ui::agent_row(
                        &p.kind,
                        p.short_label.clone(),
                        None,
                        detail,
                        trailing,
                        p.kind == s.cfg_snapshot.provider && p.installed,
                        format!("welcome-row-{}", p.id),
                    ));
                }
            }

            let ready_count = PRIMARY_PROVIDERS
                .iter()
                .filter(|kind| s.providers.iter().any(|p| &p.kind == *kind && p.signed_in == Some(true)))
                .count();
            let status_summary = if ready_count > 0 {
                format!("{ready_count} subscription provider{} ready · {}", if ready_count == 1 { "" } else { "s" }, s.cfg_snapshot.model_pill_label())
            } else {
                "Connect any subscription below to get started (no API key needed)".into()
            };

            center = center
                .child(logo(68.))
                .child(heading("Connect your AI subscription"))
                .child(note(&status_summary))
                .child(el().h(4.))
                .child(checklist)
                .children(providers::auth_flow_banner(s, k).map(|b| b.w_full().max_w(580.)))
                .children(
                    s.connection_note
                        .as_ref()
                        .filter(|_| s.auth_flow.is_none())
                        .map(|n| {
                            text(n.clone())
                                .w(content_width.min(560.))
                                .wrap()
                                .align(rune::Align::Center)
                                .font(inter_style(12.5, 420.).lh(18.))
                                .color(text_muted())
                        }),
                )
                .child(
                    row()
                        .w_full()
                        .flex_wrap()
                        .gap(10.)
                        .center()
                        .pt(6.)
                        .child(
                            ui::glass_pill_btn(
                                "Choose model",
                                None,
                                None,
                                false,
                                |s: &mut CompanionState| s.finish_setup(true),
                                "choose-model",
                            ),
                        )
                        .child(
                            ui::pixel_glow_btn(
                                "Open RustDive",
                                Some(&ui::ICON_ARROW_RIGHT),
                                false,
                                |s: &mut CompanionState| s.finish_setup(false),
                                "finish",
                            ),
                        ),
                );
        }
    }
    if window.1 < 700. || small {
        center = col().key("welcome-scroll").grow(1.).shrink().min_h(0.).w_full()
            .scroll(ScrollSpec::default()).clip_rounded(0.).child(center.py(10.))
            .scroll_bar_styled(ui::t3_scrollbar());
    }
    let mut dots = row().w_full().h(if small { 40. } else { 68. }).center().gap(6.);
    for i in 0..3 {
        dots = dots.child(el().size(if page == i { 20. } else { 6. }, 6.).radius(3.)
            .fill(if page == i { text_primary() } else { border_strong() }));
    }
    col().w_full().h_full().fill(bg_void())
        .child(row().w_full().h(if small { 52. } else { 68. }).px(24.).justify_between().items_center()
            .child(ui::glass_pill_btn(
                "Back",
                Some(&ui::ICON_ARROW_LEFT),
                None,
                page == 0,
                move |s: &mut CompanionState| s.setup_page = Some(page.saturating_sub(1)),
                "intro-back",
            ))
            .child(ui::glass_pill_btn(
                "Skip setup",
                None,
                Some(&ui::ICON_ARROW_RIGHT),
                false,
                |s: &mut CompanionState| s.finish_setup(false),
                "intro-skip",
            )))
        .child(center).child(dots)
}

pub(super) fn speech_model_banner(s: &CompanionState, k: &Kit) -> Option<El> {
    if s.speech_installed && s.installing.is_none() {
        return None;
    }
    let model = s.speech_model.label();
    let content = if let Some(p) = s.installing {
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .child(
                text(format!("Installing {model} · {p}%"))
                    .font(inter_style(12.0, 500.0).lh(15.0))
                    .color(text_primary()),
            )
            .child(
                row()
                    .w(160.0)
                    .h(5.0)
                    .radius(2.5)
                    .fill(bg_hover())
                    .child(el().w(1.6 * p as f32).h(5.0).radius(2.5).fill(text_primary())),
            )
    } else {
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        text(format!("{model} voice model not installed"))
                            .font(inter_style(12.5, 600.0).lh(16.0))
                            .color(text_primary()),
                    )
                    .child(
                        text(
                            s.setup_error
                                .clone()
                                .unwrap_or_else(|| format!("{} speech recognition on this computer ({} MB).",
                                    s.speech_model.language_summary(), crate::install::download_mb(s.speech_model, true))),
                        )
                        .font(inter_style(11.5, 400.0).lh(15.0))
                        .color(text_muted())
                        .truncate(),
                    ),
            )
            .child(
                Button::new(&format!("Install {model}"))
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut CompanionState| s.install_voice())
                    .build(k)
                    .key("banner-install-speech"),
            )
    };

    Some(
        row()
            .key("speech-model-banner")
            .w_full()
            .px(24.0)
            .pt(12.0)
            .child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .radius(10.0)
                    .fill(bg_surface())
                    .border(1.0, border_strong())
                    .child(content),
            ),
    )
}

pub(super) fn vision_model_update_banner(s: &CompanionState, k: &Kit) -> Option<El> {
    if s.vision_update_dismissed && s.ultra_fast_installing.is_none() {
        return None;
    }
    let needs_update = if s.deps.is_some() {
        rustdive_providers::discover_dive_vision().needs_update
    } else {
        s.preview_vision_update
    };
    if !needs_update && s.ultra_fast_installing.is_none() {
        return None;
    }
    let content = if let Some(p) = s.ultra_fast_installing {
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .child(
                text(format!("Installing Dive-Vision 0.8B v2.5 · {p}%"))
                    .font(inter_style(12.0, 500.0).lh(15.0))
                    .color(text_primary()),
            )
            .child(
                row()
                    .w(160.0)
                    .h(5.0)
                    .radius(2.5)
                    .fill(bg_hover())
                    .child(el().w(1.6 * p as f32).h(5.0).radius(2.5).fill(text_primary())),
            )
    } else {
        let dl_mb = crate::install::vision_download_mb();
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        text("New Dive-Vision 0.8B v2.5 model available")
                            .font(inter_style(12.5, 600.0).lh(16.0))
                            .color(text_primary()),
                    )
                    .child(
                        text(
                            s.ultra_fast_error.clone().unwrap_or_else(|| {
                                format!(
                                    "Major upgrade over v1: A100 unfrozen vision (90.7% ScreenSpot), Live Eyes & sharper 768-tok reading ({dl_mb} MB)."
                                )
                            }),
                        )
                        .font(inter_style(11.5, 400.0).lh(15.0))
                        .color(if s.ultra_fast_error.is_some() { warning_color() } else { text_muted() })
                        .truncate(),
                    ),
            )
            .child(
                row()
                    .items_center()
                    .gap(6.0)
                    .child(
                        Button::new("Later")
                            .variant(ButtonVariant::GhostMuted)
                            .control_size(ControlSize::Small)
                            .on_press(|s: &mut CompanionState| s.vision_update_dismissed = true)
                            .build(k)
                            .key("banner-dismiss-vision"),
                    )
                    .child(
                        Button::new(&format!("Update to v2.5 · {dl_mb} MB"))
                            .variant(ButtonVariant::Contrast)
                            .control_size(ControlSize::Small)
                            .disabled(s.reflex_installing.is_some() || s.onejev_installing.is_some())
                            .on_press(|s: &mut CompanionState| s.install_ultra_fast_packs(true))
                            .build(k)
                            .key("banner-update-vision"),
                    ),
            )
    };

    Some(
        row()
            .key("vision-update-banner")
            .w_full()
            .px(24.0)
            .pt(12.0)
            .child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .radius(10.0)
                    .fill(bg_surface())
                    .border(1.0, border_strong())
                    .child(content),
            ),
    )
}

pub(super) fn startup_notice(provider: &ProviderKind, (width, height): (f32, f32)) -> El {
    let compact = height < 440. || width < 340.;
    let inset = if compact { 10. } else { 18. };
    let title = format!("Starting {} CLI", provider.short_name());
    let mut copy = col().grow(1.).shrink().min_w(0.).gap(2.)
        .child(text(title.clone()).truncate().font(inter_style(13.5, 560.).lh(18.)).color(text_primary()));
    if !compact {
        copy = copy.child(text("The first launch can take a few seconds.")
            .truncate().font(inter_style(12.5, 430.).lh(17.)).color(text_muted()));
    }
    ui::glass_surface(
        row().key("cli-startup").role("status").label(title)
            .pin(None, None, Some(inset), Some(inset))
            .w((width - 2. * inset).clamp(0., if compact { 228. } else { 290. }))
            .items_center().gap(12.).px(14.).py(if compact { 9. } else { 13. })
            .children((height >= 270.).then(|| row().size(30., 30.).radius(8.).center().fill(Color::srgb(0xFFFFFF).alpha(0.08))
                .child(icon(&ICON_TERMINAL, 16.).color(accent()))))
            .child(copy),
        14.,
        false,
    )
}

pub(super) fn voice_setup(s: &CompanionState, k: &Kit) -> El {
    let mut panel = col().w_full().gap(12.).items_center();
    let model = s.speech_model.label();
    if let Some(p) = s.installing {
        return panel.child(field_label(&format!("Installing {model}  ·  {p}%")))
            .child(row().w(280.).h(5.).radius(2.5).fill(bg_hover())
                .child(el().w(2.8 * p as f32).h(5.).radius(2.5).fill(text_primary())));
    }
    if s.voice_ui.ready && s.speech_installed {
        let label = s.voice_ui.backend_label.trim();
        let loading = s.voice_ui.reloading || label.starts_with("Loading ");
        panel = panel.child(if loading {
            field_label(&format!("Loading {model}…"))
        } else {
            let ready_name = if label.is_empty() { model } else { label };
            ui::ready_mark(&format!("{ready_name} is ready on this computer"))
        });
        // Give existing Dive 2 users on Moonshine a direct 1-click upgrade button to Cohere Transcribe 2 Nano!
        if s.speech_model == SpeechModel::Moonshine && SpeechModel::Cohere2Nano.installed_path().is_none() {
            let dll_ok = s.cfg_snapshot.voice.transcribe_dll_path.contains("voice-0.6")
                || s.voice_ui.backend_label.contains("0.6.");
            let runtime_ready = std::path::Path::new(&s.cfg_snapshot.voice.transcribe_dll_path).is_file()
                && std::path::Path::new(&s.cfg_snapshot.voice.vad_model_path).is_file()
                && dll_ok;
            let mb = crate::install::download_mb(SpeechModel::Cohere2Nano, runtime_ready);
            panel = panel
                .child(
                    Button::new(&format!("Install Cohere 2 Nano  ·  {mb} MB"))
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Regular)
                        .on_press(|s: &mut CompanionState| {
                            s.choose_speech_model(SpeechModel::Cohere2Nano);
                            s.install_voice();
                        })
                        .build(k)
                        .key("upgrade-cohere2"),
                )
                .child(field_label("Cohere supports 14 languages and runs locally."));
        }
        return panel;
    }
    if s.voice_ui.last_error.is_none() && (s.voice_ui.backend_label.starts_with("Initializing")
        || s.voice_ui.backend_label.starts_with("Loading")) {
        return panel.child(field_label("Checking speech files…"));
    }
    if let Some(error) = &s.setup_error {
        panel = panel.child(text(error.clone()).w_full().max_w(440.).wrap().color(warning_color()));
    }
    let runtime_ready = std::path::Path::new(&s.cfg_snapshot.voice.transcribe_dll_path).is_file()
        && std::path::Path::new(&s.cfg_snapshot.voice.vad_model_path).is_file();
    let label = if s.setup_error.is_some() {
        format!("Retry {model} download")
    } else {
        format!("Download  ·  {} MB", crate::install::download_mb(s.speech_model, runtime_ready))
    };
    panel.child(Button::new(&label)
        .variant(ButtonVariant::Contrast).control_size(ControlSize::Large)
        .on_press(|s: &mut CompanionState| s.install_voice()).build(k).key("install-voice"))
        .child(field_label(&format!(
            "{model} ({}) with voice detection and speech libraries",
            s.speech_model.quant_label()
        )))
}
