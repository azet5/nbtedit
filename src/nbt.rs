use std::{fmt::{Display, Formatter}, fs::File, io::{ErrorKind, Read, Write}, path::Path, slice::Iter};

use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use iced::{Alignment, Element, Length, alignment::Horizontal, widget::{Button, Column, Container, Row, Scrollable, Text, button}};

use crate::AppMessage;

#[derive(Debug, Clone)]
pub enum TagType {
    End,
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(Vec<Tag>),
    Compound(Vec<Tag>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl TagType {
    pub fn type_name(&self) -> String {
        match self {
            TagType::End => "TAG_End".to_string(),
            TagType::Byte(_) => "TAG_Byte".to_string(),
            TagType::Short(_) => "TAG_Short".to_string(),
            TagType::Int(_) => "TAG_Int".to_string(),
            TagType::Long(_) => "TAG_Long".to_string(),
            TagType::Float(_) => "TAG_Float".to_string(),
            TagType::Double(_) => "TAG_Double".to_string(),
            TagType::ByteArray(_) => "TAG_ByteArray".to_string(),
            TagType::String(_) => "TAG_String".to_string(),
            TagType::List(_) => "TAG_List".to_string(),
            TagType::Compound(_) => "TAG_Compound".to_string(),
            TagType::IntArray(_) => "TAG_IntArray".to_string(),
            TagType::LongArray(_) => "TAG_LongArray".to_string(),
        }
    }

    pub fn tag_id(&self) -> u8 {
        match self {
            TagType::End => 0x00,
            TagType::Byte(_) => 0x01,
            TagType::Short(_) => 0x02,
            TagType::Int(_) => 0x03,
            TagType::Long(_) => 0x04,
            TagType::Float(_) => 0x05,
            TagType::Double(_) => 0x06,
            TagType::ByteArray(_) => 0x07,
            TagType::String(_) => 0x08,
            TagType::List(_) => 0x09,
            TagType::Compound(_) => 0x0a,
            TagType::IntArray(_) => 0x0b,
            TagType::LongArray(_) => 0x0c,
        }
    }

    pub fn is_compound(&self) -> bool {
        match self {
            TagType::ByteArray(_) |
            TagType::List(_) |
            TagType::Compound(_) |
            TagType::IntArray(_) |
            TagType::LongArray(_) => true,
            _ => false,
        }
    }

    pub fn replace(&self, str: &String) -> Self {
        match self {
            TagType::End => self.clone(),
            TagType::Byte(_) => TagType::Byte(str.parse().unwrap()),
            TagType::Short(_) => TagType::Short(str.parse().unwrap()),
            TagType::Int(_) => TagType::Int(str.parse().unwrap()),
            TagType::Long(_) => TagType::Long(str.parse().unwrap()),
            TagType::Float(_) => TagType::Float(str.parse().unwrap()),
            TagType::Double(_) => TagType::Double(str.parse().unwrap()),
            TagType::String(_) => TagType::String(str.clone()),
            _ => unreachable!("cannot directly edit compound types' values"),
        }
    }
}

impl Display for TagType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            TagType::End => String::new(),
            TagType::Byte(x) => x.to_string(),
            TagType::Short(x) => x.to_string(),
            TagType::Int(x) => x.to_string(),
            TagType::Long(x) => x.to_string(),
            TagType::Float(x) => x.to_string(),
            TagType::Double(x) => x.to_string(),
            TagType::String(x) => x.to_string(),
            TagType::ByteArray(x) => format!("{} item(s)", x.len()),
            TagType::List(x) => format!("{} item(s)", x.len()),
            TagType::Compound(x) => format!("{} item(s)", x.len()),
            TagType::IntArray(x) => format!("{} item(s)", x.len()),
            TagType::LongArray(x) => format!("{} item(s)", x.len()),
        })
    }
}

#[derive(Debug, Clone)]
pub enum TagMessage {
    ExpandTag(bool),
    SelectTag(Option<String>, Tag),
    EditTag {
        name: Option<String>,
        value: Option<TagType>
    },
    CreateTag {
        name: String,
        tag: TagType,
    },
    RemoveTag,
}

#[derive(Debug, Clone)]
pub struct Tag {
    id: usize,
    name: Option<String>,
    tag: TagType,
    expanded: bool,
    hidden: bool,
}

impl Default for Tag {
    fn default() -> Self {
        Self {
            id: 0,
            name: None,
            tag: TagType::End,
            expanded: false,
            hidden: false,
        }
    }
}

impl Tag {
    pub fn get(&self) -> &TagType {
        &self.tag
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }

    pub fn remove(&mut self, id: usize) {
        if let TagType::Compound(tags) = &mut self.tag {
            if let Some(i) = tags.iter_mut().map(|x| {
                x.remove(id);
                x
            }).position(|x| x.id == id) {
                tags.remove(i);
                return;
            }
        }
    }

    pub fn find(&self, id: usize) -> Option<&Self> {
        if self.id == id {
            return Some(self);
        }

        match &self.tag {
            TagType::Compound(tags) |
            TagType::List(tags) => {
                for tag in tags {
                    if let Some(s) = tag.find(id) {
                        return Some(s);
                    }
                }
            },
            _ => {},
        }

        None
    }

    pub fn find_mut(&mut self, id: usize) -> Option<&mut Self> {
        if self.id == id {
            return Some(self);
        }

        match &mut self.tag {
            TagType::Compound(tags) |
            TagType::List(tags) => {
                for tag in tags {
                    if let Some(s) = tag.find_mut(id) {
                        return Some(s);
                    }
                }
            },
            _ => {},
        }

        None
    }

    pub fn update(&mut self, message: TagMessage) {
        match message {
            TagMessage::ExpandTag(expanded) => self.expanded = expanded,
            TagMessage::EditTag {
                name,
                value
            } => {
                self.name = name;

                if let Some(value) = value {
                    self.tag = value;
                }
            },
            TagMessage::RemoveTag => self.hidden = true,
            _ => {},
        }
    }

    pub fn view(&self) -> Column<'_, AppMessage> {
        let mut column = Column::new().padding([2, 16]);
        if !self.hidden {
            column = column.push(Row::new()
                .push(Button::new(
                        Text::new(if self.expanded { "-" } else { "+" }).center()
                    .align_x(Horizontal::Center))
                    .width(25)
                    .height(25)
                    .on_press_maybe(match self.tag {
                        TagType::Compound(_) |
                        TagType::List(_) |
                        TagType::ByteArray(_) |
                        TagType::IntArray(_) |
                        TagType::LongArray(_) => Some(AppMessage::TagEvent(self.id, TagMessage::ExpandTag(!self.expanded))),
                        _ => None,
                    })
                    .style(button::subtle)
                )
                .push(Button::new(Text::new(if let Some(s) = self.name.as_ref() { s.as_str() } else { "(empty)" } ).center())
                    .on_press(AppMessage::TagEvent(self.id, TagMessage::SelectTag(self.name.clone(), self.clone())))
                    .height(25)
                    .style(button::subtle)
                )
                .align_y(Alignment::Center)
            );
    
            if let TagType::Compound(tags) = &self.tag {
                if self.expanded {
                    for tag in tags {
                        column = column.push(tag.view());
                    }
                }
            } else if let TagType::List(tags) = &self.tag {
                if self.expanded {
                    for tag in tags {
                        column = column.push(tag.view());
                    }
                }
            } else if let TagType::ByteArray(array) = &self.tag {
                if self.expanded {
                    for i in 0..array.len() {
                        column = column.push(Button::new(Text::new(format!("[{}]: {}", i, array[i]))).style(button::subtle));
                    }
                }
            } else if let TagType::IntArray(array) = &self.tag {
                if self.expanded {
                    for i in 0..array.len() {
                        column = column.push(Button::new(Text::new(format!("[{}]: {}", i, array[i]))).style(button::subtle));
                    }
                }
            } else if let TagType::LongArray(array) = &self.tag {
                if self.expanded {
                    for i in 0..array.len() {
                        column = column.push(Button::new(Text::new(format!("[{}]: {}", i, array[i]))).style(button::subtle));
                    }
                }
            }
        }

        column
    }
}

pub struct NbtFile(Tag);

impl NbtFile {
    pub fn get_mut_tag(&mut self) -> &mut Tag {
        &mut self.0
    }

    pub fn get_tag(&self) -> &Tag {
        &self.0
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        Container::new(
            Scrollable::new(self.0.view())
        ).padding([8, 0]).width(Length::Fill).into()
    }
}

#[derive(Debug)]
pub enum ParseError {
    EndOfBuffer,
    InvalidTagType,
    InvalidPayload,
    InvalidRootTag,
    IOError(String),
}

pub struct ParserData<'a> {
    bytes: Iter<'a, u8>,
    max_id: usize,
}

impl<'a> ParserData<'a> {
    pub fn from(bytes: &'a Vec<u8>) -> Self {
        Self {
            bytes: bytes.iter(),
            max_id: 0,
        }
    }

    pub fn advance(&mut self) -> Result<u8, ParseError> {
        match self.bytes.next() {
            Some(t) => Ok(*t),
            None => Err(ParseError::EndOfBuffer),
        }
    }

    fn get_type(&mut self) -> Result<u8, ParseError> {
        match self.advance()? {
            0x0d.. => Err(ParseError::InvalidTagType),
            t => Ok(t),
        }
    }

    fn read_utf8_string(&mut self) -> Result<String, ParseError> {
        let name = {
            let upper = self.advance()?;
            let lower = self.advance()?;
            let len = u16::from_be_bytes([upper, lower]);
            let mut name = Vec::with_capacity(len.into());
            for _ in 0..len {
                if let Some(c) = self.bytes.next() {
                    name.push(*c);
                } else {
                    return Err(ParseError::EndOfBuffer);
                }
            }
            name
        };
        
        if let Ok(str) = String::from_utf8(name) {
            Ok(str)
        } else {
            Err(ParseError::InvalidPayload)
        }
    }

    fn read_byte(&mut self) -> Result<TagType, ParseError> {
        let byte = self.advance()?;
        Ok(TagType::Byte(byte as i8))
    }

    fn read_short(&mut self) -> Result<TagType, ParseError> {
        let bytes = [self.advance()?, self.advance()?];
        Ok(TagType::Short(i16::from_be_bytes(bytes)))
    }

    fn read_int(&mut self) -> Result<TagType, ParseError> {
        let bytes = [self.advance()?, self.advance()?, self.advance()?, self.advance()?];
        Ok(TagType::Int(i32::from_be_bytes(bytes)))
    }

    fn read_long(&mut self) -> Result<TagType, ParseError> {
        let bytes = [self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?];
        Ok(TagType::Long(i64::from_be_bytes(bytes)))
    }

    fn read_float(&mut self) -> Result<TagType, ParseError> {
        let bytes = [self.advance()?, self.advance()?, self.advance()?, self.advance()?];
        Ok(TagType::Float(f32::from_be_bytes(bytes)))
    }

    fn read_double(&mut self) -> Result<TagType, ParseError> {
        let bytes = [self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?];
        Ok(TagType::Double(f64::from_be_bytes(bytes)))
    }

    fn read_byte_array(&mut self) -> Result<TagType, ParseError> {
        let length = i32::from_be_bytes([self.advance()?, self.advance()?, self.advance()?, self.advance()?]);
        let mut bytes = Vec::with_capacity(length as usize);
        for _ in 0..length {
            bytes.push(self.advance()? as i8);
        }

        Ok(TagType::ByteArray(bytes))
    }

    fn read_string(&mut self) -> Result<TagType, ParseError> {
        Ok(TagType::String(self.read_utf8_string()?))
    }

    fn read_int_array(&mut self) -> Result<TagType, ParseError> {
        let length = i32::from_be_bytes([self.advance()?, self.advance()?, self.advance()?, self.advance()?]);
        let mut array = Vec::with_capacity(length as usize * 4);
        for _ in 0..length {
            array.push(i32::from_be_bytes([self.advance()?, self.advance()?, self.advance()?, self.advance()?]));
        }

        Ok(TagType::IntArray(array))
    }

    fn read_long_array(&mut self) -> Result<TagType, ParseError> {
        let length = i32::from_be_bytes([self.advance()?, self.advance()?, self.advance()?, self.advance()?]);
        let mut array = Vec::with_capacity(length as usize * 8);
        for _ in 0..length {
            array.push(i64::from_be_bytes([self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?, self.advance()?]));
        }

        Ok(TagType::LongArray(array))
    }

    fn read_list(&mut self) -> Result<TagType, ParseError> {
        let tag_type = self.advance()?;
        let length = i32::from_be_bytes([self.advance()?, self.advance()?, self.advance()?, self.advance()?]);
        let mut list = Vec::with_capacity(length as usize);
        
        for _ in 0..length {
            self.max_id += 1;
            let tag = Tag {
                id: self.max_id,
                tag: match tag_type {
                    0x00 => TagType::End,
                    0x01 => self.read_byte()?,
                    0x02 => self.read_short()?,
                    0x03 => self.read_int()?,
                    0x04 => self.read_long()?,
                    0x05 => self.read_float()?,
                    0x06 => self.read_double()?,
                    0x07 => self.read_byte_array()?,
                    0x08 => self.read_string()?,
                    0x09 => self.read_list()?,
                    0x0a => self.read_compound()?,
                    0x0b => self.read_int_array()?,
                    0x0c => self.read_long_array()?,
                    x => unreachable!("this tag type does not exist: {}", x),
                },
                ..Default::default()
            };

            list.push(tag);
        }

        Ok(TagType::List(list))
    }

    fn read_compound(&mut self) -> Result<TagType, ParseError> {
        let mut tags = Vec::new();
        loop {
            self.max_id += 1;
            match self.get_type()? {
                0x00 => {
                    return Ok(TagType::Compound(tags));
                },
                0x01 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_byte()?,
                    ..Default::default()
                }),
                0x02 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_short()?,
                    ..Default::default()
                }),
                0x03 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_int()?,
                    ..Default::default()
                }),
                0x04 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_long()?,
                    ..Default::default()
                }),
                0x05 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_float()?,
                    ..Default::default()
                }),
                0x06 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_double()?,
                    ..Default::default()
                }),
                0x07 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_byte_array()?,
                    ..Default::default()
                }),
                0x08 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_string()?,
                    ..Default::default()
                }),
                0x09 => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_list()?,
                    ..Default::default()
                }),
                0x0a => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_compound()?,
                    ..Default::default()
                }),
                0x0b => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_int_array()?,
                    ..Default::default()
                }),
                0x0c => tags.push(Tag {
                    id: self.max_id,
                    name: Some(self.read_utf8_string()?),
                    tag: self.read_long_array()?,
                    ..Default::default()
                }),
                x => unreachable!("this tag type does not exist: {}", x),
            }
        }
    }

    pub fn parse(&mut self) -> Result<NbtFile, ParseError> {
        if self.get_type()? == 0x0a {
            Ok(NbtFile(Tag {
                name: Some(self.read_utf8_string()?),
                tag: self.read_compound()?,
                ..Default::default()
            }))
        } else {
            Err(ParseError::InvalidRootTag)
        }
    }

}

impl Tag {
    fn write_to_bytes(&self, buf: &mut Vec<u8>, with_type: bool) -> Vec<u8> {
        if with_type {
            buf.push(self.tag.tag_id());
        }

        if let Some(name) = &self.name {
            Self::push_tag_name(buf, name.clone());
        }

        match self.tag {
            TagType::End => {},
            TagType::Byte(b) => Self::push_byte(buf, b),
            TagType::Short(s) => Self::push_short(buf, s),
            TagType::Int(i) => Self::push_int(buf, i),
            TagType::Long(l) => Self::push_long(buf, l),
            TagType::Float(f) => Self::push_float(buf, f),
            TagType::Double(d) => Self::push_double(buf, d),
            TagType::ByteArray(ref vec) => Self::push_byte_array(buf, &vec),
            TagType::String(ref str) => Self::push_string(buf, str),
            TagType::List(ref vec) => Self::push_list(buf, &vec),
            TagType::Compound(ref vec) => Self::push_compound(buf, &vec),
            TagType::IntArray(ref vec) => Self::push_int_array(buf, &vec),
            TagType::LongArray(ref vec) => Self::push_long_array(buf, &vec),
        }

        buf.clone()
    }

    fn push_tag_name(buf: &mut Vec<u8>, name: String) {
        let len = name.len() as u16;
        let len = len.to_be_bytes();

        buf.push(len[0]);
        buf.push(len[1]);
        buf.extend_from_slice(name.as_bytes());
    }

    fn push_byte(buf: &mut Vec<u8>, value: i8) {
        buf.push(value.to_be_bytes()[0]);
    }

    fn push_short(buf: &mut Vec<u8>, value: i16) {
        let bytes = value.to_be_bytes();
        for b in bytes { buf.push(b) }
    }

    fn push_int(buf: &mut Vec<u8>, value: i32) {
        let bytes = value.to_be_bytes();
        for b in bytes { buf.push(b) }
    }

    fn push_long(buf: &mut Vec<u8>, value: i64) {
        let bytes = value.to_be_bytes();
        for b in bytes { buf.push(b) }
    }

    fn push_float(buf: &mut Vec<u8>, value: f32) {
        let bytes = value.to_be_bytes();
        for b in bytes { buf.push(b) }
    }

    fn push_double(buf: &mut Vec<u8>, value: f64) {
        let bytes = value.to_be_bytes();
        for b in bytes { buf.push(b) }
    }

    fn push_byte_array(buf: &mut Vec<u8>, value: &Vec<i8>) {
        let len = (value.len() as u32).to_be_bytes();
        buf.push(len[0]);
        buf.push(len[1]);
        buf.push(len[2]);
        buf.push(len[3]);
        for i in value {
            buf.push(*i as u8);
        }
    }

    fn push_string(buf: &mut Vec<u8>, value: &String) {
        let len = (value.len() as u16).to_be_bytes();
        buf.push(len[0]);
        buf.push(len[1]);
        buf.extend_from_slice(value.as_bytes());
    }

    fn push_list(buf: &mut Vec<u8>, value: &Vec<Tag>) {
        // TODO: refactor TagType::List to contain info about stored tag if list is empty
        // for now this call always gives TAG_End type for empty lists
        buf.push(value.get(0).unwrap_or(&Tag::default()).tag.tag_id());
        let len = (value.len() as u32).to_be_bytes();
        buf.push(len[0]);
        buf.push(len[1]);
        buf.push(len[2]);
        buf.push(len[3]);
        for i in value {
            i.write_to_bytes(buf, false);
        }
    }

    fn push_compound(buf: &mut Vec<u8>, value: &Vec<Tag>) {
        for i in value {
            i.write_to_bytes(buf, true);
        }
        buf.push(0x00);
    }
    fn push_int_array(buf: &mut Vec<u8>, value: &Vec<i32>) {
        let len = (value.len() as u32).to_be_bytes();
        buf.push(len[0]);
        buf.push(len[1]);
        buf.push(len[2]);
        buf.push(len[3]);
        for i in value {
            for b in i.to_be_bytes() {
                buf.push(b)
            }
        }
    }
    fn push_long_array(buf: &mut Vec<u8>, value: &Vec<i64>) {
        let len = (value.len() as u32).to_be_bytes();
        buf.push(len[0]);
        buf.push(len[1]);
        buf.push(len[2]);
        buf.push(len[3]);
        for i in value {
            for b in i.to_be_bytes() {
                buf.push(b)
            }
        }
    }
}

impl NbtFile {
    pub fn open(path: impl AsRef<Path>) -> Result<NbtFile, ParseError> {
        'gz: {
            if let Ok(file) = File::open(&path) {
                let mut buf = Vec::new();
                match GzDecoder::new(file).read_to_end(&mut buf) {
                    Ok(_) => return ParserData::from(&buf).parse(),
                    Err(e) => if e.kind() == ErrorKind::InvalidInput {
                        break 'gz;
                    } else {
                        return Err(ParseError::IOError(e.to_string()));
                    },
                }
            }
        }

        match File::open(path) {
            Ok(mut file) => {
                let mut buf = Vec::new();
                match file.read_to_end(&mut buf) {
                    Ok(_) => ParserData::from(&buf).parse(),
                    Err(e) => Err(ParseError::IOError(e.to_string())),
                }
            },
            Err(e) => Err(ParseError::IOError(e.to_string())),
        }
    }

    pub fn write(&mut self, path: impl AsRef<Path>) -> Result<usize, std::io::Error> {
        let buf = Vec::new();
        let mut encoder = GzEncoder::new(buf, Compression::default());
        encoder.write_all(self.0.write_to_bytes(&mut Vec::new(), true).as_slice())?;
        let buf = encoder.finish()?;
        Ok(File::create(path)?.write(buf.as_slice())?)
    }
}