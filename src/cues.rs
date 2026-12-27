use std::{fs, io};
use std::path::PathBuf;
use directories::ProjectDirs;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct Cue {
    pub(crate) name: String,
    pub(crate) id: usize,
    #[serde(default)]
    pub(crate) audio: Option<PathBuf>,
}

fn data_path(filename: &str) -> io::Result<PathBuf> {
    let proj_dirs = ProjectDirs::from("", "", env!("CARGO_PKG_NAME"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Could not determine home directory"))?;
    Ok(proj_dirs.data_dir().join(filename))
}

fn load_data(filename: &str) -> io::Result<String> {
    fs::read_to_string(data_path(filename)?)
}

fn save_data(filename: &str, contents: &[u8]) -> io::Result<()> {
    let file_path = data_path(filename)?;
    if let Some(dir) = file_path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(file_path, contents)
}

pub fn save_cues(cues: &Vec<Cue>) {
    let json: String = serde_json::to_string_pretty(&cues).unwrap();
    save_data("cues.json", &json.as_bytes()).unwrap();
}

pub fn load_cues() -> Vec<Cue> {
    let text = match load_data("cues.json") {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => panic!("failed to load cues: {e}"),
    };

    serde_json::from_str(text.as_str()).unwrap()
}

pub fn clear_cues(cues: &mut Vec<Cue>) {
    cues.clear()

}
pub fn add_cue(cues: &mut Vec<Cue>, name: &str) {
    let id = cues.iter().map(|c| c.id + 1).max().unwrap_or(0);
    cues.push(Cue { name: name.to_string(), id, audio: None });
}