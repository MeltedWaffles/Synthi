use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use rodio::{MixerDeviceSink, Player};

pub fn play_audio(output: &MixerDeviceSink, path: &Path) -> Player {
    let file = BufReader::new(File::open(path).unwrap());
    rodio::play(output.mixer(), file).unwrap()
}