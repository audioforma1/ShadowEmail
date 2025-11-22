const LOGO: &str = r#"  ░██████   ░██                          ░██                                 ░███     ░███            ░██░██ 
 ░██   ░██  ░██                          ░██                                 ░████   ░████               ░██ 
░██         ░████████   ░██████    ░████████  ░███████  ░██    ░██    ░██    ░██░██ ░██░██  ░██████   ░██░██ 
 ░████████  ░██    ░██       ░██  ░██    ░██ ░██    ░██ ░██    ░██    ░██    ░██ ░████ ░██       ░██  ░██░██ 
        ░██ ░██    ░██  ░███████  ░██    ░██ ░██    ░██  ░██  ░████  ░██     ░██  ░██  ░██  ░███████  ░██░██ 
 ░██   ░██  ░██    ░██ ░██   ░██  ░██   ░███ ░██    ░██   ░██░██ ░██░██      ░██       ░██ ░██   ░██  ░██░██ 
  ░██████   ░██    ░██  ░█████░██  ░█████░██  ░███████     ░███   ░███       ░██       ░██  ░█████░██ ░██░██                                                                                                                                                                                                                                                       
"#;

use std::io::{self, Write};
use reqwest::Client;
use serde_json::json;
use tokio;

fn read_input(prompt: &str) -> String {
    let mut input = String::new();
    print!("{}", prompt);
    io::stdout().flush().expect("Flush error");
    io::stdin().read_line(&mut input).expect("Read error");
    input.trim().to_string()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("{}", LOGO);
    let api_key = read_input("API KEY: ");

    let client = Client::new();

    let body = json!({
        "note": "alias via Rust"
    });

    let resp = client
        .post("https://app.simplelogin.io/api/alias/random/new")
        .header("Authentication", api_key)
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        eprintln!("Errore API ({}): {}", resp.status(), resp.text().await?);
        return Ok(());
    }

    let json_resp: serde_json::Value = resp.json().await?;
    if let Some(email) = json_resp.get("email").and_then(|v| v.as_str()) {
        println!("Alias generato: {}", email);
    } else {
        println!("Risposta API senza campo 'email': {json_resp}");
    }

    Ok(())
}
