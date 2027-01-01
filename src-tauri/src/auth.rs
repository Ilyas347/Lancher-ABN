//! Microsoft sign-in with the device-code flow. Only accounts that own the game are added.
use crate::{mc::http, store::*};
use serde_json::{json, Value};
use std::time::Duration;

const OAUTH: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0";
const SCOPE: &str = "XboxLive.signin offline_access";

pub fn client_id() -> String {
    std::env::var("ABN_CLIENT_ID").unwrap_or_else(|_| include_str!("../client_id.txt").into()).trim().to_string()
}

fn text<'a>(v: &'a Value, k: &str) -> Res<&'a str> { v[k].as_str().ok_or_else(|| format!("sign-in reply had no {k}")) }

pub async fn start() -> Res<Value> {
    if client_id().is_empty() { return Err("no_client_id".into()); }
    let v: Value = http().post(format!("{OAUTH}/devicecode")).form(&[("client_id", client_id().as_str()), ("scope", SCOPE)])
        .send().await.map_err(err)?.json().await.map_err(err)?;
    if v["device_code"].is_string() { Ok(v) } else { Err(v["error_description"].as_str().unwrap_or("sign-in could not start").into()) }
}

/// Poll until the player finishes in the browser.
pub async fn finish(code: &Value) -> Res<Account> {
    let mut wait = code["interval"].as_u64().unwrap_or(5);
    let end = now() + code["expires_in"].as_u64().unwrap_or(900);
    while now() < end {
        tokio::time::sleep(Duration::from_secs(wait)).await;
        let sent = http().post(format!("{OAUTH}/token")).form(&[("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id().as_str()), ("device_code", text(code, "device_code")?)]).send().await;
        let Ok(r) = sent else { continue };
        let v: Value = r.json().await.map_err(err)?;
        match v["error"].as_str() {
            None => return minecraft(&v).await,
            Some("authorization_pending") => {}
            Some("slow_down") => wait += 5,
            Some("authorization_declined") => return Err("declined".into()),
            Some("expired_token") => break,
            Some(e) => return Err(v["error_description"].as_str().unwrap_or(e).into()),
        }
    }
    Err("expired".into())
}

pub enum Refresh { Ok(Account), Offline, Failed(String) }

pub async fn refresh(a: &Account) -> Refresh {
    if a.expires > now() + 600 { return Refresh::Ok(a.clone()); }
    let token = match unseal(&a.refresh) { Ok(t) => t, Err(e) => return Refresh::Failed(e) };
    let sent = http().post(format!("{OAUTH}/token")).form(&[("grant_type", "refresh_token"), ("client_id", client_id().as_str()),
        ("refresh_token", token.as_str()), ("scope", SCOPE)]).send().await;
    let r = match sent { Ok(r) => r, Err(e) if e.is_connect() || e.is_timeout() => return Refresh::Offline, Err(e) => return Refresh::Failed(err(e)) };
    let v: Value = match r.json().await { Ok(v) => v, Err(e) => return Refresh::Failed(err(e)) };
    if v["error"].is_string() { return Refresh::Failed("sign_in_again".into()); }
    match minecraft(&v).await { Ok(a) => Refresh::Ok(a), Err(e) => Refresh::Failed(e) }
}

async fn post(url: &str, body: Value) -> Res<(u16, Value)> {
    let r = http().post(url).header("Accept", "application/json").json(&body).send().await.map_err(err)?;
    Ok((r.status().as_u16(), r.json().await.unwrap_or(Value::Null)))
}

async fn minecraft(ms: &Value) -> Res<Account> {
    let (_, xbl) = post("https://user.auth.xboxlive.com/user/authenticate", json!({
        "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={}", text(ms, "access_token")?) },
        "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT" })).await?;
    let (_, xsts) = post("https://xsts.auth.xboxlive.com/xsts/authorize", json!({
        "Properties": { "SandboxId": "RETAIL", "UserTokens": [text(&xbl, "Token")?] },
        "RelyingParty": "rp://api.minecraftservices.com/", "TokenType": "JWT" })).await?;
    match xsts["XErr"].as_u64() {
        Some(2148916233) => return Err("no_xbox".into()),
        Some(2148916236..=2148916238) => return Err("child_account".into()),
        Some(e) => return Err(format!("Xbox error {e}")),
        None => {}
    }
    let uhs = xsts.pointer("/DisplayClaims/xui/0/uhs").and_then(Value::as_str).ok_or("Xbox reply had no user")?;
    let (status, mc) = post("https://api.minecraftservices.com/authentication/login_with_xbox",
        json!({ "identityToken": format!("XBL3.0 x={uhs};{}", text(&xsts, "Token")?) })).await?;
    // Mojang answers 403 until it approves the application id.
    if status == 403 { return Err("app_not_approved".into()); }
    let token = text(&mc, "access_token")?;
    let r = http().get("https://api.minecraftservices.com/minecraft/profile").bearer_auth(token).send().await.map_err(err)?;
    if r.status() == 404 { return Err("not_owned".into()); }
    let p: Value = r.error_for_status().map_err(err)?.json().await.map_err(err)?;
    Ok(Account { id: text(&p, "id")?.into(), name: text(&p, "name")?.into(), refresh: seal(text(ms, "refresh_token")?)?,
        token: seal(token)?, expires: now() + mc["expires_in"].as_u64().unwrap_or(3600) })
}
