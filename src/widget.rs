pub mod dir;
pub mod properties;

pub use dir::DirMessage;
pub use dir::DirViewer;
use iced::Alignment;
use iced::Border;
use iced::Element;
use iced::Theme;
use iced::widget::Row;
use iced::widget::Text;
use iced::widget::container;
pub use properties::PropertiesPane;

pub fn labeled_input<'a>(label: &'a str, element: impl Into<Element<'a, crate::AppMessage>>) -> Element<'a, crate::AppMessage> {
    Row::new()
        .push(Text::new(label).width(100))
        .push(element)
        .align_y(Alignment::Center)
        .padding(4)
        .spacing(4)
        .into()
}

pub fn tooltip_style(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();
    container::Style {
        background: Some(palette.background.weakest.color.into()),
        border: Border {
            color: palette.background.strong.color.into(),
            width: 2.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}