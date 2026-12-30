//! Original Rune artwork with a lock-free background-threaded 60fps Gemini-style rainbow wave.
//!
//! Rasterizes the live flowing cubic-bezier rainbow strands off the UI thread and streams frames
//! into a single reusable `rune::Pixels` atlas slot via `Pixels::replace`, so `view()` never
//! re-runs for wave frames and clicks/transitions stay 100% instantaneous.
use rune::{El, Pixels, el};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tiny_skia::{
    Color, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode, Stroke,
    Transform,
};

const WAVE_W: u32 = 560;
const WAVE_H: u32 = 160;

fn pixels(canvas: Pixmap) -> Pixels {
    let rgba = canvas
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Pixels::from_rgba(canvas.width(), canvas.height(), rgba)
}

fn cursor_pixmap() -> &'static Pixmap {
    static CURSOR: OnceLock<Pixmap> = OnceLock::new();
    CURSOR.get_or_init(|| {
        Pixmap::decode_png(include_bytes!("../../../assets/cursor.png"))
            .expect("bundled cursor artwork")
    })
}

/// Transparent mark, with the same aspect ratio as the source artwork.
pub fn sidebar_mark(height: f32) -> El {
    static MARK: OnceLock<(Pixels, f32)> = OnceLock::new();
    let (mark, aspect) = MARK.get_or_init(|| {
        let image = cursor_pixmap();
        let aspect = image.width() as f32 / image.height() as f32;
        (pixels(image.clone()), aspect)
    });
    el().size(height * aspect, height).pixels(mark)
}

/// Pre-baked soft dark circular halo + crisp RustDive cursor mark composited on top of the wave.
fn center_core_pixels() -> &'static Pixels {
    static CORE: OnceLock<Pixels> = OnceLock::new();
    CORE.get_or_init(|| {
        let mut frame = Pixmap::new(220, 220).unwrap();
        let mut pen = Paint::default();
        pen.anti_alias = true;
        for radius in (22..106).rev().step_by(2) {
            pen.set_color(Color::from_rgba8(7, 7, 9, 20));
            frame.fill_path(
                &PathBuilder::from_circle(110., 110., radius as f32).unwrap(),
                &pen,
                tiny_skia::FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        let mark = cursor_pixmap();
        let scale = 1.05;
        let mw = mark.width() as f32 * scale;
        let mh = mark.height() as f32 * scale;
        frame.draw_pixmap(
            0,
            0,
            mark.as_ref(),
            &tiny_skia::PixmapPaint {
                quality: tiny_skia::FilterQuality::Bicubic,
                ..Default::default()
            },
            Transform::from_row(scale, 0., 0., scale, (220. - mw) * 0.5, (220. - mh) * 0.5),
            None,
        );
        pixels(frame)
    })
}

#[derive(Clone, Copy)]
struct RibbonShape {
    // Bezier control parameters in 560x160 space
    c1x: f32,
    c1y_base: f32,
    c1y_span: f32,
    c2x: f32,
    c2y_base: f32,
    c2y_span: f32,
    mid_y_base: f32,
    mid_y_span: f32,
    c3x: f32,
    c3y_base: f32,
    c3y_span: f32,
    c4x: f32,
    c4y_base: f32,
    c4y_span: f32,
    wave_amp: f32,
    wave_freq: f32,
    palette: [(u8, u8, u8); 5],
}

const SHAPES: [RibbonShape; 5] = [
    // 0: Cohere 2 Nano — classic silky aurora wings
    RibbonShape {
        c1x: 112., c1y_base: 52., c1y_span: 70.,
        c2x: 166., c2y_base: 196., c2y_span: -204.,
        mid_y_base: 90., mid_y_span: -18.,
        c3x: 388., c3y_base: -42., c3y_span: 191.,
        c4x: 420., c4y_base: 134., c4y_span: -58.,
        wave_amp: 12., wave_freq: 2.2,
        palette: [(169, 115, 251), (255, 157, 197), (255, 205, 146), (241, 140, 193), (120, 231, 206)],
    },
    // 1: GigaAM — high-arc double-helix bloom
    RibbonShape {
        c1x: 92., c1y_base: 132., c1y_span: -116.,
        c2x: 196., c2y_base: -28., c2y_span: 204.,
        mid_y_base: 74., mid_y_span: 16.,
        c3x: 364., c3y_base: 188., c3y_span: -204.,
        c4x: 464., c4y_base: 24., c4y_span: 112.,
        wave_amp: 15., wave_freq: 3.1,
        palette: [(99, 102, 241), (56, 189, 248), (192, 132, 252), (244, 114, 182), (45, 212, 191)],
    },
    // 2: Qwen3-ASR — wide ocean swell
    RibbonShape {
        c1x: 140., c1y_base: 20., c1y_span: 124.,
        c2x: 212., c2y_base: 168., c2y_span: -152.,
        mid_y_base: 84., mid_y_span: -8.,
        c3x: 344., c3y_base: 8., c3y_span: 148.,
        c4x: 436., c4y_base: 156., c4y_span: -124.,
        wave_amp: 13., wave_freq: 1.7,
        palette: [(59, 130, 246), (34, 211, 238), (52, 211, 153), (129, 140, 248), (192, 132, 252)],
    },
    // 3: Whisper Urdu — calligraphic golden-rose twist
    RibbonShape {
        c1x: 124., c1y_base: 148., c1y_span: -140.,
        c2x: 156., c2y_base: 12., c2y_span: 156.,
        mid_y_base: 67., mid_y_span: 29.,
        c3x: 404., c3y_base: 156., c3y_span: -160.,
        c4x: 444., c4y_base: 14., c4y_span: 132.,
        wave_amp: 13., wave_freq: 2.7,
        palette: [(236, 72, 153), (251, 146, 60), (250, 204, 21), (244, 114, 182), (168, 85, 247)],
    },
    // 4: Parakeet Ultra — radiant harmonic fan
    RibbonShape {
        c1x: 84., c1y_base: 8., c1y_span: 152.,
        c2x: 220., c2y_base: 208., c2y_span: -220.,
        mid_y_base: 80., mid_y_span: 0.,
        c3x: 340., c3y_base: -48., c3y_span: 220.,
        c4x: 476., c4y_base: 152., c4y_span: -144.,
        wave_amp: 16., wave_freq: 3.6,
        palette: [(34, 211, 238), (43, 92, 253), (139, 92, 246), (236, 72, 153), (52, 211, 153)],
    },
];

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    (
        lerp(a.0 as f32, b.0 as f32, t).round() as u8,
        lerp(a.1 as f32, b.1 as f32, t).round() as u8,
        lerp(a.2 as f32, b.2 as f32, t).round() as u8,
    )
}

fn blend_shape(from: RibbonShape, to: RibbonShape, morph: f32) -> RibbonShape {
    let t = 1. - (1. - morph.clamp(0., 1.)).powi(3);
    RibbonShape {
        c1x: lerp(from.c1x, to.c1x, t),
        c1y_base: lerp(from.c1y_base, to.c1y_base, t),
        c1y_span: lerp(from.c1y_span, to.c1y_span, t),
        c2x: lerp(from.c2x, to.c2x, t),
        c2y_base: lerp(from.c2y_base, to.c2y_base, t),
        c2y_span: lerp(from.c2y_span, to.c2y_span, t),
        mid_y_base: lerp(from.mid_y_base, to.mid_y_base, t),
        mid_y_span: lerp(from.mid_y_span, to.mid_y_span, t),
        c3x: lerp(from.c3x, to.c3x, t),
        c3y_base: lerp(from.c3y_base, to.c3y_base, t),
        c3y_span: lerp(from.c3y_span, to.c3y_span, t),
        c4x: lerp(from.c4x, to.c4x, t),
        c4y_base: lerp(from.c4y_base, to.c4y_base, t),
        c4y_span: lerp(from.c4y_span, to.c4y_span, t),
        wave_amp: lerp(from.wave_amp, to.wave_amp, t),
        wave_freq: lerp(from.wave_freq, to.wave_freq, t),
        palette: [
            lerp_rgb(from.palette[0], to.palette[0], t),
            lerp_rgb(from.palette[1], to.palette[1], t),
            lerp_rgb(from.palette[2], to.palette[2], t),
            lerp_rgb(from.palette[3], to.palette[3], t),
            lerp_rgb(from.palette[4], to.palette[4], t),
        ],
    }
}

fn draw_wave_frame(frame: &mut Pixmap, out: &mut Vec<u8>, s: RibbonShape, time: f32, morph: f32) {
    frame.fill(Color::TRANSPARENT);
    let mut pen = Paint::default();
    pen.anti_alias = true;
    let stroke = Stroke {
        width: 0.88,
        ..Stroke::default()
    };

    let pulse = (1. - morph.clamp(0., 1.)) * 12. * (morph * std::f32::consts::PI).sin();
    let strands = 40;
    let [c0, c1, c2, c3, c4] = s.palette;
    let shimmer = (time * 0.48).sin() * 0.05;
    let p1 = (0.20 + shimmer).clamp(0.06, 0.34);
    let p2 = (0.40 + shimmer).clamp(0.24, 0.50);
    let p4 = (0.68 - shimmer).clamp(0.56, 0.80);
    let p5 = (0.84 - shimmer).clamp(0.72, 0.94);

    for i in 0..strands {
        let u = i as f32 / (strands - 1) as f32;
        let phase = time * 1.85 + u * s.wave_freq * std::f32::consts::PI;
        let ripple_l = phase.sin() * (s.wave_amp + pulse);
        let ripple_r = (phase + 1.35).cos() * (s.wave_amp + pulse);
        let shift_x = (time * 0.9 + u * 2.5).sin() * 10.;

        let mut path = PathBuilder::new();
        path.move_to(0., 88. + (time * 1.1 + u * 2.).sin() * 3.5);
        path.cubic_to(
            s.c1x + shift_x,
            s.c1y_base + s.c1y_span * u + ripple_l,
            s.c2x - shift_x * 0.6,
            s.c2y_base + s.c2y_span * u - ripple_r * 0.9,
            267.,
            s.mid_y_base + s.mid_y_span * u + (time * 1.4).sin() * 2.5,
        );
        path.cubic_to(
            s.c3x + shift_x * 0.6,
            s.c3y_base + s.c3y_span * u + ripple_r,
            s.c4x - shift_x,
            s.c4y_base + s.c4y_span * u - ripple_l * 0.85,
            WAVE_W as f32,
            73. + (time * 1.1 + u * 2. + 1.0).cos() * 3.5,
        );

        let alpha = (38. + 150. * (u * std::f32::consts::PI).sin().powi(3)).min(225.) as u8;
        let stops = [
            (0.0, c0.0, c0.1, c0.2, 0),
            (p1, c0.0, c0.1, c0.2, alpha),
            (p2, c1.0, c1.1, c1.2, alpha),
            (0.52, c2.0, c2.1, c2.2, alpha),
            (p4, c3.0, c3.1, c3.2, alpha),
            (p5, c4.0, c4.1, c4.2, alpha),
            (1.0, c4.0, c4.1, c4.2, 0),
        ];
        pen.shader = LinearGradient::new(
            Point::from_xy(0., 0.),
            Point::from_xy(WAVE_W as f32, 0.),
            stops
                .map(|(t, r, g, b, a)| GradientStop::new(t, Color::from_rgba8(r, g, b, a)))
                .to_vec(),
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        if let Some(p) = path.finish() {
            frame.stroke_path(&p, &pen, &stroke, Transform::identity(), None);
        }
    }

    let need = (WAVE_W * WAVE_H * 4) as usize;
    out.clear();
    if out.capacity() < need {
        out.reserve(need - out.capacity());
    }
    for px in frame.pixels() {
        let a = px.alpha();
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            let c = px.demultiply();
            out.extend_from_slice(&[c.red(), c.green(), c.blue(), a]);
        }
    }
}

struct WaveStream {
    pixels: Pixels,
    active: Arc<AtomicBool>,
    target: Arc<AtomicUsize>,
    wake: Arc<(Mutex<bool>, Condvar)>,
}

fn wave_stream() -> &'static WaveStream {
    static STREAM: OnceLock<WaveStream> = OnceLock::new();
    STREAM.get_or_init(|| {
        let pixels = Pixels::new();
        let active = Arc::new(AtomicBool::new(false));
        let target = Arc::new(AtomicUsize::new(0));
        let wake = Arc::new((Mutex::new(false), Condvar::new()));

        // Seed frame 0 synchronously once so first paint is never blank.
        let mut init_pm = Pixmap::new(WAVE_W, WAVE_H).unwrap();
        let mut init_buf = Vec::with_capacity((WAVE_W * WAVE_H * 4) as usize);
        draw_wave_frame(&mut init_pm, &mut init_buf, SHAPES[0], 0.0, 1.0);
        pixels.set(WAVE_W, WAVE_H, init_buf);

        let bg_pixels = pixels.clone();
        let bg_active = Arc::clone(&active);
        let bg_target = Arc::clone(&target);
        let bg_wake = Arc::clone(&wake);
        let _ = std::thread::Builder::new()
            .name("rustdive-wave-anim".into())
            .spawn(move || {
                let mut pm = init_pm;
                let mut buf = Vec::with_capacity((WAVE_W * WAVE_H * 4) as usize);
                let mut time = 0.0_f32;
                let mut current_idx = 0_usize;
                let mut from_shape = SHAPES[0];
                let mut to_shape = SHAPES[0];
                let mut morph = 1.0_f32;
                let mut last = Instant::now();

                loop {
                    if !bg_active.load(Ordering::Acquire) {
                        let (lock, cv) = &*bg_wake;
                        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                        while !bg_active.load(Ordering::Acquire) {
                            *guard = false;
                            guard = cv.wait(guard).unwrap_or_else(|e| e.into_inner());
                        }
                        last = Instant::now();
                    }

                    let frame_start = Instant::now();
                    let dt = frame_start.duration_since(last).as_secs_f32().min(0.05);
                    last = frame_start;
                    time += dt;

                    let desired = bg_target.load(Ordering::Acquire) % SHAPES.len();
                    if desired != current_idx {
                        from_shape = blend_shape(from_shape, to_shape, morph);
                        to_shape = SHAPES[desired];
                        current_idx = desired;
                        morph = 0.0;
                    }
                    if morph < 1.0 {
                        morph = (morph + dt * 2.1).min(1.0);
                    }

                    let shape = blend_shape(from_shape, to_shape, morph);
                    draw_wave_frame(&mut pm, &mut buf, shape, time, morph);
                    // Zero-allocation double-buffer swap straight into Rune's GPU atlas!
                    buf = bg_pixels.replace(WAVE_W, WAVE_H, buf);

                    let spent = frame_start.elapsed();
                    if let Some(rest) = Duration::from_millis(16).checked_sub(spent) {
                        std::thread::sleep(rest);
                    }
                }
            });

        WaveStream {
            pixels,
            active,
            target,
            wake,
        }
    })
}

/// Enables/disables the background 60fps wave renderer (0% CPU when not on onboarding pages 0/1).
pub fn set_wave_active(on: bool) {
    let stream = wave_stream();
    let prev = stream.active.swap(on, Ordering::AcqRel);
    if on && !prev {
        let (lock, cv) = &*stream.wake;
        if let Ok(mut guard) = lock.lock() {
            *guard = true;
            cv.notify_one();
        }
    }
}

/// Smoothly morphs the live cubic-bezier wave into the given speech-model preset (0..5).
pub fn set_wave_preset(index: usize) {
    wave_stream().target.store(index % SHAPES.len(), Ordering::Release);
}

/// Zero-overhead `El` showing the live background-rendered 60fps rainbow wave + static core mark.
pub fn light_live(width: f32, reveal: f32) -> El {
    let w = width * (0.6 + 0.4 * reveal);
    let h = width / 3.5;
    let core_size = h * 0.92;
    let core_x = (w - core_size) * 0.5;
    let core_y = (h - core_size) * 0.5;

    el().size(w, h)
        .opacity(reveal)
        .child(el().size(w, h).pixels(&wave_stream().pixels))
        .child(
            el().pin(Some(core_x), Some(core_y), None, None)
                .size(core_size, core_size)
                .pixels(center_core_pixels()),
        )
}

pub fn signature(t: f32) -> El {
    static LETTERS: OnceLock<Pixels> = OnceLock::new();
    let letters = LETTERS.get_or_init(|| {
        let font = rustdive_cursor::typography::inter(false);
        let mut canvas = Pixmap::new(960, 192).unwrap();
        if let Some(font) = font {
            let word = "Welcome to";
            let size = 129.;
            let width: f32 = rustdive_cursor::typography::measure_text(word, size, Some(font));
            rustdive_cursor::typography::draw_text(
                &mut canvas,
                font,
                word,
                size,
                ((960. - width) / 2.) as i32,
                134,
                (246, 243, 249),
            );
        }
        pixels(canvas)
    });
    el().size(320., 64.).child(
        el().size(320. * t, 64.)
            .clip_rounded(0.1)
            .child(el().size(320., 64.).min_w(320.).pixels(letters)),
    )
}
