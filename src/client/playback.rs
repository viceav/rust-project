use std::{error::Error, io::Cursor};

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

use crate::protocol::Audio;

pub struct Playback {
    handle: MixerDeviceSink,
    player: Player,
}

impl Playback {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let mut handle = DeviceSinkBuilder::open_default_sink()?;
        handle.log_on_drop(false);
        let player = Player::connect_new(&handle.mixer());
        Ok(Playback {
            handle: handle,
            player: player,
        })
    }

    pub fn play(&self, audio: Audio) -> Result<(), Box<dyn Error>> {
        let source = Decoder::try_from(Cursor::new(audio))?;
        self.player.append(source);
        Ok(())
    }

    pub fn stop(&self) {
        self.player.stop();
    }
}
