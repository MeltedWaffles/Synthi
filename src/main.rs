mod cues;
mod audio;

use cues::{clear_cues, add_cue, save_cues, load_cues};
use crate::cues::Cue;
use audio::play_audio;

use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{window, Theme, Alignment, Element, Fill, Length, Color, Font};

use rfd;

use rodio::{MixerDeviceSink, Player};

use time::macros::format_description;
use time::OffsetDateTime;

pub fn main() -> iced::Result {
    iced::application(Synthi::new, Synthi::update, Synthi::view)
        .subscription(Synthi::subscription)
        .theme(|_: &Synthi| Theme::CatppuccinMocha)
        .window(window::Settings {
            fullscreen: true,
            ..Default::default()
        })
        .run()
}

struct Synthi {
    cues: Vec<Cue>,
    selected_cue: Option<Cue>,
    output: MixerDeviceSink,
    player: Option<Player>,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    AddCue,
    SaveCues,
    ClearCues,
    SelectCue(Cue),
    AddAudio,
    PlayAudio,
    ToggleAudio,
}

fn cues_column(cues: &[Cue]) -> Element<'_, Message> {
    let items = cues.iter().map(|cue| {
        row![
            button(text!("{} - {}", cue.id, cue.name))
                .width(Length::Fill)
                .on_press(Message::SelectCue(cue.clone())),
        ]
        .align_y(Alignment::Center)
        .into()
    });

    column(items)
        .spacing(8)
        .into()
}

fn heading() -> Element<'static, Message> {
    container(
        row![
            text("Stage Console")
                .size(20)
                .font(Font::MONOSPACE),
            text({
                let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
                let today = now.date();
                let format = format_description!("[month repr:long] [day padding:none], [year]");
                today.format(&format).unwrap()
            })
                .size(20)
                .font(Font::MONOSPACE),
            text({
                let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
                format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())
            })
                .size(20)
                .font(Font::MONOSPACE),
        ]
        .spacing(20)
        .padding(20)
    )
    .width(Length::Fill)
    .height(60)
    .style(|theme: &Theme| {
        let palette = theme.extended_palette();

        container::Style {
            background: Some(palette.background.weak.color.into()),
            text_color: Some(palette.background.weak.text),
            ..Default::default()
        }
    })
    .into()
}

fn cue_info_board(app: &Synthi) -> Element<'_, Message> {
    let current_cue = &app.selected_cue;
    let current_index = app
        .selected_cue
        .as_ref()
        .and_then(|selected| app.cues.iter().position(|cue| cue == selected));
    let previous = current_index
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| app.cues.get(i));
    let next = current_index
        .and_then(|i| app.cues.get(i + 1));

    container(
        column![
            space().height(Length::Fill),
            row![
                text(
                    match previous {
                        Some(cue) => format!("Previous: {} - {}", cue.id, cue.name),
                        None => "Previous: None".to_string(),
                    }
                ),
                space().width(Length::Fill),
                text(
                    match next {
                        Some(cue) => format!("Next: {} - {}", cue.id, cue.name),
                        None => "Next: None".to_string(),
                    }
                )
            ]
        ].padding(20)
    )
    .style(container::bordered_box)
    .height(500)
    .width(800)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .into()
}

fn cue_gui(app: &Synthi) -> Element<'_, Message> {
    container(
        row!(
            cue_info_board(app),
            column!(
                scrollable(
                    cues_column(&app.cues)
                )
                .height(100)
                .width(100),

                button("New Cue")
                    .on_press(Message::AddCue),
                button("Save Cues")
                    .on_press(Message::SaveCues),
                button("Clear Cues")
                    .on_press(Message::ClearCues),
            ).spacing(10),

            column!(
                text(match &app.selected_cue {
                    Some(cue) => format!("Selected: {} - {}", cue.id, cue.name),
                    None => "No cue selected".to_string(),
                }),

                text!("Cues: {}", app.cues.len()),
                button("Add Audio")
                    .on_press(Message::AddAudio),
                button("Play Audio")
                    .on_press(Message::PlayAudio),
                button(
                    if app.player.as_ref().is_some_and(|p| p.is_paused()) {
                        "Resume"
                    } else {
                        "Pause"
                    }
                ).on_press(Message::ToggleAudio),
            ).spacing(10)
        )
        .padding(20)
        .spacing(10)
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .into()
}

impl Synthi {
    fn subscription(&self) -> iced::Subscription<Message> {
        iced::time::every(std::time::Duration::from_millis(200))
            .map(|_| Message::Tick)
    }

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
            Message::Tick => {}
            Message::AddCue => add_cue(&mut self.cues, "test"),
            Message::SaveCues => save_cues(&mut self.cues),
            Message::ClearCues => clear_cues(&mut self.cues),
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
            column!(
                heading(),
                cue_gui(self)
            )
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}