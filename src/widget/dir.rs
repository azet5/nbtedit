use std::{fs::{self, DirEntry}, io, path::{Path, PathBuf}};

use iced::{Element, Length, widget::{Button, Column, Container, Row, Scrollable, Text, Tooltip, button, rule}};

use crate::{AppMessage, helpers::{is_entry_hidden, is_mc_save}, settings, widget};

#[derive(Debug, Clone)]
pub enum DirMessage {
    ChangePath(PathBuf),
}

#[derive(Debug)]
pub struct DirViewer {
    breadcrumb: DirBreadcrumb,
    listing: DirListing,
    latest: DirPlaces,
    places: DirPlaces,
    show_hidden: bool,
}

impl DirViewer {
    pub fn new(path: impl AsRef<Path>, settings: &settings::AppSettings) -> Self {
        Self {
            breadcrumb: DirBreadcrumb::new(&path),
            listing: DirListing::new(&path, settings.show_hidden_files),
            latest: DirPlaces::with_latest(settings),
            places: DirPlaces::with_places(),
            show_hidden: settings.show_hidden_files,
        }
    }

    pub fn update(&mut self, message: DirMessage) {
        match message {
            DirMessage::ChangePath(path_buf) => {
                self.breadcrumb = DirBreadcrumb::new(&path_buf);
                self.listing = DirListing::new(path_buf, self.show_hidden);
            },
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        Column::new()
            .push(self.breadcrumb.view())
            .push(rule::horizontal(1))
            .push(Row::new()
                .push(Column::new()
                    .push("Places")
                    .push(self.places.view())
                    .push(rule::horizontal(1))
                    .push(self.latest.view())
                    .width(240)
                    .spacing(4)
                    .padding(4)
                )
                .push(self.listing.view())
                .spacing(4)
                .padding(4)
            )
            .spacing(4)
            .padding(4)
            .into()
    }

    pub fn apply_settings(&mut self, settings: &settings::AppSettings) {
        self.show_hidden = settings.show_hidden_files;
        self.listing.show_hidden = settings.show_hidden_files;
        self.latest = DirPlaces::with_latest(settings);
    }
}

#[derive(Debug, Clone)]
pub struct PathComponent {
    pub(self) caption: String,
    pub(self) path: PathBuf,
    pub(self) is_nbt: bool,
    pub(self) breadcrumb: bool,
}

impl PathComponent {
    fn view(&self) -> Element<'_, AppMessage> {
        Button::new(self.caption.as_str())
            .on_press(if self.is_nbt {
                AppMessage::TryOpenFile(self.path.clone().into_os_string().into_string().unwrap())
            } else {
                AppMessage::PassToBreadcrumb(DirMessage::ChangePath(self.path.clone()))
            })
            .width(if self.breadcrumb { Length::Shrink } else { 250.into() })
            .style(if self.is_nbt { button::success } else { button::subtle })
            .into()
    }
}

#[derive(Debug)]
pub struct DirBreadcrumb {
    parts: Vec<PathComponent>,
}

impl DirBreadcrumb {
    fn split_path_into_parts(path: impl AsRef<Path>) -> Vec<PathComponent> {
        let mut absolute = PathBuf::new();
        path.as_ref().iter().map(|part| {
            absolute.push(part);
            PathComponent {
                caption: part.to_str().unwrap().to_string(),
                path: absolute.clone(),
                is_nbt: false,
                breadcrumb: true,
            }
        }).collect()
    }

    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            parts: Self::split_path_into_parts(&path),
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        Scrollable::new(
            Row::from_vec(self.parts.iter().map(|p| p.view()).collect())
        ).horizontal().spacing(1).into()
    }
}

#[derive(Debug)]
pub struct DirListing {
    listing: Result<Vec<PathComponent>, io::Error>,
    pub(self) show_hidden: bool,
}

impl DirListing {
    fn filter_item(item: Result<DirEntry, io::Error>, show_hidden: bool) -> Option<PathComponent> {
        if let Ok(item) = item {
            let show = !is_entry_hidden(&item) || show_hidden;
            item.file_type().map_or(None, |file| {
                let is_nbt = is_mc_save(&item.path());
                if show && file.is_dir() || is_nbt {
                    Some(PathComponent {
                        caption: item.file_name().into_string().unwrap(),
                        path: item.path(),
                        is_nbt,
                        breadcrumb: false,
                    })
                } else { None }
            })
        } else { None }
    }

    fn list_path(path: impl AsRef<Path>, show_hidden: bool) -> Result<Vec<PathComponent>, io::Error> {
        fs::read_dir(path.as_ref()).map(|dir| {
            let mut vec: Vec<PathComponent> = dir.filter_map(|item| {
                Self::filter_item(item, show_hidden)
            }).collect();
            vec.sort_by(|a, b| {
                a.caption.to_lowercase().cmp(&b.caption.to_lowercase())
            });
            vec
        })
    }

    pub fn new(path: impl AsRef<Path>, show_hidden: bool) -> Self {
        Self {
            listing: Self::list_path(&path, show_hidden),
            show_hidden,
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        Scrollable::new(
            match &self.listing {
                Ok(listing) => Column::from_vec(listing.iter().map(|el| {
                    el.view()
                }).collect()).spacing(1).into(),
                Err(e) => Into::<Element<'_, AppMessage>>::into(Text::new(e.to_string())),
            }
        ).spacing(1).into()
    }
}

#[derive(Debug)]
struct DirPlaces {
    places: Vec<(String, String)>,
    latest: bool,
}

impl DirPlaces {
    fn add_place_if_exists(places: &mut Vec<(String, String)>, name: &str, path: &PathBuf) -> bool {
        if let Ok(true) = fs::exists(path) {
            places.push((name.to_string(), path.to_str().unwrap().to_string()));
            true
        } else {
            false
        }
    }

    pub fn with_latest(settings: &settings::AppSettings) -> Self {
        Self {
            places: settings.latest_files.iter().map(|path| {
                let split: Vec<&str> = path.rsplitn(3, '/').collect();
                let mut name = String::new();
                name.push_str(split[1]);
                name.push('/');
                name.push_str(split[0]);
                (name, path.clone())
            }).collect(),
            latest: true,
        }
    }

    #[cfg(all(target_family = "unix", not(target_os = "macos")))]
    pub fn with_places() -> Self {
        use std::env;

        let mut places = Vec::new();
        // assume user directory always exists
        // actually i don't think it might be otherwise
        let home = env::home_dir().unwrap();
        Self::add_place_if_exists(&mut places, ".minecraft", &home.join(".minecraft"));
        Self::add_place_if_exists(&mut places, "PrismLauncher", &home.join(".local/share/PrismLauncher"));
        Self::add_place_if_exists(&mut places, "MultiMC", &home.join(".config/local/multimc"));

        Self {
            places,
            latest: false,
        }
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        Column::from_vec(self.places.iter().map(|(name, path)| {
            Tooltip::new(
                Button::new(name.as_str())
                    .on_press(if self.latest {
                        AppMessage::TryOpenFile(PathBuf::new().join(path).to_str().unwrap().to_string())
                    } else {
                        AppMessage::PassToBreadcrumb(DirMessage::ChangePath(PathBuf::new().join(path)))
                    })
                    .width(Length::Fill)
                    .style(button::subtle),
                Container::new(path.as_str()).padding(4).style(widget::tooltip_style),
                iced::widget::tooltip::Position::FollowCursor
            ).into()
        }).collect())
            .spacing(2)
            .width(Length::Fill)
            .into()
    }
}