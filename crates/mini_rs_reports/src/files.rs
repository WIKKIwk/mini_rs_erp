use super::*;
use crate::tables::Sheet;
use chrono::{NaiveDate, NaiveDateTime};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};
// Enforce the cap during compression, including the outer worker archive.
struct Bounded(Cursor<Vec<u8>>);
impl Write for Bounded {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        limit((self.0.position() as usize).saturating_add(b.len()))?;
        self.0.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl io::Seek for Bounded {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}
type Archive = ZipWriter<Bounded>;
fn archive() -> Archive {
    ZipWriter::new(Bounded(Cursor::new(Vec::new())))
}
fn start(a: &mut Archive, name: &str, compress: bool) -> io::Result<()> {
    let opt = SimpleFileOptions::default();
    a.start_file(
        name,
        if compress {
            opt.compression_method(CompressionMethod::Deflated)
                .compression_level(Some(1))
        } else {
            opt.compression_method(CompressionMethod::Stored)
        },
    )?;
    Ok(())
}
fn finish(a: Archive) -> io::Result<Vec<u8>> {
    let data = a.finish()?.0.into_inner();
    limit(data.len())?;
    Ok(data)
}
fn limit(size: usize) -> io::Result<()> {
    if size > MAX_OUTPUT {
        Err(io::Error::other("export size limit"))
    } else {
        Ok(())
    }
}
fn safe(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().take(64) {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            out.push(c)
        } else if !out.ends_with('_') {
            out.push('_')
        }
    }
    out
}
fn csv(zip: &mut Archive, tables: &[Sheet], prefix: &str, deadline: Instant) -> io::Result<()> {
    for (i, t) in tables.iter().enumerate() {
        check(deadline)?;
        start(
            zip,
            &format!("{prefix}{:02}_{}.csv", i + 1, safe(t.title)),
            true,
        )?;
        let mut buffer = String::from("\u{feff}");
        let headers: Vec<_> = t.columns.iter().map(|x| json!(x)).collect();
        for row in std::iter::once(&headers).chain(&t.body) {
            for (j, v) in row.iter().enumerate() {
                if j > 0 {
                    buffer.push(',')
                }
                if v.is_null() || v == "" {
                    continue;
                }
                let text = display(v);
                if v.is_number() {
                    buffer.push_str(&text);
                    continue;
                }
                buffer.push('"');
                if text.trim_start().starts_with(['=', '+', '-', '@'])
                    || text.starts_with(['\r', '\t', '\n'])
                {
                    buffer.push('\'')
                }
                buffer.push_str(&text.replace('"', "\"\""));
                buffer.push('"');
            }
            buffer.push_str("\r\n");
            if buffer.len() > 65536 {
                zip.write_all(buffer.as_bytes())?;
                buffer.clear();
            }
        }
        zip.write_all(buffer.as_bytes())?;
    }
    Ok(())
}

fn xml(v: &str) -> String {
    v.chars()
        .filter(|c| *c >= ' ' || matches!(c, '\n' | '\r' | '\t'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn col(i: usize) -> String {
    let mut name = String::new();
    let mut n = i + 1;
    while n > 0 {
        n -= 1;
        name.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26
    }
    name
}
fn date_serial(k: &str, v: &str) -> Option<(usize, f64)> {
    let epoch = NaiveDate::from_ymd_opt(1899, 12, 30)?.and_hms_opt(0, 0, 0)?;
    let (style, dt) = match k {
        "Sana" => (
            4,
            NaiveDate::parse_from_str(v, "%Y-%m-%d")
                .ok()?
                .and_hms_opt(0, 0, 0)?,
        ),
        "Yaratilgan"
        | "Ishlab chiqarildi"
        | "Yopildi"
        | "Boshlanish"
        | "Tugash"
        | "Vaqt"
        | "Asl vaqt"
        | "Boshlandi"
        | "Yangilandi"
        | "Biriktirildi"
        | "Qaytarildi"
        | "Birinchi rulon tugadi"
        | "Oxirgi rulon tugadi" => (
            6,
            NaiveDateTime::parse_from_str(v, "%Y-%m-%d %H:%M:%S").ok()?,
        ),
        _ => return None,
    };
    Some((style, (dt - epoch).num_seconds() as f64 / 86400.))
}
fn xlsx(tables: &[Sheet], deadline: Instant) -> io::Result<Vec<u8>> {
    const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
    const MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";
    let mut a = archive();
    let mut types = format!(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="{MIME}.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="{MIME}.styles+xml"/>"#
    );
    let mut book = format!(r#"<workbook xmlns="{MAIN}" xmlns:r="{REL}"><sheets>"#);
    let mut links = format!(
        r#"<Relationships xmlns="{PKG}"><Relationship Id="style" Type="{REL}/styles" Target="styles.xml"/>"#
    );
    start(&mut a, "_rels/.rels", true)?;
    write!(
        a,
        r#"<Relationships xmlns="{PKG}"><Relationship Id="rId1" Type="{REL}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
    )?;
    start(&mut a, "xl/styles.xml", true)?;
    a.write_all(include_bytes!("styles.xml"))?;
    for (i, t) in tables.iter().enumerate() {
        check(deadline)?;
        let n = i + 1;
        let title = xml(t.title);
        let path = format!("worksheets/sheet{n}.xml");
        types +=
            &format!(r#"<Override PartName="/xl/{path}" ContentType="{MIME}.worksheet+xml"/>"#);
        links += &format!(r#"<Relationship Id="rId{n}" Type="{REL}/worksheet" Target="{path}"/>"#);
        book += &format!(r#"<sheet name="{title}" sheetId="{n}" r:id="rId{n}"/>"#);
        start(&mut a, &format!("xl/{path}"), true)?;
        let mut w = io::BufWriter::with_capacity(65536, &mut a);
        write!(
            w,
            r#"<worksheet xmlns="{MAIN}"><sheetViews><sheetView workbookViewId="0" showGridLines="0"><pane xSplit="1" ySplit="2" topLeftCell="B3" activePane="bottomRight" state="frozen"/></sheetView></sheetViews><cols>"#
        )?;
        let cols: Vec<_> = (0..t.columns.len()).map(col).collect();
        for (j, k) in t.columns.iter().enumerate() {
            let width = (t
                .body
                .iter()
                .take(150)
                .map(|r| display(&r[j]).chars().count())
                .max()
                .unwrap_or(0)
                .max(k.chars().count())
                + 4)
            .clamp(if i == 0 { 32 } else { 15 }, 54);
            write!(
                w,
                r#"<col min="{0}" max="{0}" width="{width}" customWidth="1"/>"#,
                j + 1
            )?;
        }
        write!(
            w,
            r#"</cols><sheetData><row r="1" ht="34" customHeight="1"><c r="A1" s="1" t="inlineStr"><is><t>  ACCORD    /    {title}</t></is></c></row>"#
        )?;
        let headers: Vec<_> = t.columns.iter().map(|x| json!(x)).collect();
        for (idx, row) in std::iter::once(&headers).chain(&t.body).enumerate() {
            let r = idx + 2;
            let even = usize::from(r % 2 == 0);
            let style = if idx == 0 { 2 } else { even * 3 };
            write!(w, r#"<row r="{r}">"#)?;
            for (j, v) in row.iter().enumerate() {
                if v.is_null() || v == "" {
                    continue;
                }
                let c = &cols[j];
                if v.is_number() {
                    write!(w, r#"<c r="{c}{r}" s="{style}"><v>{v}</v></c>"#)?;
                } else if let Some((fmt, d)) = v.as_str().and_then(|x| date_serial(t.columns[j], x))
                {
                    write!(w, r#"<c r="{c}{r}" s="{}"><v>{d}</v></c>"#, fmt + even)?;
                } else {
                    write!(
                        w,
                        r#"<c r="{c}{r}" s="{style}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                        xml(&display(v))
                    )?;
                }
            }
            w.write_all(b"</row>")?;
        }
        let end = cols.last().unwrap();
        write!(
            w,
            r#"</sheetData><autoFilter ref="A2:{end}{}"/><mergeCells count="1"><mergeCell ref="A1:{end}1"/></mergeCells>"#,
            t.body.len() + 2
        )?;
        if matches!(i, 3 | 4) && !t.body.is_empty() {
            let c = &cols[t.columns.iter().position(|x| *x == "Metr").unwrap()];
            write!(
                w,
                r#"<conditionalFormatting sqref="{c}3:{c}{}"><cfRule type="dataBar" priority="1"><dataBar><cfvo type="min"/><cfvo type="max"/><color rgb="FF5AC8BC"/></dataBar></cfRule></conditionalFormatting>"#,
                t.body.len() + 2
            )?;
        }
        w.write_all(
            br#"<pageSetup orientation="landscape" fitToWidth="1" fitToHeight="0"/></worksheet>"#,
        )?;
        w.flush()?;
    }
    for (name, body) in [
        ("[Content_Types].xml", types + "</Types>"),
        ("xl/workbook.xml", book + "</sheets></workbook>"),
        ("xl/_rels/workbook.xml.rels", links + "</Relationships>"),
    ] {
        start(&mut a, name, true)?;
        a.write_all(body.as_bytes())?;
    }
    finish(a)
}

pub fn render(
    mut data: V,
    catalog: Vec<Machine>,
    conditions: &[Criteria],
    format: Format,
    period: &str,
    selection: usize,
    deadline: Instant,
) -> io::Result<Vec<Artifact>> {
    check(deadline)?;
    let report = filter::Report::new(&mut data, catalog, conditions, true);
    if report.orders.is_empty() || report.requested > 0 && report.workers.is_empty() {
        return Ok(vec![]);
    }
    // Bound table expansion before allocating rows for every input link and stage.
    let records = report.all.records.values().map(Vec::len).sum::<usize>();
    let links = report
        .all
        .get("batches")
        .iter()
        .map(|r| rows(r, "inputs").len())
        .sum::<usize>();
    if records + links + report.stages.len() + rows(report.raw, "products").len() > 150_000 {
        return Err(io::Error::other("report row budget exceeded"));
    }
    let mut labels = vec![if selection == 0 {
        "Barchasi".to_owned()
    } else {
        format!("{selection} ta tanlandi")
    }];
    for c in conditions {
        let mut parts = Vec::new();
        if let Some(f) = &c.family {
            parts.push(
                match f.as_str() {
                    "pechat" => "Bosma",
                    "laminatsiya" => "Laminatsiya",
                    "rezka" => "Rezka",
                    "paket" => "Paket",
                    "kley" => "Kley",
                    _ => "Boshqa",
                }
                .to_owned(),
            )
        }
        parts.extend(c.machines.iter().map(|m| report.machine(m).to_owned()));
        parts.extend(c.statuses.iter().map(|x| layout::label(x).to_owned()));
        labels.push(parts.join(", "));
    }
    if report.requested > 1 {
        labels.extend(report.workers.values().map(|x| x.to_string()))
    }
    let filters = labels.join(" / ");
    let stem = format!("Accord_{}", safe(period));
    let single = report.requested == 1;
    let mut files = Vec::new();
    let mut workers = archive();
    // One workbook at a time. The worker index keeps shared sessions separate.
    for (i, id) in std::iter::once(None)
        .chain(report.workers.keys().copied().map(Some))
        .enumerate()
    {
        if single && id.is_none() {
            continue;
        }
        check(deadline)?;
        let person = id.map_or("Umumiy", |w| report.workers[w]);
        let tables = tables::build(&report, id, period, &filters);
        let name = format!("{stem}_{}", safe(person));
        let nested = id.is_some() && !single;
        let (bytes, ext, mime) = match format {
            Format::Excel => (
                xlsx(&tables, deadline)?,
                "xlsx",
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ),
            Format::PDF => (
                pdf::write(&tables, period, person, deadline)?,
                "pdf",
                "application/pdf",
            ),
            Format::CSV if nested => {
                csv(&mut workers, &tables, &format!("{i:03}_{name}/"), deadline)?;
                continue;
            }
            Format::CSV => {
                let mut a = archive();
                csv(&mut a, &tables, "", deadline)?;
                (finish(a)?, "zip", "application/zip")
            }
        };
        limit(bytes.len())?;
        if nested {
            // The inner PDF / XLSX is compressed already.
            start(&mut workers, &format!("{i:03}_{name}.{ext}"), false)?;
            workers.write_all(&bytes)?;
        } else {
            files.push(Artifact {
                name: format!("{name}.{ext}"),
                worker: id.map(|_| person.to_string()),
                mime,
                bytes,
            });
        }
    }
    if !single && !report.workers.is_empty() {
        files.push(Artifact {
            name: format!("{stem}_Ishchilar_{format:?}.zip"),
            worker: None,
            mime: "application/zip",
            bytes: finish(workers)?,
        });
    }
    limit(files.iter().map(|f| f.bytes.len()).sum())?;
    Ok(files)
}
