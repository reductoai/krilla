use krilla::geom::{Rect, Size};
use krilla::image::Image;
use krilla::paint::FillRule;
use krilla::surface::Surface;
use usvg::ImageKind;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::util::RectExt;
use crate::{group, ProcessContext};

type Encoded = HashMap<usize, Vec<(Arc<Vec<u8>>, Option<Image>)>>;

thread_local! {
    // Patched: an image drawn again (a later PDF of the same bytes, in any tree) reuses its encoding.
    static ENCODED: RefCell<Encoded> = RefCell::default();
}

/// Drops the encoded images of bytes no tree holds any more.
pub fn release_images() {
    ENCODED.with(|e| {
        e.borrow_mut().retain(|_, list| {
            list.retain(|(bytes, _)| Arc::strong_count(bytes) > 1);
            !list.is_empty()
        })
    });
}

fn encoded(bytes: &Arc<Vec<u8>>, make: fn(krilla::Data) -> Option<Image>) -> Option<Image> {
    let same = |b: &Arc<Vec<u8>>| Arc::ptr_eq(b, bytes) || **b == **bytes;
    let hit = ENCODED.with(|e| {
        let mut e = e.borrow_mut();
        let list = e.get_mut(&bytes.len())?;
        let at = list.iter().position(|(b, _)| same(b))?;
        // The newest bytes stand for the entry, so it lives as long as the tree that drew it.
        list[at].0 = bytes.clone();
        Some(list[at].1.clone())
    });
    if let Some(image) = hit {
        return image;
    }
    let image = make(bytes.clone().into());
    ENCODED.with(|e| e.borrow_mut().entry(bytes.len()).or_default().push((bytes.clone(), image.clone())));
    image
}

/// Render an image into a surface.
///
/// Returns `None` if the image could not be rendered.
pub(crate) fn render(
    image: &usvg::Image,
    surface: &mut Surface,
    process_context: &mut ProcessContext,
) -> Option<()> {
    if !image.is_visible() {
        return Some(());
    }

    let size = Size::from_wh(image.size().width(), image.size().height()).unwrap();

    match image.kind() {
        ImageKind::JPEG(d) => {
            let image = encoded(d, |d| Image::from_jpeg(d, false).ok())?;
            surface.draw_image(image, size);
        }
        ImageKind::PNG(d) => {
            let image = encoded(d, |d| Image::from_png(d, false).ok())?;
            surface.draw_image(image, size);
        }
        ImageKind::GIF(d) => {
            let image = encoded(d, |d| Image::from_gif(d, false).ok())?;
            surface.draw_image(image, size);
        }
        ImageKind::WEBP(d) => {
            let image = Image::from_webp(d.clone().into(), false).ok()?;
            surface.draw_image(image, size);
        }
        ImageKind::SVG(t) => {
            let clip_path =
                Rect::from_xywh(0.0, 0.0, t.size().width(), t.size().height())?.to_clip_path();
            surface.push_clip_path(&clip_path, &FillRule::NonZero);
            group::render(t.root(), surface, process_context);
            surface.pop();
        }
    }

    Some(())
}
