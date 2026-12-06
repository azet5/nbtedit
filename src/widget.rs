pub mod dir;
pub mod properties;

pub use dir::DirMessage;
pub use dir::DirViewer;
use iced::Alignment;
use iced::Element;
use iced::widget::Row;
pub use properties::PropertiesPane;

pub fn labeled_input<'a>(label: &'a str, element: impl Into<Element<'a, crate::AppMessage>>) -> Element<'a, crate::AppMessage> {
    Row::new()
        .push(label)
        .push(element)
        .align_y(Alignment::Center)
        .padding(4)
        .spacing(4)
        .into()
}