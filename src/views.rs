//! 主视图：顶栏、侧栏、队列页、设置页与下拉浮层。

use gpui::prelude::*;
use gpui::{
    div, point, px, transparent_black, AnyElement, App, BoxShadow, ClickEvent, Context, Div,
    Edges, ExternalPaths, FontWeight, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Rgba, Stateful, Styled, Window, WindowControlArea,
};

use crate::app::{self, FileItem, Filter, FluxApp, Page};
use crate::icons::Icon;
use crate::options;
use crate::theme;
use crate::widgets::{
    self as w, BtnKind, Ui,
};

pub fn render(app: &FluxApp, window: &mut Window, cx: &mut Context<FluxApp>) -> AnyElement {
    let dark = app.dark();
    let pal = theme::palette(dark);
    let ui = Ui {
        pal,
        lang: app.lang.clone(),
        w: window.viewport_size().width.as_f32(),
        dark,
    };

    let mut root = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .bg(pal.bg)
        .text_color(pal.text)
        .font_family(theme::ui_font())
        .text_size(px(14.))
        .track_focus(&app.root_focus)
        .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, _, cx| this.on_root_key(ev, cx)));
    if !app.preparing() {
        root = root.on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            this.add_paths(paths.paths().to_vec(), cx);
        }));
    }

    root = root.child(topbar(app, &ui, cx));

    let workspace = div()
        .flex()
        .flex_row()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .child(sidebar(app, &ui, cx));
    let workspace = if app.page == Page::Queue {
        let mut ws = workspace.child(queue_page(app, &ui, cx));
        if !app.files.is_empty() {
            ws = ws.child(crate::inspector::render(app, &ui, cx));
        }
        ws
    } else {
        workspace.child(settings_page(app, &ui, cx))
    };
    root = root.child(workspace);

    // 滑块拖动时覆盖全窗口的透明捕获层
    if app.slider_drag.is_some() {
        root = root.child(
            div()
                .id("slider-overlay")
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .size_full()
                .occlude()
                .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _, cx| {
                    this.slider_move(ev.position.x, cx);
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, ev: &MouseUpEvent, _, cx| {
                        this.slider_up(ev.position.x, cx);
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, cx| {
                        this.slider_drag = None;
                        cx.notify();
                    }),
                ),
        );
    }

    // 下拉菜单：点击空白关闭，浮层锚定到触发控件下方
    if let Some(dd) = app.dropdown.as_ref() {
        let anchor = app
            .bounds_map
            .borrow()
            .get(&format!("sel:{}:{}", dd.kind, dd.key))
            .copied();
        if let Some(anchor) = anchor {
            root = root.child(
                div()
                    .id("dd-backdrop")
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                            this.close_dropdown(cx);
                            cx.stop_propagation();
                        }),
                    ),
            );
            let options = app.dropdown_options(&dd.kind, &dd.key);
            let current = if dd.kind == "out" {
                if dd.key == "naming" {
                    app.naming.clone()
                } else {
                    app.conflict.clone()
                }
            } else {
                app.pv(&dd.kind, &dd.key).as_str()
            };
            let mut panel = div()
                .id("dd-list")
                .w(anchor.size.width)
                .max_h(px(300.))
                .flex()
                .flex_col()
                .py(px(4.))
                .overflow_y_scroll()
                .track_scroll(&app.scroll_dropdown)
                .bg(pal.surface)
                .border(px(1.))
                .border_color(pal.line3)
                .rounded(px(8.))
                .occlude()
                .shadow(vec![BoxShadow::new(
                    px(0.),
                    px(10.),
                    gpui::rgba(0x00000040).into(),
                )
                .blur_radius(px(30.))]);
            for (i, (value, label)) in options.iter().enumerate() {
                let selected = *value == current;
                let kind_s = dd.kind.clone();
                let key_s = dd.key.clone();
                let val_s = value.clone();
                let mut item = div()
                    .id(format!("dd-{}", i))
                    .h(px(28.))
                    .mx(px(4.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .flex_none()
                    .cursor_pointer()
                    .font_family(theme::ui_font())
                    .text_size(px(13.))
                    .line_height(px(18.));
                if selected {
                    item = item.bg(pal.accent_soft).text_color(pal.accent_ink);
                } else {
                    item = item
                        .bg(transparent_black())
                        .text_color(pal.text)
                        .hover(move |s| s.bg(pal.surface3));
                }
                let item = item
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.choose_option(&kind_s, &key_s, &val_s, cx);
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .child(label.clone()),
                    );
                panel = panel.child(item);
            }
            let anchored = gpui::anchored()
                .position(point(
                    anchor.origin.x,
                    anchor.origin.y + anchor.size.height + px(4.),
                ))
                .snap_to_window_with_margin(Edges::all(px(4.)))
                .child(panel);
            root = root.child(anchored);
        }
    }

    root.into_any_element()
}

// ---------------------------------------------------------------- topbar

fn icon_btn(
    ui: &Ui,
    id: &str,
    ic: Icon,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let mut el = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(32.))
        .rounded(px(8.))
        .border(px(1.))
        .border_color(transparent_black())
        .bg(transparent_black())
        .group(id.to_string())
        .hover(move |s| s.bg(pal.surface3))
        .id(id.to_string())
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, on_down);
    if cfg!(windows) {
        el = el.occlude();
    }
    el.child(w::icon(ic, 18., pal.text2).group_hover(id.to_string(), move |s| s.text_color(pal.text)))
}

fn wbtn(
    ui: &Ui,
    id: &str,
    icon: Icon,
    area: WindowControlArea,
    close: bool,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let group = format!("wbtn-{}", id);
    let mut el = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(46.))
        .h_full()
        .bg(transparent_black())
        .group(group.clone())
        .id(id.to_string());
    if close {
        el = el.hover(move |s| s.bg(gpui::rgb(0xc42b1c)));
    } else {
        el = el.hover(move |s| s.bg(pal.surface4));
    }
    let icon_color = if close { pal.text2 } else { pal.text2 };
    let svg = w::icon(icon, 10., icon_color).group_hover(group.clone(), move |s| {
        s.text_color(if close {
            gpui::rgb(0xffffff)
        } else {
            pal.text
        })
    });
    if cfg!(windows) {
        el = el.occlude().window_control_area(area);
    } else {
        el = el.cursor_pointer().on_mouse_down(MouseButton::Left, on_down);
    }
    el.child(svg)
}

fn topbar(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>) -> Div {
    let pal = ui.pal;
    let mut header = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(14.))
        .h(px(42.))
        .flex_none()
        .pl(px(15.))
        .border_b(px(1.))
        .border_color(pal.line)
        .bg(pal.surface)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .child(w::icon(Icon::Brand, 22., pal.text))
                .child(w::label(ui, "Flux", 15., pal.text, FontWeight::SEMIBOLD)),
        );

    if cfg!(windows) {
        header = header.window_control_area(WindowControlArea::Drag);
    } else {
        header = header.on_mouse_down(
            MouseButton::Left,
            cx.listener(|_this, ev: &MouseDownEvent, window, _cx| {
                if ev.click_count == 2 {
                    window.zoom_window();
                } else {
                    window.start_window_move();
                }
            }),
        );
    }

    let theme_ic = match app.theme.as_str() {
        "system" => Icon::Monitor,
        "light" => Icon::Sun,
        _ => Icon::Moon,
    };
    let theme_btn = icon_btn(
        ui,
        "icon-theme",
        theme_ic,
        cx.listener(|this, _: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            this.toggle_theme(cx);
        }),
    );

    let min_btn = wbtn(
        ui,
        "win-min",
        Icon::WinMin,
        WindowControlArea::Min,
        false,
        cx.listener(|_this, _: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            window.minimize_window();
        }),
    );
    let max_btn = wbtn(
        ui,
        "win-max",
        if app.maximized {
            Icon::WinRestore
        } else {
            Icon::WinMax
        },
        WindowControlArea::Max,
        false,
        cx.listener(|_this, _: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            window.zoom_window();
        }),
    );
    let close_btn = wbtn(
        ui,
        "win-close",
        Icon::WinClose,
        WindowControlArea::Close,
        true,
        cx.listener(|_this, _: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            window.remove_window();
        }),
    );

    let wctl = div()
        .flex()
        .items_stretch()
        .h_full()
        .flex_none()
        .ml(px(8.))
        .child(min_btn)
        .child(max_btn)
        .child(close_btn);

    let right = div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(6.))
        .h_full()
        .flex_none()
        .child(theme_btn)
        .child(wctl);

    header.child(right)
}

// ---------------------------------------------------------------- sidebar

fn nav_item(
    ui: &Ui,
    id: &str,
    ic: Icon,
    text: String,
    count: Option<usize>,
    active: bool,
    collapsed: bool,
    sub: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pal = ui.pal;
    let mut el = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(if sub { 32. } else { 34. }))
        .rounded(px(8.))
        .bg(transparent_black())
        .font_family(theme::ui_font())
        .text_size(px(if sub { 13.5 } else { 14. }))
        .line_height(px(19.))
        .font_weight(if active {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        });
    if collapsed {
        el = el.justify_center().px(px(0.));
    } else if sub {
        el = el.pl(px(34.)).pr(px(10.));
    } else {
        el = el.px(px(10.));
    }
    if active {
        let bg = if ui.dark { pal.surface3 } else { pal.surface };
        el = el
            .bg(bg)
            .text_color(pal.text)
            .shadow(w::shadow_xs(ui));
    } else {
        el = el
            .text_color(pal.text2)
            .hover(move |s| s.bg(pal.hover).text_color(pal.text));
    }
    let icon_color = if active { pal.text } else { pal.text3 };
    let mut el = el
        .id(id.to_string())
        .cursor_pointer()
        .on_click(on_click)
        .child(w::icon(ic, if sub { 17. } else { 19. }, icon_color));
    if !collapsed {
        el = el.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .child(text),
        );
        if let Some(n) = count {
            let c = if active { pal.text2 } else { pal.text4 };
            el = el.child(w::mono(ui, n.to_string(), 12.5, c, FontWeight::NORMAL));
        }
    }
    el
}

fn sidebar(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>) -> Div {
    let pal = ui.pal;
    let collapsed = ui.le(1040.);
    let width = if collapsed { 56. } else { 212. };
    let mut side = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width))
        .h_full()
        .min_h(px(0.))
        .gap(px(4.))
        .py(px(12.))
        .px(px(if collapsed { 7. } else { 10. }))
        .border_r(px(1.))
        .border_color(pal.line)
        .bg(pal.sidebar);

    if !collapsed {
        side = side.child(
            div()
                .px(px(10.))
                .pt(px(8.))
                .pb(px(8.))
                .child(w::label(
                    ui,
                    ui.t("side.queue").to_uppercase(),
                    12.,
                    pal.text4,
                    FontWeight::SEMIBOLD,
                )),
        );
    }

    side = side
        .child(nav_item(
            ui,
            "nav-all",
            Icon::Layers,
            ui.t("kind.all"),
            Some(app.queued_count()),
            app.page == Page::Queue && app.filter == Filter::All,
            collapsed,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.set_filter(Filter::All, cx)),
        ))
        .child(nav_item(
            ui,
            "nav-image",
            Icon::Image,
            ui.t("kind.image"),
            Some(app.kind_count("image")),
            app.page == Page::Queue && app.filter == Filter::Image,
            collapsed,
            true,
            cx.listener(|this, _: &ClickEvent, _, cx| this.set_filter(Filter::Image, cx)),
        ))
        .child(nav_item(
            ui,
            "nav-video",
            Icon::Film,
            ui.t("kind.video"),
            Some(app.kind_count("video")),
            app.page == Page::Queue && app.filter == Filter::Video,
            collapsed,
            true,
            cx.listener(|this, _: &ClickEvent, _, cx| this.set_filter(Filter::Video, cx)),
        ))
        .child(nav_item(
            ui,
            "nav-audio",
            Icon::Wave,
            ui.t("kind.audio"),
            Some(app.kind_count("audio")),
            app.page == Page::Queue && app.filter == Filter::Audio,
            collapsed,
            true,
            cx.listener(|this, _: &ClickEvent, _, cx| this.set_filter(Filter::Audio, cx)),
        ))
        .child(nav_item(
            ui,
            "nav-task",
            Icon::Target,
            ui.t("kind.task"),
            Some(app.task_count()),
            app.page == Page::Queue && app.filter == Filter::Task,
            collapsed,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.set_filter(Filter::Task, cx)),
        ));

    // 底部：输出目录 + 设置入口
    let mut dest = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(8.))
        .bg(transparent_black())
        .cursor_pointer()
        .hover(move |s| s.bg(pal.hover))
        .id("side-dest")
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.pick_dir(cx)));
    if collapsed {
        dest = dest.justify_center().h(px(34.)).px(px(0.));
    } else {
        dest = dest.px(px(10.)).py(px(7.));
    }
    dest = dest.child(w::icon(Icon::Folder, 16., pal.text3));
    if !collapsed {
        dest = dest.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .font_family(theme::mono_font())
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(pal.text2)
                .child(app.dir.clone()),
        );
    }

    let settings_nav = nav_item(
        ui,
        "nav-settings",
        Icon::Gear,
        ui.t("nav.settings"),
        None,
        app.page == Page::Settings,
        collapsed,
        false,
        cx.listener(|this, _: &ClickEvent, _, cx| this.open_settings(cx)),
    );

    side.child(
        div()
            .mt_auto()
            .flex()
            .flex_col()
            .gap(px(4.))
            .pt(px(10.))
            .child(
                div()
                    .h(px(1.))
                    .mx(px(10.))
                    .mb(px(10.))
                    .bg(pal.line2),
            )
            .child(dest)
            .child(settings_nav),
    )
}

// ---------------------------------------------------------------- queue page

fn queue_page(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>) -> Stateful<Div> {
    let pal = ui.pal;
    let is_task_page = app.filter == Filter::Task;
    let kind_filter = app.filter.kind();
    let list: Vec<&FileItem> = if is_task_page {
        app.files.iter().filter(|f| f.status != "queued").collect()
    } else {
        app.files
            .iter()
            .filter(|f| {
                f.status == "queued" && kind_filter.map_or(true, |k| f.kind == k)
            })
            .collect()
    };
    let empty = list.is_empty();

    let mut scroll = div()
        .id("queue-scroll")
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .overflow_y_scroll()
        .track_scroll(&app.scroll_queue)
        .flex()
        .flex_col();
    if ui.le(1040.) {
        scroll = scroll.px(px(14.)).pt(px(14.)).pb(px(24.));
    } else {
        scroll = scroll.px(px(28.)).pt(px(20.)).pb(px(32.));
    }

    let mut inner = div()
        .w_full()
        .min_w(px(0.))
        .max_w(px(1560.))
        .mx_auto()
        .flex()
        .flex_col()
        .gap(px(16.))
        .flex_auto();

    if !empty {
        let title = if is_task_page {
            ui.t("kind.task")
        } else if let Some(k) = kind_filter {
            ui.t(options::kind_label(k))
        } else {
            ui.t("q.title")
        };
        let mut qhead = div()
            .flex()
            .items_baseline()
            .gap(px(10.))
            .child(w::label(ui, title, 16., pal.text, FontWeight::SEMIBOLD));
        if !ui.le(900.) {
            qhead = qhead.child(w::mono(
                ui,
                format!("{} · {}", list.len(), app::total_size(&list)),
                13.,
                pal.text3,
                FontWeight::NORMAL,
            ));
        }
        qhead = qhead.child(
            div().ml_auto().flex().items_center().gap(px(6.)).child(w::btn(
                ui,
                "q-clear",
                ui.t("clear"),
                true,
                BtnKind::Default,
                cx.listener(|this, _: &ClickEvent, _, cx| this.clear_all(cx)),
            )),
        );
        inner = inner.child(qhead);
    }

    // 拖放区 / 空状态
    if is_task_page {
        if empty {
            let empty_box = div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(14.))
                .flex_auto()
                .min_h(px(300.))
                .px(px(20.))
                .py(px(40.))
                .border(px(1.))
                .border_dashed()
                .border_color(pal.line3)
                .rounded(px(14.))
                .bg(pal.surface)
                .child(w::label(ui, ui.t("task.empty"), 14., pal.text2, FontWeight::NORMAL));
            inner = inner.child(div().flex_auto().flex().flex_col().child(empty_box));
        }
    } else if empty {
        let empty_box = if app.preparing() {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(14.))
                .flex_auto()
                .min_h(px(300.))
                .px(px(20.))
                .py(px(40.))
                .border(px(1.))
                .border_dashed()
                .border_color(pal.line3)
                .rounded(px(14.))
                .bg(pal.surface)
                .child(w::spinner(26., pal.accent))
                .child(w::label(
                    ui,
                    ui.t("engine.preparing"),
                    14.,
                    pal.text2,
                    FontWeight::NORMAL,
                ))
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(14.))
                .flex_auto()
                .min_h(px(300.))
                .px(px(20.))
                .py(px(40.))
                .border(px(1.))
                .border_dashed()
                .border_color(pal.line3)
                .rounded(px(14.))
                .bg(pal.surface)
                .drag_over::<ExternalPaths>(move |s, _, _, _| {
                    s.border_color(pal.accent).bg(pal.accent_soft)
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(46.))
                        .rounded(px(12.))
                        .bg(pal.surface3)
                        .child(w::icon(Icon::Plus, 22., pal.text3)),
                )
                .child(w::label(ui, ui.t("empty.t"), 14., pal.text2, FontWeight::NORMAL))
                .child(w::btn(
                    ui,
                    "empty-add",
                    ui.t("add"),
                    true,
                    BtnKind::Primary,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.pick_files(cx)),
                ))
        };
        inner = inner.child(div().flex_auto().flex().flex_col().child(empty_box));
    } else {
        let drop_row = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(13.))
            .border(px(1.))
            .border_dashed()
            .border_color(pal.line3)
            .rounded(px(10.))
            .bg(pal.surface)
            .drag_over::<ExternalPaths>(move |s, _, _, _| {
                s.border_color(pal.accent).bg(pal.accent_soft)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_none()
                    .size(px(30.))
                    .rounded(px(8.))
                    .bg(pal.surface3)
                    .child(w::icon(Icon::Plus, 15., pal.text2)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(w::label(ui, ui.t("drop"), 13.5, pal.text2, FontWeight::NORMAL)),
            )
            .child(w::btn(
                ui,
                "drop-add",
                ui.t("add"),
                true,
                BtnKind::Default,
                cx.listener(|this, _: &ClickEvent, _, cx| this.pick_files(cx)),
            ));
        inner = inner.child(div().flex().flex_col().child(drop_row));
    }

    // 选中提示条
    if !is_task_page && !empty {
        let sel_count = app.selected_files().len();
        if sel_count > 0 {
            let tmpl = ui.t("selected");
            let count = sel_count.to_string();
            let parts: Vec<(String, Rgba, FontWeight, bool)> = match tmpl.split_once("{n}") {
                Some((pre, post)) => vec![
                    (pre.to_string(), pal.text2, FontWeight::NORMAL, false),
                    (count, pal.text, FontWeight::MEDIUM, true),
                    (post.to_string(), pal.text2, FontWeight::NORMAL, false),
                ],
                None => vec![(format!("{} {}", tmpl, count), pal.text2, FontWeight::NORMAL, false)],
            };
            let text_el = w::rich_div(&parts, 13., 18.).flex_1().min_w(px(0.));
            inner = inner.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .border(px(1.))
                    .border_color(pal.line3)
                    .rounded(px(8.))
                    .bg(pal.surface)
                    .shadow(w::shadow_xs(ui))
                    .child(text_el)
                    .child(w::btn(
                        ui,
                        "sel-clear",
                        ui.t("clearSel"),
                        true,
                        BtnKind::Xs,
                        cx.listener(|this, _: &ClickEvent, _, cx| this.clear_sel(cx)),
                    )),
            );
        }
    }

    // 分组卡片
    if !empty {
        let mut sections = div().flex().flex_col().gap(px(16.));
        if is_task_page {
            sections = sections.child(section(app, ui, "task", &list, false, cx));
        } else {
            for kind in ["video", "audio", "image"] {
                let group: Vec<&FileItem> = list
                    .iter()
                    .filter(|f| f.kind == kind)
                    .copied()
                    .collect();
                if !group.is_empty() {
                    sections = sections.child(section(app, ui, kind, &group, true, cx));
                }
            }
        }
        inner = inner.child(sections);
    }

    scroll.child(inner)
}

fn section(
    app: &FluxApp,
    ui: &Ui,
    kind: &str,
    list: &[&FileItem],
    selectable: bool,
    cx: &mut Context<FluxApp>,
) -> Div {
    let pal = ui.pal;
    let mut head = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .h(px(32.))
        .pl(px(12.))
        .pr(px(10.))
        .border_b(px(1.))
        .border_color(pal.line2)
        .bg(pal.surface2)
        .child(w::icon(
            Icon::by_name(options::kind_icon(kind)),
            15.,
            pal.text3,
        ))
        .child(w::label(
            ui,
            ui.t(options::kind_label(kind)),
            13.,
            pal.text,
            FontWeight::SEMIBOLD,
        ))
        .child(w::mono(
            ui,
            format!("{} · {}", list.len(), app::total_size(list)),
            11.5,
            pal.text4,
            FontWeight::NORMAL,
        ))
        .child(div().flex_1());
    if selectable {
        let all = list.iter().all(|f| f.selected);
        let kind_owned = kind.to_string();
        head = head.child(
            div()
                .id(format!("sec-all-{}", kind))
                .px(px(4.))
                .py(px(2.))
                .rounded(px(4.))
                .cursor_pointer()
                .font_family(theme::ui_font())
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(pal.text3)
                .hover(move |s| s.bg(pal.surface3).text_color(pal.text))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.toggle_kind(&kind_owned, cx);
                }))
                .child(if all {
                    ui.t("unselectAll")
                } else {
                    ui.t("selectAll")
                }),
        );
    }

    let mut body = div().flex().flex_col();
    let n = list.len();
    for (i, f) in list.iter().enumerate() {
        body = body.child(row(app, ui, f, i + 1 == n, cx));
    }

    div()
        .flex()
        .flex_col()
        .border(px(1.))
        .border_color(pal.line)
        .rounded(px(10.))
        .bg(pal.surface)
        .overflow_hidden()
        .shadow(w::shadow_xs(ui))
        .child(head)
        .child(body)
}

fn sr_text(ui: &Ui, f: &FileItem) -> String {
    let raw = if f.p.sr == "src" {
        f.src_sr.clone()
    } else {
        f.p.sr.clone()
    };
    let n: i64 = raw.trim().parse().unwrap_or(0);
    if n <= 0 {
        return if f.p.sr == "src" {
            ui.t("src")
        } else {
            String::new()
        };
    }
    let khz = n as f64 / 1000.0;
    let txt = if khz.fract() != 0.0 {
        format!("{:.2}", khz)
    } else {
        format!("{}", khz as i64)
    };
    format!("{} kHz", txt)
}

fn param_summary(ui: &Ui, f: &FileItem) -> String {
    let p = &f.p;
    match app::eff_kind(f) {
        "video" => {
            let res = if p.res == "src" {
                f.dim.clone()
            } else {
                p.res.clone()
            };
            let res = if res.is_empty() { f.dim.clone() } else { res };
            let rate = if p.rate == "crf" {
                format!("CRF {}", options::fmt_num(p.crf))
            } else {
                format!("{} kbps", p.vbr)
            };
            let mut out = vec![res, rate, app::codec_short(&p.vcodec)];
            if p.fps != "src" {
                out.insert(1, format!("{} fps", p.fps));
            }
            out.into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        }
        "audio" => {
            let br = if p.mode == "lossless" {
                ui.t("mode.lossless")
            } else {
                format!("{} kbps", p.br)
            };
            [app::codec_short(&p.codec), br, sr_text(ui, f)]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        }
        _ => {
            let q = if p.lossless {
                ui.t("mode.lossless")
            } else {
                format!("{}%", options::fmt_num(p.q))
            };
            let size = if p.resize == "src" {
                f.dim.clone()
            } else if p.resize == "long" {
                format!("{} px", p.long)
            } else {
                format!("{}%", p.pct)
            };
            [q, size]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        }
    }
}

fn row_params(ui: &Ui, f: &FileItem) -> String {
    let p = &f.p;
    match app::eff_kind(f) {
        "video" => {
            let res = if p.res == "src" {
                f.dim.clone()
            } else {
                p.res.clone()
            };
            let res = if res.is_empty() { f.dim.clone() } else { res };
            let rate = if p.rate == "crf" {
                format!("CRF {}", options::fmt_num(p.crf))
            } else {
                format!("{} kbps", p.vbr)
            };
            [res, rate]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        }
        "audio" => {
            let sr = sr_text(ui, f);
            if p.mode == "lossless" {
                format!("{} · {}", ui.t("mode.lossless"), sr)
            } else {
                format!("{} kbps · {}", p.br, sr)
            }
        }
        _ => {
            if p.lossless {
                ui.t("mode.lossless")
            } else {
                format!("{}%", options::fmt_num(p.q))
            }
        }
    }
}

fn meta_parts(ui: &Ui, f: &FileItem) -> Vec<(String, Rgba, FontWeight, bool)> {
    let pal = ui.pal;
    let n = FontWeight::NORMAL;
    match f.status.as_str() {
        "converting" => {
            let text = if f.dur > 0.0 {
                format!(
                    "{} / {}",
                    app::tc(f.dur * f.progress / 100.0),
                    app::tc(f.dur)
                )
            } else {
                param_summary(ui, f)
            };
            vec![(text, pal.text3, n, true)]
        }
        "done" => vec![(format!("→ {}", f.out), pal.text3, n, true)],
        "failed" => vec![(f.err.clone(), pal.fail, n, true)],
        _ => {
            let mut parts: Vec<(String, Rgba, FontWeight, bool)> = Vec::new();
            if ui.le(900.) {
                parts.push((
                    format!("{} → {} · ", f.ext, options::label(&f.p.format)),
                    pal.text4,
                    n,
                    true,
                ));
            }
            let a = if f.dur > 0.0 {
                format!("{} · {}", app::size_label(f.size), app::tc(f.dur))
            } else {
                app::size_label(f.size)
            };
            parts.push((a, pal.text3, n, true));
            if !ui.le(1320.) {
                let b = row_params(ui, f);
                if !b.is_empty() {
                    parts.push((format!(" · {}", b), pal.text4, n, true));
                }
            }
            parts
        }
    }
}

fn row(
    app: &FluxApp,
    ui: &Ui,
    f: &FileItem,
    is_last: bool,
    cx: &mut Context<FluxApp>,
) -> Stateful<Div> {
    let _ = app;
    let pal = ui.pal;
    let selected = f.selected;
    let row_id = f.id.clone();

    let mut row = div()
        .id(format!("row-{}", f.id))
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .min_h(px(44.))
        .px(px(10.))
        .py(px(5.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_row(&row_id, cx);
        }));
    if selected {
        row = row.bg(pal.accent_soft);
    } else {
        row = row.hover(move |s| s.bg(pal.surface2));
    }
    if !is_last {
        row = row.border_b(px(1.)).border_color(pal.line2);
    }
    if selected {
        row = row.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .bottom(px(0.))
                .w(px(2.))
                .bg(pal.accent),
        );
    }

    // 勾选
    let check_w = if ui.le(900.) { 24. } else { 26. };
    let chk_id = f.id.clone();
    let check = w::checkbox(
        ui,
        format!("chk-{}", f.id),
        f.selected,
        cx.listener(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            this.toggle_sel(&chk_id, cx);
        }),
    );
    row = row.child(
        div()
            .flex_none()
            .w(px(check_w))
            .flex()
            .items_center()
            .child(check),
    );

    // 文件名 + 摘要
    let parts = meta_parts(ui, f);
    row = row.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .pr(px(8.))
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(
                div()
                    .truncate()
                    .font_family(theme::ui_font())
                    .text_size(px(13.5))
                    .line_height(px(18.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(pal.text)
                    .child(f.name.clone()),
            )
            .child(w::rich_div(&parts, 12., 16.)),
    );

    // 格式列
    if !ui.le(900.) {
        let fmt_w = if ui.le(1260.) { 104. } else { 140. };
        row = row.child(
            div()
                .flex_none()
                .w(px(fmt_w))
                .flex()
                .items_center()
                .gap(px(6.))
                .child(w::mono(ui, f.ext.clone(), 12., pal.text4, FontWeight::NORMAL))
                .child(w::icon(Icon::ChevR, 13., pal.text4))
                .child(w::mono(
                    ui,
                    options::label(&f.p.format),
                    12.,
                    pal.text,
                    FontWeight::MEDIUM,
                )),
        );
    }

    // 状态列
    let st_w = if ui.le(900.) {
        116.
    } else if ui.le(1260.) {
        142.
    } else {
        168.
    };
    let mut st = div()
        .flex_none()
        .w(px(st_w))
        .min_w(px(0.))
        .pr(px(6.))
        .flex()
        .flex_col();
    if f.status == "converting" {
        let pct = f.progress.floor();
        st = st
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(w::dot(pal.accent, 6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::ui_font())
                            .text_size(px(12.5))
                            .line_height(px(16.))
                            .text_color(pal.text2)
                            .child(f.stage.clone()),
                    )
                    .child(div().flex_none().ml_auto().child(w::mono(
                        ui,
                        format!("{}%", pct as i64),
                        11.5,
                        pal.text3,
                        FontWeight::NORMAL,
                    ))),
            )
            .child(w::fraction_bar(ui, f.progress / 100.0));
    } else {
        let dot_color = match f.status.as_str() {
            "done" => pal.done,
            "failed" => pal.fail,
            _ => pal.text4,
        };
        let key = format!("status.{}", f.status);
        st = st.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(w::dot(dot_color, 6.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .font_family(theme::ui_font())
                        .text_size(px(12.5))
                        .line_height(px(16.))
                        .text_color(pal.text2)
                        .child(ui.t(&key)),
                ),
        );
    }
    row = row.child(st);

    // 操作列
    let acts_w = if ui.le(900.) {
        76.
    } else if ui.le(1260.) {
        84.
    } else {
        92.
    };
    let mut acts = div()
        .flex_none()
        .w(px(acts_w))
        .flex()
        .items_center()
        .justify_end()
        .gap(px(2.));
    match f.status.as_str() {
        "queued" | "converting" => {
            let id = f.id.clone();
            acts = acts.child(w::btn(
                ui,
                &format!("act-cancel-{}", f.id),
                ui.t("cancel"),
                true,
                BtnKind::Xs,
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.cancel_one(&id, cx);
                }),
            ));
        }
        "failed" | "cancelled" => {
            let id = f.id.clone();
            acts = acts.child(w::btn(
                ui,
                &format!("act-retry-{}", f.id),
                ui.t("retry"),
                true,
                BtnKind::Xs,
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.retry_one(&id, cx);
                }),
            ));
        }
        "done" => {
            let id = f.id.clone();
            acts = acts.child(w::btn(
                ui,
                &format!("act-show-{}", f.id),
                ui.t("show"),
                true,
                BtnKind::Xs,
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.reveal(&id);
                }),
            ));
        }
        _ => {}
    }
    let del_group = format!("del-{}", f.id);
    let del_id = f.id.clone();
    acts = acts.child(
        div()
            .id(format!("del-{}", f.id))
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .size(px(24.))
            .rounded(px(6.))
            .bg(transparent_black())
            .cursor_pointer()
            .group(del_group.clone())
            .hover(move |s| s.bg(pal.surface4))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.remove_one(&del_id, cx);
            }))
            .child(w::icon(Icon::Trash, 15., pal.text4).group_hover(del_group.clone(), move |s| {
                s.text_color(pal.text)
            })),
    );
    row = row.child(acts);

    row
}

// ---------------------------------------------------------------- settings page

fn seg_ctl(
    ui: &Ui,
    id_prefix: &str,
    items: Vec<(String, String)>,
    current: &str,
    cx: &mut Context<FluxApp>,
    on_select: impl Fn(&mut FluxApp, String, &mut Context<FluxApp>) + Copy + 'static,
) -> Div {
    let mut grp = w::seg_group(ui);
    for (value, label) in items {
        let active = value == current;
        let v = value.clone();
        let item = w::seg_item(
            ui,
            format!("{}-{}", id_prefix, value),
            label,
            active,
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                on_select(this, v.clone(), cx);
            }),
        );
        grp = grp.child(item);
    }
    grp
}

fn set_group(ui: &Ui, title: String) -> Div {
    let pal = ui.pal;
    let color = if ui.dark { pal.text3 } else { pal.text4 };
    div()
        .flex()
        .flex_col()
        .border_t(px(1.))
        .border_color(pal.line)
        .pt(px(14.))
        .child(
            div().mb(px(8.)).child(w::label(
                ui,
                title.to_uppercase(),
                11.5,
                color,
                FontWeight::SEMIBOLD,
            )),
        )
}

fn set_row(
    ui: &Ui,
    label: String,
    sub: Option<String>,
    control: impl IntoElement,
    last: bool,
) -> Div {
    let pal = ui.pal;
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .min_h(px(38.))
        .py(px(6.));
    if !last {
        row = row.border_b(px(1.)).border_color(pal.line2);
    }
    let mut left = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .child(w::label(ui, label, 13.5, pal.text, FontWeight::NORMAL));
    if let Some(s) = sub {
        left = left.child(
            div()
                .mt(px(1.))
                .whitespace_normal()
                .font_family(theme::ui_font())
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(pal.text4)
                .child(s),
        );
    }
    row.child(left).child(control)
}

fn set_row_path(
    ui: &Ui,
    label: String,
    path: String,
    control: impl IntoElement,
    last: bool,
) -> Div {
    let pal = ui.pal;
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .min_h(px(38.))
        .py(px(6.));
    if !last {
        row = row.border_b(px(1.)).border_color(pal.line2);
    }
    let left = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .child(w::label(ui, label, 13.5, pal.text, FontWeight::NORMAL))
        .child(val_path(ui, path).mt(px(1.)));
    row.child(left).child(control)
}

fn val_text(ui: &Ui, text: String, max_w: f32) -> Div {
    let pal = ui.pal;
    w::mono(ui, text, 12.5, pal.text3, FontWeight::NORMAL)
        .max_w(px(max_w))
        .truncate()
}

fn val_path(ui: &Ui, text: String) -> Div {
    let pal = ui.pal;
    w::mono(ui, text, 11.5, pal.text3, FontWeight::NORMAL)
        .max_w(px(360.))
        .truncate()
}

const DEPS: &[(&str, &str, &str, &str)] = &[
    ("GPUI", "0.3", "Apache-2.0", "use.shell"),
    ("tokio", "1.40", "MIT", "use.async"),
    ("serde", "1.0", "MIT / Apache-2.0", "use.config"),
    ("FFmpeg", "", "GPL-3.0-or-later", "use.codec"),
    ("ffprobe", "", "GPL-3.0-or-later", "use.probe"),
];

fn settings_page(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>) -> Stateful<Div> {
    let pal = ui.pal;
    let mut scroll = div()
        .id("settings-scroll")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .track_scroll(&app.scroll_settings)
        .flex()
        .flex_col()
        .bg(pal.bg);
    if ui.le(1040.) {
        scroll = scroll.px(px(14.)).pt(px(14.)).pb(px(24.));
    } else {
        scroll = scroll.px(px(28.)).pt(px(20.)).pb(px(32.));
    }

    let mut wrap = div()
        .w_full()
        .max_w(px(1160.))
        .self_center()
        .flex()
        .flex_col()
        .gap(px(20.))
        .pt(px(18.))
        .px(px(4.))
        .pb(px(40.));

    // 标题 + 返回
    wrap = wrap.child(
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .mb(px(2.))
            .child(w::label(
                ui,
                ui.t("nav.settings"),
                16.,
                pal.text,
                FontWeight::SEMIBOLD,
            ))
            .child(
                w::set_back(
                    ui,
                    "set-back",
                    ui.t("back.queue"),
                    cx.listener(|this, _: &ClickEvent, _, cx| this.go_back(cx)),
                )
                .ml_auto(),
            ),
    );

    // 外观
    let theme_ctl = seg_ctl(
        ui,
        "set-theme",
        vec![
            ("system".into(), ui.t("theme.system")),
            ("light".into(), ui.t("theme.light")),
            ("dark".into(), ui.t("theme.dark")),
        ],
        &app.theme.clone(),
        cx,
        |this, v, cx| this.set_theme(v, cx),
    );
    let lang_ctl = seg_ctl(
        ui,
        "set-lang",
        vec![
            ("zh".into(), "中文".into()),
            ("en".into(), "English".into()),
        ],
        &app.lang.clone(),
        cx,
        |this, v, cx| this.set_lang(v, cx),
    );
    wrap = wrap.child(
        set_group(ui, ui.t("set.appearance"))
            .child(set_row(
                ui,
                ui.t("set.theme"),
                None,
                theme_ctl,
                false,
            ))
            .child(set_row(ui, ui.t("set.lang"), None, lang_ctl, true)),
    );

    // 转换
    let parallel_ctl = seg_ctl(
        ui,
        "set-parallel",
        vec![
            ("1".into(), "1".into()),
            ("2".into(), "2".into()),
            ("4".into(), "4".into()),
            ("6".into(), "6".into()),
        ],
        &app.parallel.to_string(),
        cx,
        |this, v, cx| {
            if let Ok(n) = v.parse::<u32>() {
                this.set_parallel(n, cx);
            }
        },
    );
    let hw_on = app.hw_usable() && app.hw_accel;
    let hw_click = cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_flag("hwAccel", cx));
    let hw_ctl = w::switch(ui, "set-hw-switch".into(), hw_on, app.hw_usable(), hw_click);
    let dir_ctl = w::set_back(
        ui,
        "set-pick-dir",
        ui.t("dir.change"),
        cx.listener(|this, _: &ClickEvent, _, cx| this.pick_dir(cx)),
    );
    let naming_ctl = seg_ctl(
        ui,
        "set-naming",
        vec![
            ("keep".into(), ui.t("naming.keep")),
            ("suffix".into(), ui.t("naming.suffix")),
        ],
        &app.naming.clone(),
        cx,
        |this, v, cx| this.set_naming(v, cx),
    );
    let conflict_ctl = seg_ctl(
        ui,
        "set-conflict",
        vec![
            ("rename".into(), ui.t("conflict.rename")),
            ("overwrite".into(), ui.t("conflict.overwrite")),
        ],
        &app.conflict.clone(),
        cx,
        |this, v, cx| this.set_conflict(v, cx),
    );
    let open_click = cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_flag("openAfter", cx));
    let open_ctl = w::switch(ui, "set-open-switch".into(), app.open_after, true, open_click);

    wrap = wrap.child(
        set_group(ui, ui.t("set.conv"))
            .child(set_row(
                ui,
                ui.t("set.parallel"),
                Some(ui.t("set.parallel.sub")),
                parallel_ctl,
                false,
            ))
            .child(set_row(
                ui,
                ui.t("set.hw"),
                Some(app.hw_sub_text()),
                hw_ctl,
                false,
            ))
            .child(set_row_path(
                ui,
                ui.t("f.dir"),
                app.dir.clone(),
                dir_ctl,
                false,
            ))
            .child(set_row(
                ui,
                ui.t("set.naming"),
                None,
                naming_ctl,
                false,
            ))
            .child(set_row(
                ui,
                ui.t("set.conflict"),
                None,
                conflict_ctl,
                false,
            ))
            .child(set_row(
                ui,
                ui.t("set.open"),
                None,
                open_ctl,
                true,
            )),
    );

    // 工具
    let ver = if app.ffmpeg.is_empty() {
        ui.t("tool.missing")
    } else {
        app.ffmpeg.clone()
    };
    let path = if app.ffmpeg_path.is_empty() {
        ui.t("tool.missing")
    } else {
        app.ffmpeg_path.clone()
    };
    wrap = wrap.child(
        set_group(ui, ui.t("set.tools"))
            .child(set_row(
                ui,
                ui.t("tool.version"),
                None,
                val_text(ui, ver, 420.),
                false,
            ))
            .child(set_row(
                ui,
                ui.t("tool.path"),
                None,
                val_path(ui, path),
                true,
            )),
    );

    // 关于
    wrap = wrap.child(
        set_group(ui, ui.t("set.about"))
            .child(set_row(
                ui,
                "Flux".into(),
                None,
                val_text(ui, app.version.clone(), 420.),
                false,
            ))
            .child(set_row(
                ui,
                ui.t("about.license"),
                None,
                val_text(ui, "MIT".into(), 420.),
                false,
            ))
            .child(set_row(
                ui,
                ui.t("about.platform"),
                None,
                val_text(ui, "Windows 10 · 11 (x64)".into(), 420.),
                true,
            )),
    );

    // 依赖与许可
    let mut table = div().flex().flex_col().w_full();
    let th_color = pal.text4;
    let mut head = div()
        .flex()
        .items_center()
        .border_b(px(1.))
        .border_color(pal.line);
    let th = |text: String| {
        div()
            .py(px(6.))
            .font_family(theme::ui_font())
            .text_size(px(11.5))
            .line_height(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(th_color)
            .child(text.to_uppercase())
    };
    head = head
        .child(div().flex_none().w(px(180.)).child(th(ui.t("tbl.name"))))
        .child(div().flex_1().min_w(px(0.)).child(th(ui.t("tbl.version"))))
        .child(div().flex_none().w(px(200.)).child(th(ui.t("tbl.license"))))
        .child(div().flex_none().w(px(210.)).child(th(ui.t("tbl.use"))));
    table = table.child(head);

    for (i, d) in DEPS.iter().enumerate() {
        let ver = if d.1.is_empty() {
            if app.ffmpeg.is_empty() {
                "—".to_string()
            } else {
                app.ffmpeg.clone()
            }
        } else {
            d.1.to_string()
        };
        let mut tr = div().flex().items_center().py(px(7.));
        if i + 1 < DEPS.len() {
            tr = tr.border_b(px(1.)).border_color(pal.line2);
        }
        tr = tr
            .child(
                div()
                    .flex_none()
                    .w(px(180.))
                    .pr(px(8.))
                    .truncate()
                    .font_family(theme::ui_font())
                    .text_size(px(13.))
                    .line_height(px(18.))
                    .text_color(pal.text)
                    .child(d.0.to_string()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .pr(px(8.))
                    .truncate()
                    .font_family(theme::mono_font())
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(pal.text2)
                    .child(ver),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(200.))
                    .pr(px(8.))
                    .truncate()
                    .font_family(theme::mono_font())
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(pal.text2)
                    .child(d.2.to_string()),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(210.))
                    .truncate()
                    .font_family(theme::mono_font())
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(pal.text2)
                    .child(ui.t(d.3)),
            );
        table = table.child(tr);
    }
    wrap = wrap.child(set_group(ui, ui.t("about.deps")).child(table));

    scroll.child(wrap)
}

impl gpui::Render for FluxApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render(self, window, cx)
    }
}
