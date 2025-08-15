mod config;
mod image_processor;
mod handlers;
mod bot;

use config::Config;
use bot::TelegramBot;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let config = Config::from_env()?;

    let telegram_bot = TelegramBot::new(config).await?;
    telegram_bot.run().await?;

    Ok(())
}
