mod cues;

use iced::widget::{button, column, container, row, space, text, Text};
use iced::{Alignment, Element, Fill, Length};

pub fn main() -> iced::Result {
    cues::main();
    iced::run(Synthi::update, Synthi::view)
}

#[derive(Default)]
struct Synthi {

}

#[derive(Debug, Clone, Copy)]
enum Message {

}

impl Synthi {
    fn update(&mut self, message: Message) {

    }

    fn view(&self) -> Element<'_, Message> {
        container(
            Text::new("name")
        ).into()
    }
}