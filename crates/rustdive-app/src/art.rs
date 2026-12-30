//! Original Rune artwork with live-animated Gemini-style morphing rainbow ribbon.
use rune::{El, Pixels, el};
use std::sync::OnceLock;
use tiny_skia::{
    Color, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode, Stroke,
    Transform,
};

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

#[derive(Clone, Copy)]
struct RibbonShape {
    // Bezier geometry parameters (in 700x200 space)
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
        c1x: 140., c1y_base: 65., c1y_span: 88.,
        c2x: 208., c2y_base: 245., c2y_span: -255.,
        mid_y_base: 112., mid_y_span: -22.,
        c3x: 485., c3y_base: -52., c3y_span: 239.,
        c4x: 525., c4y_base: 168., c4y_span: -72.,
        wave_amp: 14., wave_freq: 2.2,
        palette: [(169, 115, 251), (255, 157, 197), (255, 205, 146), (241, 140, 193), (120, 231, 206)],
    },
    // 1: GigaAM — high-arc double-helix bloom
    RibbonShape {
        c1x: 115., c1y_base: 165., c1y_span: -145.,
        c2x: 245., c2y_base: -35., c2y_span: 255.,
        mid_y_base: 92., mid_y_span: 20.,
        c3x: 455., c3y_base: 235., c3y_span: -255.,
        c4x: 580., c4y_base: 30., c4y_span: 140.,
        wave_amp: 18., wave_freq: 3.1,
        palette: [(99, 102, 241), (56, 189, 248), (192, 132, 252), (244, 114, 182), (45, 212, 191)],
    },
    // 2: Qwen3-ASR — wide ocean swell
    RibbonShape {
        c1x: 175., c1y_base: 25., c1y_span: 155.,
        c2x: 265., c2y_base: 210., c2y_span: -190.,
        mid_y_base: 105., mid_y_span: -10.,
        c3x: 430., c3y_base: 10., c3y_span: 185.,
        c4x: 545., c4y_base: 195., c4y_span: -155.,
        wave_amp: 16., wave_freq: 1.7,
        palette: [(59, 130, 246), (34, 211, 238), (52, 211, 153), (129, 140, 248), (192, 132, 252)],
    },
    // 3: Whisper Urdu — calligraphic golden-rose twist
    RibbonShape {
        c1x: 155., c1y_base: 185., c1y_span: -175.,
        c2x: 195., c2y_base: 15., c2y_span: 195.,
        mid_y_base: 84., mid_y_span: 36.,
        c3x: 505., c3y_base: 195., c3y_span: -200.,
        c4x: 555., c4y_base: 18., c4y_span: 165.,
        wave_amp: 15., wave_freq: 2.7,
        palette: [(236, 72, 153), (251, 146, 60), (250, 204, 21), (244, 114, 182), (168, 85, 247)],
    },
    // 4: Parakeet Ultra — radiant harmonic fan
    RibbonShape {
        c1x: 105., c1y_base: 10., c1y_span: 190.,
        c2x: 275., c2y_base: 260., c2y_span: -275.,
        mid_y_base: 100., mid_y_span: 0.,
        c3x: 425., c3y_base: -60., c3y_span: 275.,
        c4x: 595., c4y_base: 190., c4y_span: -180.,
        wave_amp: 20., wave_freq: 3.6,
        palette: [(34, 211, 238), (43, 92, 253), (139, 92, 246), (236, 72, 153), (52, 211, 153)],
    },
];

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    (
        lerp(a.0 as f32, b.0 as f32, t).round() as u8,
        lerp(a.1 as f32, b.1 as f32, t).round() as u8,
        lerp(a.2 as f32, b.2 as f32, t).round() as u8,
    )
}

fn blend_shape(from: usize, to: usize, morph: f32) -> RibbonShape {
    let a = SHAPES[from % SHAPES.len()];
    let b = SHAPES[to % SHAPES.len()];
    let t = 1. - (1. - morph.clamp(0., 1.)).powi(3);
    RibbonShape {
        c1x: lerp(a.c1x, b.c1x, t),
        c1y_base: lerp(a.c1y_base, b.c1y_base, t),
        c1y_span: lerp(a.c1y_span, b.c1y_span, t),
        c2x: lerp(a.c2x, b.c2x, t),
        c2y_base: lerp(a.c2y_base, b.c2y_base, t),
        c2y_span: lerp(a.c2y_span, b.c2y_span, t),
        mid_y_base: lerp(a.mid_y_base, b.mid_y_base, t),
        mid_y_span: lerp(a.mid_y_span, b.mid_y_span, t),
        c3x: lerp(a.c3x, b.c3x, t),
        c3y_base: lerp(a.c3y_base, b.c3y_base, t),
        c3y_span: lerp(a.c3y_span, b.c3y_span, t),
        c4x: lerp(a.c4x, b.c4x, t),
        c4y_base: lerp(a.c4y_base, b.c4y_base, t),
        c4y_span: lerp(a.c4y_span, b.c4y_span, t),
        wave_amp: lerp(a.wave_amp, b.wave_amp, t),
        wave_freq: lerp(a.wave_freq, b.wave_freq, t),
        palette: [
            lerp_rgb(a.palette[0], b.palette[0], t),
            lerp_rgb(a.palette[1], b.palette[1], t),
            lerp_rgb(a.palette[2], b.palette[2], t),
            lerp_rgb(a.palette[3], b.palette[3], t),
            lerp_rgb(a.palette[4], b.palette[4], t),
        ],
    }
}

/// Live-animated Gemini-style rainbow wave that ripples continuously and morphs on model taps.
pub fn light_animated(
    width: f32,
    reveal: f32,
    time: f32,
    preset_from: usize,
    preset_to: usize,
    morph: f32,
) -> El {
    let s = blend_shape(preset_from, preset_to, morph);
    let mut frame = Pixmap::new(700, 200).unwrap();
    let mut pen = Paint::default();
    pen.anti_alias = true;

    let pulse = (1. - morph.clamp(0., 1.)) * 14. * (morph * std::f32::consts::PI).sin();
    let strands = 42;
    for i in 0..strands {
        let u = i as f32 / (strands - 1) as f32;
        let phase = time * 1.8 + u * s.wave_freq * std::f32::consts::PI;
        let ripple_l = phase.sin() * (s.wave_amp + pulse);
        let ripple_r = (phase + 1.35).cos() * (s.wave_amp + pulse);
        let shift_x = (time * 0.9 + u * 2.5).sin() * 12.;

        let mut path = PathBuilder::new();
        path.move_to(0., 110. + (time * 1.1 + u * 2.).sin() * 4.);
        path.cubic_to(
            s.c1x + shift_x,
            s.c1y_base + s.c1y_span * u + ripple_l,
            s.c2x - shift_x * 0.6,
            s.c2y_base + s.c2y_span * u - ripple_r * 0.9,
            334.,
            s.mid_y_base + s.mid_y_span * u + (time * 1.4).sin() * 3.,
        );
        path.cubic_to(
            s.c3x + shift_x * 0.6,
            s.c3y_base + s.c3y_span * u + ripple_r,
            s.c4x - shift_x,
            s.c4y_base + s.c4y_span * u - ripple_l * 0.85,
            700.,
            91. + (time * 1.1 + u * 2. + 1.0).cos() * 4.,
        );

        let alpha = (38. + 148. * (u * std::f32::consts::PI).sin().powi(3)).min(220.) as u8;
        let [c0, c1, c2, c3, c4] = s.palette;
        let shimmer = (time * 0.45).sin() * 0.05;
        let stops = [
            (0.0, c0.0, c0.1, c0.2, 0),
            ((0.20 + shimmer).clamp(0.05, 0.35), c0.0, c0.1, c0.2, alpha),
            ((0.40 + shimmer).clamp(0.25, 0.52), c1.0, c1.1, c1.2, alpha),
            (0.52, c2.0, c2.1, c2.2, alpha),
            ((0.68 - shimmer).clamp(0.55, 0.80), c3.0, c3.1, c3.2, alpha),
            ((0.84 - shimmer).clamp(0.72, 0.95), c4.0, c4.1, c4.2, alpha),
            (1.0, c4.0, c4.1, c4.2, 0),
        ];
        pen.shader = LinearGradient::new(
            Point::from_xy(0., 0.),
            Point::from_xy(700., 0.),
            stops
                .map(|(t, r, g, b, a)| GradientStop::new(t, Color::from_rgba8(r, g, b, a)))
                .to_vec(),
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        let path = path.finish().unwrap();
        frame.stroke_path(
            &path,
            &pen,
            &Stroke {
                width: 0.95,
                ..Stroke::default()
            },
            Transform::identity(),
            None,
        );
    }

    // Soft dark core behind the RustDive mark
    for radius in (18..82).rev().step_by(2) {
        pen.set_color(Color::from_rgba8(8, 8, 10, 22));
        frame.fill_path(
            &PathBuilder::from_circle(350., 100., radius as f32).unwrap(),
            &pen,
            tiny_skia::FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    let mark = cursor_pixmap();
    let bob = (time * 2.1).sin() * 2.0;
    frame.draw_pixmap(
        0,
        0,
        mark.as_ref(),
        &tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Bicubic,
            ..Default::default()
        },
        Transform::from_row(0.8, 0., 0., 0.8, 320., 66. + bob),
        None,
    );
    let picture = pixels(frame);
    el().size(width * (0.6 + 0.4 * reveal), width / 3.5)
        .pixels(&picture)
        .opacity(reveal)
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
