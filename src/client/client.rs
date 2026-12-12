use crate::protocol::Audio;

struct Word {
    word: String,
    audio: Audio,
}

impl Word {
    fn new(word: String, audio: Audio) -> Self {
        Word { word, audio }
    }
}

struct Client {}
