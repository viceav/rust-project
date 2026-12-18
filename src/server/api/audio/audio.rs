use crate::{protocol::Audio, server::api::audio::models::QueryResponse};

pub struct AudioHandler {
    base_url: String,
    client: reqwest::Client,
}

impl AudioHandler {
    pub fn new(base_url: &str) -> Self {
        AudioHandler {
            base_url: base_url.to_string(),
            client: reqwest::Client::builder()
                .user_agent("SpellingGame/1.0")
                .build()
                .expect("Failed to build HTTP client"),
        }
    }

    pub async fn get_audio(&self, audio_filename: &str) -> Result<Audio, String> {
        let audio_url = self.get_audio_url(audio_filename).await?;

        let response = self
            .client
            .get(audio_url)
            .send()
            .await
            .map_err(|e| format!("Failed to send request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to fetch audio: HTTP {}", response.status()));
        }

        let audio_bytes = response
            .bytes()
            .await
            .map_err(|e| format!("Failed to read audio bytes: {}", e))?;

        Ok(audio_bytes.to_vec())
    }

    async fn get_audio_url(&self, audio_filename: &str) -> Result<String, String> {
        let response = self
            .client
            .get(format!("{}/w/api.php", self.base_url))
            .query(&[
                ("action", "query"),
                ("titles", &format!("File:{}", audio_filename)),
                ("prop", "imageinfo"),
                ("iiprop", "url"),
                ("format", "json"),
            ])
            .send()
            .await
            .map_err(|e| format!("Failed to send request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!(
                "Failed to fetch audio URL: HTTP {}",
                response.status()
            ));
        }

        let query_response: QueryResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        for (_, p) in query_response.query.pages {
            if let Some(audio) = p.imageinfo.first() {
                return Ok(audio.url.clone());
            }
        }

        Err("Audio URL not found".to_string())
    }
}
