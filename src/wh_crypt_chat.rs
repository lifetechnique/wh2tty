use std::{io::Write, path::Path};
use argon2::Argon2;
use base64::prelude::*;
use aes_gcm::{
    Aes256Gcm, aead::{Aead, Generate, KeyInit}
};
use serde_json::json;
use reqwest::{Client, multipart::{self, Part}};

pub fn derive_key(password: &str) -> [u8; 32] {
    const ARGON_SALT: &[u8] = b"put_ur_salt_here";
    let mut key = [0u8; 32];
    Argon2::default().hash_password_into(password.as_bytes(), ARGON_SALT, &mut key).expect("argon error");
    key
    }

pub async fn send_picture(name: String, text: String, webhook_url: String, client: Client) -> Result<(), Box<dyn std::error::Error>> {
    let raw = text.strip_prefix("/img ");
    let path = Path::new(match raw {
        Some(p) => p,
        None => {
            print!("\r\x1b[2KEXAMPLE: /img path/to/your/picture.png\n");
            std::io::stdout().flush()?;
            "none"
        }
    });

    let img_bytes = tokio::fs::read(path).await?;
    let img = Part::bytes(img_bytes).file_name("file.png");

    let form = multipart::Form::new();
    let js = form.text("username", name).part("content", img);
    let _ = client.post(webhook_url).multipart(js).send().await?;
    
    Ok(())
}

pub async fn webhook_chat(name: String, webhook_url: String, text: String, key: [u8; 32]) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    if text.contains("/img") {
        send_picture(name.clone(), text.clone(), webhook_url.clone(), client.clone()).await?;
        return Ok(())
    }

    let cipher = Aes256Gcm::new(&key.into());
    let nonce = aes_gcm::Nonce::generate();
    let ciphertext = cipher.encrypt(&nonce, text.as_bytes())?;

    let mut ciphervector = nonce.as_slice().to_vec();
    ciphervector.extend_from_slice(&ciphertext);

    let base64cipher = BASE64_STANDARD.encode(&ciphervector);

    let payload = json!({
        "username": name,
        "content": base64cipher,
    });

    let _ = client.post(webhook_url).json(&payload).send().await?;
    Ok(())
}