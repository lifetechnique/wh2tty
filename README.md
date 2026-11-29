# wh2tty

example: <img width="1550" height="611" alt="image" src="https://github.com/user-attachments/assets/78c64d6a-a05d-4272-a910-e683c241a991" />


An EXPERIMENTAL Rust terminal chat client that uses discord webhooks to send messages and images. Shitcode but it works

Once the bot is set up, people using a preconfigured build dont need a discord account or the discord app.

You can share one webhook url with everyone, or use a separate webhooks for each participant. All webhooks should point to the same channel. Separate webhooks can make the setup more stable.

The bot uses the `GUILD_MESSAGES` and `MESSAGE_CONTENT` gateway intents. Enable the Message Content Intent in the Discord Developer Portal and invite the bot to the server with access to the chat channel.

## Configure the bot token and argon salt before build

### Bot token

Set `BOT_TOKEN` in `src/main.rs`.

```rust
const BOT_TOKEN: &str = "YOUR_BOT_TOKEN";
```

!!keep the token private!!

### argon salt

Set `ARGON_SALT` in `src/wh_crypt_chat.rs`. Everyone in the conversation must use the same salt and password.

```rust
const ARGON_SALT: &[u8] = b"YOUR_ARGON_SALT";
```

Keep the value the same for all clients that need to read the same messages. Changing the password or salt means messages encrypted with the previous values can no longer be decrypted.

## Build

```bash
cargo build --release
```

Run the exe from target/release. Enter your username(actually just display name), webhook url, and password when prompted. The bot must be invited to the server and be able to view and read the chat channel.

## Send an image

```text
/img path/to/picture.png
```

images are not encrypted by this version (maybe i'll do it later). received images need a sixel-capable terminal
