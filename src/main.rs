mod cues;

use cues::{clear_cues, add_cue, save_cues, load_cues};
use iced::widget::{text, column, Column, container, row, space, Text, Button, Scrollable};
use iced::{Alignment, Element, Fill, Length};
use crate::cues::Cue;

pub fn main() -> iced::Result {
    iced::application(Synthi::new, Synthi::update, Synthi::view).run()
}

#[derive(Default)]
struct Synthi {
    cues: Vec<Cue>,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    AddCue,
    SaveCues,
}

fn cues_column(cues: &[Cue]) -> Element<'_, Message> {
    let items = cues.iter().map(|cue| {
        row![
            Button::new(text(format!("{} - {}", cue.id, cue.name)))
                .width(Length::Fill),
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
        Self { cues: load_cues() }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::AddCue => add_cue(&mut self.cues, "test"),
            Message::SaveCues => save_cues(&mut self.cues),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        container(
            row!(
                Scrollable::new(
                    cues_column(&self.cues)
                )
                .height(100)
                .width(100),
                column!(
                    Text::new(format!("Cues: {}", self.cues.len())),
                    Button::new("New Cue")
                        .on_press(Message::AddCue),
                    Button::new("Save Cues")
                        .on_press(Message::SaveCues),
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