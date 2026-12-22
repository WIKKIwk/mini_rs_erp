use super::*;
use krilla::{
    Document,
    color::rgb,
    geom::{PathBuilder, Point, Rect},
    page::PageSettings,
    paint::Fill,
    surface::Surface,
    text::{Font, GlyphId, KrillaGlyph, TextDirection},
};
use std::sync::LazyLock;
use tables::Sheet;

const LATIN: &[u8] = include_bytes!("../assets/GoogleSans-Regular.ttf");
const ARABIC: &[u8] = include_bytes!("../assets/NotoNaskhArabic.ttf");
static FONTS: LazyLock<[Font; 2]> =
    LazyLock::new(|| [LATIN, ARABIC].map(|b| Font::new(b.to_vec().into(), 0).unwrap()));
static FACE: LazyLock<ttf_parser::Face> =
    LazyLock::new(|| ttf_parser::Face::parse(LATIN, 0).unwrap());

fn color(surface: &mut Surface, r: u8, g: u8, b: u8) {
    surface.set_fill(Some(Fill {
        paint: rgb::Color::new(r, g, b).into(),
        ..Default::default()
    }));
}
fn band(surface: &mut Surface, y: f32, height: f32) {
    let mut path = PathBuilder::new();
    path.push_rect(Rect::from_xywh(24., y, 794., height).unwrap());
    surface.draw_path(&path.finish().unwrap());
}
fn glyph(c: char) -> (GlyphId, f32) {
    let gid = FACE.glyph_index(c).unwrap_or_default();
    (
        GlyphId::new(gid.0.into()),
        FACE.glyph_hor_advance(gid).unwrap_or_default() as f32 / FACE.units_per_em() as f32,
    )
}
// Reuse the font metrics for IDs and numeric cells instead of running the
// shaping engine for every value. Arabic runs still require shaping.
static ASCII: LazyLock<[(GlyphId, f32); 128]> =
    LazyLock::new(|| std::array::from_fn(|i| glyph(i as u8 as char)));
fn metrics(c: char) -> (GlyphId, f32) {
    if c.is_ascii() {
        ASCII[c as usize]
    } else {
        glyph(c)
    }
}
fn text(surface: &mut Surface, x: f32, y: f32, size: f32, t: &str) {
    if t.is_empty() {
        return;
    }
    if t.chars().any(|c| ('\u{0600}'..='\u{08ff}').contains(&c)) {
        surface.draw_text(
            Point::from_xy(x, y),
            FONTS[1].clone(),
            size,
            t,
            false,
            TextDirection::Auto,
        );
        return;
    }
    let glyphs: Vec<_> = t
        .char_indices()
        .map(|(i, c)| {
            let (glyph_id, x_advance) = metrics(c);
            KrillaGlyph {
                glyph_id,
                x_advance,
                text_range: i..i + c.len_utf8(),
                x_offset: 0.,
                y_offset: 0.,
                y_advance: 0.,
                location: None,
            }
        })
        .collect();
    surface.draw_glyphs(
        Point::from_xy(x, y),
        &glyphs,
        FONTS[0].clone(),
        t,
        size,
        false,
    );
}
fn wrap(value: &str, width: f32) -> Vec<String> {
    let mut out = vec![];
    let mut line = String::new();
    let mut w = 0.;
    for c in value.chars() {
        let adv = if ('\u{0600}'..='\u{08ff}').contains(&c) {
            8.
        } else {
            metrics(c).1 * 7.5
        };
        if w + adv > width || c == '\n' {
            out.push(std::mem::take(&mut line));
            w = 0.;
        }
        if !c.is_control() {
            line.push(c);
            w += adv;
        }
    }
    out.push(line);
    out
}
fn cells(surface: &mut Surface, lines: &[Vec<String>], width: f32, y: f32, start: usize, n: usize) {
    for (i, cell) in lines.iter().enumerate() {
        for (j, line) in cell.iter().skip(start).take(n).enumerate() {
            text(
                surface,
                58. + i as f32 * width,
                y + 11. + j as f32 * 10.,
                7.5,
                line,
            );
        }
    }
}

pub fn write(
    tables: &[Sheet],
    period: &str,
    person: &str,
    deadline: Instant,
) -> io::Result<Vec<u8>> {
    let mut doc = Document::new();
    let mut page_no = 0;
    for (i, t) in tables.iter().enumerate() {
        let mut offset = 1;
        while offset < t.columns.len() {
            let end = (offset + 9).min(t.columns.len());
            let cols: Vec<_> = std::iter::once(0).chain(offset..end).collect();
            let width = 760. / cols.len() as f32;
            let headings: Vec<_> = cols
                .iter()
                .map(|&c| wrap(t.columns[c], width - 6.))
                .collect();
            let header_height = 6. + 10. * headings.iter().map(Vec::len).max().unwrap_or(1) as f32;
            let mut row = 0;
            let mut line = 0;
            let mut content = Vec::new();
            loop {
                check(deadline)?;
                page_no += 1;
                if page_no > 5000 {
                    return Err(io::Error::other("PDF page budget exceeded"));
                }
                let mut page = doc.start_page_with(PageSettings::from_wh(842., 595.).unwrap());
                let mut surface = page.surface();
                color(&mut surface, 18, 52, 80);
                band(&mut surface, 18., 36.);
                color(&mut surface, 255, 255, 255);
                text(
                    &mut surface,
                    32.,
                    41.,
                    13.,
                    &format!(
                        "ACCORD   /   {:02}   {}{}",
                        i + 1,
                        t.title,
                        if offset > 1 { "  ·  Davomi" } else { "" }
                    ),
                );
                text(&mut surface, 568., 40., 10., period);
                text(&mut surface, 765., 40., 10., &format!("# {page_no}"));
                color(&mut surface, 0, 125, 120);
                band(&mut surface, 55., header_height);
                color(&mut surface, 255, 255, 255);
                text(&mut surface, 28., 66., 8., "№");
                cells(&mut surface, &headings, width, 55., 0, 10);
                let mut y = 55. + header_height;
                color(&mut surface, 18, 52, 80);
                text(
                    &mut surface,
                    25.,
                    580.,
                    8.,
                    &format!(
                        "Ishlab chiqarish   /   {}   /   Toshkent UTC+5",
                        person.chars().take(90).collect::<String>()
                    ),
                );
                if t.body.is_empty() {
                    text(
                        &mut surface,
                        30.,
                        y + 18.,
                        10.,
                        "Bu bo‘limda ma’lumot yo‘q.",
                    )
                }
                while row < t.body.len() && y + 16. <= 563. {
                    if content.is_empty() {
                        content = cols
                            .iter()
                            .map(|&k| {
                                let v = display(&t.body[row][k]);
                                wrap(if v.is_empty() { "—" } else { &v }, width - 6.)
                            })
                            .collect::<Vec<_>>();
                    }
                    let height = content.iter().map(Vec::len).max().unwrap_or(1);
                    let room = ((563. - y - 6.) / 10.) as usize;
                    if line == 0 && height > room && height <= 44 {
                        break;
                    }
                    let n = (height - line).min(room);
                    let h = n as f32 * 10. + 6.;
                    if row % 2 == 0 {
                        color(&mut surface, 240, 246, 249);
                        band(&mut surface, y, h)
                    }
                    color(&mut surface, 18, 52, 80);
                    text(&mut surface, 27., y + 11., 7., &(row + 1).to_string());
                    cells(&mut surface, &content, width, y, line, n);
                    y += h;
                    line += n;
                    if line == height {
                        row += 1;
                        line = 0;
                        content.clear()
                    }
                }
                surface.finish();
                page.finish();
                if row == t.body.len() {
                    break;
                }
            }
            if t.body.is_empty() {
                break;
            }
            offset = end;
        }
    }
    doc.finish()
        .map_err(|_| io::Error::other("PDF generation failed"))
}
