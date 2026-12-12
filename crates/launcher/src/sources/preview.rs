//! Produce a small, inert preview from the same verified bytes used for actions.
use super::{Match, media};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;

#[derive(Serialize, Debug)]
#[serde(untagged)]
pub enum Preview {
    Text { start: usize, lines: Vec<String> },
    Image { src: String, pages: usize },
}

impl Match {
    pub fn preview(&self, line: Option<i64>, page: usize) -> Result<Preview, &'static str> {
        let bytes = self
            .verified()
            .ok_or("Source changed. Refresh files to continue.")?;
        if media(&self.path) {
            let pdf = self.path.extension().unwrap().eq_ignore_ascii_case("pdf");
            let (png, pages) = if pdf {
                render_page(bytes, page)
            } else {
                thumbnail(bytes)
            }
            .ok_or("Preview unavailable for this file")?;
            return Ok(Preview::Image {
                src: format!("data:image/png;base64,{}", STANDARD.encode(png)),
                pages,
            });
        }
        let start = match line {
            Some(n) if self.lines.contains(&n) => (n as usize).saturating_sub(6).max(1),
            None if self.lines.is_empty() => 1,
            _ => return Err("Invalid match"),
        };
        let text = std::str::from_utf8(&bytes).map_err(|_| "Invalid text")?;
        let lines = text
            .lines()
            .skip(start - 1)
            .take(16)
            .map(|s| {
                let mut chars = s.chars();
                let mut snippet = chars.by_ref().take(1024).collect::<String>();
                if chars.next().is_some() {
                    snippet.push('…')
                }
                snippet
            })
            .collect();
        Ok(Preview::Text { start, lines })
    }
}

fn thumbnail(data: Vec<u8>) -> Option<(Vec<u8>, usize)> {
    use image::{ImageFormat, ImageReader, Limits};
    use std::io::Cursor;
    let mut reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return None;
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 << 20);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let mut out = Cursor::new(Vec::new());
    image
        .thumbnail(900, 720)
        .write_to(&mut out, ImageFormat::Png)
        .ok()?;
    Some((out.into_inner(), 1))
}

fn render_page(bytes: Vec<u8>, page: usize) -> Option<(Vec<u8>, usize)> {
    use hayro::{
        PixmapSettings, RenderCache, hayro_syntax::Pdf, vello_cpu::color::palette::css::WHITE,
    };
    let pdf = Pdf::new(bytes).ok()?;
    let pages = pdf.pages();
    let page = pages.get(page)?;
    let (w, h) = page.render_dimensions();
    if !(1.0..=20000.0).contains(&w) || !(1.0..=20000.0).contains(&h) {
        return None;
    }
    let scale = (1152.0 / w).min(1440.0 / h);
    let image = hayro::render(
        page,
        &RenderCache::new(),
        &Default::default(),
        &Default::default(),
        &PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: WHITE,
        },
    );
    Some((image.into_png().ok()?, pages.len()))
}
