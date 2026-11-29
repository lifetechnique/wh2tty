use base64::prelude::*;
use aes_gcm::{
    Aes256Gcm,
    aead::{Aead,  KeyInit}
};
use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::prelude::*;
use std::io::{self, Write};
use rustyline_async::SharedWriter;
use image;
use reqwest;
use icy_sixel;

pub async fn decrypt(cipher: &Aes256Gcm, text: &str) -> Option<String> {
    let decoded_bytes = BASE64_STANDARD.decode(&text).ok()?;
    
    if decoded_bytes.len() < 28 {
        return None
    };
    
    let (nonce_bytes, ciphertext) = decoded_bytes.split_at(12);
    let nonce = aes_gcm::Nonce::try_from(nonce_bytes).ok()?;
    
    let textbytes = cipher.decrypt(&nonce, ciphertext).ok()?;
    String::from_utf8(textbytes).ok()
}

pub async fn show_image(client: &reqwest::Client, url: &str, mut writer: SharedWriter) -> Result<(), Box<dyn std::error::Error>> {
    let img_bytes = client.get(url).send().await?.bytes().await?;
    let img = image::load_from_memory(&img_bytes)?;

    let size = img.thumbnail(600, 600).to_rgba8();
    let (w, h) = size.dimensions();

    let pic = icy_sixel::SixelImage::from_rgba(size.into_raw(), w as usize, h as usize).encode()?;
    let _ = writeln!(writer, "{}", pic);
    Ok(())
}

struct ChatListener {
    channel_id: u64,
    client: reqwest::Client,
    cipher: Aes256Gcm,
    printer: SharedWriter
}

#[async_trait]
impl EventHandler for ChatListener {
    async fn message(&self, _ctx: Context, msg: Message) {
        let mut writer = self.printer.clone();
        let my_username = crate::USERNAME.get().unwrap();

        if msg.channel_id.get() != self.channel_id  {
            return;
        }

        if &msg.author.name == my_username {
            return;
        }

        if !msg.content.is_empty() {
            let text_to_show = match decrypt(&self.cipher, &msg.content).await {
                Some(decrypted) => decrypted,
                None => msg.content.clone(),
            };
            let _ = writeln!(writer, "\r[{}]: {}", msg.author.name, text_to_show);
        }

        for attachment in &msg.attachments {
            let url = &attachment.url;
            let _ = writeln!(writer, "\r[{}]: ", msg.author.name);
            let _ = writer.flush();
            let _ = show_image(&self.client, &url, writer.clone()).await;
        }

        let _ = io::stdout().flush();
    }
}

async fn find_channel_id(client: &reqwest::Client, webhook_url: String) -> u64 {
    loop {
        if let Ok(resp) = client.get(&webhook_url).send().await {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(id) = json["channel_id"].as_str().and_then(|s| s.parse().ok()) {
                    return id;
                }
            }
        }
        println!("\r\x1b[2Khold a sec...");
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}


pub async fn start_listener(bot_token: String, key: [u8; 32], webhook_url: String, printer: SharedWriter) {
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let http_client = reqwest::Client::new();
    let channel_id = find_channel_id(&http_client, webhook_url).await;
    let cipher = Aes256Gcm::new(&key.into());

    let mut client = match Client::builder(&bot_token, intents)
        .event_handler(ChatListener { channel_id, client: http_client, cipher, printer})
        .await
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("\rerr: {:?}", e);
            return;
        }
    };

    tokio::spawn(async move {
        if let Err(why) = client.start().await {
            eprintln!("\rerr: {:?}", why);
        }
    });
}
