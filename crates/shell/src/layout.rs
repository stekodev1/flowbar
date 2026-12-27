//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use flowbar_compose::painter::Shared;
use flowbar_core::config::{BarLayout, Edge, Island};
use flowbar_core::layout::{fit_apps, grow, grow_split, row, row_split, Item, Placed};
use flowbar_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const SPLIT_GAP: f32 = 5.0;
pub const MARGIN: f32 = 8.0;
/// Native Windows 11 taskbar height when using the integrated split dock.
pub const DOCK_H: f32 = 48.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;

pub fn strip(st: &State) -> f32 {
    if st.cfg.bar.layout == BarLayout::Split {
        DOCK_H
    } else {
        STRIP
    }
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| !matches!(i.kind, Island::Tray | Island::Pill) || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let search_w = if st.cfg.bar.layout == BarLayout::Split { bar::SEARCH_W } else { 0.0 };
        let (least, room) = (10.0 + bar::SLOT + search_w, ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    let split = st.cfg.bar.layout == BarLayout::Split;
    let gap = if split { SPLIT_GAP } else { GAP };
    let mut left_count = 0;
    if split {
        let (mut left, right): (Vec<_>, Vec<_>) = items.into_iter().partition(|i| i.kind == Island::Apps);
        left_count = left.len();
        left.extend(right);
        items = left;
    }
    let mut placed = if split { row_split(&items, left_count, ctx.w, gap, MARGIN) } else { row(&items, ctx.w, GAP) };
    if let Some((i, s)) = grown {
        if split {
            placed = grow_split(&placed, left_count, i, s.0, ctx.w, gap, MARGIN);
        } else {
            // A panel stays over its island, and one from the side opens away from the pill.
            let at = order.iter().position(|o| *o == i).unwrap_or(mid);
            let hold = match at.cmp(&mid) {
                Ordering::Less => 1.0,
                Ordering::Equal => 0.5,
                Ordering::Greater => 0.0,
            };
            placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
        }
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let pill_h = bar::pill_base_height(st);
    let base_h = bar::island_height(st);
    let line = if split {
        if bottom { ctx.h - DOCK_H / 2.0 } else { DOCK_H / 2.0 }
    } else if bottom {
        ctx.h - MARGIN - pill_h / 2.0
    } else {
        MARGIN + pill_h / 2.0
    };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { pill_h } else if p.kind == Island::Apps { bar::H } else { base_h };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ if p.kind == Island::Apps => bar::H,
            _ => base_h,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let inset = if st.cfg.bar.layout == BarLayout::Split {
        DOCK_H + 6.0
    } else {
        let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
        MARGIN + bar::pill_height(st) + gap
    };
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let pill_h = bar::pill_base_height(st);
    let bottom = ctx.h - MARGIN - pill_h;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + pill_h - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}
/// Upper-middle Spotlight anchor: stays fixed at the top edge as results expand downward.
pub fn spotlight(ctx: Ctx, s: (f32, f32)) -> Rect {
    let w = s.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = s.1.min((ctx.h - 2.0 * MARGIN).max(1.0));
    let top = (ctx.h * 0.22).round().max(MARGIN);
    let y = top.min((ctx.h - h - MARGIN).max(MARGIN));
    rect(((ctx.w - w) / 2.0).round().clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN)), y, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flowbar_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = flowbar_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, spanish: false, polish: false, accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = flowbar_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(flowbar_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, mut st) = screen(w, h);
                st.cfg.bar.layout = BarLayout::Centered;
                st.cfg.bar.compact_pill = false;
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.layout = BarLayout::Centered;
        st.cfg.bar.compact_pill = false;
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.layout = BarLayout::Centered;
        st.cfg.bar.compact_pill = false;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
    #[test]
    fn split_layout_puts_apps_left_and_pill_with_system_right() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.layout = BarLayout::Split;
        st.cfg.bar.compact_pill = true;
        st.cfg.bar.order = vec![Island::Apps, Island::Pill, Island::System, Island::Status];
        // When idle in split+compact mode, Pill hides cleanly.
        let idle = islands(&st, &sh, &mut ctx, None);
        assert_eq!(idle[0].0, Island::Apps);
        assert_eq!(idle[0].1.x, MARGIN);
        assert!(!idle.iter().any(|i| i.0 == Island::Pill));
        assert_eq!(idle.last().unwrap().0, Island::Status);
        assert!((idle.last().unwrap().1.right() - (1920.0 - MARGIN)).abs() <= 1.0);
        // When media plays, Pill appears right next to System on the right.
        st.track = Some(flowbar_platform::media::Track {
            app: "Spotify".into(),
            title: "Song".into(),
            artist: "Artist".into(),
            cover: None,
            playing: true,
            position: 0.0,
            duration: 100.0,
            at: std::time::Instant::now(),
            can_next: true,
            can_prev: true,
            can_seek: false,
            sources: 1,
        });
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!(v[1].0, Island::Pill);
        assert_eq!(v[1].1.h, bar::H_SPLIT);
        assert!((v[2].1.x - (v[1].1.right() + SPLIT_GAP)).abs() <= 1.0);
    }
}
