#!/bin/bash

# Environment o'zgaruvchilarini yuklash
if [ -f .env ]; then
    # Izohlarni va bo'sh qatorlarni olib tashlash
    export $(grep -v '^#' .env | grep -v '^$' | xargs)
else
    echo ".env fayli topilmadi!"
    echo "Iltimos .env faylini yarating va quyidagi ma'lumotlarni kiriting:"
    echo "API_ID=your_api_id"
    echo "API_HASH=your_api_hash" 
    echo "BOT_TOKEN=your_bot_token"
    exit 1
fi

echo "🤖 Image Compressor Bot ishga tushirilmoqda..."
cargo run --release
