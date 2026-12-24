mod cues;
mod audio;

use cues::{clear_cues, add_cue, save_cues, load_cues};
use audio::play_audio;
use iced::widget::{text, column, Column, container, row, space, Text, Button, Scrollable};
use iced::{Alignment, Element, Fill, Length};
use crate::cues::Cue;
use rfd;
use rodio::{MixerDeviceSink, Player};

pub fn main() -> iced::Result {
    iced::application(Synthi::new, Synthi::update, Synthi::view).run()
}

struct Synthi {
    cues: Vec<Cue>,
    selected_cue: Option<Cue>,
    output: MixerDeviceSink,
    player: Option<Player>,
}

#[derive(Debug, Clone)]
enum Message {
    AddCue,
    SaveCues,
    SelectCue(Cue),
    AddAudio,
    PlayAudio,
    ToggleAudio,
}

fn cues_column(cues: &[Cue]) -> Element<'_, Message> {
    let items = cues.iter().map(|cue| {
        row![
            Button::new(text(format!("{} - {}", cue.id, cue.name)))
                .width(Length::Fill)
                .on_press(Message::SelectCue(cue.clone())),
        ]
        .align_y(Alignment::Center)
        .spacing(10)
        .into()
    });


    Column::new()
        .extend(items)
        .spacing(8)
        .into()
}
impl Synthi {
    fn new() -> Self {
        Self {
            cues: load_cues(),
            selected_cue: None,
            output: rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream"),
            player: None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::AddCue => add_cue(&mut self.cues, "test"),
            Message::SaveCues => save_cues(&mut self.cues),
            Message::SelectCue(cue) => self.selected_cue = Option::from(cue),
            Message::AddAudio => {
                let Some(selected) = &mut self.selected_cue else { return };

                let file = rfd::FileDialog::new()
                    .add_filter("Audio", &["mp3", "wav", "ogg", "flac"])
                    .pick_file();

                if let Some(file) = file {
                    selected.audio = Some(file.clone());

                    if let Some(cue) = self.cues.iter_mut().find(|c| c.id == selected.id) {
                        cue.audio = Some(file);
                        save_cues(&self.cues);
                    }
                }
            },
            Message::PlayAudio => {
                self.player = None;
                if let Some(path) = self.selected_cue.as_ref().and_then(|cue| cue.audio.as_ref()) {
                    self.player = Some(play_audio(&self.output, path));
                }
            },
            Message::ToggleAudio => {
                if let Some(player) = &self.player {
                    if player.is_paused() {
                        player.play();
                    } else {
                        player.pause();
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        container(
            row!(
                column!(
                    Scrollable::new(
                        cues_column(&self.cues)
                    )
                    .height(100)
                    .width(100),

                    Button::new("New Cue")
                        .on_press(Message::AddCue),
                    Button::new("Save Cues")
                        .on_press(Message::SaveCues),
                ).spacing(10),

                column!(
                    Text::new(match &self.selected_cue {
                        Some(cue) => format!("Selected: {} - {}", cue.id, cue.name),
                        None => "No cue selected".to_string(),
                    }),

                    Text::new(format!("Cues: {}", self.cues.len())),
                    Button::new("Add Audio")
                        .on_press(Message::AddAudio),
                    Button::new("Play Audio")
                        .on_press(Message::PlayAudio),
                    Button::new(
                        if self.player.as_ref().is_some_and(|p| p.is_paused()) {
                            "Resume"
                        } else {
                            "Pause"
                        }
                    ).on_press(Message::ToggleAudio),
                ).spacing(10)
            ).spacing(10)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
    }
}