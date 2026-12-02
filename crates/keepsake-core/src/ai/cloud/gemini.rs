//! Gemini (Google), through `generateContent` (ADR-038).
//!
//! Google recommends its newer Interactions API for new work but says
//! `generateContent` "remains fully supported"; it is the documented, stable
//! one. The photo goes inline; the answer is held to the tag schema with
//! `responseJsonSchema`. On the free tier Google may use what is sent to
//! improve its products, so Settings asks for a key from a project with
//! billing.

use serde_json::{json, Value};

use super::{base64, fail, http_error, tag_task, tidy, CloudModel, CloudTags, Provider, Task};
use crate::ai::AiError;

/// The API, up to the model id.
pub const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models/";

/// Why an answer stopped that means Gemini will not tag this photo.
const BLOCKED: [&str; 9] = [
    "SAFETY",
    "RECITATION",
    "BLOCKLIST",
    "PROHIBITED_CONTENT",
    "SPII",
    "IMAGE_SAFETY",
    "IMAGE_PROHIBITED_CONTENT",
    "IMAGE_RECITATION",
    "LANGUAGE",
];

/// The URL for a model.
pub fn url(model: CloudModel) -> String {
    format!("{API_BASE}{}:generateContent", model.id())
}

/// The URL, headers and body for one photo.
pub(crate) fn call(
    model: CloudModel,
    key: &str,
    jpeg: &[u8],
    task: &Task,
) -> (String, Vec<(&'static str, String)>, Value) {
    let headers = vec![
        ("content-type", "application/json".to_owned()),
        ("x-goog-api-key", key.to_owned()),
    ];
    (url(model), headers, body(jpeg, task))
}

/// The request body for tagging one photo (the model is in the URL).
pub fn request(jpeg: &[u8], names: &[String]) -> Value {
    body(jpeg, &tag_task(Provider::Gemini, names))
}

/// `additionalProperties` taken out everywhere: Google's docs do not list
/// it for answers.
fn without_additional(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.remove("additionalProperties");
            o.values_mut().for_each(without_additional);
        }
        Value::Array(a) => a.iter_mut().for_each(without_additional),
        _ => {}
    }
}

/// The request body for one photo and `task`. `responseJsonSchema` takes
/// JSON Schema.
pub(crate) fn body(jpeg: &[u8], task: &Task) -> Value {
    let mut s = task.schema.clone();
    without_additional(&mut s);
    let mut parts = Vec::new();
    if !jpeg.is_empty() {
        parts.push(json!({"inlineData": {"mimeType": "image/jpeg", "data": base64(jpeg)}}));
    }
    parts.push(json!({"text": task.ask}));
    let mut body = json!({
        "systemInstruction": {"parts": [{"text": task.system}]},
        "contents": [{"role": "user", "parts": parts}],
        "generationConfig": {
            "responseMimeType": "application/json",
            "responseJsonSchema": s,
            "thinkingConfig": {"thinkingLevel": "LOW"},
            "maxOutputTokens": 16000,
        },
    });
    if task.web_search {
        // Grounded in Google Search; free text, as for the other providers.
        if let Some(g) = body["generationConfig"].as_object_mut() {
            g.remove("responseMimeType");
            g.remove("responseJsonSchema");
        }
        body["tools"] = json!([{"google_search": {}}]);
    }
    body
}

/// Read the API's answer to the tagging question.
pub fn parse_response(status: u16, body: &str, names: &[String]) -> Result<CloudTags, AiError> {
    let (text, model) = answer(status, body, &tag_task(Provider::Gemini, names))?;
    tidy(Provider::Gemini, &text, names, &model)
}

/// The answer's JSON text and the model that gave it.
pub(crate) fn answer(status: u16, body: &str, task: &Task) -> Result<(String, String), AiError> {
    const P: Provider = Provider::Gemini;
    let declined = || {
        fail(
            format!("Gemini declined to {} this photo", task.verb),
            false,
        )
    };
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    if status != 200 {
        let message = v["error"]["message"].as_str().unwrap_or("");
        // A bad key is a 400 with its own reason, not a 401.
        let bad_key = v["error"]["details"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|d| d["reason"] == "API_KEY_INVALID")
            || message.contains("API key not valid");
        return Err(if bad_key {
            http_error(P, 401, message)
        } else {
            http_error(P, status, message)
        });
    }
    if v["promptFeedback"]["blockReason"].is_string() {
        return Err(declined());
    }
    let candidate = &v["candidates"][0];
    let reason = candidate["finishReason"].as_str().unwrap_or("");
    if BLOCKED.contains(&reason) {
        return Err(declined());
    }
    if reason == "MAX_TOKENS" {
        return Err(fail("Gemini's answer was cut short".into(), true));
    }
    // The answer's text, without any thoughts.
    let text: String = candidate["content"]["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["thought"] != true)
        .filter_map(|p| p["text"].as_str())
        .collect();
    if text.trim().is_empty() {
        return Err(fail(format!("Gemini's answer had no {}", task.noun), true));
    }
    Ok((text, v["modelVersion"].as_str().unwrap_or("").to_owned()))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{names, tagger, Fake};
    use super::super::{Tagger, ASK, SYSTEM};
    use super::*;

    fn ok(text: &str) -> String {
        json!({
            "modelVersion": "gemini-3.6-flash",
            "candidates": [{
                "finishReason": "STOP",
                "content": {"role": "model", "parts": [
                    {"text": "Looking at the photo…", "thought": true},
                    {"text": text},
                ]},
            }],
        })
        .to_string()
    }

    #[test]
    fn the_request_sends_the_photo_the_list_and_a_schema() {
        let r = request(b"foo", &names());
        let parts = &r["contents"][0]["parts"];
        assert_eq!(parts[0]["inlineData"]["mimeType"], "image/jpeg");
        assert_eq!(parts[0]["inlineData"]["data"], "Zm9v");
        let ask = parts[1]["text"].as_str().unwrap();
        assert!(ask.starts_with(ASK));
        for n in names() {
            assert!(ask.lines().any(|l| l == n), "{n} is in the question");
        }
        assert_eq!(r["systemInstruction"]["parts"][0]["text"], SYSTEM);
        let g = &r["generationConfig"];
        assert_eq!(g["responseMimeType"], "application/json");
        assert_eq!(g["thinkingConfig"]["thinkingLevel"], "LOW");
        let s = &g["responseJsonSchema"];
        // Gemini refuses the list as an enum.
        assert_eq!(s["properties"]["tags"]["items"], json!({"type": "string"}));
        assert_eq!(s["required"], json!(["tags", "new_tags"]));
        assert!(s.get("additionalProperties").is_none());
        assert_eq!(
            url(CloudModel::Gemini35FlashLite),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.5-flash-lite:generateContent"
        );
    }

    #[test]
    fn the_answer_leaves_out_thoughts() {
        let t = parse_response(
            200,
            &ok(r#"{"tags": ["People"], "new_tags": ["Picnic"]}"#),
            &names(),
        )
        .unwrap();
        assert_eq!(t.tags, ["People"]);
        assert_eq!(t.new_tags, ["Picnic"]);
        assert_eq!(t.model, "gemini-3.6-flash");
    }

    #[test]
    fn only_tags_on_the_list_are_kept_without_an_enum() {
        let t = parse_response(
            200,
            &ok(r#"{"tags": ["dog", "Dragon", "People"], "new_tags": []}"#),
            &names(),
        )
        .unwrap();
        assert_eq!(t.tags, ["Dog", "People"]);
    }

    #[test]
    fn problems_say_whether_trying_again_helps() {
        let retry = |s: u16, b: &str| match parse_response(s, b, &names()) {
            Err(AiError::Cloud { retry, message }) => (retry, message),
            other => panic!("{other:?}"),
        };
        let bad_key = json!({"error": {
            "code": 400, "status": "INVALID_ARGUMENT",
            "message": "API key not valid. Please pass a valid API key.",
            "details": [{"reason": "API_KEY_INVALID"}],
        }})
        .to_string();
        assert_eq!(
            retry(400, &bad_key),
            (
                false,
                "Gemini did not accept the API key: check it in Settings".into()
            )
        );
        assert!(retry(429, r#"{"error": {"status": "RESOURCE_EXHAUSTED"}}"#).0);
        assert!(retry(503, r#"{"error": {"status": "UNAVAILABLE"}}"#).0);
        let (r, m) = retry(
            400,
            r#"{"error": {"message": "Unable to process input image"}}"#,
        );
        assert!(!r && m.ends_with("Unable to process input image"), "{m}");
        let blocked = json!({"promptFeedback": {"blockReason": "SAFETY"}}).to_string();
        assert_eq!(
            retry(200, &blocked),
            (false, "Gemini declined to tag this photo".into())
        );
        let unsafe_image = json!({"candidates": [{"finishReason": "IMAGE_SAFETY"}]}).to_string();
        assert!(!retry(200, &unsafe_image).0);
        let short = json!({"candidates": [{"finishReason": "MAX_TOKENS",
                                           "content": {"parts": [{"text": "{\"tags"}]}}]})
        .to_string();
        assert!(retry(200, &short).0);
        assert!(retry(200, &ok("not json")).0);
        assert!(retry(200, "{}").0, "no candidate");
    }

    #[test]
    fn gemini_sends_the_key_in_its_header_and_the_model_in_the_url() {
        let http = Fake::new(200, ok(r#"{"tags": ["Beach"], "new_tags": []}"#));
        let t = tagger(http.clone(), CloudModel::Gemini4Argon);
        assert_eq!(
            t.tag(Provider::Gemini, b"x", &names()).unwrap().tags,
            ["Beach"]
        );
        let (url, _, body) = http.last();
        assert!(url.ends_with("/gemini-4-argon:generateContent"), "{url}");
        assert_eq!(
            http.header("x-goog-api-key").as_deref(),
            Some("gemini-test-key-000000")
        );
        assert!(
            !body.contains("gemini-test-key"),
            "the key is not in the body"
        );
        assert!(!url.contains("key="), "nor in the URL");
    }
}
