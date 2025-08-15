# Image Compressor Bot 🤖📸

Grammers kutubxonasi yordamida yozilgan rasm siqish Telegram boti. Modular arxitektura bilan yozilgan.

## Arxitektura 🏗️

```
src/
├── main.rs              # Asosiy kirish nuqtasi  
├── lib.rs              # Kutubxona modullari
├── config.rs           # Konfiguratsiya va env variables
├── bot.rs              # Telegram bot asosiy logikasi
├── handlers.rs         # Xabar handlerlari va buyruqlar
└── image_processor.rs  # Rasm siqish logikasi
```

### Modullar tafsiloti:

- **`config.rs`** - Environment o'zgaruvchilarini yuklash va validatsiya
- **`bot.rs`** - TelegramBot struct va ulanish logikasi  
- **`handlers.rs`** - Har xil xabar turlari uchun handlerlar
- **`image_processor.rs`** - Rasm siqish algoritmlari
- **`main.rs`** - Barcha modullarni birlashtirish

## Xususiyatlari ✨

- 📸 Rasm hajmini kamaytirish
- 🎯 Sifatni optimallashtirish  
- ⚡ Tez ishlash
- 🔄 JPG, PNG, WebP formatlarini qo'llab-quvvatlash
- 📊 Siqish statistikasini ko'rsatish
- 🏗️ Modular arxitektura
- 🔧 Konfiguratsiya orqali boshqarish

## O'rnatish 🛠️

1. Repositoriyani klonlash:
```bash
git clone <your-repo-url>
cd image-compressor-bot
```

2. Dependencies o'rnatish:
```bash
cargo build
```

3. Environment o'zgaruvchilarini o'rnatish:

`.env` faylini tahrirlang va quyidagi ma'lumotlarni kiriting:

### Telegram API ma'lumotlarini olish:

1. **API_ID va API_HASH olish:**
   - https://my.telegram.org ga kiriting
   - Login qiling
   - "API Development Tools" bo'limiga o'ting
   - Yangi app yarating va API ID va API Hash ni oling

2. **Bot Token olish:**
   - Telegram da @BotFather botini toping
   - `/newbot` buyrug'ini yuboring
   - Bot nomi va username ni kiriting
   - Token ni oling

3. `.env` faylini to'ldiring:
```env
API_ID=your_api_id_here
API_HASH=your_api_hash_here
BOT_TOKEN=your_bot_token_here
```

## Ishga tushirish 🚀

```bash
# Environment o'zgaruvchilarini yuklash va botni ishga tushirish
./run.sh
```

yoki

```bash
# To'g'ridan-to'g'ri ishga tushirish
API_ID=your_api_id API_HASH=your_api_hash BOT_TOKEN=your_bot_token cargo run
```

## Foydalanish 📱

1. Botni telegram da toping
2. `/start` buyrug'i bilan boshlang
3. Rasm yuboring
4. Siqilgan rasmni qabul qiling!

## Buyruqlar 💡

- `/start` - Botni ishga tushirish
- `/help` - Yordam olish

## Kod tuzilmasi 📚

### Config moduli
Environment o'zgaruvchilarini boshqaradi va konfiguratsiya yaratadi.

### Bot moduli  
TelegramBot struct orqali asosiy bot funksiyalarini ta'minlaydi.

### Handlers moduli
Har xil xabar turlari uchun alohida handlerlar mavjud:
- `/start` va `/help` buyruqlari
- Rasm xabarlari
- Media va hujjatlar
- Noma'lum xabarlar

### Image Processor moduli
Rasm siqish algoritmlari va statistika hisoblash.

## Joriy holat 📋

Bot hozirda asosiy strukturaga ega va quyidagi funksiyalarni qo'llab-quvvatlaydi:
- ✅ Modular arxitektura
- ✅ Environment configuration  
- ✅ Buyruq handling
- ✅ Rasm detection
- ✅ Error handling

Keyingi versiyalarda:
- Rasm yuklab olish va qayta ishlash
- To'liq siqish algoritmlari
- Statistika ko'rsatish

## Texnik tafsilotlar 🔧

- **Til**: Rust
- **Framework**: Grammers 0.7
- **Rasm ishlash**: image crate 0.24
- **Async runtime**: Tokio 1.x
- **Logging**: env_logger

## Development 👨‍💻

Kodni kengaytirish uchun:
1. Yangi handler `handlers.rs` ga qo'shing
2. Rasm processing `image_processor.rs` da kengaytiring  
3. Config yangi parametrlarni `config.rs` ga qo'shing

## Litsenziya 📄

MIT License
