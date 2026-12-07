use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::ops::Range;

use fontdb::Database;
use krilla::color::rgb;
use krilla::geom::Point;
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::{FontRef, MetadataProvider};
use smallvec::SmallVec;
use usvg::tiny_skia_path::Transform;
use usvg::{FontOpticalSizing, FontVariation, PaintOrder};

use crate::util::{convert_fill, convert_stroke, UsvgTransformExt};
use crate::{path, ProcessContext};

/// Glyphs of one span that share a font and a linear transform, drawn as one text run.
// Patched: upstream draws every glyph as its own text object, which PDF viewers snap
// to whole pixels one glyph at a time.
struct Run {
    font: Font,
    base: Transform,
    text: String,
    glyphs: Vec<KrillaGlyph>,
    origins: Vec<(f32, f32)>,
}

fn same_linear(a: &Transform, b: &Transform) -> bool {
    a.sx == b.sx && a.ky == b.ky && a.kx == b.kx && a.sy == b.sy
}

fn runs(span: &usvg::layout::Span, process_context: &mut ProcessContext) -> Vec<Run> {
    let size = span.font_size.get();
    let mut out: Vec<Run> = Vec::new();
    for glyph in &span.positioned_glyphs {
        let Some(font) = process_context.fonts.retrieve(span, glyph.font) else {
            continue;
        };
        let upem = font.units_per_em();
        // The text transform contains the scale transform `font_size / upem`; krilla
        // applies the font size itself.
        let transform = glyph
            .transform()
            .pre_concat(Transform::from_scale(upem / size, upem / size));
        let joins = out
            .last()
            .is_some_and(|r| r.font == font && same_linear(&r.base, &transform));
        if !joins {
            out.push(Run {
                font: font.clone(),
                base: transform,
                text: String::new(),
                glyphs: Vec::new(),
                origins: Vec::new(),
            });
        }
        let run = out.last_mut().expect("run pushed above");
        let Some(inverse) = run.base.invert() else {
            out.pop();
            continue;
        };
        let mut origin = usvg::tiny_skia_path::Point::from_xy(transform.tx, transform.ty);
        inverse.map_point(&mut origin);
        let start = run.text.len();
        run.text.push_str(&glyph.text);
        run.glyphs.push(KrillaGlyph::new(
            GlyphId::new(glyph.id.0 as u32),
            0.0,
            0.0,
            origin.y / size,
            0.0,
            Range { start, end: run.text.len() },
            None,
        ));
        run.origins.push((origin.x, origin.y));
    }
    for run in &mut out {
        let n = run.glyphs.len();
        for i in 0..n.saturating_sub(1) {
            run.glyphs[i].x_advance = (run.origins[i + 1].0 - run.origins[i].0) / size;
        }
        for g in &mut run.glyphs {
            g.y_offset = -g.y_offset;
        }
    }
    out
}

fn draw_run(
    surface: &mut Surface,
    span: &usvg::layout::Span,
    run: &Run,
    fill: Option<Fill>,
    stroke: Option<Stroke>,
    embed_text: bool,
) {
    surface.set_fill(fill);
    surface.set_stroke(stroke);
    surface.draw_glyphs(
        Point::from_xy(run.origins[0].0, 0.0),
        &run.glyphs,
        run.font.clone(),
        &run.text,
        span.font_size.get(),
        !embed_text,
    );
}

/// Render a text into a surface.
pub(crate) fn render(
    text: &usvg::Text,
    surface: &mut Surface,
    process_context: &mut ProcessContext,
) {
    for span in text.layouted() {
        if !span.visible {
            continue;
        }

        if let Some(overline) = &span.overline {
            path::render(overline, surface, process_context);
        }

        if let Some(underline) = &span.underline {
            path::render(underline, surface, process_context);
        }

        for run in runs(span, process_context) {
            let Some(inverted) = run.base.invert() else {
                continue;
            };

            // The paint must not follow the glyph transform; see `convert_paint`.
            let fill = span
                .fill
                .as_ref()
                .map(|f| convert_fill(f, surface.stream_builder(), process_context, inverted));

            let stroke = span
                .stroke
                .as_ref()
                .map(|s| convert_stroke(s, surface.stream_builder(), process_context, inverted));

            let embed = process_context.svg_settings.embed_text;
            surface.push_transform(&run.base.to_krilla());

            if fill.is_none() && stroke.is_none() {
                // Emulate invisible glyphs by drawing them with an opacity of zero.
                let clear = Fill {
                    paint: rgb::Color::new(0, 0, 0).into(),
                    opacity: NormalizedF32::ZERO,
                    rule: Default::default(),
                };
                draw_run(surface, span, &run, Some(clear), None, embed);
            } else if matches!(span.paint_order, PaintOrder::FillAndStroke)
                || fill.is_none()
                || stroke.is_none()
            {
                draw_run(surface, span, &run, fill, stroke, embed);
            } else {
                // Stroke outlined first so the text is not embedded twice.
                draw_run(surface, span, &run, None, stroke, false);
                draw_run(surface, span, &run, fill, None, embed);
            }

            surface.pop();
        }

        if let Some(line_through) = &span.line_through {
            path::render(line_through, surface, process_context);
        }
    }
}

/// Manages the krilla fonts used by an SVG.
pub(crate) struct Fonts<'a> {
    db: &'a mut Database,
    fonts: HashMap<FontInstance, Option<Font>>,
    supported_axes: HashMap<fontdb::ID, SmallVec<[[u8; 4]; 2]>>,
}

/// Identifies a font at specific variation coordinates.
type FontInstance = (fontdb::ID, FontVariations);
type FontVariations = SmallVec<[FontVariation; 2]>;

impl<'a> Fonts<'a> {
    pub(crate) fn new(db: &'a mut Database) -> Self {
        Self {
            db,
            fonts: HashMap::new(),
            supported_axes: HashMap::new(),
        }
    }

    /// Retrieves the font identified by `id` from the cache or loads it.
    fn retrieve(&mut self, span: &usvg::layout::Span, id: fontdb::ID) -> Option<Font> {
        let variations = self.resolve_variations(span, id);
        match self.fonts.entry((id, variations)) {
            Entry::Occupied(entry) => entry.get().clone(),
            Entry::Vacant(entry) => {
                let font = if let Some((font_data, index)) =
                    unsafe { self.db.make_shared_face_data(id) }
                {
                    let variations = &entry.key().1;
                    let coords: SmallVec<[_; 2]> = variations
                        .iter()
                        .map(|var| (krilla::text::Tag::new(&var.tag), var.value))
                        .collect();
                    Font::new_variable(font_data.into(), index, &coords)
                } else {
                    None
                };

                entry.insert(font.clone());
                font
            }
        }
    }

    /// Resolves which variations are applicable for the given font (filtering out undefined axis
    /// values and taking into account optical sizing).
    fn resolve_variations(&mut self, span: &usvg::layout::Span, id: fontdb::ID) -> FontVariations {
        let supported_axes = self.supported_axes.entry(id).or_insert_with(|| {
            self.db
                .with_face_data(id, |data, index| {
                    FontRef::from_index(data, index)
                        .into_iter()
                        .flat_map(|font| font.axes().iter())
                        .map(|axis| axis.tag().to_be_bytes())
                        .collect()
                })
                .unwrap_or_default()
        });
        let is_supported = |tag| supported_axes.contains(tag);

        let mut variations: FontVariations = span
            .variations
            .iter()
            .filter(|var| is_supported(&var.tag))
            .copied()
            .collect();

        // Set the font size for optical sizing if desired, supported, and not manually set.
        const OPSZ: &[u8; 4] = b"opsz";
        if span.font_optical_sizing == FontOpticalSizing::Auto
            && is_supported(OPSZ)
            && !variations.iter().any(|v| v.tag == *OPSZ)
        {
            variations.push(FontVariation {
                tag: *OPSZ,
                value: span.font_size.get(),
            });
        }

        variations
    }
}
