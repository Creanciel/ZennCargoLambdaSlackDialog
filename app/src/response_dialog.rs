use lambda_http::{Body, Request};
use std::collections::HashMap;

pub async fn execute(request: &Request) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let slack_token = std::env::var("SLACK_TOKEN")?;

    // parse body
    let body_string = match request.body() {
        Body::Empty => "".to_owned(),
        Body::Text(s) => s.clone(),
        Body::Binary(b) => String::from_utf8_lossy(b).into_owned(),
    };
    let body_map = body_string
        .split('&')
        .filter_map(|pair| {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next()?.to_string();
            let value = urlencoding::decode(parts.next()?).ok()?.into_owned();
            Some((key, value))
        })
        .collect::<HashMap<String, String>>();

    // get trigger id
    let trigger_id = body_map
        .get("trigger_id")
        .ok_or("Failed to get trigger_id")?
        .to_owned();

    let dialog_json = serde_json::json!({
        "trigger_id": trigger_id,
        "view": {
            "type": "modal",
            "title": {
                "type": "plain_text",
                "text": "Dialog"
            },
            "blocks": [
                {
                    "type": "section",
                    "text": {
                        "type": "plain_text",
                        "text": "Hello Slack"
                    }
                }
            ]
        }
    });

    let client = reqwest::Client::new();
    client
        .post("https://slack.com/api/views.open")
        .header("Authorization", format!("Bearer {}", slack_token))
        .header("Content-Type", "application/json")
        .json(&dialog_json)
        .send()
        .await?;

    Ok(())
}
