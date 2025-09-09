use reqwest::{Client, StatusCode};
use serde::Serialize;
use std::env;
use std::time::Duration;

const BASE: &str = "https://console.vast.ai/api/v0";

#[derive(Serialize)]
struct ManageBody<'a> {
    // Vast uses the concept of “intended status”; `running` or `stopped`.
    // Label is optional; omit if you don’t need it.
    #[serde(rename = "intended_status")]
    intended_status: &'a str,
    // #[serde(skip_serializing_if = "Option::is_none")]
    // label: Option<&'a str>,
}

fn bearer() -> String {
    // Put your Vast API key in env: VAST_API_KEY
    format!("Bearer {}", env::var("VAST_API_KEY").expect("VAST_API_KEY not set"))
}

pub async fn stop_instance(id: u64) -> anyhow::Result<()> {
    let client = Client::builder().timeout(Duration::from_secs(30)).build()?;
    let url = format!("{BASE}/instances/{id}/");
    let body = ManageBody { intended_status: "stopped" };

    let res = client.put(&url)
        .header("Authorization", bearer())
        .header("Accept", "application/json")
        .json(&body)
        .send().await?;

    if res.status().is_success() { Ok(()) } else {
        Err(anyhow::anyhow!("stop failed: {} - {}", res.status(), res.text().await?))
    }
}

pub async fn start_instance(id: u64) -> anyhow::Result<()> {
    let client = Client::builder().timeout(Duration::from_secs(30)).build()?;
    let url = format!("{BASE}/instances/{id}/");
    let body = ManageBody { intended_status: "running" };

    let res = client.put(&url)
        .header("Authorization", bearer())
        .header("Accept", "application/json")
        .json(&body)
        .send().await?;

    if res.status().is_success() { Ok(()) } else {
        Err(anyhow::anyhow!("start failed: {} - {}", res.status(), res.text().await?))
    }
}

// Optional: single-call reboot if you just want stop+start
pub async fn reboot_instance(id: u64) -> anyhow::Result<()> {
    let client = Client::builder().timeout(Duration::from_secs(30)).build()?;
    let url = format!("{BASE}/instances/reboot/{id}/");

    let res = client.put(&url)
        .header("Authorization", bearer())
        .header("Accept", "application/json")
        .send().await?;

    if res.status().is_success() { Ok(()) } else {
        Err(anyhow::anyhow!("reboot failed: {} - {}", res.status(), res.text().await?))
    }
}

// (Optional) quick poll to see current/target state
pub async fn show_instance_raw(id: u64) -> anyhow::Result<String> {
    let client = Client::new();
    let url = format!("{BASE}/instances/{id}/");
    let res = client.get(&url)
        .header("Authorization", bearer())
        .header("Accept", "application/json")
        .send().await?;

    if res.status() == StatusCode::OK {
        Ok(res.text().await?)
    } else {
        Err(anyhow::anyhow!("show failed: {} - {}", res.status(), res.text().await?))
    }
}
