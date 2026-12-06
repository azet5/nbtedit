use iced::{Alignment, Length, widget::{Row, Text}};

use crate::screen::Screen;

pub struct EditScreen;

impl Screen for EditScreen {
    fn view<'a>(&'a self, app: &'a crate::NbtEdit) -> iced::Element<'a, crate::AppMessage, iced::Theme> {
        // let mut properties_pane = Column::new().width(Length::Fill).padding(8).spacing(8);
        // if let Some(t) = app.tag_properties.tag.as_ref() {
        //     properties_pane = properties_pane.push(labeled_element("Tag Type:", TextInput::new("", &t.get().type_name()).into()));
    
        //     if let Some(_) = t.name() {
        //         properties_pane = properties_pane.push(labeled_element(
        //             "Key",
        //             TextInput::new("", &app.temp_name)
        //                 .on_input(AppMessage::InputName)
        //                 .into()
        //         ));
        //     }
    
        //     let content = t.get().to_string();
        //     if t.get().is_compound() {
        //         properties_pane = properties_pane.push(labeled_element("Content:", Text::new(content).into()));
        //     } else {
        //         properties_pane = properties_pane.push(labeled_element(
        //             "Value",
        //             TextInput::new("123", &app.temp_value)
        //                 .on_input(AppMessage::InputValue)
        //                 .into()
        //         ));
        //     }
    
        //     properties_pane = properties_pane.push(Space::new().height(20));
        //     let mut row = Row::new().spacing(4)
        //         .push(btn_centered("Apply", 100)
        //             .on_press_maybe(if t.get().is_compound() {
        //                     None
        //                 } else {
        //                     Some(AppMessage::TagEvent(t.id(), TagMessage::EditTag {
        //                         name: t.name().cloned(),
        //                         value: Some(t.get().replace(&app.temp_value)),
        //                     }))
        //                 })
        //             // .on_press_maybe(None)
        //         );
        //     if let TagType::Compound(_) = t.get() {
        //         row = row.push(btn_centered("Insert Tag", 100).on_press(AppMessage::ToggleCreate(ToggleCreateMode::Tag)));
        //     } else if let TagType::List(tags) = t.get() {
        //         row = row.push(btn_centered("Insert Item", 100).on_press(if tags.len() > 0 {
        //             AppMessage::ToggleCreate(ToggleCreateMode::ListItem(tags[0].get().clone()))
        //         } else {
        //             AppMessage::ToggleCreate(ToggleCreateMode::Tag)
        //         }));
        //     }
        //     row = row.push(btn_centered("Delete", 100)
        //         .on_press(AppMessage::TagEvent(t.id(), TagMessage::RemoveTag))
        //         .style(button::danger));
        //     properties_pane = properties_pane.push(row);
        // }

        // match &app.create_screen {
        //     ToggleCreateMode::None => {},
        //     ToggleCreateMode::Tag => {
        //         properties_pane = properties_pane.push("Insert new tag")
        //             .push(labeled_element("Name", TextInput::new(
        //                 "",
        //                 app.create_data.as_ref().unwrap().name.as_str()
        //             ).on_input(|x| AppMessage::InputTagName(x)).into()))
        //             .push(labeled_element("Type", PickList::new(
        //                 &TagChoice::ALL[..],
        //                 Some(app.create_data.as_ref().unwrap().tag),
        //                 |x| AppMessage::InputTagValue(x)).into()))
        //             .push(Row::new().spacing(4)
        //                 .push(btn_centered("Done", 70))
        //                 .push(btn_centered("Cancel", 70).on_press(AppMessage::ToggleCreate(ToggleCreateMode::None)))   
        //             );
        //     },
        //     ToggleCreateMode::ListItem(_) => {
        //         properties_pane = properties_pane.push("Insert new item")
        //             .push(labeled_element("Value", TextInput::new(
        //                 "",
        //                 app.create_data.as_ref().unwrap().name.as_str()
        //             ).into()))
        //             .push(Row::new().spacing(4)
        //                 .push(btn_centered("Done", 70))
        //                 .push(btn_centered("Cancel", 70).on_press(AppMessage::ToggleCreate(ToggleCreateMode::None)))   
        //             );
        //     },
        // }

        if let Some(tree) = app.level_dat.as_ref() {
            Row::new()
                .push(tree.view())
                .push(app.tag_properties.view())
                .into()
        } else {
            Row::new()
                .push(Text::new("Please open file before editing."))
                .align_y(Alignment::Center)
                .height(Length::Fill)
                .into()
        }
    }
    
    fn get_type<'a>(&'a self) -> super::ScreenTy {
        super::ScreenTy::Edit
    }
}