use crate::image_processor::{calculate_compression_stats, compress_image};
use grammers_client::{types::Chat, types::Message, Client};
use log::{error, info};
use std::fs;
use tempfile::NamedTempFile;

pub struct BotMessages;

impl BotMessages {
    pub const WELCOME: &'static str = "👋 Salom! Men rasm siqish botiman.\n\n📸 Menga rasm yuboring va men uni siqib qaytaraman.\n\n✨ Xususiyatlar:\n• Rasm hajmini kamaytirish\n• Sifatni optimallashtirish\n• Tez ishlash";

    pub const HELP: &'static str = "📋 Yordam:\n\n1. Menga rasm yuboring\n2. Men uni siqib qaytaraman\n3. Faqat JPG, PNG, WebP formatlarini qo'llab-quvvatlayman\n\n⚡ Bot tez va bepul ishlaydi!";

    pub const PROCESSING: &'static str = "🔄 Rasm siqilmoqda...";
    pub const DOCUMENT_ERROR: &'static str = "📎 Hujjat o'rniga iltimos rasm yuboring";
    pub const UNKNOWN_COMMAND: &'static str =
        "❓ Menga rasm yuboring yoki /help buyrug'ini ishlating";
}

pub struct MessageHandler;

impl MessageHandler {
    pub async fn handle_start(
        client: &Client,
        chat: &Chat,
    ) -> Result<(), Box<dyn std::error::Error>> {
        client.send_message(chat, BotMessages::WELCOME).await?;
        Ok(())
    }

    pub async fn handle_help(
        client: &Client,
        chat: &Chat,
    ) -> Result<(), Box<dyn std::error::Error>> {
        client.send_message(chat, BotMessages::HELP).await?;
        Ok(())
    }

    pub async fn handle_photo(
        client: &Client,
        message: &Message,
    ) -> Result<(), Box<dyn std::error::Error>> {
        info!("Yangi rasm qabul qilindi");
        
        let chat = message.chat();

        client.send_message(&chat, BotMessages::PROCESSING).await?;

        let temp_file = NamedTempFile::new()?;
        let temp_path = temp_file.path();

        match message.download_media(temp_path).await {
            Ok(_) => {},
            Err(e) => {
                error!("Rasmni download qilishda xatolik: {}", e);
                client
                    .send_message(&chat, "❌ Rasmni download qilishda xatolik yuz berdi")
                    .await?;
                return Ok(());
            }
        }

        let image_data = match fs::read(temp_path) {
            Ok(data) => data,
            Err(e) => {
                error!("Faylni o'qishda xatolik: {}", e);
                client
                    .send_message(&chat, "❌ Faylni o'qishda xatolik yuz berdi")
                    .await?;
                return Ok(());
            }
        };

        let compressed_data = match compress_image(&image_data).await {
            Ok(data) => data,
            Err(e) => {
                error!("Rasm siqishda xatolik: {}", e);
                let error_message = if e.to_string().contains("Rasm formati aniqlanmadi") {
                    "❌ Rasm formati qo'llab-quvvatlanmaydi.\n\n✅ Qo'llab-quvvatlanadigan formatlar:\n• JPEG (.jpg, .jpeg)\n• PNG (.png)\n• WebP (.webp)\n• GIF (.gif)\n• BMP (.bmp)\n\nIltimos, boshqa formatdagi rasm yuboring."
                } else if e.to_string().contains("juda katta") {
                    "❌ Fayl hajmi juda katta.\n\n📏 Maksimal hajm: 20MB\nIltimos, kichikroq rasm yuboring."
                } else if e.to_string().contains("bo'sh") {
                    "❌ Fayl bo'sh yoki buzilgan.\nIltimos, to'g'ri rasm yuboring."
                } else {
                    "❌ Rasm siqishda xatolik yuz berdi. Iltimos, qaytadan urinib ko'ring."
                };
                client.send_message(&chat, error_message).await?;
                return Ok(());
            }
        };

        let stats = calculate_compression_stats(image_data.len(), compressed_data.len());
        let stats_message = stats.format_message();

        client.send_message(&chat, stats_message.as_str()).await?;

        info!(
            "Rasm muvaffaqiyatli siqildi. Original: {}KB, Siqilgan: {}KB",
            stats.original_kb, stats.compressed_kb
        );

        Ok(())
    }

    pub async fn handle_media(
        client: &Client,
        chat: &Chat,
    ) -> Result<(), Box<dyn std::error::Error>> {
        client
            .send_message(chat, BotMessages::DOCUMENT_ERROR)
            .await?;
        Ok(())
    }

    pub async fn handle_unknown(
        client: &Client,
        chat: &Chat,
    ) -> Result<(), Box<dyn std::error::Error>> {
        client
            .send_message(chat, BotMessages::UNKNOWN_COMMAND)
            .await?;
        Ok(())
    }

    pub async fn handle_message(
        client: &Client,
        message: &Message,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let chat = message.chat();
        let text = message.text();

        match text {
            "/start" => Self::handle_start(client, &chat).await?,
            "/help" => Self::handle_help(client, &chat).await?,
            _ => {
                if message.photo().is_some() {
                    Self::handle_photo(client, message).await?;
                } else if text.is_empty() && message.media().is_some() {
                    Self::handle_media(client, &chat).await?;
                } else if !text.is_empty() && text != "/start" && text != "/help" {
                    Self::handle_unknown(client, &chat).await?;
                }
            }
        }

        Ok(())
    }
}
