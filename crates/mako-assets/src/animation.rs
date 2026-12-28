use serde_json::Value;

use crate::{BlockAtlas, Image};

const MAX_SEQUENCE: usize = 4096;
const MAX_FRAME_TIME: u32 = 100_000;
const MAX_ANIMATED_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct TileAnimation {
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub size: u32,
    pub frames: Vec<Vec<u8>>,
    pub sequence: Vec<(u32, u32)>,
    pub interpolate: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Meta {
    frame_time: u32,
    interpolate: bool,
    frames: Option<Vec<(u32, Option<u32>)>>,
}

fn meta(json: &[u8]) -> Option<Meta> {
    let value: Value = serde_json::from_slice(json).ok()?;
    let animation = value.get("animation")?;
    let frame_time = animation
        .get("frametime")
        .and_then(Value::as_u64)
        .map_or(1, |t| t.clamp(1, u64::from(MAX_FRAME_TIME)) as u32);
    let interpolate = animation
        .get("interpolate")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let frames = animation
        .get("frames")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .take(MAX_SEQUENCE)
                .filter_map(|entry| match entry {
                    Value::Number(n) => Some((u32::try_from(n.as_u64()?).ok()?, None)),
                    Value::Object(o) => {
                        let index = u32::try_from(o.get("index")?.as_u64()?).ok()?;
                        let time = o
                            .get("time")
                            .and_then(Value::as_u64)
                            .map(|t| t.clamp(1, u64::from(MAX_FRAME_TIME)) as u32);
                        Some((index, time))
                    }
                    _ => None,
                })
                .collect()
        });
    Some(Meta {
        frame_time,
        interpolate,
        frames,
    })
}

fn scaled_frame(strip: &Image, index: u32, tile_size: u32) -> Vec<u8> {
    let width = u64::from(strip.width);
    let tile = u64::from(tile_size);
    let top = u64::from(index) * width;
    let mut out = Vec::with_capacity(tile_size as usize * tile_size as usize * 4);
    for y in 0..tile {
        let sy = top + y * width / tile;
        for x in 0..tile {
            let sx = x * width / tile;
            let at = ((sy * width + sx) * 4) as usize;
            out.extend_from_slice(&strip.rgba[at..at + 4]);
        }
    }
    out
}

fn tile_origin(atlas: &BlockAtlas, name: &str) -> Option<(u32, u32, u32)> {
    let rect = atlas.tiles.get(name)?;
    let width = atlas.image.width as f32;
    let height = atlas.image.height as f32;
    let x = (rect.u0 * width - 0.5).round();
    let y = (rect.v0 * height - 0.5).round();
    let size = ((rect.u1 - rect.u0) * width + 1.0).round();
    let fits = x >= 0.0
        && y >= 0.0
        && size >= 1.0
        && x + size <= width
        && y + size <= height
        && atlas.image.rgba.len() >= atlas.image.width as usize * atlas.image.height as usize * 4;
    fits.then_some((x as u32, y as u32, size as u32))
}

pub(crate) fn build(
    atlas: &BlockAtlas,
    name: &str,
    strip: &Image,
    mcmeta: &[u8],
) -> Option<TileAnimation> {
    let meta = meta(mcmeta)?;
    let width = strip.width;
    if width == 0 || !strip.height.is_multiple_of(width) || strip.height == width {
        return None;
    }
    let count = strip.height / width;
    if strip.rgba.len() != strip.width as usize * strip.height as usize * 4 {
        return None;
    }
    let (x, y, size) = tile_origin(atlas, name)?;
    if size as usize * size as usize * 4 * count as usize > MAX_ANIMATED_BYTES {
        return None;
    }
    let sequence: Vec<(u32, u32)> = match &meta.frames {
        Some(list) => list
            .iter()
            .filter(|(index, _)| *index < count)
            .map(|&(index, time)| (index, time.unwrap_or(meta.frame_time)))
            .collect(),
        None => (0..count.min(MAX_SEQUENCE as u32))
            .map(|index| (index, meta.frame_time))
            .collect(),
    };
    if sequence.len() < 2 {
        return None;
    }
    let frames = (0..count).map(|i| scaled_frame(strip, i, size)).collect();
    Some(TileAnimation {
        name: name.to_owned(),
        x,
        y,
        size,
        frames,
        sequence,
        interpolate: meta.interpolate,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileUpdate<'a> {
    pub x: u32,
    pub y: u32,
    pub size: u32,
    pub rgba: &'a [u8],
}

struct Playing {
    animation: TileAnimation,
    position: usize,
    ticks: u32,
    always: bool,
    /// The picture changed and was not given out yet.
    stale: bool,
}

impl Playing {
    /// One game tick; whether the picture changes.
    fn step(&mut self) -> bool {
        self.ticks += 1;
        let advanced = self.ticks >= self.animation.sequence[self.position].1;
        if advanced {
            self.ticks = 0;
            self.position = (self.position + 1) % self.animation.sequence.len();
        }
        advanced || self.animation.interpolate
    }

    fn picture<'a>(&'a self, scratch: &'a mut [u8]) -> TileUpdate<'a> {
        let animation = &self.animation;
        let (frame, time) = animation.sequence[self.position];
        let from = &animation.frames[frame as usize];
        let rgba: &[u8] = if animation.interpolate {
            let next = animation.sequence[(self.position + 1) % animation.sequence.len()].0;
            let out = &mut scratch[..from.len()];
            blend_frames(
                from,
                &animation.frames[next as usize],
                self.ticks.min(time),
                time,
                out,
            );
            out
        } else {
            from
        };
        TileUpdate {
            x: animation.x,
            y: animation.y,
            size: animation.size,
            rgba,
        }
    }
}

/// `from` on its way to `to`, `ratio` of `time` ticks far, rounded down.
fn blend_frames(from: &[u8], to: &[u8], ratio: u32, time: u32, out: &mut [u8]) {
    // Every byte moves by its distance x ratio / time, and there are only 511 distances.
    let moved: [i16; 511] = std::array::from_fn(|index| {
        let distance = index as i64 - 255;
        (distance * i64::from(ratio)).div_euclid(i64::from(time.max(1))) as i16
    });
    for ((out, &from), &to) in out.iter_mut().zip(from).zip(to) {
        let distance = usize::from(to) + 255 - usize::from(from);
        *out = (i16::from(from) + moved[distance]) as u8;
    }
}

const ALWAYS_ANIMATED: [&str; 6] = [
    "fire_layer_0",
    "fire_layer_1",
    "water_still",
    "water_flow",
    "lava_still",
    "lava_flow",
];

const TICKS_PER_SECOND: f64 = 20.0;
const MAX_BACKLOG_TICKS: f64 = 4.0;
/// The pictures of one tick go out over this time, which ends before the next tick.
const SPREAD_SECONDS: f64 = 0.04;

pub struct Animator {
    playing: Vec<Playing>,
    scratch: Vec<u8>,
    clock: f64,
    /// How many pictures a second go out after the last tick, and the part of one that is owed.
    rate: f64,
    owed: f64,
    next: usize,
}

impl Animator {
    pub fn new(animations: Vec<TileAnimation>) -> Self {
        let largest = animations
            .iter()
            .map(|a| a.size as usize * a.size as usize * 4)
            .max()
            .unwrap_or(0);
        Self {
            playing: animations
                .into_iter()
                .map(|animation| Playing {
                    always: ALWAYS_ANIMATED.contains(&animation.name.as_str()),
                    animation,
                    position: 0,
                    ticks: 0,
                    stale: false,
                })
                .collect(),
            scratch: vec![0; largest],
            clock: 0.0,
            rate: 0.0,
            owed: 0.0,
            next: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.playing.is_empty()
    }

    pub fn len(&self) -> usize {
        self.playing.len()
    }

    pub fn advance(&mut self, seconds: f64, all: bool, mut update: impl FnMut(TileUpdate<'_>)) {
        self.clock = (self.clock + seconds.max(0.0) * TICKS_PER_SECOND).min(MAX_BACKLOG_TICKS);
        while self.clock >= 1.0 {
            self.clock -= 1.0;
            self.tick(all, &mut update);
        }
    }

    /// Like `advance`, but the pictures of one tick go out over the frames until the next one. All of them in
    /// one frame made that frame several times slower than the others, 20 times a second.
    pub fn advance_spread(
        &mut self,
        seconds: f64,
        all: bool,
        mut update: impl FnMut(TileUpdate<'_>),
    ) {
        self.clock = (self.clock + seconds.max(0.0) * TICKS_PER_SECOND).min(MAX_BACKLOG_TICKS);
        let ticked = self.clock >= 1.0;
        while self.clock >= 1.0 {
            self.clock -= 1.0;
            for playing in &mut self.playing {
                if all || playing.always {
                    playing.stale |= playing.step();
                }
            }
        }
        if ticked {
            let stale = self.playing.iter().filter(|playing| playing.stale).count();
            self.rate = stale as f64 / SPREAD_SECONDS;
        }
        if self.rate == 0.0 {
            return;
        }
        self.owed += self.rate * seconds.max(0.0);
        for _ in 0..self.playing.len() {
            if self.owed < 1.0 {
                return;
            }
            let index = self.next;
            self.next = (index + 1) % self.playing.len();
            let playing = &mut self.playing[index];
            if std::mem::take(&mut playing.stale) {
                self.owed -= 1.0;
                update(playing.picture(&mut self.scratch));
            }
        }
        // Everything is out.
        self.rate = 0.0;
        self.owed = 0.0;
    }

    fn tick(&mut self, all: bool, mut update: impl FnMut(TileUpdate<'_>)) {
        for playing in &mut self.playing {
            if !all && !playing.always {
                continue;
            }
            if playing.step() {
                update(playing.picture(&mut self.scratch));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::UvRect;

    fn strip(frames: u32) -> Image {
        let rgba = (0..frames)
            .flat_map(|i| [i as u8 * 10, 0, 0, 255].repeat(4))
            .collect();
        Image {
            width: 2,
            height: 2 * frames,
            rgba,
        }
    }

    fn atlas() -> BlockAtlas {
        BlockAtlas {
            image: Image {
                width: 4,
                height: 4,
                rgba: vec![0; 64],
            },
            tiles: HashMap::from([(
                "t".to_owned(),
                UvRect {
                    u0: 2.5 / 4.0,
                    v0: 0.5 / 4.0,
                    u1: 3.5 / 4.0,
                    v1: 1.5 / 4.0,
                },
            )]),
        }
    }

    fn colours(animator: &mut Animator, ticks: usize) -> Vec<Option<u8>> {
        (0..ticks)
            .map(|_| {
                let mut seen = None;
                animator.tick(true, |u| seen = Some(u.rgba[0]));
                seen
            })
            .collect()
    }

    #[test]
    fn plays_all_frames_in_order_with_the_frame_time() {
        let json = br#"{"animation":{"frametime":2}}"#;
        let animation = build(&atlas(), "t", &strip(3), json).unwrap();
        assert_eq!((animation.x, animation.y, animation.size), (2, 0, 2));
        let mut animator = Animator::new(vec![animation]);
        assert_eq!(
            colours(&mut animator, 8),
            [
                None,
                Some(10),
                None,
                Some(20),
                None,
                Some(0),
                None,
                Some(10)
            ]
        );
    }

    #[test]
    fn explicit_frames_and_per_frame_times() {
        let json = br#"{"animation":{"frames":[2,{"index":0,"time":3},9]}}"#;
        let animation = build(&atlas(), "t", &strip(3), json).unwrap();
        assert_eq!(animation.sequence, [(2, 1), (0, 3)]);
        let mut animator = Animator::new(vec![animation]);
        assert_eq!(
            colours(&mut animator, 5),
            [Some(0), None, None, Some(20), Some(0)]
        );
    }

    #[test]
    fn interpolation_blends_towards_the_next_frame() {
        let json = br#"{"animation":{"frametime":4,"interpolate":true}}"#;
        let animation = build(&atlas(), "t", &strip(2), json).unwrap();
        let mut animator = Animator::new(vec![animation]);
        let seen: Vec<u8> = colours(&mut animator, 4).into_iter().flatten().collect();
        assert_eq!(seen, [2, 5, 7, 10]);
    }

    #[test]
    fn rejects_bad_input() {
        let a = atlas();
        assert!(build(&a, "t", &strip(3), b"not json").is_none());
        assert!(build(&a, "t", &strip(3), b"{}").is_none());
        assert!(build(&a, "missing", &strip(3), br#"{"animation":{}}"#).is_none());
        assert!(build(&a, "t", &strip(1), br#"{"animation":{}}"#).is_none());
        let odd = Image {
            width: 2,
            height: 3,
            rgba: vec![0; 24],
        };
        assert!(build(&a, "t", &odd, br#"{"animation":{}}"#).is_none());
        assert!(build(&a, "t", &strip(3), br#"{"animation":{"frames":[7,8]}}"#).is_none());
    }

    #[test]
    fn scales_large_frames_down_like_the_atlas() {
        let big = Image {
            width: 4,
            height: 8,
            rgba: (0..4 * 8 * 4).map(|i| (i / 16) as u8).collect(),
        };
        let frame = scaled_frame(&big, 1, 2);
        assert_eq!(frame.len(), 16);
        assert_eq!(frame[0], 4);
        assert_eq!(frame[(2 + 1) * 4], 6);
    }

    #[test]
    fn frametime_defaults_to_one_tick() {
        let json = br#"{"animation":{"frametime":"fast"}}"#;
        let animation = build(&atlas(), "t", &strip(3), json).unwrap();
        assert_eq!(animation.sequence, [(0, 1), (1, 1), (2, 1)]);
    }

    #[test]
    fn clock_runs_whole_ticks_at_twenty_per_second() {
        let json = br#"{"animation":{}}"#;
        let animation = build(&atlas(), "t", &strip(3), json).unwrap();
        let mut animator = Animator::new(vec![animation]);
        let advance = |animator: &mut Animator, seconds: f64| {
            let mut n = 0;
            animator.advance(seconds, true, |_| n += 1);
            n
        };
        assert_eq!(advance(&mut animator, 0.03), 0);
        assert_eq!(advance(&mut animator, 0.03), 1);
        assert_eq!(advance(&mut animator, 0.1), 2);
        assert_eq!(advance(&mut animator, 0.0), 0);
    }

    #[test]
    fn a_tick_goes_out_over_the_frames_before_the_next_one() {
        let animation = build(&atlas(), "t", &strip(3), br#"{"animation":{}}"#).unwrap();
        let mut animator = Animator::new(vec![animation; 20]);
        let frame = |animator: &mut Animator, seconds: f64| {
            let mut seen = Vec::new();
            animator.advance_spread(seconds, true, |u| seen.push(u.rgba[0]));
            seen
        };
        assert!(frame(&mut animator, 0.049).is_empty());
        let frames: Vec<_> = (0..49).map(|_| frame(&mut animator, 0.001)).collect();
        assert!(frames.iter().all(|seen| seen.len() <= 1));
        assert_eq!(
            frames.concat(),
            [10; 20],
            "every tile shows the new frame once"
        );
        // A slow game still gets all of them.
        assert_eq!(frame(&mut animator, 0.05), [20; 20]);
    }

    #[test]
    fn blended_frames_round_down_like_before() {
        let all: Vec<u8> = (0..=255).collect();
        for time in [1, 2, 3, 7, 20, 300] {
            for ratio in [0, 1, time / 2, time] {
                for to in [0u8, 1, 77, 128, 254, 255] {
                    let mut out = [0; 256];
                    blend_frames(&all, &[to; 256], ratio, time, &mut out);
                    for (&from, &got) in all.iter().zip(&out) {
                        let want =
                            (u32::from(from) * (time - ratio) + u32::from(to) * ratio) / time;
                        assert_eq!(u32::from(got), want);
                    }
                }
            }
        }
    }

    #[test]
    fn clock_caps_the_backlog() {
        let json = br#"{"animation":{}}"#;
        let animation = build(&atlas(), "t", &strip(3), json).unwrap();
        let mut animator = Animator::new(vec![animation]);
        let mut n = 0;
        animator.advance(10.0, true, |_| n += 1);
        assert_eq!(n, MAX_BACKLOG_TICKS as usize);
    }

    #[test]
    fn only_fire_water_and_lava_move_when_the_rest_is_switched_off() {
        let json = br#"{"animation":{}}"#;
        let animation = build(&atlas(), "t", &strip(3), json).unwrap();
        let updates = |name: &str, all: bool| {
            let mut named = animation.clone();
            named.name = name.to_owned();
            let mut n = 0;
            Animator::new(vec![named]).advance(0.05, all, |_| n += 1);
            n
        };
        for name in [
            "fire_layer_0",
            "fire_layer_1",
            "water_still",
            "water_flow",
            "lava_still",
            "lava_flow",
        ] {
            assert_eq!(updates(name, false), 1, "{name}");
        }
        for name in ["portal", "sea_lantern", "prismarine_rough"] {
            assert_eq!(updates(name, false), 0, "{name}");
            assert_eq!(updates(name, true), 1, "{name}");
        }
    }
}
