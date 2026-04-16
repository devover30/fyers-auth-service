use crate::helpers::app_id_hash;
use crate::{error::ApiError, models::ValidateAuthResp};
use reqwest::Client;
use serde_json::Value;
use std::io::{self, Write};
use url::Url;

pub async fn fetch_user_profile(app_id: String, access_token: String) -> Result<String, ApiError> {
    let auth_header = format!("{}:{}", app_id, access_token);
    let client = Client::new();

    let resp = client
        .get("https://api-t1.fyers.in/api/v3/profile")
        .header("Authorization", auth_header)
        .send()
        .await?;

    let json: Value = resp.json().await.unwrap();

    if json.get("s").unwrap() == "error" && json.get("code").unwrap() == -8 {
        return Err(ApiError::AuthenticationFailed);
    }

    Ok(access_token)
}

pub async fn fetch_access_token(
    app_id: String,
    redirect_uri: String,
    secret_key: String,
) -> Result<String, ApiError> {
    let state = "stock_buy_alert";
    // --- Step 1: build the login URL (user must open and login) ---
    let mut auth_url = Url::parse("https://api-t1.fyers.in/api/v3/generate-authcode")?;
    auth_url
        .query_pairs_mut()
        .append_pair("client_id", &app_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("state", state);

    println!("Open this URL in a browser, login, and allow access:");
    println!("{}", auth_url);

    // Paste the `code` you received on your redirect URI
    print!("Enter the `code` from the redirect URI: ");
    io::stdout().flush()?;
    let mut code = String::new();
    io::stdin().read_line(&mut code)?;
    let code = code.trim();

    // --- Step 2: validate-authcode using SHA-256(app_id:app_secret) ---
    let app_id_hash = app_id_hash(&app_id, &secret_key);

    let client = Client::new();

    let token_resp: ValidateAuthResp = client
        .post("https://api-t1.fyers.in/api/v3/validate-authcode")
        .json(&serde_json::json!({
            "grant_type": "authorization_code",
            "appIdHash": app_id_hash,
            "code": code
        }))
        .send()
        .await?
        .error_for_status()? // surface API errors
        .json()
        .await?;

    println!("{:?}", token_resp);

    Ok(token_resp.access_token.unwrap())
}
