//! Repros for the patches in this fork; see patches/README.md.

use std::sync::Arc;

use krilla::configure::{ConfigurationBuilder, PdfVersion};
use krilla::geom::{PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::metadata::Metadata;
use krilla::paint::Fill;
use krilla::tagging::{
    Artifact, ArtifactType, ContentTag, ListNumbering, SpanTag, Tag, TagGroup, TagTree,
};
use krilla::text::{Font, GlyphId, KrillaGlyph, TextDirection};
use krilla::{Document, SerializeSettings};
use krilla_svg::{SurfaceExt, SvgSettings};

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts");

fn settings(pdf20: bool, every: bool) -> SerializeSettings {
    let mut b = ConfigurationBuilder::new();
    if pdf20 {
        b = b.with_version(PdfVersion::Pdf20);
    }
    #[allow(unused_mut)]
    let mut s = SerializeSettings {
        pretty: true,
        ascii_compatible: true,
        compress_content_streams: false,
        configuration: b.finish().unwrap(),
        ..Default::default()
    };
    #[cfg(feature = "fork")]
    {
        s.map_every_glyph = every;
    }
    let _ = every;
    s
}

fn font(name: &str) -> Font {
    let path = if name.starts_with('/') {
        name.to_string()
    } else {
        format!("{ASSETS}/{name}")
    };
    Font::new(Arc::new(std::fs::read(path).unwrap()).into(), 0).unwrap()
}

/// An RGBA PNG of noise, `side` pixels square.
fn noise_png(side: u32) -> Vec<u8> {
    let mut seed = 0x2545_f491u32;
    let px: Vec<u8> = (0..side * side * 4)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        })
        .collect();
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, side, side);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    enc.write_header().unwrap().write_image_data(&px).unwrap();
    out
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() {
                T[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}

fn show(pdf: Vec<u8>, keys: &[&str]) {
    let text = String::from_utf8_lossy(&pdf);
    for line in text.lines() {
        if keys.iter().any(|k| line.contains(k)) {
            println!("  {}", line.trim());
        }
    }
}

fn rect_doc(t: Transform) -> Vec<u8> {
    let mut d = Document::new_with(settings(false, false));
    let mut p = d.start_page();
    let mut s = p.surface();
    s.push_transform(&t);
    s.set_fill(Some(Fill::default()));
    let mut pb = PathBuilder::new();
    pb.push_rect(Rect::from_xywh(10.0, 20.0, 30.0, 40.0).unwrap());
    s.draw_path(&pb.finish().unwrap());
    s.pop();
    s.finish();
    p.finish();
    d.finish().unwrap()
}

/// Two glyphs that both claim the whole of "text", as a caller that tags a run does.
fn run_doc(text: &str, every: bool) -> Vec<u8> {
    let mut d = Document::new_with(settings(false, every));
    let mut p = d.start_page();
    let mut s = p.surface();
    let glyphs: Vec<KrillaGlyph> = [68u32, 69]
        .iter()
        .map(|&g| KrillaGlyph::new(GlyphId::new(g), 0.6, 0.0, 0.0, 0.0, 0..text.len(), None))
        .collect();
    s.draw_glyphs(
        Point::from_xy(10.0, 50.0),
        &glyphs,
        font("NotoSans-Regular.ttf"),
        text,
        12.0,
        false,
    );
    s.finish();
    p.finish();
    d.finish().unwrap()
}

fn tagged(pdf20: bool, tag: impl Into<krilla::tagging::TagKind>) -> Vec<u8> {
    let mut d = Document::new_with(settings(pdf20, false));
    let mut p = d.start_page();
    let mut s = p.surface();
    let id = s.start_tagged(ContentTag::Span(SpanTag::empty()));
    s.draw_text(
        Point::from_xy(10.0, 50.0),
        font("NotoSans-Regular.ttf"),
        12.0,
        "a",
        false,
        TextDirection::Auto,
    );
    s.end_tagged();
    s.finish();
    p.finish();
    let mut tree = TagTree::new();
    let mut g = TagGroup::new(tag);
    g.push(id);
    tree.push(g);
    d.set_tag_tree(tree);
    d.finish().unwrap()
}

fn svg_doc(svg: &str, times: usize) -> Vec<u8> {
    let mut opt = usvg::Options::default();
    opt.fontdb_mut().load_fonts_dir(ASSETS);
    opt.font_family = "Noto Sans".into();
    let tree = usvg::Tree::from_str(svg, &opt).unwrap();
    let mut d = Document::new_with(settings(false, false));
    for _ in 0..times {
        let mut p = d.start_page();
        let mut s = p.surface();
        s.draw_svg(
            &tree,
            Size::from_wh(tree.size().width(), tree.size().height()).unwrap(),
            SvgSettings::default(),
        );
        s.finish();
        p.finish();
    }
    d.finish().unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
    match arg(1).as_str() {
        "drop" => {
            let r = std::panic::catch_unwind(|| {
                let mut d = Document::new();
                let mut p = d.start_page();
                let mut s = p.surface();
                s.push_transform(&Transform::from_scale(2.0, 2.0));
                panic!("the caller panics with a push open");
            });
            println!("  caught: {}", r.is_err());
        }
        "nan" => {
            let n = rect_doc(Transform::from_row(f32::NAN, 0.0, 0.0, 1.0, 0.0, 0.0)).len();
            println!("  finished, {} bytes", n);
        }
        "png" => {
            let data = noise_png(64);
            let cut = data[..data.len() * 2 / 3].to_vec();
            match Image::from_png(Arc::new(cut).into(), false) {
                Err(e) => println!("  from_png: Err({e:?})"),
                Ok(img) => {
                    println!("  from_png: Ok");
                    let mut d = Document::new();
                    let mut p = d.start_page();
                    let mut s = p.surface();
                    s.draw_image(img, Size::from_wh(50.0, 50.0).unwrap());
                    s.finish();
                    p.finish();
                    let e = d.finish().map(|v| v.len()).map_err(|e| format!("{e:?}"));
                    println!(
                        "  finish: {}",
                        format!("{e:?}").chars().take(90).collect::<String>()
                    );
                }
            }
        }
        "alpha" => {
            let data: krilla::Data = Arc::new(noise_png(4000)).into();
            let t = std::time::Instant::now();
            let mut d = Document::new();
            let mut p = d.start_page();
            let mut s = p.surface();
            s.draw_image(
                Image::from_png(data, false).unwrap(),
                Size::from_wh(50.0, 50.0).unwrap(),
            );
            s.finish();
            p.finish();
            let pdf = d.finish().unwrap();
            let sum = pdf
                .iter()
                .fold(0u64, |a, &b| a.wrapping_mul(31).wrapping_add(b as u64));
            println!("  {} bytes, checksum {sum:x}, {:?}", pdf.len(), t.elapsed());
        }
        "rect" => {
            for back in [false, true] {
                println!(" returns to its start with a line: {back}");
                let mut d = Document::new_with(settings(false, false));
                let mut p = d.start_page();
                let mut s = p.surface();
                s.set_fill(Some(Fill::default()));
                let mut pb = PathBuilder::new();
                pb.move_to(10.0, 20.0);
                pb.line_to(40.0, 20.0);
                pb.line_to(40.0, 60.0);
                pb.line_to(10.0, 60.0);
                if back {
                    pb.line_to(10.0, 20.0);
                }
                pb.close();
                s.draw_path(&pb.finish().unwrap());
                s.finish();
                p.finish();
                show(d.finish().unwrap(), &[" re", " m", " l"]);
            }
        }
        "artifact" => {
            let mut d = Document::new_with(settings(false, false));
            let mut p = d.start_page();
            let mut s = p.surface();
            s.start_tagged(ContentTag::Artifact(Artifact::with_kind(
                ArtifactType::Other,
            )));
            s.end_tagged();
            s.set_fill(Some(Fill::default()));
            let mut pb = PathBuilder::new();
            pb.move_to(0.0, 0.0);
            pb.line_to(5.0, 9.0);
            pb.line_to(9.0, 0.0);
            pb.close();
            s.draw_path(&pb.finish().unwrap());
            s.finish();
            p.finish();
            d.set_tag_tree(TagTree::new());
            show(d.finish().unwrap(), &["BMC", "EMC", "BDC"]);
        }
        "note" => show(tagged(true, Tag::Note), &["/S /", "/NS ", "iso.org"]),
        "note17" => show(tagged(false, Tag::Note), &["/S /", "/NS ", "iso.org"]),
        #[cfg(feature = "fork")]
        "list" => show(
            tagged(true, Tag::L(ListNumbering::Ordered)),
            &["ListNumbering"],
        ),
        #[cfg(not(feature = "fork"))]
        "list" => show(
            tagged(true, Tag::L(ListNumbering::None)),
            &["ListNumbering"],
        ),
        "pdfua" => {
            let mut s = settings(true, false);
            s.xmp_metadata = true;
            let mut d = Document::new_with(s);
            d.start_page().finish();
            #[allow(unused_mut)]
            let mut m = Metadata::new().title("A title".into());
            #[cfg(feature = "fork")]
            {
                m = m.pdfua(2, 2024);
            }
            d.set_metadata(m);
            let pdf = d.finish().unwrap();
            let text = String::from_utf8_lossy(&pdf);
            for key in ["<pdfuaid:part>", "<pdfuaid:rev>"] {
                let value = text.split(key).nth(1).and_then(|t| t.split('<').next());
                println!("  {key} {value:?}");
            }
            show(pdf, &["DisplayDocTitle"]);
        }
        "run" => {
            for every in [false, true] {
                println!(" map_every_glyph={every}");
                show(
                    run_doc("ab", every),
                    &[
                        "beginbfchar",
                        "endbfchar",
                        "> <",
                        "ActualText",
                        " Tj",
                        " TJ",
                    ],
                );
            }
        }
        "pua" => {
            for every in [false, true] {
                println!(" map_every_glyph={every}");
                show(run_doc("\u{f0b7}a", every), &["ActualText"]);
            }
        }
        "svgtext" => {
            let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="40"><text x="10" y="25" font-family="Noto Sans" font-size="16">Hello</text></svg>"#;
            let pdf = svg_doc(svg, 1);
            let text = String::from_utf8_lossy(&pdf);
            println!(
                "  BT count: {}",
                text.lines().filter(|l| l.trim() == "BT").count()
            );
            show(pdf, &[" Tj", " TJ", " Tm"]);
        }
        "svgimage" => {
            let b64 = base64(&noise_png(2000));
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="100" height="100"><image width="100" height="100" xlink:href="data:image/png;base64,{b64}"/></svg>"#
            );
            let t = std::time::Instant::now();
            let mut total = 0;
            for _ in 0..20 {
                total += svg_doc(&svg, 1).len();
            }
            println!(
                "  20 PDFs of one 2000 x 2000 image, {total} bytes, {:?}",
                t.elapsed()
            );
        }
        "emoji" => {
            let mut d = Document::new_with(settings(false, false));
            let mut p = d.start_page();
            let mut s = p.surface();
            s.draw_text(
                Point::from_xy(10.0, 50.0),
                font(&arg(2)),
                20.0,
                &arg(3),
                false,
                TextDirection::Auto,
            );
            s.finish();
            p.finish();
            show(
                d.finish().unwrap(),
                &[" cm", " Do", " rg", " scn", " sh", "/Subtype /Type3"],
            );
        }
        other => panic!("unknown repro {other}"),
    }
}
