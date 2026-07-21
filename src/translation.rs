use serde::Deserialize;
use std::{
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetLanguage {
    Chinese,
    English,
}

impl TargetLanguage {
    pub fn langpair(self) -> &'static str {
        match self {
            Self::Chinese => "en|zh-CN",
            Self::English => "zh-CN|en",
        }
    }
}

pub fn suggested_target(text: &str) -> TargetLanguage {
    if text
        .chars()
        .any(|character| ('\u{4e00}'..='\u{9fff}').contains(&character))
    {
        TargetLanguage::English
    } else {
        TargetLanguage::Chinese
    }
}

pub struct TranslationRequest {
    pub id: u64,
    pub text: String,
    pub target: TargetLanguage,
}

pub struct TranslationResult {
    pub id: u64,
    pub text: Result<String, String>,
}

#[derive(Deserialize)]
struct TranslateResponse {
    #[serde(rename = "responseData")]
    response_data: ResponseData,
}

#[derive(Deserialize)]
struct ResponseData {
    #[serde(rename = "translatedText")]
    translated_text: String,
}

pub fn start_worker() -> (Sender<TranslationRequest>, Receiver<TranslationResult>) {
    let (request_tx, request_rx) = mpsc::channel::<TranslationRequest>();
    let (result_tx, result_rx) = mpsc::channel::<TranslationResult>();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("failed to start translation runtime");

        while let Ok(mut request) = request_rx.recv() {
            while let Ok(newer) = request_rx.try_recv() {
                request = newer;
            }

            let text = runtime
                .block_on(translate(&request.text, request.target.langpair()))
                .map_err(|error| format!("翻译失败：{error}"));
            let _ = result_tx.send(TranslationResult {
                id: request.id,
                text,
            });
        }
    });

    (request_tx, result_rx)
}

async fn translate(text: &str, langpair: &str) -> anyhow::Result<String> {
    let response = reqwest::Client::new()
        .get("https://api.mymemory.translated.net/get")
        .query(&[("q", text), ("langpair", langpair)])
        .timeout(Duration::from_secs(8))
        .send()
        .await?
        .error_for_status()?
        .json::<TranslateResponse>()
        .await?;

    Ok(response.response_data.translated_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_english_for_chinese_text() {
        assert_eq!(suggested_target("你好，GPUI"), TargetLanguage::English);
    }

    #[test]
    fn suggests_chinese_for_non_chinese_text() {
        assert_eq!(suggested_target("Hello, GPUI"), TargetLanguage::Chinese);
    }
}
