use std::env::VarError;

use rift::rso::{RsoClient, authorize_url};

fn variable_or(name: &str, fallback: &str) -> Result<String, VarError> {
    match std::env::var(name) {
        Err(VarError::NotPresent) => Ok(fallback.to_string()),
        result => result,
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    match dotenvy::dotenv() {
        Err(error) if !error.not_found() => return Err(error.into()),
        _ => {}
    }

    let client_id = variable_or("RSO_CLIENT_ID", "your-client-id")?;
    let redirect_uri = variable_or("RSO_REDIRECT_URI", "https://app.example/callback")?;

    let url = authorize_url(&client_id, &redirect_uri, &["openid", "cpid"]);

    println!("1. Send the user to sign in:");
    println!("   {url}");
    println!();
    println!("2. Riot redirects back with a `code` query parameter.");
    println!("3. Exchange it for tokens:");
    println!("     let rso = RsoClient::new()?;");
    println!("     let tokens = rso");
    println!("         .token_exchange(client_id, client_secret, code, redirect_uri)");
    println!("         .await?;");

    let (Ok(client_secret), Ok(code)) =
        (std::env::var("RSO_CLIENT_SECRET"), std::env::var("RSO_CODE"))
    else {
        println!();
        println!("(set RSO_CLIENT_SECRET and RSO_CODE to perform a live exchange)");
        return Ok(());
    };

    let rso = RsoClient::new()?;

    let tokens = rso.token_exchange(&client_id, &client_secret, &code, &redirect_uri).await?;

    println!();
    println!("access token expires in {} seconds", tokens.expires_in);

    Ok(())
}
