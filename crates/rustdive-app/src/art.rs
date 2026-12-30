//! Original, GPU-cached Rune artwork.
//! All 5 Gemini-style ribbon presets are rasterized once and cached as stable `Pixels` textures
//! so `view()` does zero per-frame CPU rasterization or GPU texture uploads (silky 60fps).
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
        palette: [(169, 115, 251), (255, 157, 197), (255, 205, 146), (241, 140, 193), (120, 231, 206)],
    },
    // 1: GigaAM — high-arc double-helix bloom
    RibbonShape {
        c1x: 115., c1y_base: 165., c1y_span: -145.,
        c2x: 245., c2y_base: -35., c2y_span: 255.,
        mid_y_base: 92., mid_y_span: 20.,
        c3x: 455., c3y_base: 235., c3y_span: -255.,
        c4x: 580., c4y_base: 30., c4y_span: 140.,
        palette: [(99, 102, 241), (56, 189, 248), (192, 132, 252), (244, 114, 182), (45, 212, 191)],
    },
    // 2: Qwen3-ASR — wide ocean swell
    RibbonShape {
        c1x: 175., c1y_base: 25., c1y_span: 155.,
        c2x: 265., c2y_base: 210., c2y_span: -190.,
        mid_y_base: 105., mid_y_span: -10.,
        c3x: 430., c3y_base: 10., c3y_span: 185.,
        c4x: 545., c4y_base: 195., c4y_span: -155.,
        palette: [(59, 130, 246), (34, 211, 238), (52, 211, 153), (129, 140, 248), (192, 132, 252)],
    },
    // 3: Whisper Urdu — calligraphic golden-rose twist
    RibbonShape {
        c1x: 155., c1y_base: 185., c1y_span: -175.,
        c2x: 195., c2y_base: 15., c2y_span: 195.,
        mid_y_base: 84., mid_y_span: 36.,
        c3x: 505., c3y_base: 195., c3y_span: -200.,
        c4x: 555., c4y_base: 18., c4y_span: 165.,
        palette: [(236, 72, 153), (251, 146, 60), (250, 204, 21), (244, 114, 182), (168, 85, 247)],
    },
    // 4: Parakeet Ultra — radiant harmonic fan
    RibbonShape {
        c1x: 105., c1y_base: 10., c1y_span: 190.,
        c2x: 275., c2y_base: 260., c2y_span: -275.,
        mid_y_base: 100., mid_y_span: 0.,
        c3x: 425., c3y_base: -60., c3y_span: 275.,
        c4x: 595., c4y_base: 190., c4y_span: -180.,
        palette: [(34, 211, 238), (43, 92, 253), (139, 92, 246), (236, 72, 153), (52, 211, 153)],
    },
];

fn render_preset(shape: RibbonShape) -> Pixels {
    let mut frame = Pixmap::new(700, 200).unwrap();
    let mut pen = Paint::default();
    pen.anti_alias = true;

    let strands = 48;
    for i in 0..strands {
        let u = i as f32 / (strands - 1) as f32;
        let mut path = PathBuilder::new();
        path.move_to(0., 110.);
        path.cubic_to(
            shape.c1x,
            shape.c1y_base + shape.c1y_span * u,
            shape.c2x,
            shape.c2y_base + shape.c2y_span * u,
            334.,
            shape.mid_y_base + shape.mid_y_span * u,
        );
        path.cubic_to(
            shape.c3x,
            shape.c3y_base + shape.c3y_span * u,
            shape.c4x,
            shape.c4y_base + shape.c4y_span * u,
            700.,
            91.,
        );

        let alpha = (38. + 148. * (u * std::f32::consts::PI).sin().powi(3)).min(220.) as u8;
        let [c0, c1, c2, c3, c4] = shape.palette;
        let stops = [
            (0.0, c0.0, c0.1, c0.2, 0),
            (0.22, c0.0, c0.1, c0.2, alpha),
            (0.42, c1.0, c1.1, c1.2, alpha),
            (0.54, c2.0, c2.1, c2.2, alpha),
            (0.68, c3.0, c3.1, c3.2, alpha),
            (0.84, c4.0, c4.1, c4.2, alpha),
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
                width: 0.9,
                ..Stroke::default()
            },
            Transform::identity(),
            None,
        );
    }

    // Soft dark core behind the RustDive mark
    for radius in (18..82).rev().step_by(3) {
        pen.set_color(Color::from_rgba8(8, 8, 10, 26));
        frame.fill_path(
            &PathBuilder::from_circle(350., 100., radius as f32).unwrap(),
            &pen,
            tiny_skia::FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    let mark = cursor_pixmap();
    frame.draw_pixmap(
        0,
        0,
        mark.as_ref(),
        &tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Bicubic,
            ..Default::default()
        },
        Transform::from_row(0.8, 0., 0., 0.8, 320., 66.),
        None,
    );
    pixels(frame)
}

fn preset_pixels(index: usize) -> &'static Pixels {
    static CACHE: [OnceLock<Pixels>; 5] = [
        OnceLock::new(),
        OnceLock::new(),
        OnceLock::new(),
        OnceLock::new(),
        OnceLock::new(),
    ];
    let idx = index % SHAPES.len();
    CACHE[idx].get_or_init(|| render_preset(SHAPES[idx]))
}

/// GPU-composited Gemini-style rainbow wave: zero per-frame CPU rasterization, silky 60fps
/// breathing + smooth crossfade & scale morph whenever the user taps a speech model.
pub fn light_animated(
    width: f32,
    reveal: f32,
    time: f32,
    preset_from: usize,
    preset_to: usize,
    morph: f32,
) -> El {
    let t = 1. - (1. - morph.clamp(0., 1.)).powi(3);
    let breathe = 1.0 + 0.025 * (time * 1.9).sin();
    let w = width * (0.6 + 0.4 * reveal);
    let h = width / 3.5;

    let mut stage = el().size(w, h).opacity(reveal);

    if t < 0.999 && preset_from != preset_to {
        let out_scale = 1.0 + 0.06 * t;
        let out_w = w * out_scale;
        let out_h = h * out_scale;
        let out_dx = (w - out_w) * 0.5;
        let out_dy = (h - out_h) * 0.5;
        stage = stage.child(
            el().pin(Some(out_dx), Some(out_dy), None, None)
                .size(out_w, out_h)
                .pixels(preset_pixels(preset_from))
                .opacity((1. - t).powf(1.2)),
        );
    }

    let in_scale = breathe * (0.94 + 0.06 * t);
    let in_w = w * in_scale;
    let in_h = h * in_scale;
    let in_dx = (w - in_w) * 0.5;
    let in_dy = (h - in_h) * 0.5;
    stage.child(
        el().pin(Some(in_dx), Some(in_dy), None, None)
            .size(in_w, in_h)
            .pixels(preset_pixels(preset_to))
            .opacity(if preset_from == preset_to { 1. } else { t }),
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
