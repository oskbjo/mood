use std::error::Error;

use reqwest::Response;
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let url: &str = "http://localhost:8096/Sessions";
    let api_key: &str = "7c3ebb8b9aad4b8d82a56b1a3507847a";

    let client: Client = Client::new();
    let response: Response = client
        .get(url)
        .header(
            reqwest::header::AUTHORIZATION,
            format!("MediaBrowser Token=\"{}\"", api_key),
        )
        .send()
        .await?;

    let ans: String = response.text().await?;
    let play_state: String = ans
        .split("PlayState")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let is_paused: bool = play_state.contains("IsPaused");

    println!("{}", ans);
    // println!("{}", play_state);
    println!("{}", is_paused);
    Ok(())
}
