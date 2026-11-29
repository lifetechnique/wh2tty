mod bot;
mod wh_crypt_chat;

use bot::start_listener;
use crossterm::style::Stylize;
use wh_crypt_chat::webhook_chat;
use inquire::{self, Password, Text};
use console::Term;
use std::sync::OnceLock;
use rustyline_async::{Readline, ReadlineEvent};

pub static USERNAME: OnceLock<String> = OnceLock::new();
const BOT_TOKEN: &str = "ur_token_here";
const ART: &str = r#"
    
                  888       .d8888b.  888    888             
                  888      d88P  Y88b 888    888             
                  888             888 888    888             
    888  888  888 88888b.       .d88P 888888 888888 888  888 
    888  888  888 888 "88b  .od888P"  888    888    888  888 
    888  888  888 888  888 d88P"      888    888    888  888 
    Y88b 888 d88P 888  888 888"       Y88b.  Y88b.  Y88b 888 
     "Y8888888P"  888  888 888888888   "Y888  "Y888  "Y88888 
                                                         888 
                                                    Y8b d88P 
                                                     "Y88P"   

"#;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
loop {
    println!("{}", ART);

    let input_username = Text::new("username: ").prompt()?;
    let username = input_username.clone(); USERNAME.set(input_username).unwrap();
    let webhook_url = Text::new("webhook url: ").prompt()?;
    let password = Password::new("password: ").prompt()?;

    let _ = Term::stdout().clear_screen();

    let (mut rl, stdout) = Readline::new(">> ".green().to_string())?;

    let key = wh_crypt_chat::derive_key(&password);

    start_listener(BOT_TOKEN.to_string(), key, webhook_url.clone(), stdout).await;
    loop {
        match rl.readline().await {
            Ok(ReadlineEvent::Line(line)) => {
                let text = line.trim().to_string();
                if text.is_empty() {
                    continue;
                }

                rl.add_history_entry(text.clone());
                if let Err(_) = webhook_chat(username.clone(), webhook_url.clone(), text, key).await {
                    eprintln!("\r\x1b[2Ktry again")
                }
            }
            Ok(ReadlineEvent::Eof) | Ok(ReadlineEvent::Interrupted) => break,
            Err(e) => {
                let _ = eprintln!("error: {}", e);
                break;
            }
        }
    }
}
}
