use precursor_appkit_core::fixed::TURN;
use precursor_appkit_core::keys::Key;

use crate::ifs::*;
use crate::model::*;
use crate::raster::*;

const W: i32 = 336;
const H: i32 = 443;

/// The whole picture, and how many slices of a thousand copies it took.
fn drawn(v: &View, frames: u32) -> (Raster, usize) {
    let mut r = Raster::new(W as usize, H as usize);
    let mut d = v.drawing(frames);
    let mut n = 0;
    while !d.finished() {
        d.step(1000, &mut r);
        n += 1;
        assert!(n < 3000, "{} never ends", v.fractal().name);
    }
    (r, n)
}

fn dark(r: &Raster) -> usize { (0..r.height()).map(|y| r.runs(y).map(|(_, n)| n).sum::<usize>()).sum() }

/// First and last dark column and row.
fn extent(r: &Raster) -> (usize, usize, usize, usize) {
    let mut e = (usize::MAX, 0, usize::MAX, 0);
    for y in 0..r.height() {
        for (x, n) in r.runs(y) {
            e = (e.0.min(x), e.1.max(x + n - 1), e.2.min(y), e.3.max(y));
        }
    }
    e
}

#[test]
fn maps_can_be_undone() {
    for i in 0..KINDS {
        for m in known(i).maps {
            let Some(back) = m.back() else { continue };
            for p in [(0, 0), (ONE, -ONE / 3), (5 * ONE, 2 * ONE)] {
                let q = back.apply(m.apply(p));
                assert!((q.0 - p.0).abs() < 200 && (q.1 - p.1).abs() < 200, "{p:?} {q:?}");
            }
        }
    }
}

#[test]
fn every_one_fits_the_screen_and_fills_it() {
    let all = (0..KINDS).map(known).chain((0..60).map(|n| wild(n * 1237)));
    for f in all {
        let v = View::new(f, W, H);
        let (r, n) = drawn(&v, 0);
        let (x0, x1, y0, y1) = extent(&r);
        let name = &v.fractal().name;
        assert!(x1 - x0 > 300 || y1 - y0 > 400, "{name}: {x0}..{x1}, {y0}..{y1}");
        // in the middle, not cut off at a side
        assert!((x0 as i32 - (W - 1 - x1 as i32)).abs() < 24 && (y0 as i32 - (H - 1 - y1 as i32)).abs() < 24, "{name}: {x0}..{x1}, {y0}..{y1}");
        assert!(dark(&r) > 700, "{name}: {}", dark(&r));
        assert!(n < 1800, "{name} takes {n} slices");
    }
}

#[test]
fn the_carpet_is_a_carpet() {
    let (r, _) = drawn(&View::new(known(7), W, H), 0);
    let (x0, x1, y0, y1) = extent(&r);
    let side = x1 - x0;
    assert!((side as i32 - (y1 - y0) as i32).abs() <= 2);
    // The middle ninth is a hole, the middle of the upper left ninth too.
    let at = |a: usize, b: usize| r.dot(x0 + side * a / 18, y0 + side * b / 18);
    assert!(!at(9, 9) && !at(7, 11) && !at(3, 3) && !at(15, 3));
    assert!((0..=side).all(|x| r.dot(x0 + x, y0 + 1)), "a whole edge");
}

/// Falling must come round to the same picture once every lap.
#[test]
fn falling_never_ends() {
    for i in [0, 1, 3, 4, 5, 7] {
        let v = View::new(known(i), W, H);
        let far = v.lap * 5;
        let (a, _) = drawn(&v, far);
        let (b, _) = drawn(&v, far + v.lap);
        let differ = (0..H as usize).flat_map(|y| (0..W as usize).map(move |x| (x, y))).filter(|&(x, y)| a.dot(x, y) != b.dot(x, y)).count();
        assert!(differ * 12 < dark(&a), "{}: {differ} of {}", v.fractal().name, dark(&a));
        assert!(dark(&drawn(&v, 5000).0) > 200, "{} runs out", v.fractal().name);
    }
}

#[test]
fn a_frame_of_falling_is_a_small_step() {
    for i in 0..KINDS {
        let v = View::new(known(i), W, H);
        assert!(v.lap.is_power_of_two() && (1..=32).contains(&v.lap));
        for f in [0, 1, v.lap, 3 * v.lap + 1] {
            assert!(dark(&drawn(&v, f).0) > 200, "{} at {f}", v.fractal().name);
        }
    }
}

#[test]
fn wild_ones_are_their_number() {
    assert_eq!(wild(77), wild(77));
    let plants = (0..200).filter(|&n| wild(n).name.starts_with("Plant")).count();
    assert!((70..130).contains(&plants), "{plants}");
    for n in [0, 1, u32::MAX] {
        assert_ne!(wild(n).maps, wild(n.wrapping_add(1)).maps);
    }
}

#[test]
fn bending_keeps_the_stem_upright() {
    let f = known(2);
    let b = f.bent(TURN / 30);
    assert_eq!(f.maps[0], b.maps[0]);
    assert_ne!(f.maps[1], b.maps[1]);
    for i in 0..KINDS {
        for angle in [-TURN / 12, TURN / 12] {
            assert!(dark(&drawn(&View::new(known(i).bent(angle), W, H), 0).0) > 500, "{i}");
        }
    }
}

#[test]
fn runs_turn_the_old_picture_into_the_new_one() {
    let v = View::new(known(3), W, H);
    let (old, new) = (drawn(&v, 0).0, drawn(&v, 3).0);
    for y in 0..H as usize {
        let mut row: Vec<bool> = (0..W as usize).map(|x| old.dot(x, y)).collect();
        for on in [true, false] {
            for (x, n) in new.new_runs(&old, y, on) {
                row[x..x + n].iter_mut().for_each(|c| *c = on);
            }
        }
        assert!((0..W as usize).all(|x| row[x] == new.dot(x, y)));
    }
}

fn grown(m: &mut Model) {
    while m.growing() {
        m.tick();
    }
}

#[test]
fn it_grows_and_then_falls_by_itself() {
    let mut m = Model::new(W, 503, H);
    assert!(m.growing() && m.animating() && m.words());
    let mut last = 0;
    let mut ticks = 0;
    while m.growing() {
        assert!(m.tick());
        assert!(dark(m.picture()) >= last);
        last = dark(m.picture());
        ticks += 1;
    }
    assert!((4..40).contains(&ticks), "{ticks}");
    (0..400).for_each(|_| _ = m.tick());
    assert!(m.falling && !m.words());
    // later another one, and another
    let mut names = vec![m.fractal().name.clone()];
    for _ in 0..8000 {
        m.tick();
        if *names.last().unwrap() != m.fractal().name {
            names.push(m.fractal().name.clone());
        }
    }
    assert!(names.len() > 5, "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("Plant") || n.starts_with("Crystal ")));
    (0..12_000).for_each(|_| _ = m.tick());
    assert!(!m.animating());
    m.on_key(Key::Up);
    assert!(m.animating() && m.words());
}

#[test]
fn keys_do_what_they_say() {
    let mut m = Model::new(W, 503, H);
    m.on_key(Key::Right);
    assert_eq!((m.fractal().name.as_str(), m.kind()), ("Triangle", Some(1)));
    m.on_key(Key::Left);
    m.on_key(Key::Left);
    assert_eq!(m.fractal().name, "Carpet");
    assert_eq!(m.on_key(Key::Char('n')), Outcome::NewNumber);
    m.grow_wild(123_456_789);
    assert_eq!((m.kind(), m.fractal()), (None, &wild(56_789)));
    m.on_key(Key::Up);
    assert_eq!(m.fractal().name, wild(56_789).name, "bent, but the same one");
    assert_ne!(*m.fractal(), wild(56_789));
    m.on_key(Key::Left);
    assert_eq!(m.fractal().name, "Carpet");
    grown(&mut m);
    m.on_key(Key::Enter);
    (0..400).for_each(|_| _ = m.tick());
    assert!(m.falling && m.depth() > 0, "{}", m.depth());
    m.on_key(Key::Enter);
    (0..400).for_each(|_| _ = m.tick());
    assert!(m.held && !m.animating() && m.words());
    let here = m.picture().clone();
    m.on_key(Key::Enter);
    (0..100).for_each(|_| _ = m.tick());
    assert!(*m.picture() != here);
    m.on_key(Key::Char('r'));
    assert!(m.growing() && !m.falling);
    assert_eq!(m.on_key(Key::Backspace), Outcome::Leave);
}
