use std::io::{Cursor, Read};

use calamine::{Data, Reader, Xlsx};
use countimo_types::CountimoError;
use lopdf::Document as PdfDocument;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

/// Exact 24 attachment formats supported by Countimo AI attachment extractors (`docs/05`).
pub const SUPPORTED_ATTACHMENT_EXTENSIONS: &[&str] = &[
    "bmp", "csv", "docx", "gif", "htm", "html", "jpeg", "jpg", "json", "log", "markdown", "md",
    "pdf", "png", "rst", "text", "tif", "tiff", "tsv", "txt", "webp", "xlsx", "yaml", "yml",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedAttachment {
    pub extension: String,
    pub format_family: &'static str,
    pub text: String,
    pub byte_len: usize,
    pub sha256_hex: String,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AttachmentExtractor;

impl AttachmentExtractor {
    pub fn normalize_extension(ext: &str) -> String {
        ext.trim().trim_start_matches('.').to_ascii_lowercase()
    }

    pub fn is_supported_extension(ext: &str) -> bool {
        let lower = Self::normalize_extension(ext);
        SUPPORTED_ATTACHMENT_EXTENSIONS.contains(&lower.as_str())
    }

    pub fn extract(ext: &str, bytes: &[u8]) -> Result<ExtractedAttachment, CountimoError> {
        let normalized = Self::normalize_extension(ext);
        if !SUPPORTED_ATTACHMENT_EXTENSIONS.contains(&normalized.as_str()) {
            return Err(CountimoError::ValidationFailed(format!(
                "format lampiran tidak didukung: {ext}"
            )));
        }

        let sha256_hex = hex::encode(Sha256::digest(bytes));
        let (format_family, text) = match normalized.as_str() {
            "txt" | "text" | "log" | "md" | "markdown" | "rst" | "yaml" | "yml" => {
                ("plain_text", decode_utf8_clean(bytes))
            }
            "json" => ("json", extract_json(bytes)?),
            "csv" => ("delimited_csv", extract_delimited(bytes, b',')?),
            "tsv" => ("delimited_tsv", extract_delimited(bytes, b'\t')?),
            "htm" | "html" => ("html", extract_html_text(bytes)),
            "pdf" => ("pdf", extract_pdf_text(bytes)?),
            "xlsx" => ("xlsx", extract_xlsx_text(bytes)?),
            "docx" => ("docx", extract_docx_text(bytes)?),
            "png" => ("raster_image", extract_png_metadata(bytes, &sha256_hex)?),
            "jpg" | "jpeg" => ("raster_image", extract_jpeg_metadata(bytes, &sha256_hex)?),
            "gif" => ("raster_image", extract_gif_metadata(bytes, &sha256_hex)?),
            "bmp" => ("raster_image", extract_bmp_metadata(bytes, &sha256_hex)?),
            "webp" => ("raster_image", extract_webp_metadata(bytes, &sha256_hex)?),
            "tif" | "tiff" => ("raster_image", extract_tiff_metadata(bytes, &sha256_hex)?),
            other => {
                return Err(CountimoError::ValidationFailed(format!(
                    "format lampiran tidak didukung: {other}"
                )));
            }
        };

        Ok(ExtractedAttachment {
            extension: normalized,
            format_family,
            text,
            byte_len: bytes.len(),
            sha256_hex,
        })
    }

    pub fn extract_utf8_preview(ext: &str, bytes: &[u8]) -> Result<String, CountimoError> {
        Self::extract(ext, bytes).map(|extracted| extracted.text)
    }
}

fn decode_utf8_clean(bytes: &[u8]) -> String {
    let raw = String::from_utf8_lossy(bytes);
    raw.trim_start_matches('\u{feff}').to_owned()
}

fn extract_json(bytes: &[u8]) -> Result<String, CountimoError> {
    let val: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| {
        CountimoError::ValidationFailed(format!("isi lampiran JSON tidak valid: {e}"))
    })?;
    serde_json::to_string_pretty(&val)
        .map_err(|e| CountimoError::ValidationFailed(format!("gagal format JSON: {e}")))
}

fn extract_delimited(bytes: &[u8], delimiter: u8) -> Result<String, CountimoError> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(bytes);
    let mut lines = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|e| {
            CountimoError::ValidationFailed(format!("gagal membaca baris CSV/TSV: {e}"))
        })?;
        let cols: Vec<&str> = record.iter().collect();
        lines.push(cols.join(" | "));
    }
    Ok(lines.join("\n"))
}

fn extract_html_text(bytes: &[u8]) -> String {
    let html = decode_utf8_clean(bytes);
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut skip_tag: Option<&'static str> = None;
    let lower = html.to_ascii_lowercase();
    let chars: Vec<char> = html.chars().collect();
    let lower_chars: Vec<char> = lower.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if let Some(end_tag) = skip_tag {
            let needle: Vec<char> = format!("</{end_tag}").chars().collect();
            if i + needle.len() <= lower_chars.len()
                && lower_chars[i..i + needle.len()] == needle[..]
            {
                skip_tag = None;
                in_tag = true;
                i += needle.len();
                continue;
            }
            i += 1;
            continue;
        }

        let ch = chars[i];
        if ch == '<' {
            if lower_chars[i..].starts_with(&['<', 's', 'c', 'r', 'i', 'p', 't']) {
                skip_tag = Some("script");
            } else if lower_chars[i..].starts_with(&['<', 's', 't', 'y', 'l', 'e']) {
                skip_tag = Some("style");
            }
            in_tag = true;
            if !out.ends_with([' ', '\n']) {
                out.push(' ');
            }
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
        i += 1;
    }

    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");

    decoded
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn extract_pdf_text(bytes: &[u8]) -> Result<String, CountimoError> {
    let doc = PdfDocument::load_mem(bytes).map_err(|e| {
        CountimoError::ValidationFailed(format!("berkas PDF tidak dapat dibaca: {e}"))
    })?;
    let pages = doc.get_pages();
    let mut page_nums: Vec<u32> = pages.keys().copied().collect();
    page_nums.sort_unstable();

    let mut extracted_pages = Vec::new();
    for page_num in &page_nums {
        if let Ok(text) = doc.extract_text(&[*page_num]) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                extracted_pages.push(format!("[Halaman {page_num}]\n{trimmed}"));
            }
        }
    }

    if extracted_pages.is_empty() {
        return Ok(format!(
            "[PDF: {} halaman, {} byte — tidak ada lapisan teks tertanam / dokumen hasil pindai]",
            page_nums.len(),
            bytes.len()
        ));
    }

    Ok(extracted_pages.join("\n\n"))
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{:.0}", f)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#{e:?}"),
    }
}

fn extract_xlsx_text(bytes: &[u8]) -> Result<String, CountimoError> {
    let cursor = Cursor::new(bytes);
    let mut workbook = Xlsx::new(cursor).map_err(|e| {
        CountimoError::ValidationFailed(format!("berkas XLSX tidak valid: {e}"))
    })?;
    let sheet_names = workbook.sheet_names();
    let mut out = Vec::new();

    for name in sheet_names {
        if let Ok(range) = workbook.worksheet_range(&name) {
            let mut rows_text = Vec::new();
            for row in range.rows() {
                let cols: Vec<String> = row.iter().map(cell_to_string).collect();
                if cols.iter().any(|c| !c.is_empty()) {
                    rows_text.push(cols.join(" | "));
                }
            }
            out.push(format!("[Sheet: {name}]\n{}", rows_text.join("\n")));
        }
    }

    Ok(out.join("\n\n"))
}

fn extract_docx_text(bytes: &[u8]) -> Result<String, CountimoError> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| {
        CountimoError::ValidationFailed(format!("berkas DOCX bukan arsip ZIP valid: {e}"))
    })?;
    let mut doc_xml = archive.by_name("word/document.xml").map_err(|e| {
        CountimoError::ValidationFailed(format!("word/document.xml tidak ditemukan di DOCX: {e}"))
    })?;
    let mut xml = String::new();
    doc_xml.read_to_string(&mut xml).map_err(|e| {
        CountimoError::ValidationFailed(format!("gagal membaca isi XML DOCX: {e}"))
    })?;

    Ok(extract_wordprocessing_xml_text(&xml))
}

fn extract_wordprocessing_xml_text(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(open_idx) = rest.find('<') {
        let text_part = &rest[..open_idx];
        out.push_str(text_part);
        let after_lt = &rest[open_idx + 1..];
        let Some(close_idx) = after_lt.find('>') else {
            break;
        };
        let tag = &after_lt[..close_idx];
        let tag_name = tag.split_whitespace().next().unwrap_or("");
        if matches!(tag_name, "/w:p" | "w:br" | "/w:tr") && !out.ends_with('\n') {
            out.push('\n');
        } else if matches!(tag_name, "w:tab" | "/w:tc") && !out.ends_with(['\t', '\n', ' ']) {
            out.push('\t');
        }
        rest = &after_lt[close_idx + 1..];
    }
    out.push_str(rest);

    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_image_summary(
    format: &str,
    width: Option<u32>,
    height: Option<u32>,
    detail: &str,
    byte_len: usize,
    sha256_hex: &str,
) -> String {
    let dims = match (width, height) {
        (Some(w), Some(h)) => format!("{w}x{h} px"),
        _ => "dimensi tidak diketahui".to_owned(),
    };
    format!(
        "[Lampiran Gambar {format}: {dims}, {detail}, ukuran={byte_len} byte, sha256={}]",
        &sha256_hex[..16]
    )
}

fn extract_png_metadata(bytes: &[u8], sha256_hex: &str) -> Result<String, CountimoError> {
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return Err(CountimoError::ValidationFailed(
            "header berkas PNG tidak valid".to_owned(),
        ));
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    let bit_depth = bytes.get(24).copied().unwrap_or(0);
    let color_type = bytes.get(25).copied().unwrap_or(0);
    Ok(format_image_summary(
        "PNG",
        Some(width),
        Some(height),
        &format!("bit_depth={bit_depth}, color_type={color_type}"),
        bytes.len(),
        sha256_hex,
    ))
}

fn extract_jpeg_metadata(bytes: &[u8], sha256_hex: &str) -> Result<String, CountimoError> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return Err(CountimoError::ValidationFailed(
            "header berkas JPEG tidak valid".to_owned(),
        ));
    }
    let mut i = 2usize;
    let mut dims = None;
    let mut components = 0u8;
    while i + 3 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if marker == 0x00 || (0xD0..=0xD8).contains(&marker) {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            break;
        }
        // SOF0..SOF3, SOF5..SOF7, SOF9..SOF11, SOF13..SOF15
        if matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        ) && seg_len >= 8
        {
            let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
            let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            components = bytes[i + 7];
            dims = Some((w, h));
            break;
        }
        i += seg_len;
    }

    Ok(format_image_summary(
        "JPEG",
        dims.map(|d| d.0),
        dims.map(|d| d.1),
        &format!("komponen={components}"),
        bytes.len(),
        sha256_hex,
    ))
}

fn extract_gif_metadata(bytes: &[u8], sha256_hex: &str) -> Result<String, CountimoError> {
    if bytes.len() < 10 || (&bytes[0..6] != b"GIF87a" && &bytes[0..6] != b"GIF89a") {
        return Err(CountimoError::ValidationFailed(
            "header berkas GIF tidak valid".to_owned(),
        ));
    }
    let width = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
    let height = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
    let version = std::str::from_utf8(&bytes[0..6]).unwrap_or("GIF");
    Ok(format_image_summary(
        version,
        Some(width),
        Some(height),
        "indexed_palette",
        bytes.len(),
        sha256_hex,
    ))
}

fn extract_bmp_metadata(bytes: &[u8], sha256_hex: &str) -> Result<String, CountimoError> {
    if bytes.len() < 26 || &bytes[0..2] != b"BM" {
        return Err(CountimoError::ValidationFailed(
            "header berkas BMP tidak valid".to_owned(),
        ));
    }
    let dib_size = u32::from_le_bytes([bytes[14], bytes[15], bytes[16], bytes[17]]);
    let (width, height, bpp) = if dib_size == 12 && bytes.len() >= 26 {
        (
            u16::from_le_bytes([bytes[18], bytes[19]]) as u32,
            u16::from_le_bytes([bytes[20], bytes[21]]) as u32,
            u16::from_le_bytes([bytes[24], bytes[25]]),
        )
    } else if bytes.len() >= 30 {
        let w = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]).unsigned_abs();
        let h = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]).unsigned_abs();
        let bpp = u16::from_le_bytes([bytes[28], bytes[29]]);
        (w, h, bpp)
    } else {
        return Err(CountimoError::ValidationFailed(
            "header DIB BMP terpotong".to_owned(),
        ));
    };

    Ok(format_image_summary(
        "BMP",
        Some(width),
        Some(height),
        &format!("bpp={bpp}"),
        bytes.len(),
        sha256_hex,
    ))
}

fn extract_webp_metadata(bytes: &[u8], sha256_hex: &str) -> Result<String, CountimoError> {
    if bytes.len() < 16 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return Err(CountimoError::ValidationFailed(
            "header berkas WebP tidak valid".to_owned(),
        ));
    }
    let chunk = &bytes[12..16];
    let dims = if chunk == b"VP8X" && bytes.len() >= 30 {
        let w = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
        let h = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
        Some((w, h))
    } else if chunk == b"VP8 " && bytes.len() >= 30 {
        let w = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF) as u32;
        let h = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF) as u32;
        Some((w, h))
    } else if chunk == b"VP8L" && bytes.len() >= 25 {
        let b0 = bytes[21] as u32;
        let b1 = bytes[22] as u32;
        let b2 = bytes[23] as u32;
        let b3 = bytes[24] as u32;
        let bits = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
        let w = (bits & 0x3FFF) + 1;
        let h = ((bits >> 14) & 0x3FFF) + 1;
        Some((w, h))
    } else {
        None
    };

    let chunk_label = std::str::from_utf8(chunk).unwrap_or("WEBP");
    Ok(format_image_summary(
        "WebP",
        dims.map(|d| d.0),
        dims.map(|d| d.1),
        &format!("chunk={chunk_label}"),
        bytes.len(),
        sha256_hex,
    ))
}

fn extract_tiff_metadata(bytes: &[u8], sha256_hex: &str) -> Result<String, CountimoError> {
    if bytes.len() < 8 {
        return Err(CountimoError::ValidationFailed(
            "berkas TIFF terlalu pendek".to_owned(),
        ));
    }
    let le = match &bytes[0..4] {
        [b'I', b'I', 42, 0] => true,
        [b'M', b'M', 0, 42] => false,
        _ => {
            return Err(CountimoError::ValidationFailed(
                "header berkas TIFF tidak valid".to_owned(),
            ));
        }
    };
    let read_u16 = |off: usize| -> u16 {
        if le {
            u16::from_le_bytes([bytes[off], bytes[off + 1]])
        } else {
            u16::from_be_bytes([bytes[off], bytes[off + 1]])
        }
    };
    let read_u32 = |off: usize| -> u32 {
        if le {
            u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        } else {
            u32::from_be_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        }
    };

    let ifd_offset = read_u32(4) as usize;
    let mut width = None;
    let mut height = None;
    if ifd_offset + 2 <= bytes.len() {
        let count = read_u16(ifd_offset) as usize;
        for idx in 0..count {
            let entry_off = ifd_offset + 2 + idx * 12;
            if entry_off + 12 > bytes.len() {
                break;
            }
            let tag = read_u16(entry_off);
            let field_type = read_u16(entry_off + 2);
            let val = if field_type == 3 {
                read_u16(entry_off + 8) as u32
            } else {
                read_u32(entry_off + 8)
            };
            if tag == 256 {
                width = Some(val);
            } else if tag == 257 {
                height = Some(val);
            }
        }
    }

    Ok(format_image_summary(
        "TIFF",
        width,
        height,
        if le { "little_endian" } else { "big_endian" },
        bytes.len(),
        sha256_hex,
    ))
}
