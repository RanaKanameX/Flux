use gpui::{Rgba, rgb, rgba};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Rgba,
    pub surface: Rgba,
    pub surface2: Rgba,
    pub surface3: Rgba,
    pub surface4: Rgba,
    pub sidebar: Rgba,
    pub line: Rgba,
    pub line2: Rgba,
    pub line3: Rgba,
    pub text: Rgba,
    pub text2: Rgba,
    pub text3: Rgba,
    pub text4: Rgba,
    pub accent: Rgba,
    pub accent_ink: Rgba,
    pub accent_soft: Rgba,
    pub track: Rgba,
    pub btn: Rgba,
    pub btn_fg: Rgba,
    pub btn_hover: Rgba,
    pub done: Rgba,
    pub fail: Rgba,
    pub warn: Rgba,
    pub overlay: Rgba,
    pub knob: Rgba,
    pub hover: Rgba,
    pub dark: bool,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: rgb(0x101012),
            surface: rgb(0x17171a),
            surface2: rgb(0x1c1c20),
            surface3: rgb(0x222227),
            surface4: rgb(0x2b2b31),
            sidebar: rgb(0x0c0c0e),
            line: rgba(0xffffff1a),
            line2: rgba(0xffffff0f),
            line3: rgba(0xffffff2b),
            text: rgb(0xededef),
            text2: rgb(0xa5a5ad),
            text3: rgb(0x86868e),
            text4: rgb(0x6b6b73),
            accent: rgb(0x4c92ff),
            accent_ink: rgb(0x7aaeff),
            accent_soft: rgba(0x4c92ff24),
            track: rgba(0xffffff1c),
            btn: rgb(0xededef),
            btn_fg: rgb(0x131316),
            btn_hover: rgb(0xffffff),
            done: rgb(0x46c98a),
            fail: rgb(0xff6a60),
            warn: rgb(0xe0a33a),
            overlay: rgba(0x00000085),
            knob: rgb(0xe9e9ec),
            hover: rgba(0x7f7f8c1a),
            dark: true,
        }
    } else {
        Palette {
            bg: rgb(0xf4f4f5),
            surface: rgb(0xffffff),
            surface2: rgb(0xfafafb),
            surface3: rgb(0xf0f0f2),
            surface4: rgb(0xe7e7ea),
            sidebar: rgb(0xeeeeef),
            line: rgba(0x1212161a),
            line2: rgba(0x1212160f),
            line3: rgba(0x12121629),
            text: rgb(0x17171a),
            text2: rgb(0x5b5b63),
            text3: rgb(0x8a8a92),
            text4: rgb(0xa8a8b0),
            accent: rgb(0x0a6cff),
            accent_ink: rgb(0x0a5ce0),
            accent_soft: rgba(0x0a6cff17),
            track: rgba(0x12121617),
            btn: rgb(0x1b1b1f),
            btn_fg: rgb(0xffffff),
            btn_hover: rgb(0x000000),
            done: rgb(0x0f7a45),
            fail: rgb(0xbf2c22),
            warn: rgb(0x9a6200),
            overlay: rgba(0x1212164d),
            knob: rgb(0xffffff),
            hover: rgba(0x7f7f8c1a),
            dark: false,
        }
    }
}

pub fn ui_font() -> &'static str {
    if cfg!(windows) {
        "Segoe UI"
    } else {
        "Noto Sans CJK SC"
    }
}

pub fn mono_font() -> &'static str {
    if cfg!(windows) {
        "Cascadia Mono"
    } else {
        "DejaVu Sans Mono"
    }
}
