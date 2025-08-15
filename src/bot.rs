use grammers_client::{Client, Config as GrammersConfig, Update};
use grammers_session::Session;
use log::info;
use crate::config::Config;
use crate::handlers::MessageHandler;

pub struct TelegramBot {
    client: Client,
}

impl TelegramBot {
    pub async fn new(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        info!("Image Compressor Bot ishga tushmoqda...");

        let session = Self::load_or_create_session(&config.session_file).await;

        let grammers_config = GrammersConfig {
            session,
            api_id: config.api_id,
            api_hash: config.api_hash.clone(),
            params: Default::default(),
        };

        let client = match Client::connect(grammers_config).await {
            Ok(client) => {
                info!("Telegram server ga muvaffaqiyatli ulanildi");
                client
            },
            Err(e) => {
                eprintln!("Telegram server ga ulanishda xatolik: {}", e);
                return Err(format!("Telegram server ga ulanishda xatolik: {}", e).into());
            }
        };

        Self::authenticate_bot(&client, &config).await?;

        Ok(TelegramBot { client })
    }

    async fn load_or_create_session(session_file: &str) -> Session {
        if tokio::fs::metadata(session_file).await.is_ok() {
            match Session::load_file(session_file) {
                Ok(session) => {
                    info!("Mavjud session yuklandi");
                    session
                },
                Err(e) => {
                    info!("Session yuklashda xatolik: {}, yangi session yaratilmoqda", e);
                    Session::new()
                }
            }
        } else {
            info!("Session fayli topilmadi, yangi session yaratilmoqda");
            Session::new()
        }
    }

    async fn authenticate_bot(client: &Client, config: &Config) -> Result<(), Box<dyn std::error::Error>> {
        if !client.is_authorized().await? {
            match client.bot_sign_in(&config.bot_token).await {
                Ok(_) => {
                    info!("Bot muvaffaqiyatli autentifikatsiya qilindi");
                    // Session saqlashni sinab ko'ramiz, xato bo'lsa davom etamiz
                    if let Err(e) = client.session().save_to_file(&config.session_file) {
                        eprintln!("Session saqlashda xatolik (davom etamiz): {}", e);
                    } else {
                        info!("Session saqlandi");
                    }
                },
                Err(e) => {
                    eprintln!("Bot autentifikatsiyasida xatolik: {}", e);
                    return Err(format!("Bot autentifikatsiyasida xatolik: {}", e).into());
                }
            }
        } else {
            info!("Bot allaqachon autentifikatsiya qilingan");
        }

        Ok(())
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Bot tayyor. Xabarlarni kutmoqda...");

        loop {
            match self.client.next_update().await? {
                Update::NewMessage(message) if !message.outgoing() => {
                    if let Err(e) = MessageHandler::handle_message(&self.client, &message).await {
                        eprintln!("Xabarni qayta ishlashda xatolik: {}", e);
                    }
                }
                _ => {}
            }
        }
    }
}
