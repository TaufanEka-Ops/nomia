//! Logo decoding (PNG/JPEG) shared by the PDF, ESC/POS, and HTML renderers.

use std::io::Cursor;

use crate::error::PrintError;

/// Maximum accepted logo payload (2 MB, per ADR-0006).
pub const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;

/// Detected image container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoFormat {
    Png,
    Jpeg,
}

/// Validates size and magic bytes without decoding pixel data.
pub fn detect_logo_format(bytes: &[u8]) -> Result<LogoFormat, PrintError> {
    if bytes.len() > MAX_LOGO_BYTES {
        return Err(PrintError::LogoTooLarge(bytes.len()));
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Ok(LogoFormat::Png);
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(LogoFormat::Jpeg);
    }
    Err(PrintError::InvalidLogo(
        "hanya PNG atau JPEG yang didukung".to_owned(),
    ))
}

/// Normalized 8-bit pixel data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PixelData {
    Gray(Vec<u8>),
    Rgb(Vec<u8>),
    Rgba(Vec<u8>),
}

/// Decoded raster image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub pixels: PixelData,
}

impl DecodedImage {
    /// Per-pixel luminance composited on a white background.
    pub fn luminance(&self) -> Vec<u8> {
        match &self.pixels {
            PixelData::Gray(samples) => samples.clone(),
            PixelData::Rgb(samples) => samples
                .as_chunks::<3>()
                .0
                .iter()
                .map(|rgb| luminance(rgb[0], rgb[1], rgb[2]))
                .collect(),
            PixelData::Rgba(samples) => samples
                .as_chunks::<4>()
                .0
                .iter()
                .map(|rgba| {
                    let alpha = f32::from(rgba[3]) / 255.0;
                    let luma = f32::from(luminance(rgba[0], rgba[1], rgba[2]));
                    (luma * alpha + 255.0 * (1.0 - alpha)).round() as u8
                })
                .collect(),
        }
    }
}

fn luminance(r: u8, g: u8, b: u8) -> u8 {
    (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)).round() as u8
}

/// Decodes a PNG or JPEG logo into normalized 8-bit pixels.
pub fn decode_image(bytes: &[u8]) -> Result<DecodedImage, PrintError> {
    match detect_logo_format(bytes)? {
        LogoFormat::Png => decode_png(bytes),
        LogoFormat::Jpeg => decode_jpeg(bytes),
    }
}

fn decode_png(bytes: &[u8]) -> Result<DecodedImage, PrintError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|err| PrintError::Png(err.to_string()))?;
    let mut buffer = vec![
        0u8;
        reader.output_buffer_size().ok_or_else(|| PrintError::Png(
            "ukuran buffer PNG tidak diketahui".to_owned()
        ))?
    ];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|err| PrintError::Png(err.to_string()))?;
    let data = &buffer[..info.buffer_size()];
    let pixels = match info.color_type {
        png::ColorType::Grayscale => PixelData::Gray(data.to_vec()),
        png::ColorType::Rgb => PixelData::Rgb(data.to_vec()),
        png::ColorType::Rgba => PixelData::Rgba(data.to_vec()),
        png::ColorType::GrayscaleAlpha => {
            let rgba = data
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|pair| [pair[0], pair[0], pair[0], pair[1]])
                .collect();
            PixelData::Rgba(rgba)
        }
        png::ColorType::Indexed => {
            return Err(PrintError::Png(
                "palette PNG gagal diekspansi ke RGB".to_owned(),
            ));
        }
    };
    Ok(DecodedImage {
        width: info.width,
        height: info.height,
        pixels,
    })
}

fn decode_jpeg(bytes: &[u8]) -> Result<DecodedImage, PrintError> {
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(bytes));
    let samples = decoder
        .decode()
        .map_err(|err| PrintError::Jpeg(err.to_string()))?;
    let info = decoder
        .info()
        .ok_or_else(|| PrintError::Jpeg("metadata JPEG tidak ditemukan".to_owned()))?;
    let pixels = match info.pixel_format {
        jpeg_decoder::PixelFormat::L8 => PixelData::Gray(samples),
        jpeg_decoder::PixelFormat::RGB24 => PixelData::Rgb(samples),
        jpeg_decoder::PixelFormat::CMYK32 => {
            let rgb = samples
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|cmyk| {
                    let k = u16::from(cmyk[3]);
                    let convert = |value: u8| ((u16::from(value) * (255 - k)) / 255).min(255) as u8;
                    [convert(cmyk[0]), convert(cmyk[1]), convert(cmyk[2])]
                })
                .collect();
            PixelData::Rgb(rgb)
        }
        jpeg_decoder::PixelFormat::L16 => {
            return Err(PrintError::Jpeg(
                "JPEG 16-bit grayscale tidak didukung".to_owned(),
            ));
        }
    };
    Ok(DecodedImage {
        width: u32::from(info.width),
        height: u32::from(info.height),
        pixels,
    })
}

/// Monochrome raster packed MSB-first, one bit per pixel (`1` = black).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterImage {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl RasterImage {
    pub fn bytes_per_row(&self) -> usize {
        (self.width as usize).div_ceil(8)
    }
}

/// Resizes (nearest-neighbor) and thresholds an image for ESC/POS `GS v 0`.
pub fn rasterize_monochrome(
    image: &DecodedImage,
    max_width: u32,
) -> Result<RasterImage, PrintError> {
    if image.width == 0 || image.height == 0 {
        return Err(PrintError::InvalidLogo(
            "logo tidak memiliki dimensi".to_owned(),
        ));
    }
    let width = image.width.min(max_width.max(1));
    let height =
        ((u64::from(image.height) * u64::from(width)) / u64::from(image.width)).max(1) as u32;
    let luma = image.luminance();
    let bytes_per_row = (width as usize).div_ceil(8);
    let mut data = vec![0u8; bytes_per_row * height as usize];
    for y in 0..height as usize {
        let src_y = (y as u64 * u64::from(image.height) / u64::from(height)) as usize;
        for x in 0..width as usize {
            let src_x = (x as u64 * u64::from(image.width) / u64::from(width)) as usize;
            let index = src_y * image.width as usize + src_x;
            let dark = luma.get(index).is_some_and(|value| *value < 128);
            if dark {
                data[y * bytes_per_row + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    Ok(RasterImage {
        width,
        height,
        data,
    })
}
