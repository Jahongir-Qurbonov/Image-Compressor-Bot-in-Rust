use image::{imageops::FilterType, GenericImageView, ImageFormat, RgbImage};
use std::io::Cursor;

const MAX_FILE_SIZE: usize = 20 * 1024 * 1024; // 20MB

fn detect_image_format(data: &[u8]) -> Option<ImageFormat> {
    if data.len() < 8 {
        return None;
    }

    // JPEG format
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(ImageFormat::Jpeg);
    }
    
    // PNG format
    if data.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(ImageFormat::Png);
    }
    
    // WebP format
    if data.len() >= 12 && data[0..4] == [0x52, 0x49, 0x46, 0x46] && data[8..12] == [0x57, 0x45, 0x42, 0x50] {
        return Some(ImageFormat::WebP);
    }
    
    // GIF format
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        return Some(ImageFormat::Gif);
    }
    
    // BMP format
    if data.starts_with(&[0x42, 0x4D]) {
        return Some(ImageFormat::Bmp);
    }
    
    None
}

pub async fn compress_image(image_data: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if image_data.len() > MAX_FILE_SIZE {
        return Err("Fayl hajmi juda katta (maksimal 20MB)".into());
    }
    
    if image_data.is_empty() {
        return Err("Fayl bo'sh".into());
    }
    
    log::info!("Fayl hajmi: {} bayt ({:.1} KB)", image_data.len(), image_data.len() as f64 / 1024.0);

    if let Some(format) = detect_image_format(image_data) {
        log::info!("Aniqlangan rasm formati: {:?}", format);
    } else {
        return Err("Rasm formati aniqlanmadi. Qo'llab-quvvatlanadigan formatlar: JPEG, PNG, WebP, GIF, BMP".into());
    }

    let img = match image::load_from_memory(image_data) {
        Ok(img) => img,
        Err(e) => {
            log::error!("Rasmni yuklashda xatolik: {}", e);
            return Err(format!("Rasm yuklanmadi: {}", e).into());
        }
    };

    let (width, height) = img.dimensions();
    log::info!("Asl rasm o'lchami: {}x{}", width, height);
    
    let new_img = if width > 1920 || height > 1080 {
        let scale_factor = f32::min(1920.0 / width as f32, 1080.0 / height as f32);
        let new_width = (width as f32 * scale_factor) as u32;
        let new_height = (height as f32 * scale_factor) as u32;
        log::info!("Rasm o'lchami o'zgartirildi: {}x{}", new_width, new_height);
        img.resize(new_width, new_height, FilterType::Lanczos3)
    } else {
        log::info!("Rasm o'lchami o'zgartirilmadi");
        img
    };

    let mut buffer = Vec::new();
    let mut cursor = Cursor::new(&mut buffer);

    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, 80);
    
    match encoder.encode(
        new_img.as_bytes(),
        new_img.width(),
        new_img.height(),
        new_img.color().into()
    ) {
        Ok(_) => {
            log::info!("JPEG encoding muvaffaqiyatli");
        },
        Err(e) => {
            log::error!("JPEG encoding xatolik: {}", e);
            new_img.write_to(&mut cursor, ImageFormat::Jpeg)
                .map_err(|e| format!("Rasm saqlashda xatolik: {}", e))?;
        }
    }

    log::info!("Siqilgan rasm hajmi: {} bayt ({:.1} KB)", buffer.len(), buffer.len() as f64 / 1024.0);
    Ok(buffer)
}

#[allow(dead_code)]
pub fn create_demo_image() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let width = 500u32;
    let height = 300u32;

    let mut img = RgbImage::new(width, height);

    // Gradient yaratish
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width) as u8;
            let g = ((y * 255) / height) as u8;
            let b = 128u8;
            img.put_pixel(x, y, image::Rgb([r, g, b]));
        }
    }

    let mut buffer = Vec::new();
    let mut cursor = Cursor::new(&mut buffer);

    let dynamic_img = image::DynamicImage::ImageRgb8(img);
    dynamic_img.write_to(&mut cursor, ImageFormat::Jpeg)?;

    Ok(buffer)
}

pub fn calculate_compression_stats(
    original_size: usize,
    compressed_size: usize,
) -> CompressionStats {
    let original_kb = original_size / 1024;
    let compressed_kb = compressed_size / 1024;
    let saved_kb = original_kb.saturating_sub(compressed_kb);
    let saved_percent = if original_kb > 0 {
        (saved_kb * 100) / original_kb
    } else {
        0
    };

    CompressionStats {
        original_kb,
        compressed_kb,
        saved_kb,
        saved_percent,
    }
}

#[derive(Debug)]
pub struct CompressionStats {
    pub original_kb: usize,
    pub compressed_kb: usize,
    pub saved_kb: usize,
    pub saved_percent: usize,
}

impl CompressionStats {
    pub fn format_message(&self) -> String {
        format!(
            "✅ Tayyor!\n📊 Asl hajm: {} KB\n📉 Yangi hajm: {} KB\n💾 Tejaldi: {} KB ({}%)",
            self.original_kb, self.compressed_kb, self.saved_kb, self.saved_percent
        )
    }
}
