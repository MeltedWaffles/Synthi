use iced::{
    widget::{
        container,
        row,
        column,
        Text,
        button,
        space
    },
    Length,
    Fill,
    Element,
    Alignment
};

pub fn main() -> iced::Result {
    iced::run(Synthi::update, Synthi::view)
}

#[derive(Default, Debug)]
struct Cue {
    id: u32,
    name: String,
    length: u32
}

#[derive(Default)]
struct Synthi {
    cue_index: u32,
    current_cue: Cue,
    curtains_closed: bool,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    NextCue,
    PreviousCue,
}

fn cue_info(cue_index: u32, current_cue: &Cue) -> Element<'static, Message> {
    container(
        column![
                Text::new(format!("Cue {}/Placeholder", cue_index.to_string())),
                Text::new(format!("Placeholder {}", current_cue.name.clone())),

                space()
                .height(Length::Fill),

                row![
                    Text::new("Placeholder Previous Cue"),
                    space().width(Length::Fill),
                    Text::new("Placeholder Next Cue"),
                ].spacing(10),

            ].spacing(10),
    )
        .padding(20)
        .width(400)
        .height(300)
        .into()
}

fn cue_gui(cue_index: u32, current_cue: &Cue) -> Element<'static, Message> {
    container(
        column![
            Text::new(format!("Current cue: {}", cue_index.to_string())),
            row![
            button("Play"),
            button("Stop")
            ].spacing(10),

            cue_info(cue_index, current_cue),

            row![
            button("Next")
                .on_press(Message::NextCue),
            button("Set Cue"),
            button("Previous")
                .on_press(Message::PreviousCue),
            ].spacing(10)
        ]
        .spacing(10)
        .align_x(Alignment::Center),
    )
    .padding(20)
    .center_x(Fill)
    .center_y(Fill)
    .into()
}

impl Synthi {
    fn update(&mut self, message: Message) {
        match message {
            Message::NextCue => {self.cue_index = self.cue_index.saturating_add(1);},
            Message::PreviousCue => {self.cue_index = self.cue_index.saturating_sub(1)},
        }
    }
    
    fn view(&self) -> Element<'_, Message> {
        container(
            row![
                cue_gui(self.current_cue.id, &self.current_cue),
            ]
        )
        .into()
    }
}
