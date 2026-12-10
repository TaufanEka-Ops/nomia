//! XLSX and CSV renderers for tabular reports.

use rust_decimal::prelude::ToPrimitive;
use rust_xlsxwriter::{Color, Format, FormatAlign, Workbook};

use crate::error::PrintError;
use crate::format::parse_hex_color;
use crate::types::{SheetCell, SheetData};

fn sanitize_sheet_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| match ch {
            '[' | ']' | ':' | '*' | '?' | '/' | '\\' => '-',
            _ => ch,
        })
        .take(31)
        .collect();
    if cleaned.trim().is_empty() {
        "Sheet1".to_owned()
    } else {
        cleaned
    }
}

fn rgb_value(hex: &str) -> u32 {
    parse_hex_color(hex)
        .map(|(r, g, b)| (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
        .unwrap_or(0x2F5D50)
}

fn cell_text(cell: &SheetCell) -> String {
    match cell {
        SheetCell::Text(text) => text.clone(),
        SheetCell::Number(value) => value.normalize().to_string(),
    }
}

/// Renders a sheet into an `.xlsx` workbook (frozen header, Decimal numbers, bold totals).
pub fn render_xlsx(sheet: &SheetData, accent_hex: &str) -> Result<Vec<u8>, PrintError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet
        .set_name(sanitize_sheet_name(&sheet.title))
        .map_err(|err| PrintError::Xlsx(err.to_string()))?;

    let header_format = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(rgb_value(accent_hex)))
        .set_font_color(Color::White)
        .set_align(FormatAlign::Center);
    let total_format = Format::new().set_bold();

    for (column, header) in sheet.headers.iter().enumerate() {
        worksheet
            .write_string_with_format(0, column as u16, header, &header_format)
            .map_err(|err| PrintError::Xlsx(err.to_string()))?;
    }

    for (row_index, row) in sheet.rows.iter().enumerate() {
        for (column, cell) in row.iter().enumerate() {
            write_cell(worksheet, row_index as u32 + 1, column as u16, cell, None)?;
        }
    }

    if let Some(totals) = &sheet.totals {
        let row_index = sheet.rows.len() as u32 + 1;
        for (column, cell) in totals.iter().enumerate() {
            write_cell(
                worksheet,
                row_index,
                column as u16,
                cell,
                Some(&total_format),
            )?;
        }
    }

    worksheet
        .set_freeze_panes(1, 0)
        .map_err(|err| PrintError::Xlsx(err.to_string()))?;

    let column_count = sheet
        .headers
        .len()
        .max(sheet.rows.iter().map(Vec::len).max().unwrap_or(0))
        .max(sheet.totals.as_ref().map(Vec::len).unwrap_or(0));
    for column in 0..column_count {
        let mut width = sheet
            .headers
            .get(column)
            .map(|header| header.chars().count())
            .unwrap_or(8);
        for row in &sheet.rows {
            if let Some(cell) = row.get(column) {
                width = width.max(cell_text(cell).chars().count());
            }
        }
        if let Some(cell) = sheet.totals.as_ref().and_then(|totals| totals.get(column)) {
            width = width.max(cell_text(cell).chars().count());
        }
        worksheet
            .set_column_width(column as u16, (width as f64 + 2.0).clamp(8.0, 60.0))
            .map_err(|err| PrintError::Xlsx(err.to_string()))?;
    }

    workbook
        .save_to_buffer()
        .map_err(|err| PrintError::Xlsx(err.to_string()))
}

fn write_cell(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    column: u16,
    cell: &SheetCell,
    format: Option<&Format>,
) -> Result<(), PrintError> {
    match cell {
        SheetCell::Text(text) => {
            if let Some(format) = format {
                worksheet
                    .write_string_with_format(row, column, text, format)
                    .map_err(|err| PrintError::Xlsx(err.to_string()))?;
            } else {
                worksheet
                    .write_string(row, column, text)
                    .map_err(|err| PrintError::Xlsx(err.to_string()))?;
            }
        }
        SheetCell::Number(value) => {
            let number = value
                .to_f64()
                .ok_or_else(|| PrintError::Xlsx(format!("nilai {value} tidak dapat diekspor")))?;
            if let Some(format) = format {
                worksheet
                    .write_number_with_format(row, column, number, format)
                    .map_err(|err| PrintError::Xlsx(err.to_string()))?;
            } else {
                worksheet
                    .write_number(row, column, number)
                    .map_err(|err| PrintError::Xlsx(err.to_string()))?;
            }
        }
    }
    Ok(())
}

fn csv_field(raw: &str) -> String {
    if raw.contains(',') || raw.contains('"') || raw.contains('\n') || raw.contains('\r') {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw.to_owned()
    }
}

fn push_csv_row(out: &mut String, cells: &[String]) {
    out.push_str(
        &cells
            .iter()
            .map(|cell| csv_field(cell))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
}

/// Renders a sheet as RFC 4180 CSV.
pub fn render_csv(sheet: &SheetData) -> String {
    let mut out = String::new();
    push_csv_row(&mut out, &sheet.headers);
    for row in &sheet.rows {
        let cells: Vec<String> = row.iter().map(cell_text).collect();
        push_csv_row(&mut out, &cells);
    }
    if let Some(totals) = &sheet.totals {
        let cells: Vec<String> = totals.iter().map(cell_text).collect();
        push_csv_row(&mut out, &cells);
    }
    out
}
