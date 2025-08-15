pub mod config;
pub mod image_processor;
pub mod handlers;
pub mod bot;

pub use config::Config;
pub use bot::TelegramBot;
pub use image_processor::{compress_image, calculate_compression_stats, CompressionStats};
pub use handlers::{MessageHandler, BotMessages};
