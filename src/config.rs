use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub bot_token: String,
    pub session_file: String,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let api_id = match env::var("API_ID") {
            Ok(id) => match id.parse::<i32>() {
                Ok(parsed_id) => parsed_id,
                Err(e) => {
                    eprintln!("API_ID ni parserlashda xatolik: {}", e);
                    return Err(format!("API_ID ni parserlashda xatolik: {}", e).into());
                }
            },
            Err(e) => {
                eprintln!("API_ID environment variable topilmadi: {}", e);
                return Err(format!("API_ID environment variable topilmadi: {}", e).into());
            }
        };

        let api_hash = match env::var("API_HASH") {
            Ok(hash) => hash,
            Err(e) => {
                eprintln!("API_HASH environment variable topilmadi: {}", e);
                return Err(format!("API_HASH environment variable topilmadi: {}", e).into());
            }
        };

        let bot_token = match env::var("BOT_TOKEN") {
            Ok(token) => token,
            Err(e) => {
                eprintln!("BOT_TOKEN environment variable topilmadi: {}", e);
                return Err(format!("BOT_TOKEN environment variable topilmadi: {}", e).into());
            }
        };

        Ok(Config {
            api_id,
            api_hash,
            bot_token,
            session_file: "./bot.session".to_string(),
        })
    }
}
