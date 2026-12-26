//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use flowbar_core::config::BarLayout;
use flowbar_core::i18n::tr;
use flowbar_core::{rect, Rect};

const PAD: f32 = 18.0;
const PAD_S: f32 = 14.0;
const COLS: usize = 6;
const COLS_S: usize = 5;
const TILE: f32 = 92.0;
const TILE_S: f32 = 74.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
const ROW_S: f32 = 44.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

fn compact(st: &State) -> bool {
    st.cfg.bar.layout == BarLayout::Split
}
fn pad(st: &State) -> f32 {
    if compact(st) { PAD_S } else { PAD }
}
fn cols(st: &State) -> usize {
    if compact(st) { COLS_S } else { COLS }
}
fn tile_h(st: &State) -> f32 {
    if compact(st) { TILE_S } else { TILE }
}
fn search_h(st: &State) -> f32 {
    if compact(st) { 40.0 } else { 48.0 }
}
fn foot_h(st: &State) -> f32 {
    if compact(st) { 34.0 } else { 40.0 }
}

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[flowbar_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let p = pad(st);
    let sh = search_h(st);
    let fh = foot_h(st);
    let c = cols(st);
    let t = tile_h(st);
    let row_h = if compact(st) { ROW_S } else { ROW };
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * row_h).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        let w: f32 = if compact(st) { 640.0 } else { 800.0 };
        return (w.min(ctx.w - 24.0), p + sh + 10.0 + list + 10.0 + 20.0 + p);
    }
    let pins = pinned(st).len().div_ceil(c).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 30.0 + if compact(st) { 1.6 } else { 2.4 } * t };
    let head_h = if compact(st) { 24.0 } else { 30.0 };
    let list = head_h + pins * t + if recent > 0.0 { 30.0 + recent * 44.0 } else { 0.0 } + apps;
    let w = if compact(st) { 476.0 } else { 640.0 };
    let max_h = if compact(st) { (ctx.h - 80.0).min(520.0) } else { ctx.h - 24.0 };
    (w, (p + sh + 10.0 + list + 8.0 + fh + p).min(max_h))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let p = pad(st);
    let sh = search_h(st);
    let fh = foot_h(st);
    let nc = cols(st);
    let th = tile_h(st);
    let mut a = ui.p.area().inset(p, p);
    let top = a.cut_top(sh);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), if compact(st) { 13.5 } else { 15.0 });
    a.cut_top(10.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(fh);
    a.cut_bottom(8.0);
    let head_h = if compact(st) { 24.0 } else { 30.0 };
    let list = head_h
        + pinned(st).len().div_ceil(nc).max(1) as f32 * th
        + if recent(st) > 0 { 30.0 + recent(st).div_ceil(2) as f32 * 44.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 30.0 + listed(st).len().div_ceil(nc) as f32 * th };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(if compact(st) { 200.0 } else { 260.0 });
    let av = if compact(st) { 24.0 } else { 30.0 };
    let pic = rect(me.x, me.cy() - av / 2.0, av, av);
    ui.p.fill(pic, av / 2.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, if compact(st) { 12.0 } else { 13.5 }, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 9.0, me.y, me.w - av - 10.0, me.h), if compact(st) { 12.5 } else { 13.0 }, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 14.0, Act::Url("ms-settings:yourinfo".into()));
    let bw = if compact(st) { 34.0 } else { 40.0 };
    let bs = if compact(st) { 32.0 } else { 36.0 };
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(bw);
        ui.icon_button(b.center(bs, bs), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let small = compact(ui.st);
    let q = r.inset(3.0, 2.0);
    ui.spot(q, &name, if small { 12.0 } else { 16.0 }, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    let sz = if small { 32.0 } else { 40.0 };
    let top = if small { 9.0 } else { 12.0 };
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - sz / 2.0, q.y + top, sz, sz));
    ui.center(&name, rect(q.x + 4.0, q.bottom() - if small { 22.0 } else { 28.0 }, q.w - 8.0, 18.0), if small { 11.0 } else { 12.0 }, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let nc = cols(st);
    let th = tile_h(st);
    let head_h = if compact(st) { 24.0 } else { 30.0 };
    let mut a = ui.p.area();
    ui.text(tr("Pinned"), a.cut_top(head_h).inset(6.0, 0.0), if compact(st) { 12.0 } else { 13.0 }, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(th).inset(6.0, 0.0), 12.5, 400, c.faint);
    }
    for row in pins.chunks(nc) {
        for (id, r) in row.iter().zip(a.cut_top(th).columns(nc, 0.0)) {
            tile(ui, r, id);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(30.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(44.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(26.0).center(24.0, 24.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.0, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(30.0).inset(6.0, 0.0), 12.0, 600, c.dim);
    }
    for row in listed(st).chunks(nc) {
        for (app, r) in row.iter().zip(a.cut_top(th).columns(nc, 0.0)) {
            tile(ui, r, &app.id);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    let row_h = if compact(st) { ROW_S } else { ROW };
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(row_h);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

const SPOT_W: f32 = 600.0;
const SPOT_BAR: f32 = 56.0;
const SPOT_ROW: f32 = 46.0;
const SPOT_FOOT: f32 = 34.0;

pub fn spotlight_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = SPOT_W.min((ctx.w - 32.0).max(320.0));
    if !searching(st) {
        return (w, SPOT_BAR);
    }
    let body = if st.results.is_empty() {
        116.0
    } else {
        8.0 + st.results.len().min(ROWS) as f32 * SPOT_ROW + 8.0 + SPOT_FOOT
    };
    (w, (SPOT_BAR + 1.0 + body).min((ctx.h - 120.0).max(SPOT_BAR)))
}

pub fn draw_spotlight(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full_w = ui.p.area().w;
    let mut a = ui.p.area();
    ui.p.stroke(a.inset(0.5, 0.5), 14.0, 1.0, c.accent.alpha(0.32));
    let bar = a.cut_top(SPOT_BAR);
    let s = ui.spot(bar, tr("Search apps, files and the web"), 14.0, Act::Field(Field::Search));
    s.role = Role::Field;
    s.glow = None;
    let mut inner = bar.inset(18.0, 0.0);
    let active = searching(st);
    ui.p.icon(g::SEARCH, inner.cut_left(22.0), 18.0, if active { c.accent } else { c.dim });
    inner.cut_left(10.0);
    ui.edit(inner, Field::Search, tr("Search apps, files and the web"), 17.0);
    if !active {
        return;
    }
    ui.p.fill(a.cut_top(1.0).inset(14.0, 0.0), 0.0, c.line);
    if st.results.is_empty() {
        ui.empty(a.inset(16.0, 10.0), g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    let mut foot_bar = a.cut_bottom(SPOT_FOOT);
    ui.p.fill(rect(14.0, foot_bar.y, full_w - 28.0, 1.0), 0.0, c.line);
    foot_bar = foot_bar.inset(14.0, 7.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot_bar.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot_bar.cut_left(6.0);
        let w = ui.p.measure(what, 11.5, 400) + 16.0;
        ui.text(what, foot_bar.cut_left(w), 11.5, 400, c.faint);
    }
    let mut list = a.inset(10.0, 8.0);
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = list.cut_top(SPOT_ROW);
        let q = r.inset(0.0, 2.0);
        let selected = i == st.selected;
        if selected {
            ui.out.ring = Some((q, 10.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 10.0, Act::Result(i));
        s.role = Role::Radio(selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let kw = ui.p.measure(h.kind, 11.0, 600) + 14.0;
        let badge = r.cut_right(kw).center(kw, 21.0);
        ui.p.fill(badge, 6.0, if selected { c.accent.alpha(0.16) } else { c.well });
        ui.p.stroke(badge, 6.0, 1.0, if selected { c.accent.alpha(0.35) } else { c.line });
        ui.center(h.kind, badge, 11.0, 600, if selected { c.accent } else { c.dim });
        r.cut_right(10.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 14.0, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 4.0, r.w, 19.0), 14.0, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
        }
    }
}
