use anyhow::Result;
use gpui::{
    svg, AssetSource, Pixels, Rgba, SharedString, Styled, Svg, TimedTransformation, Transformation,
};
use std::borrow::Cow;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Icon {
    AddNote,
    AddFolder,
    ArrowRight,
    Bin,
    Bubble,
    Check,
    CheckCircle,
    ChevronDown,
    ChevronRight,
    Circle,
    ClockShift,
    Copy,
    ExclamationCircle,
    ExportedCircle,
    ExportTray,
    ExternalLink,
    FileText,
    Folder,
    FolderCopy,
    Gear,
    Globe,
    Key,
    LineBelow,
    Loader,
    MusicNote,
    Pause,
    Pencil,
    Play,
    Playhead,
    Redo,
    Rewind,
    Scroll,
    Sliders,
    Sparkles,
    Stop,
    Tap,
    Undo,
    Volume,
    VolumeOff,
    Warning,
    X,
}

impl Icon {
    const ALL: &'static [Self] = &[
        Self::AddNote,
        Self::AddFolder,
        Self::ArrowRight,
        Self::Bin,
        Self::Bubble,
        Self::Check,
        Self::CheckCircle,
        Self::ChevronDown,
        Self::ChevronRight,
        Self::Circle,
        Self::ClockShift,
        Self::Copy,
        Self::ExclamationCircle,
        Self::ExportedCircle,
        Self::ExportTray,
        Self::ExternalLink,
        Self::FileText,
        Self::Folder,
        Self::FolderCopy,
        Self::Gear,
        Self::Globe,
        Self::Key,
        Self::LineBelow,
        Self::Loader,
        Self::MusicNote,
        Self::Pause,
        Self::Pencil,
        Self::Play,
        Self::Playhead,
        Self::Redo,
        Self::Rewind,
        Self::Scroll,
        Self::Sliders,
        Self::Sparkles,
        Self::Stop,
        Self::Tap,
        Self::Undo,
        Self::Volume,
        Self::VolumeOff,
        Self::Warning,
        Self::X,
    ];

    fn asset_path(self) -> String {
        format!("icons/{self:?}.svg")
    }

    fn shapes(self) -> &'static str {
        match self {
            Self::AddNote => {
                r#"<path d="M8 17V5l7-1.5V8M20 16h-6M17 13v6"/><circle cx="5.5" cy="17" r="2.5"/>"#
            }
            Self::AddFolder => {
                r#"<path d="M21 11V9a2 2 0 0 0-2-2h-7l-2-3H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h7M15 17h6M18 14v6"/>"#
            }
            Self::ArrowRight => r#"<path d="M4 12h16M14 6l6 6-6 6"/>"#,
            Self::Bin => r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5"/>"#,
            Self::Bubble => {
                r#"<path d="M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-7l-5 4v-4H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM8 9h8M8 12.5h5"/>"#
            }
            Self::Check => r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#,
            Self::CheckCircle => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M8 12.5l2.8 2.8L16 9.7"/>"#
            }
            Self::ChevronDown => r#"<path d="M6 9.5l6 6 6-6"/>"#,
            Self::ChevronRight => r#"<path d="M9.5 6l6 6-6 6"/>"#,
            Self::Circle => r#"<circle cx="12" cy="12" r="9"/>"#,
            Self::ClockShift => {
                r#"<circle cx="12" cy="10" r="6.5"/><path d="M12 6.5V10l2 1.5M3 20.5h18M6 18l-3 2.5L6 23M18 18l3 2.5-3 2.5"/>"#
            }
            Self::Copy => {
                r#"<rect x="9" y="9" width="11" height="12" rx="2"/><path d="M15 9V5a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/>"#
            }
            Self::ExclamationCircle => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 7.5v5.5M12 16.3v.2"/>"#
            }
            Self::ExportedCircle => {
                r#"<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zM12 6.5l5 5-1.4 1.4-2.6-2.6v7.2h-2v-7.2l-2.6 2.6L7 11.5z"/>"#
            }
            Self::ExportTray => {
                r#"<path d="M12 15V3.5M7.5 8L12 3.5 16.5 8M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/>"#
            }
            Self::ExternalLink => {
                r#"<path d="M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>"#
            }
            Self::FileText => {
                r#"<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5M9 13h6M9 16.5h4"/>"#
            }
            Self::Folder => {
                r#"<path d="M3 18V6a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#
            }
            Self::FolderCopy => {
                r#"<path d="M7 15V5a2 2 0 0 1 2-2h3l2 2.5h5a2 2 0 0 1 2 2V15a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2zM3 8v11a2 2 0 0 0 2 2h12"/>"#
            }
            Self::Gear => {
                r#"<circle cx="12" cy="12" r="3"/><path d="M12 2.8v3M12 18.2v3M2.8 12h3M18.2 12h3M5.5 5.5l2.1 2.1M16.4 16.4l2.1 2.1M5.5 18.5l2.1-2.1M16.4 7.6l2.1-2.1"/><circle cx="12" cy="12" r="6.4"/>"#
            }
            Self::Globe => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c5 5.5 5 12.5 0 18M12 3c-5 5.5-5 12.5 0 18"/>"#
            }
            Self::Key => {
                r#"<circle cx="7.5" cy="15.5" r="4.5"/><path d="M10.8 12.2L20 3M16 7l3 3M13.5 9.5l2 2"/>"#
            }
            Self::LineBelow => r#"<path d="M4 5h16M4 10h10M12 14v7M8.5 17.5h7"/>"#,
            Self::Loader => r#"<path d="M12 3a9 9 0 1 1-8.5 6"/>"#,
            Self::MusicNote => {
                r#"<path d="M9 17.5V5.5L20 3v12.5"/><circle cx="6" cy="17.5" r="3"/><circle cx="17" cy="15.5" r="3"/>"#
            }
            Self::Pause => {
                r#"<rect x="6" y="4.5" width="4" height="15" rx="1" fill="currentColor"/><rect x="14" y="4.5" width="4" height="15" rx="1" fill="currentColor"/>"#
            }
            Self::Pencil => {
                r#"<path d="M4 20l1-4.5L16.5 4a2 2 0 0 1 3 0l.5.5a2 2 0 0 1 0 3L8.5 19zM14.5 6l3.5 3.5"/>"#
            }
            Self::Play => r#"<path d="M7 4.5v15l12-7.5z" fill="currentColor"/>"#,
            Self::Playhead => r#"<path d="M12 9v12M8 3h8v3.5L12 10 8 6.5zM4 14v4M20 14v4"/>"#,
            Self::Redo => r#"<path d="M15 14l5-5-5-5M20 9H10a6 6 0 0 0 0 12h3"/>"#,
            Self::Rewind => r#"<path d="M6 5v14M19 5.5v13L9.5 12z"/>"#,
            Self::Scroll => r#"<path d="M4 5h10M4 10h16M4 15h7M17 14v7M13.5 17.5L17 21l3.5-3.5"/>"#,
            Self::Sliders => {
                r#"<path d="M4 7h7M17 7h3M4 17h3M13 17h7"/><circle cx="14" cy="7" r="3"/><circle cx="10" cy="17" r="3"/>"#
            }
            Self::Sparkles => {
                r#"<path d="M10 4l1.8 5.2L17 11l-5.2 1.8L10 18l-1.8-5.2L3 11l5.2-1.8zM18.5 3v4M16.5 5h4M18.5 16v4M16.5 18h4"/>"#
            }
            Self::Stop => {
                r#"<rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor"/>"#
            }
            Self::Tap => {
                r#"<path d="M9 13V6.5a1.8 1.8 0 0 1 3.6 0V12l5 1a2.5 2.5 0 0 1 2 2.9l-.6 3.1a2.5 2.5 0 0 1-2.5 2h-4.2a3 3 0 0 1-2.5-1.3L6 14.5a1.6 1.6 0 0 1 2.5-2zM5.5 7.5a5.5 5.5 0 0 1 10.6 0"/>"#
            }
            Self::Undo => r#"<path d="M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3"/>"#,
            Self::Volume => {
                r#"<path d="M4 9.5v5h3.5L12 19V5L7.5 9.5zM15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"/>"#
            }
            Self::VolumeOff => {
                r#"<path d="M4 9.5v5h3.5L12 19V5L7.5 9.5zM16 9.5l5 5M21 9.5l-5 5"/>"#
            }
            Self::Warning => r#"<path d="M12 4L2.8 20h18.4zM12 10v4.5M12 17.3v.2"/>"#,
            Self::X => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        }
    }
}

pub(crate) fn icon(name: Icon, size: Pixels, color: Rgba) -> Svg {
    svg()
        .path(name.asset_path())
        .size(size)
        .flex_none()
        .text_color(color)
}

pub(crate) fn turning_ring(size: Pixels, color: Rgba) -> Svg {
    icon(Icon::Loader, size, color).with_timed_transformation(TimedTransformation::rotation(
        Duration::from_millis(1100),
        Transformation::default(),
    ))
}

pub struct EmbeddedIcons;

impl AssetSource for EmbeddedIcons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::ALL
            .iter()
            .find(|icon| icon.asset_path() == path)
            .map(|icon| Cow::Owned(svg_document(icon.shapes()).into_bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .iter()
            .map(|icon| icon.asset_path())
            .filter(|asset_path| asset_path.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

fn svg_document(shapes: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">{shapes}</svg>"#
    )
}
