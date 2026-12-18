use random_word::Lang;

use crate::server::api::words::models::PronunciationResponse;

pub struct Word {
    pub word: String,
    pub audio_filename: String,
}

pub struct WordHandler {
    base_url: String,
    edition: String,
    lang: Lang,
    client: reqwest::Client,
}

impl WordHandler {
    pub fn new(base_url: &str, edition: &str) -> Self {
        let (edition, lang) = Self::edition_and_lang(edition);
        WordHandler {
            base_url: base_url.to_string(),
            edition: edition,
            lang: lang,
            client: reqwest::Client::new(),
        }
    }

    fn edition_and_lang(lang: &str) -> (String, Lang) {
        let en = ("en".to_string(), Lang::En);

        match lang {
            "en" => en,
            "es" => ("es".to_string(), Lang::Es),
            _ => en,
        }
    }

    pub fn change_edition(&mut self, new_edition: &str) {
        let (edition, lang) = Self::edition_and_lang(new_edition);
        self.edition = edition;
        self.lang = lang;
    }

    pub async fn new_word(&self) -> Word {
        let mut word: String;
        let audio_filename: Option<String>;
        'retry: loop {
            word = random_word::get(self.lang).to_string();
            match self.get_audio_filename(&word).await {
                Ok(audio_filename) => {
                    break Word {
                        word: word.to_string(),
                        audio_filename,
                    };
                }
                Err(_) => continue 'retry,
            };
        }
    }

    async fn get_audio_filename(&self, word: &str) -> Result<String, String> {
        let response = self
            .client
            .get(format!(
                "{}/v1/{}/word/{}/pronunciations",
                self.base_url, self.edition, word
            ))
            .send()
            .await
            .map_err(|e| format!("Failed to send request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!(
                "Failed to fetch pronunciations: HTTP {}",
                response.status()
            ));
        }

        let pronunciation_response: PronunciationResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        for p in pronunciation_response.pronunciations {
            if p.lang_code == self.edition {
                for s in p.sounds {
                    if let Some(audio) = s.audio {
                        return Ok(audio);
                    }
                }
            }
        }

        return Err("No audio found for the given word and edition".to_string());
    }
}
