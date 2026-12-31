//! 右侧参数面板（inspector）：输出设置、按媒体类型分组的转换参数、元数据与开始/取消操作。

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent,
    ParentElement, Rgba, Styled,
};

use crate::app::{self, FluxApp};
use crate::icons::Icon;
use crate::options;
use crate::theme::{self, Palette};
use crate::widgets::{self as w, BtnKind, Ui};

const PAD: f32 = 14.;

pub fn render(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>) -> Div {
    let pal = ui.pal;
    let width = if ui.w > 1180. {
        400.
    } else if ui.w > 1040. {
        306. + (ui.w - 1040.) / 140. * 94.
    } else if ui.w > 900. {
        320.
    } else {
        252.
    };
    let aside = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width))
        .h_full()
        .min_h(px(0.))
        .border_l(px(1.))
        .border_color(pal.line)
        .bg(pal.surface);

    let targets = app.targets();
    if targets.is_empty() {
        return aside;
    }
    let kinds = app.kinds_of(&targets);
    let has = |k: &str| kinds.iter().any(|x| *x == k);

    // ---- 头部：标题 + 当前作用范围
    let head_pad = if ui.le(900.) { 12. } else { 14. };
    let mut scope = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .mt(px(2.))
        .font_family(theme::ui_font())
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(pal.text3);
    if targets.len() == 1 {
        scope = scope.child(
            div()
                .min_w(px(0.))
                .truncate()
                .text_color(pal.text2)
                .child(targets[0].name.clone()),
        );
    } else if !app.selected_files().is_empty() {
        let parts = count_parts(&ui.t("scope.sel"), app.selected_files().len(), pal);
        scope = scope.child(w::rich_div(&parts, 12., 16.));
    } else {
        let parts = count_parts(&ui.t("scope.all"), targets.len(), pal);
        scope = scope.child(w::rich_div(&parts, 12., 16.));
    }
    let head = div()
        .flex()
        .flex_col()
        .flex_none()
        .px(px(head_pad))
        .pt(px(12.))
        .pb(px(10.))
        .border_b(px(1.))
        .border_color(pal.line2)
        .child(
            div()
                .font_family(theme::ui_font())
                .text_size(px(13.5))
                .line_height(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.text)
                .child(ui.t("insp.title")),
        )
        .child(scope);

    // ---- 中部：可滚动参数区
    let mut body = div()
        .id("insp-scroll")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .track_scroll(&app.scroll_insp)
        .flex()
        .flex_col()
        .pb(px(8.));
    body = body.child(output_group(app, ui, cx));
    if has("video") {
        let n = targets.iter().filter(|f| f.kind == "video").count();
        let last_meta = !has("audio") && !has("image");
        body = body.child(video_group(app, ui, cx, n, last_meta));
    }
    if has("audio") {
        let n = targets.iter().filter(|f| f.kind == "audio").count();
        let last_meta = !has("image");
        body = body.child(audio_group(app, ui, cx, n, last_meta));
    }
    if has("image") {
        let n = targets.iter().filter(|f| f.kind == "image").count();
        body = body.child(image_group(app, ui, cx, n));
    }

    // ---- 底部：合计 + 开始 / 全部取消
    let foot_pad = if ui.le(900.) { 12. } else { 14. };
    let mut foot = div()
        .flex()
        .flex_col()
        .flex_none()
        .px(px(foot_pad))
        .border_t(px(1.))
        .border_color(pal.line)
        .bg(pal.surface);
    if ui.le(900.) {
        foot = foot.pt(px(8.)).pb(px(10.));
    } else {
        foot = foot.pt(px(10.)).pb(px(12.));
    }
    let meta_row = div()
        .flex()
        .items_center()
        .justify_between()
        .mb(px(8.))
        .font_family(theme::mono_font())
        .text_size(px(11.5))
        .line_height(px(15.))
        .text_color(pal.text4)
        .child(div().child(ui.t("total")))
        .child(div().child(app::total_size(&targets)));
    let start = w::btn(
        ui,
        "insp-start",
        ui.t("start"),
        app.queued_count() > 0,
        BtnKind::LgPrimary,
        cx.listener(|this, _: &ClickEvent, _, cx| this.start_run(cx)),
    )
    .flex_1();
    let mut row2 = div().flex().items_center().gap(px(6.)).child(start);
    if app.busy_count() > 0 {
        row2 = row2.child(w::btn(
            ui,
            "insp-cancel-all",
            ui.t("cancelAll"),
            true,
            BtnKind::Lg,
            cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_all(cx)),
        ));
    }
    foot = foot.child(meta_row).child(row2);

    aside.child(head).child(body).child(foot)
}

// ---------------------------------------------------------------- fields

fn count_parts(tpl: &str, n: usize, pal: Palette) -> Vec<(String, Rgba, FontWeight, bool)> {
    match tpl.split_once("{n}") {
        Some((pre, post)) => vec![
            (pre.to_string(), pal.text3, FontWeight::NORMAL, false),
            (n.to_string(), pal.text2, FontWeight::MEDIUM, true),
            (post.to_string(), pal.text3, FontWeight::NORMAL, false),
        ],
        None => vec![(tpl.to_string(), pal.text3, FontWeight::NORMAL, false)],
    }
}

/// 标准字段：标签（行背景上的小标题）在上，控件在下；右侧可选的等宽数值。
fn fld(
    ui: &Ui,
    label: Option<String>,
    value: Option<String>,
    control: impl IntoElement,
) -> Div {
    let pal = ui.pal;
    let lab = match label {
        Some(l) if !l.is_empty() => {
            let mut row = div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(8.))
                .mb(px(3.))
                .child(
                    div()
                        .font_family(theme::ui_font())
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(pal.text2)
                        .child(l),
                );
            if let Some(v) = value {
                row = row.child(
                    div()
                        .flex_none()
                        .font_family(theme::mono_font())
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(pal.text3)
                        .child(v),
                );
            }
            row
        }
        _ => div().mb(px(3.)),
    };
    div()
        .flex()
        .flex_col()
        .px(px(PAD))
        .pt(px(1.))
        .pb(px(6.))
        .child(lab)
        .child(control)
}

fn grid2(ui: &Ui, a: impl IntoElement, b: impl IntoElement) -> Div {
    if ui.le(900.) {
        div().flex().flex_col().child(a).child(b)
    } else {
        div()
            .flex()
            .flex_row()
            .gap_x(px(8.))
            .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(a))
            .child(div().flex().flex_col().flex_1().min_w(px(0.)).child(b))
    }
}

fn sel_field(
    app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    kind: &str,
    key: &str,
    label: &str,
) -> Div {
    let options = app.dropdown_options(kind, key);
    let current = if kind == "out" {
        if key == "naming" {
            app.naming.clone()
        } else {
            app.conflict.clone()
        }
    } else {
        app.pv(kind, key).as_str()
    };
    let display = options
        .iter()
        .find(|(v, _)| *v == current)
        .map(|(_, l)| l.clone())
        .unwrap_or_else(|| ui.loc(&current));
    let focused = app
        .dropdown
        .as_ref()
        .map(|d| d.kind == kind && d.key == key)
        .unwrap_or(false);
    let kind_s = kind.to_string();
    let key_s = key.to_string();
    let trigger = w::select_trigger(
        ui,
        &app.bounds_map,
        kind,
        key,
        format!("sel-{}-{}", kind, key),
        &display,
        focused,
        cx.listener(move |this, _: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            this.toggle_dropdown(&kind_s, &key_s, cx);
        }),
    );
    fld(ui, Some(label.to_string()), None, trigger)
}

fn rng_field(
    app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    kind: &str,
    key: &str,
    label: &str,
    value: f64,
    min: f64,
    max: f64,
    suffix: &str,
) -> Div {
    let vtext = format!("{}{}", options::fmt_num(value), suffix);
    let ks = kind.to_string();
    let kk = key.to_string();
    let slider = w::slider(ui, &app.bounds_map, kind, key, value, min, max).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            this.slider_down(&ks, &kk, ev.position.x, cx);
        }),
    );
    fld(
        ui,
        Some(label.to_string()),
        Some(vtext),
        div().flex().flex_col().pt(px(2.)).child(slider),
    )
}

fn tgl_field(
    _app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    kind: &str,
    key: &str,
    label: String,
    on: bool,
) -> Div {
    let pal = ui.pal;
    let ks = kind.to_string();
    let kk = key.to_string();
    let sw = w::switch(
        ui,
        format!("tgl-{}-{}", kind, key),
        on,
        true,
        cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.toggle_flag_param(&ks, &kk, cx);
        }),
    );
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .px(px(PAD))
        .py(px(5.))
        .child(w::label(ui, label, 12.5, pal.text2, FontWeight::NORMAL))
        .child(sw)
}

fn txt_field(
    app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    kind: &str,
    key: &str,
    label: &str,
    value: String,
    placeholder: String,
) -> Div {
    let active = app
        .input
        .as_ref()
        .filter(|i| i.kind == kind && i.key == key)
        .map(|i| (i.cursor, i.anchor));
    let ks = kind.to_string();
    let kk = key.to_string();
    let input = w::text_input(
        ui,
        &app.bounds_map,
        kind,
        key,
        &value,
        &placeholder,
        active,
        cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            this.input_down(&ks, &kk, ev, window, cx);
        }),
    );
    fld(ui, Some(label.to_string()), None, input)
}

/// 分组容器：上下 8px 内边距，非末组带底部分隔线。
fn grp(ui: &Ui, last: bool) -> Div {
    let pal = ui.pal;
    let mut g = div().flex().flex_col().py(px(8.));
    if !last {
        g = g.border_b(px(1.)).border_color(pal.line2);
    }
    g
}

fn group_head(ui: &Ui, ic: Icon, title: String, extra: Option<String>) -> Div {
    let pal = ui.pal;
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(7.))
        .px(px(PAD))
        .pb(px(8.))
        .child(w::icon(ic, 15., pal.text3))
        .child(
            div()
                .font_family(theme::ui_font())
                .text_size(px(11.5))
                .line_height(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.text3)
                .child(title.to_uppercase()),
        );
    if let Some(x) = extra {
        row = row.child(div().flex_1()).child(
            div()
                .font_family(theme::mono_font())
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(pal.text4)
                .child(x),
        );
    }
    row
}

fn sub_label(ui: &Ui, text: String) -> Div {
    let pal = ui.pal;
    div()
        .flex()
        .flex_col()
        .px(px(PAD))
        .pt(px(9.))
        .pb(px(2.))
        .child(
            div()
                .font_family(theme::ui_font())
                .text_size(px(11.))
                .line_height(px(15.))
                .font_weight(FontWeight::NORMAL)
                .text_color(pal.text4)
                .child(text.to_uppercase()),
        )
}

fn hw_hint(ui: &Ui, text: String) -> Div {
    let pal = ui.pal;
    div()
        .flex()
        .flex_col()
        .px(px(PAD))
        .pb(px(2.))
        .child(
            div()
                .whitespace_normal()
                .font_family(theme::ui_font())
                .text_size(px(11.))
                .line_height(px(15.))
                .font_weight(FontWeight::NORMAL)
                .text_color(pal.text4)
                .child(text),
        )
}

// ---------------------------------------------------------------- groups

fn output_group(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>) -> Div {
    let pal = ui.pal;
    let g = grp(ui, false).child(group_head(ui, Icon::Folder, ui.t("grp.output"), None));
    let dest = div()
        .flex_1()
        .min_w(px(0.))
        .h(px(28.))
        .px(px(8.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .border(px(1.))
        .border_color(pal.line)
        .bg(pal.surface2)
        .child(
            div()
                .min_w(px(0.))
                .truncate()
                .font_family(theme::mono_font())
                .text_size(px(11.5))
                .line_height(px(16.))
                .text_color(pal.text2)
                .child(app.dir.clone()),
        );
    let change = div()
        .id("out-pick-dir")
        .flex_none()
        .h(px(28.))
        .px(px(9.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .border(px(1.))
        .border_color(pal.line)
        .bg(pal.surface)
        .font_family(theme::ui_font())
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(pal.text)
        .cursor_pointer()
        .hover(move |s| s.bg(pal.surface3))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            this.pick_dir(cx);
        }))
        .child(ui.t("dir.change"));
    let dir_row = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(dest)
        .child(change);
    g.child(fld(ui, Some(ui.t("f.dir")), None, dir_row))
        .child(grid2(
            ui,
            sel_field(app, ui, cx, "out", "naming", &ui.t("f.naming")),
            sel_field(app, ui, cx, "out", "conflict", &ui.t("f.conflict")),
        ))
}

fn video_group(
    app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    count: usize,
    last_meta: bool,
) -> Div {
    let format = app.pv("video", "format").as_str();
    let audio_out = options::is_audio_out(&format);
    let mut g = grp(ui, false);
    if audio_out {
        g = g.child(group_head(
            ui,
            Icon::Wave,
            ui.t("kind.audio"),
            Some(count.to_string()),
        ));
    } else {
        g = g.child(group_head(
            ui,
            Icon::Film,
            ui.t("kind.video"),
            Some(count.to_string()),
        ));
    }
    g = g.child(sel_field(
        app,
        ui,
        cx,
        "video",
        "format",
        &ui.t("f.container"),
    ));

    if audio_out {
        g = g.child(sel_field(app, ui, cx, "video", "codec", &ui.t("f.codec")));
        g = g.child(sel_field(app, ui, cx, "video", "mode", &ui.t("f.mode")));
        let mode = app.pv("video", "mode").as_str();
        if mode == "cbr" {
            g = g.child(sel_field(app, ui, cx, "video", "br", &ui.t("f.abr")));
        } else if mode == "vbr" {
            let v = app.pv("video", "vbrq").as_f64();
            g = g.child(rng_field(
                app,
                ui,
                cx,
                "video",
                "vbrq",
                &ui.t("f.vbrq"),
                v,
                0.,
                9.,
                "",
            ));
        }
        g = g.child(sel_field(app, ui, cx, "video", "sr", &ui.t("f.asr")));
        g = g.child(sel_field(app, ui, cx, "video", "ch", &ui.t("f.ch")));
        g = g.child(sel_field(app, ui, cx, "video", "depth", &ui.t("f.depth")));
        g = g.child(sel_field(app, ui, cx, "video", "loud", &ui.t("f.loud")));
        g = g.child(tgl_field(
            app,
            ui,
            cx,
            "video",
            "keepmeta",
            ui.t("f.keepmeta"),
            app.pv("video", "keepmeta").as_bool(),
        ));
        return g.child(meta_group(app, ui, cx, "video", last_meta));
    }

    g = g.child(sel_field(app, ui, cx, "video", "vcodec", &ui.t("f.vcodec")));
    g = g.child(sel_field(app, ui, cx, "video", "rate", &ui.t("f.rate")));
    let rate = app.pv("video", "rate").as_str();
    if rate == "crf" {
        let v = app.pv("video", "crf").as_f64();
        g = g.child(rng_field(
            app,
            ui,
            cx,
            "video",
            "crf",
            &ui.t("f.crf"),
            v,
            0.,
            51.,
            "",
        ));
    } else {
        g = g.child(sel_field(app, ui, cx, "video", "vbr", &ui.t("f.vbr")));
    }
    g = g.child(grid2(
        ui,
        sel_field(app, ui, cx, "video", "res", &ui.t("f.res")),
        sel_field(app, ui, cx, "video", "scale", &ui.t("f.scale")),
    ));
    g = g.child(grid2(
        ui,
        sel_field(app, ui, cx, "video", "fps", &ui.t("f.fps")),
        sel_field(app, ui, cx, "video", "pixfmt", &ui.t("f.pixfmt")),
    ));
    if app.pv("video", "vcodec").as_str() != "prores" {
        g = g.child(sel_field(app, ui, cx, "video", "preset", &ui.t("f.preset")));
    }
    g = g.child(sel_field(app, ui, cx, "video", "gop", &ui.t("f.gop")));
    g = g.child(sel_field(app, ui, cx, "video", "hw", &ui.t("f.hw")));
    g = g.child(hw_hint(ui, app.hw_hint_text()));
    g = g.child(sub_label(ui, ui.t("f.atrack")));
    g = g.child(grid2(
        ui,
        sel_field(app, ui, cx, "video", "acodec", &ui.t("f.acodec")),
        sel_field(app, ui, cx, "video", "abr", &ui.t("f.abr")),
    ));
    g = g.child(sel_field(app, ui, cx, "video", "asr", &ui.t("f.asr")));
    g = g.child(sel_field(app, ui, cx, "video", "ch", &ui.t("f.ch")));
    g = g.child(tgl_field(
        app,
        ui,
        cx,
        "video",
        "keepmeta",
        ui.t("f.keepmeta"),
        app.pv("video", "keepmeta").as_bool(),
    ));
    g = g.child(tgl_field(
        app,
        ui,
        cx,
        "video",
        "deint",
        ui.t("f.deint"),
        app.pv("video", "deint").as_bool(),
    ));
    g = g.child(tgl_field(
        app,
        ui,
        cx,
        "video",
        "tonemap",
        ui.t("f.tonemap"),
        app.pv("video", "tonemap").as_bool(),
    ));
    g.child(meta_group(app, ui, cx, "video", last_meta))
}

fn audio_group(
    app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    count: usize,
    last_meta: bool,
) -> Div {
    let mut g = grp(ui, false).child(group_head(
        ui,
        Icon::Wave,
        ui.t("kind.audio"),
        Some(count.to_string()),
    ));
    g = g.child(sel_field(app, ui, cx, "audio", "format", &ui.t("f.format")));
    g = g.child(sel_field(app, ui, cx, "audio", "codec", &ui.t("f.codec")));
    g = g.child(sel_field(app, ui, cx, "audio", "mode", &ui.t("f.mode")));
    let mode = app.pv("audio", "mode").as_str();
    if mode == "cbr" {
        g = g.child(sel_field(app, ui, cx, "audio", "br", &ui.t("f.abr")));
    } else if mode == "vbr" {
        let v = app.pv("audio", "vbrq").as_f64();
        g = g.child(rng_field(
            app,
            ui,
            cx,
            "audio",
            "vbrq",
            &ui.t("f.vbrq"),
            v,
            0.,
            9.,
            "",
        ));
    }
    g = g.child(sel_field(app, ui, cx, "audio", "sr", &ui.t("f.asr")));
    g = g.child(sel_field(app, ui, cx, "audio", "ch", &ui.t("f.ch")));
    g = g.child(sel_field(app, ui, cx, "audio", "depth", &ui.t("f.depth")));
    g = g.child(sel_field(app, ui, cx, "audio", "loud", &ui.t("f.loud")));
    g = g.child(tgl_field(
        app,
        ui,
        cx,
        "audio",
        "keepmeta",
        ui.t("f.keepmeta"),
        app.pv("audio", "keepmeta").as_bool(),
    ));
    g.child(meta_group(app, ui, cx, "audio", last_meta))
}

fn image_group(app: &FluxApp, ui: &Ui, cx: &mut Context<FluxApp>, count: usize) -> Div {
    let mut g = grp(ui, true).child(group_head(
        ui,
        Icon::Image,
        ui.t("kind.image"),
        Some(count.to_string()),
    ));
    g = g.child(sel_field(app, ui, cx, "image", "format", &ui.t("f.format")));
    g = g.child(sel_field(app, ui, cx, "image", "codec", &ui.t("f.codec")));
    if !app.pv("image", "lossless").as_bool() {
        let v = app.pv("image", "q").as_f64();
        g = g.child(rng_field(
            app,
            ui,
            cx,
            "image",
            "q",
            &ui.t("f.quality"),
            v,
            1.,
            100.,
            "%",
        ));
    }
    g = g.child(tgl_field(
        app,
        ui,
        cx,
        "image",
        "lossless",
        ui.t("f.lossless"),
        app.pv("image", "lossless").as_bool(),
    ));
    let resize = app.pv("image", "resize").as_str();
    let second: AnyElement = match resize.as_str() {
        "long" => sel_field(app, ui, cx, "image", "long", "").into_any_element(),
        "pct" => sel_field(app, ui, cx, "image", "pct", "").into_any_element(),
        _ => div().into_any_element(),
    };
    g = g.child(grid2(
        ui,
        sel_field(app, ui, cx, "image", "resize", &ui.t("f.resize")),
        second,
    ));
    g = g.child(grid2(
        ui,
        sel_field(app, ui, cx, "image", "resample", &ui.t("f.resample")),
        sel_field(app, ui, cx, "image", "meta", &ui.t("f.meta")),
    ));
    g
}

fn meta_group(
    app: &FluxApp,
    ui: &Ui,
    cx: &mut Context<FluxApp>,
    kind: &str,
    last: bool,
) -> Div {
    let mut g = grp(ui, last).child(group_head(
        ui,
        Icon::Tag,
        ui.t("grp.meta"),
        Some(ui.t("m.hint")),
    ));
    let targets = app.targets();
    let tags = targets
        .iter()
        .find(|f| f.kind == kind)
        .map(|f| f.tags.clone())
        .unwrap_or_default();
    let val = |k: &str| app.pv(kind, k).as_str();
    g = g.child(txt_field(
        app,
        ui,
        cx,
        kind,
        "metaTitle",
        &ui.t("m.title"),
        val("metaTitle"),
        tags.title.clone(),
    ));
    g = g.child(grid2(
        ui,
        txt_field(
            app,
            ui,
            cx,
            kind,
            "metaArtist",
            &ui.t("m.artist"),
            val("metaArtist"),
            tags.artist.clone(),
        ),
        txt_field(
            app,
            ui,
            cx,
            kind,
            "metaAlbum",
            &ui.t("m.album"),
            val("metaAlbum"),
            tags.album.clone(),
        ),
    ));
    g = g.child(grid2(
        ui,
        txt_field(
            app,
            ui,
            cx,
            kind,
            "metaYear",
            &ui.t("m.year"),
            val("metaYear"),
            tags.year.clone(),
        ),
        txt_field(
            app,
            ui,
            cx,
            kind,
            "metaGenre",
            &ui.t("m.genre"),
            val("metaGenre"),
            tags.genre.clone(),
        ),
    ));
    g = g.child(grid2(
        ui,
        txt_field(
            app,
            ui,
            cx,
            kind,
            "metaTrack",
            &ui.t("m.track"),
            val("metaTrack"),
            tags.track.clone(),
        ),
        txt_field(
            app,
            ui,
            cx,
            kind,
            "metaComment",
            &ui.t("m.comment"),
            val("metaComment"),
            tags.comment.clone(),
        ),
    ));
    g
}
