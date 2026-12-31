//! 通用界面组件（按钮、开关、下拉触发器、输入框、滑块等）。
//! 这些组件均按原 index.html 的样式规则在 GPUI 中重绘。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    div, font, point, px, quad, relative, size, svg, transparent_black, App, BorderStyle, Bounds,
    BoxShadow, ClickEvent, Corners, Div, Edges, FontWeight, Hsla, InteractiveElement, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Rgba, SharedString, Stateful, StatefulInteractiveElement,
    Styled, StyledText, Svg, TextAlign, TextRun, TimedTransformation, Transformation, Window,
};

use crate::i18n;
use crate::icons::{self, Icon};
use crate::theme::{self, Palette};

#[derive(Clone)]
pub struct Ui {
    pub pal: Palette,
    pub lang: String,
    pub w: f32,
    pub dark: bool,
}

impl Ui {
    pub fn t(&self, key: &str) -> String {
        i18n::t(&self.lang, key)
    }
    pub fn tv(&self, key: &str, vars: &[(&str, &str)]) -> String {
        i18n::tv(&self.lang, key, vars)
    }
    pub fn loc(&self, s: &str) -> String {
        i18n::loc(&self.lang, s)
    }
    pub fn le(&self, w: f32) -> bool {
        self.w <= w
    }
}

pub fn icon(ic: Icon, size: f32, color: Rgba) -> Svg {
    svg()
        .data(icons::svg_data(ic))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

pub fn spinner(size: f32, color: Rgba) -> Svg {
    icon(Icon::Spinner, size, color).with_timed_transformation(TimedTransformation::rotation(
        Duration::from_millis(900),
        Transformation::default(),
    ))
}

pub fn raw_text(
    text: impl Into<String>,
    size: f32,
    color: Rgba,
    weight: FontWeight,
    mono: bool,
    wrap: bool,
) -> Div {
    let mut el = div()
        .font_family(if mono { theme::mono_font() } else { theme::ui_font() })
        .text_size(px(size))
        .line_height(px(size * 1.35))
        .text_color(color)
        .font_weight(weight);
    if wrap {
        el = el.whitespace_normal();
    } else {
        el = el.whitespace_nowrap();
    }
    el.child(text.into())
}

pub fn label(
    _ui: &Ui,
    text: impl Into<String>,
    size: f32,
    color: Rgba,
    weight: FontWeight,
) -> Div {
    raw_text(text, size, color, weight, false, false)
}

pub fn mono(
    _ui: &Ui,
    text: impl Into<String>,
    size: f32,
    color: Rgba,
    weight: FontWeight,
) -> Div {
    raw_text(text, size, color, weight, true, false)
}

/// 拼接多段不同样式的文本（等价于原界面的 <span> 组合）。
/// 每段：(文本, 颜色, 字重, 是否等宽)。
pub fn rich(parts: &[(String, Rgba, FontWeight, bool)], size: f32) -> StyledText {
    let mut full = String::new();
    let mut runs: Vec<TextRun> = Vec::new();
    for (text, color, weight, is_mono) in parts {
        if text.is_empty() {
            continue;
        }
        full.push_str(text);
        let mut f = font(if *is_mono {
            theme::mono_font()
        } else {
            theme::ui_font()
        });
        f.weight = *weight;
        runs.push(TextRun {
            len: text.len(),
            font: f,
            color: (*color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    }
    let _ = size;
    StyledText::new(full).with_runs(runs)
}

pub fn rich_div(
    parts: &[(String, Rgba, FontWeight, bool)],
    size: f32,
    line_height: f32,
) -> Div {
    div()
        .truncate()
        .line_height(px(line_height))
        .text_size(px(size))
        .child(rich(parts, size))
}

/// 记录元素布局位置，供自定义绘制（输入框 / 滑块 / 下拉定位）使用。
pub fn bounds_rec(
    map: &Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    key: String,
) -> impl gpui::IntoElement {
    let map = map.clone();
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, _, _| {
            map.borrow_mut().insert(key.clone(), bounds);
        },
    )
    .absolute()
    .top(px(0.))
    .left(px(0.))
    .size_full()
}

pub fn shadow_xs(ui: &Ui) -> Vec<BoxShadow> {
    let color: Hsla = if ui.dark {
        gpui::rgba(0x0000004d).into()
    } else {
        gpui::rgba(0x1212160d).into()
    };
    vec![BoxShadow::new(px(0.), px(1.), color).blur_radius(px(1.))]
}

// ---------------------------------------------------------------- switch

pub fn switch(
    ui: &Ui,
    id: String,
    on: bool,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let mut track = div()
        .relative()
        .flex_none()
        .w(px(32.))
        .h(px(19.))
        .rounded(px(10.))
        .bg(if on { pal.accent } else { pal.track });
    if enabled {
        track = track.cursor_pointer();
    } else {
        track = track.opacity(0.42);
    }
    let knob = div()
        .absolute()
        .top(px(2.))
        .left(px(if on { 15. } else { 2. }))
        .size(px(15.))
        .rounded(px(7.5))
        .bg(pal.knob)
        .shadow(vec![BoxShadow::new(
            px(0.),
            px(1.),
            gpui::rgba(0x00000038).into(),
        )
        .blur_radius(px(2.))]);
    let el = track.id(id).child(knob);
    if enabled {
        el.on_click(on_click)
    } else {
        el
    }
}

// ---------------------------------------------------------------- checkbox

pub fn checkbox(
    ui: &Ui,
    id: String,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let mut box_el = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(15.))
        .rounded(px(4.))
        .border(px(1.5));
    if on {
        box_el = box_el.bg(pal.accent).border_color(pal.accent);
    } else {
        box_el = box_el.bg(pal.surface).border_color(pal.line3);
    }
    if on {
        box_el = box_el.child(icon(Icon::Check, 10., gpui::rgb(0xffffff)));
    }
    // 点击热区
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(22.))
        .rounded(px(4.))
        .cursor_pointer()
        .on_click(on_click)
        .child(box_el)
}

// ---------------------------------------------------------------- buttons

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Default,
    Primary,
    Ghost,
    Xs,
    Lg,
    LgPrimary,
}

pub fn btn(
    ui: &Ui,
    id: &str,
    text: impl Into<String>,
    enabled: bool,
    kind: BtnKind,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let (h, pad_x, fs, weight, radius) = match kind {
        BtnKind::Xs => (22., 7., 12.5, FontWeight::NORMAL, 6.),
        BtnKind::Lg | BtnKind::LgPrimary => (34., 14., 14., FontWeight::MEDIUM, 8.),
        _ => (28., 11., 13., FontWeight::MEDIUM, 8.),
    };
    let mut base = div()
        .h(px(h))
        .px(px(pad_x))
        .rounded(px(radius))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .flex_none()
        .whitespace_nowrap()
        .text_size(px(fs))
        .line_height(px(fs * 1.2))
        .font_family(theme::ui_font())
        .font_weight(weight)
        .border(px(1.));
    match kind {
        BtnKind::Primary | BtnKind::LgPrimary => {
            base = base.border_color(transparent_black()).bg(pal.btn).text_color(pal.btn_fg);
            if enabled {
                base = base.hover(move |s| s.bg(pal.btn_hover));
            }
        }
        BtnKind::Ghost | BtnKind::Xs => {
            base = base.border_color(transparent_black()).bg(transparent_black()).text_color(pal.text2);
            if enabled {
                base = base.hover(move |s| s.bg(pal.surface3).text_color(pal.text));
            }
        }
        _ => {
            base = base.border_color(pal.line).bg(pal.surface).text_color(pal.text);
            if enabled {
                base = base.hover(move |s| s.bg(pal.surface3));
            }
        }
    }
    if !enabled {
        base = base.opacity(0.42);
    }
    let el = base.id(id.to_string()).child(text.into());
    if enabled {
        el.cursor_pointer().on_click(on_click)
    } else {
        el
    }
}

/// 设置页右上角的「返回」按钮（带左箭头）。
pub fn set_back(
    ui: &Ui,
    id: &str,
    text: impl Into<String>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    div()
        .id(id.to_string())
        .h(px(26.))
        .pl(px(7.))
        .pr(px(10.))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_none()
        .rounded(px(6.))
        .border(px(1.))
        .border_color(pal.line)
        .bg(pal.surface)
        .text_color(pal.text2)
        .text_size(px(13.))
        .font_family(theme::ui_font())
        .font_weight(FontWeight::NORMAL)
        .cursor_pointer()
        .hover(move |s| s.bg(pal.surface2).text_color(pal.text))
        .on_click(on_click)
        .child(icon(Icon::ChevL, 13., pal.text2))
        .child(text.into())
}

// ---------------------------------------------------------------- segmented

pub fn seg_wrap() -> Div {
    div().flex().items_center()
}

pub fn seg_group(ui: &Ui) -> Div {
    let pal = ui.pal;
    div()
        .flex()
        .items_center()
        .flex_none()
        .p(px(2.))
        .gap(px(2.))
        .bg(pal.surface3)
        .rounded(px(8.))
        .border(px(1.))
        .border_color(pal.line2)
}

pub fn seg_item(
    ui: &Ui,
    id: String,
    text: impl Into<String>,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let mut el = div()
        .h(px(24.))
        .px(px(9.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_none()
        .whitespace_nowrap()
        .bg(transparent_black())
        .text_size(px(12.5))
        .line_height(px(16.))
        .font_family(theme::ui_font())
        .text_color(pal.text2)
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        });
    if active {
        let bg = if ui.dark { pal.surface4 } else { pal.surface };
        el = el
            .text_color(pal.text)
            .bg(bg)
            .shadow(vec![
                BoxShadow::new(px(0.), px(1.), gpui::rgba(0x1212161a).into()).blur_radius(px(2.)),
                BoxShadow::new(px(0.), px(0.), pal.line2.into()).spread_radius(px(1.)),
            ]);
    } else {
        el = el.hover(move |s| s.text_color(pal.text));
    }
    el.id(id)
        .cursor_pointer()
        .on_click(on_click)
        .child(text.into())
}

// ---------------------------------------------------------------- select

pub fn select_trigger(
    ui: &Ui,
    bounds_map: &Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    kind: &str,
    key: &str,
    id: String,
    display: &str,
    focused: bool,
    on_mouse_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let mut el = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(28.))
        .w_full()
        .pl(px(9.))
        .pr(px(6.))
        .rounded(px(6.))
        .border(px(1.))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, on_mouse_down);
    if focused {
        el = el.bg(pal.surface).border_color(pal.accent);
    } else {
        el = el
            .bg(pal.surface2)
            .border_color(pal.line)
            .hover(move |s| s.border_color(pal.line3).bg(pal.surface3));
    }
    el.id(id)
        .child(bounds_rec(bounds_map, format!("sel:{}:{}", kind, key)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .font_family(theme::ui_font())
                .text_size(px(13.))
                .line_height(px(18.))
                .text_color(pal.text)
                .child(display.to_string()),
        )
        .child(icon(Icon::Chev, 12., pal.text4))
}

// ---------------------------------------------------------------- text input

pub fn text_input(
    ui: &Ui,
    bounds_map: &Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    kind: &str,
    key: &str,
    value: &str,
    placeholder: &str,
    active: Option<(usize, usize)>,
    on_mouse_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let pal = ui.pal;
    let focused = active.is_some();
    let value_owned = value.to_string();
    let placeholder_owned = placeholder.to_string();
    let paint_el = gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let is_empty = value_owned.is_empty();
            let text = if is_empty {
                placeholder_owned.clone()
            } else {
                value_owned.clone()
            };
            let color: Rgba = if is_empty { pal.text4 } else { pal.text };
            let mut f = font(theme::ui_font());
            f.weight = FontWeight::NORMAL;
            let runs: Vec<TextRun> = if text.is_empty() {
                Vec::new()
            } else {
                vec![TextRun {
                    len: text.len(),
                    font: f,
                    color: color.into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }]
            };
            let line = window.text_system().shape_line(
                SharedString::from(text.clone()),
                px(13.),
                &runs,
                None,
            );
            let (cursor, anchor) = active.map(|(c, a)| (c.min(text.len()), a.min(text.len())))
                .unwrap_or((0, 0));
            let avail = (bounds.size.width - px(18.)).max(px(1.));
            let caret_x = line.x_for_index(cursor);
            let max_scroll = (line.width() - avail).max(px(0.));
            let scroll = if focused {
                (caret_x - avail + px(4.)).max(px(0.)).min(max_scroll).min(caret_x)
            } else {
                px(0.)
            };
            let text_y = bounds.origin.y + (bounds.size.height - px(18.)) / 2.0;
            let text_x = bounds.origin.x + px(9.) - scroll;
            let mask = gpui::ContentMask { bounds };
            window.with_content_mask(Some(mask), |window| {
                if focused && !is_empty {
                    let (a, b) = if anchor <= cursor {
                        (anchor, cursor)
                    } else {
                        (cursor, anchor)
                    };
                    if a != b {
                        let x1 = line.x_for_index(a);
                        let x2 = line.x_for_index(b);
                        if x2 > x1 {
                            let rect = Bounds::new(
                                point(text_x + x1, bounds.origin.y + (bounds.size.height - px(18.)) / 2.0),
                                size(x2 - x1, px(18.)),
                            );
                            window.paint_quad(quad(
                                rect,
                                Corners::<Pixels>::default(),
                                pal.accent_soft,
                                Edges::default(),
                                transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                    }
                }
                if !text.is_empty() {
                    let _ = line.paint(point(text_x, text_y), px(18.), TextAlign::Left, None, window, cx);
                }
                if focused {
                    let rect = Bounds::new(
                        point(text_x + caret_x, bounds.origin.y + (bounds.size.height - px(14.)) / 2.0),
                        size(px(1.5), px(14.)),
                    );
                    window.paint_quad(quad(
                        rect,
                        px(0.75),
                        pal.accent,
                        Edges::default(),
                        transparent_black(),
                        BorderStyle::Solid,
                    ));
                }
            });
        },
    );
    let mut outer = div()
        .relative()
        .flex()
        .items_center()
        .h(px(28.))
        .w_full()
        .rounded(px(6.))
        .border(px(1.))
        .cursor_text()
        .on_mouse_down(MouseButton::Left, on_mouse_down);
    if focused {
        outer = outer.bg(pal.surface).border_color(pal.accent);
    } else {
        outer = outer
            .bg(pal.surface2)
            .border_color(pal.line)
            .hover(move |s| s.border_color(pal.line3).bg(pal.surface3));
    }
    outer
        .child(bounds_rec(bounds_map, format!("txt:{}:{}", kind, key)))
        .child(paint_el.absolute().top(px(0.)).left(px(0.)).size_full().overflow_hidden())
}

// ---------------------------------------------------------------- slider

/// 滑块控件。点击与拖动由外部通过 on_mouse_down 绑定到返回的 Div 上。
pub fn slider(
    ui: &Ui,
    bounds_map: &Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    kind: &str,
    key: &str,
    value: f64,
    min: f64,
    max: f64,
) -> Div {
    let pal = ui.pal;
    let frac = if max > min {
        ((value - min) / (max - min)).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let paint_el = gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = bounds.size.width;
            let h = bounds.size.height;
            let track_x = bounds.origin.x + px(6.5);
            let track_y = bounds.origin.y + (h - px(3.)) / 2.0;
            let track_w = (w - px(13.)).max(px(0.));
            if track_w > px(0.) {
                let rect = Bounds::new(point(track_x, track_y), size(track_w, px(3.)));
                window.paint_quad(quad(
                    rect,
                    px(1.5),
                    pal.track,
                    Edges::default(),
                    transparent_black(),
                    BorderStyle::Solid,
                ));
            }
            let kx = track_x + (track_w - px(13.)).max(px(0.)) * frac;
            let ky = bounds.origin.y + (h - px(13.)) / 2.0;
            let krect = Bounds::new(point(kx, ky), size(px(13.), px(13.)));
            window.paint_quad(quad(
                krect,
                px(6.5),
                pal.knob,
                Edges::all(px(1.)),
                pal.line3,
                BorderStyle::Solid,
            ));
        },
    );
    div()
        .relative()
        .w_full()
        .h(px(16.))
        .cursor_pointer()
        .child(bounds_rec(bounds_map, format!("slider:{}:{}", kind, key)))
        .child(paint_el.absolute().top(px(0.)).left(px(0.)).size_full())
}

/// 依据分数值绘制一个宽度占父容器的比例色块（用于进度条）。
pub fn fraction_bar(ui: &Ui, frac: f64) -> Div {
    let pal = ui.pal;
    let f = frac.clamp(0.0, 1.0) as f32;
    div()
        .w_full()
        .h(px(3.))
        .mt(px(5.))
        .rounded(px(1.5))
        .bg(pal.track)
        .overflow_hidden()
        .flex()
        .child(
            div()
                .h_full()
                .w(relative(f))
                .rounded(px(1.5))
                .bg(pal.accent),
        )
}

pub fn dot(color: Rgba, size_px: f32) -> Div {
    div()
        .flex_none()
        .size(px(size_px))
        .rounded(px(size_px / 2.0))
        .bg(color)
}
