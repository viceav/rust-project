use serde::Deserialize;

#[derive(Deserialize)]
pub struct PronunciationResponse {
    pub pronunciations: Vec<Pronunciation>,
}

#[derive(Deserialize)]
pub struct Pronunciation {
    pub lang_code: String,
    pub sounds: Vec<Sound>,
}

#[derive(Deserialize)]
pub struct Sound {
    pub audio: Option<String>,
    tags: Vec<String>,
}
