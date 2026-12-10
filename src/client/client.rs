struct Word {
    word: String,
    audio: rodio::buffer::SamplesBuffer,
}

impl Word {
    fn new(word: String, audio: rodio::buffer::SamplesBuffer) -> Self {
        Word { word, audio }
    }
}
