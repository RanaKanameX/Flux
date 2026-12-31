//! 内嵌 SVG 图标（与原界面使用同一套路径）。

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Chev,
    ChevL,
    ChevR,
    Check,
    Dash,
    Trash,
    Folder,
    Film,
    Wave,
    Image,
    Sun,
    Moon,
    Monitor,
    Globe,
    Plus,
    Layers,
    Gear,
    Target,
    Tag,
    Spinner,
    Brand,
    WinMin,
    WinMax,
    WinRestore,
    WinClose,
}

pub const ICON_NAMES: &[&str] = &["chev", "chevL", "chevR", "check", "dash", "trash", "folder", "film", "wave", "image", "sun", "moon", "monitor", "globe", "plus", "layers", "gear", "target", "tag"];

macro_rules! wrap24 {
    ($body:expr) => {
        concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">"#, $body, "</svg>").as_bytes()
    };
}

pub fn svg_data(icon: Icon) -> &'static [u8] {
    match icon {
        Icon::Chev => wrap24!(r#"<path d="M7 9.5l5 5 5-5"/>"#),
        Icon::ChevL => wrap24!(r#"<path d="M14.5 7l-5 5 5 5"/>"#),
        Icon::ChevR => wrap24!(r#"<path d="M9.5 7l5 5-5 5"/>"#),
        Icon::Check => wrap24!(r#"<path d="M5 12.6l4.4 4.3L19 7"/>"#),
        Icon::Dash => wrap24!(r#"<path d="M6.5 12h11"/>"#),
        Icon::Trash => wrap24!(r#"<path d="M4 7h16M9.6 7V4.9h4.8V7M6.7 7l.8 12a1.6 1.6 0 0 0 1.6 1.5h5.8a1.6 1.6 0 0 0 1.6-1.5L17.3 7"/>"#),
        Icon::Folder => wrap24!(r#"<path d="M3 7.6a2 2 0 0 1 2-2h3.4l2.1 2.3H19a2 2 0 0 1 2 2v8.5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#),
        Icon::Film => wrap24!(r#"<rect x="3" y="4.5" width="18" height="15" rx="2.5"/><path d="M10.2 9.3l4.6 2.7-4.6 2.7z"/>"#),
        Icon::Wave => wrap24!(r#"<path d="M3.5 10.5v3M7.2 7.5v9M11 4.5v15M14.8 8v8M18.6 10v4M22 11v2"/>"#),
        Icon::Image => wrap24!(r#"<rect x="3" y="4.5" width="18" height="15" rx="2.5"/><circle cx="8.6" cy="9.6" r="1.7"/><path d="M3.4 17.4l4.9-4.6 4.1 3.9 2.9-2.6 4.6 4.1"/>"#),
        Icon::Sun => wrap24!(r#"<circle cx="12" cy="12" r="4.2"/><path d="M12 2.6v2.3M12 19.1v2.3M2.6 12h2.3M19.1 12h2.3M5.4 5.4l1.6 1.6M17 17l1.6 1.6M18.6 5.4L17 7M7 17l-1.6 1.6"/>"#),
        Icon::Moon => wrap24!(r#"<path d="M20 13.4A8.2 8.2 0 0 1 10.6 4a8.4 8.4 0 1 0 9.4 9.4z"/>"#),
        Icon::Monitor => wrap24!(r#"<rect x="2.6" y="4.2" width="18.8" height="12.6" rx="2.2"/><path d="M9.2 21h5.6M12 16.8V21"/>"#),
        Icon::Globe => wrap24!(r#"<circle cx="12" cy="12" r="8.6"/><path d="M3.4 12h17.2M12 3.4c2.4 2.6 3.6 5.4 3.6 8.6s-1.2 6-3.6 8.6c-2.4-2.6-3.6-5.4-3.6-8.6s1.2-6 3.6-8.6z"/>"#),
        Icon::Plus => wrap24!(r#"<path d="M12 5v14M5 12h14"/>"#),
        Icon::Layers => wrap24!(r#"<path d="M4 6.5h16M4 12h16M4 17.5h10"/>"#),
        Icon::Gear => wrap24!(r#"<path d="M9.64 4.88 L10.19 2.57 L13.81 2.57 L14.36 4.88 A7.5 7.5 0 0 1 15.37 5.3 L17.38 4.05 L19.95 6.62 L18.7 8.63 A7.5 7.5 0 0 1 19.12 9.64 L21.43 10.19 L21.43 13.81 L19.12 14.36 A7.5 7.5 0 0 1 18.7 15.37 L19.95 17.38 L17.38 19.95 L15.37 18.7 A7.5 7.5 0 0 1 14.36 19.12 L13.81 21.43 L10.19 21.43 L9.64 19.12 A7.5 7.5 0 0 1 8.63 18.7 L6.62 19.95 L4.05 17.38 L5.3 15.37 A7.5 7.5 0 0 1 4.88 14.36 L2.57 13.81 L2.57 10.19 L4.88 9.64 A7.5 7.5 0 0 1 5.3 8.63 L4.05 6.62 L6.62 4.05 L8.63 5.3 A7.5 7.5 0 0 1 9.64 4.88 Z"/><circle cx="12" cy="12" r="3.1"/>"#),
        Icon::Target => wrap24!(r#"<circle cx="12" cy="12" r="8.4"/><circle cx="12" cy="12" r="3"/>"#),
        Icon::Tag => wrap24!(r#"<path d="M11.6 3.4h7a2 2 0 0 1 2 2v7a2 2 0 0 1-.6 1.4l-8.7 8.7a2 2 0 0 1-2.8 0l-6.9-6.9a2 2 0 0 1 0-2.8l8.7-8.7a2 2 0 0 1 1.3-.7z"/><circle cx="15.5" cy="8.5" r="1.6"/>"#),
        Icon::Spinner => wrap24!(r#"<circle cx="12" cy="12" r="8.5" stroke-opacity="0.22"/><path d="M12 3.5a8.5 8.5 0 1 1-8.5 8.5"/>"#),
        Icon::Brand => concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="140 140 230 230">"#, r#"<g transform="translate(256,256) scale(0.85) translate(-256,-256)"><g transform="translate(42,-23)"><path d="M 332,292 V 339 A 58,58 0 0 1 274,397 H 154 A 58,58 0 0 1 96,339 V 219 A 58,58 0 0 1 154,161 H 229" fill="none" stroke="currentColor" stroke-width="26" stroke-linecap="round" stroke-linejoin="round"/><circle cx="281" cy="227" r="58" fill="currentColor"/></g></g>"#, "</svg>").as_bytes(),
        Icon::WinMin => concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1">"#, r#"<path d="M0.5 5h9"/>"#, "</svg>").as_bytes(),
        Icon::WinMax => concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1">"#, r#"<rect x="0.5" y="0.5" width="9" height="9" rx="1.2"/>"#, "</svg>").as_bytes(),
        Icon::WinRestore => concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1">"#, r#"<path d="M2.6 0.6h6.8v6.8"/><rect x="0.6" y="2.6" width="6.8" height="6.8" rx="1"/>"#, "</svg>").as_bytes(),
        Icon::WinClose => concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1">"#, r#"<path d="M0.6 0.6l8.8 8.8M9.4 0.6L0.6 9.4"/>"#, "</svg>").as_bytes(),
    }
}

impl Icon {
    pub fn by_name(name: &str) -> Icon {
        match name {
            "chev" => Icon::Chev,
            "chevL" => Icon::ChevL,
            "chevR" => Icon::ChevR,
            "check" => Icon::Check,
            "dash" => Icon::Dash,
            "trash" => Icon::Trash,
            "folder" => Icon::Folder,
            "film" => Icon::Film,
            "wave" => Icon::Wave,
            "image" => Icon::Image,
            "sun" => Icon::Sun,
            "moon" => Icon::Moon,
            "monitor" => Icon::Monitor,
            "globe" => Icon::Globe,
            "plus" => Icon::Plus,
            "layers" => Icon::Layers,
            "gear" => Icon::Gear,
            "target" => Icon::Target,
            "tag" => Icon::Tag,
            "spinner" => Icon::Spinner,
            _ => Icon::Plus,
        }
    }
}
