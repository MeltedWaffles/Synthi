use std::fs;
use std::io;
use directories::ProjectDirs;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Cue {
    name: String,
    id: usize
}

fn load_data(filename: &str) -> io::Result<String> {
    let proj_dirs = ProjectDirs::from("", "", env!("CARGO_PKG_NAME"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Could not determine home directory"))?;
    let data_dir = proj_dirs.data_dir();
    let file_path = data_dir.join(filename);

    fs::read_to_string(file_path)
}

fn save_data(filename: &str, contents: &[u8]) -> io::Result<()> {
    let proj_dirs = ProjectDirs::from("com", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_NAME"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Could not determine home directory"))?;
    let data_dir = proj_dirs.data_dir();

    fs::create_dir_all(data_dir)?;
    let file_path = data_dir.join(filename);
    fs::write(file_path, contents)?;

    Ok(())
}

pub fn save_cues(cues: &Vec<Cue>) {
    let json: String = serde_json::to_string_pretty(&cues).unwrap();
    save_data("cues.json", &json.as_bytes()).unwrap();
}

pub fn load_cues() -> Vec<Cue> {
    let text = match load_data("cues.json") {
        Ok(text) => text,
        Err(_) => return Vec::new(),
    };

    serde_json::from_str(text.as_str()).unwrap()
}

pub fn main() {
    let mut cues: Vec<Cue> = load_cues();

    cues.push(Cue {
       name: String::from("test"),
       id: 0
    });

    cues.push(Cue {
        name: String::from("test2"),
        id: 1
    });

    save_cues(&cues);
    println!("Saved {} cues: {:?}", cues.len(), cues);
}