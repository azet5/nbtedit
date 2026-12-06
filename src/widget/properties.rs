use iced::{Element, widget::{Column, TextInput}};

use crate::{AppMessage, nbt::Tag, widget};

#[derive(Debug)]
pub struct PropertiesPane {
    pub tag: Option<Tag>,
    pub temp_name: String,
    pub temp_value: String,
}

impl PropertiesPane {
    pub fn new() -> Self {
        Self {
            tag: None,
            temp_name: String::new(),
            temp_value: String::new(),
        }
    }

    pub fn update(&mut self, message: crate::TagMessage) {
        match message {
            crate::nbt::TagMessage::ExpandTag(_) => unreachable!(),
            crate::nbt::TagMessage::SelectTag(_, tag) => {
                self.tag = Some(tag.clone());
                self.temp_name = tag.name().unwrap().to_string();
                self.temp_value = tag.get().to_string();
            },
            crate::nbt::TagMessage::EditTag { .. } => unreachable!(),
            crate::nbt::TagMessage::CreateTag { .. } => unreachable!(),
            crate::nbt::TagMessage::RemoveTag => {
                self.tag = None;
            },
        }
    }

    pub fn view(&self) -> Element<'_, crate::AppMessage> {
        let mut column = Column::new();

        if let Some(tag) = &self.tag {
            column = column.push(widget::labeled_input("Key", TextInput::new("", &self.temp_name)
                .on_input(AppMessage::InputName)));
            column = column.push(widget::labeled_input(
                if tag.get().is_compound() { "Contents" } else { "Value" },
                TextInput::new("", &self.temp_value)
                    .on_input_maybe(if tag.get().is_compound() { None } else { Some(AppMessage::InputValue) })));
        } else {
            column = column.push("Please select tag.");
        }

        column.into()
    }
}