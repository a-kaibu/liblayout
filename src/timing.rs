use crate::document::{Document, Keys, Node, Props};
use crate::time_math::{Time, UnitError, decimal_scale};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{borrow::Cow, str::SplitWhitespace};

impl Time {
    pub fn parse(raw: &str, fps: (u32, u32)) -> Result<Self> {
        ensure!(
            raw.len() <= crate::limits::TIME_BYTES
                && raw
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b"fsm./".contains(&b)),
            "invalid time"
        );
        if let Some(n) = raw.strip_suffix('f') {
            let n: u32 = n.parse()?;
            return Self::from_frame(n, fps).context("frame index out of range");
        }
        let millis = raw.ends_with("ms");
        let n = raw
            .strip_suffix("ms")
            .or_else(|| raw.strip_suffix('s'))
            .unwrap_or(raw);
        let (num, den) = if let Some((a, b)) = n.split_once('/') {
            (a.parse::<i64>()?, b.parse::<i64>()?)
        } else if let Some((a, b)) = n.split_once('.') {
            let scale = decimal_scale(b.len()).context("use up to six decimal places")?;
            (format!("{a}{b}").parse()?, scale)
        } else {
            (n.parse()?, 1)
        };
        match Self::from_units(num, den, millis) {
            Ok(t) => Ok(t),
            Err(UnitError::Invalid) => bail!("invalid time {raw}"),
            Err(UnitError::BeyondDay) => bail!("timestamp exceeds one day"),
        }
    }
    pub fn as_json(self) -> Value {
        json!(format!("{}/{}", self.0, self.1))
    }
}

pub struct Step {
    pub progress: u32,
    pub pts: Value,
    pub easing: Value,
}

fn easing(s: &str) -> Result<Value> {
    match s {
        "linear" | "ease" | "ease-in" | "ease-out" | "ease-in-out" => Ok(json!(s)),
        _ => {
            let body = s
                .strip_prefix("cubic-bezier(")
                .and_then(|x| x.strip_suffix(')'))
                .context("invalid easing")?;
            let p = body
                .split(',')
                .map(|n| n.trim().parse::<f64>())
                .collect::<Result<Vec<_>, _>>()?;
            ensure!(
                p.len() == 4 && p.iter().all(|n| (0.0..=1.0).contains(n)),
                "invalid cubic-bezier"
            );
            Ok(json!(p))
        }
    }
}

impl Node {
    // Write the source timestamps and report whether this video starts at zero.
    pub fn write_times(&self, name: &str, fps: (u32, u32), input: &mut Value) -> Result<bool> {
        let parse =
            |v: &str| Time::parse(v, fps).with_context(|| format!("{name}: invalid time {v}"));
        let start = if let Some(raw) = &self.start {
            let time = parse(raw)?;
            input["start_pts"] = time.as_json();
            time
        } else {
            Time(0, 1)
        };
        if let Some(stop) = &self.stop {
            let end = parse(stop)?;
            ensure!(start.before(end), "{name}: stop must be later than start");
            input["stop_pts"] = end.as_json();
        }
        if let Some(seek) = &self.seek {
            input["seek_pts"] = parse(seek)?.as_json();
        }
        Ok(self.text.is_none() && start.0 == 0)
    }
}

struct Clock {
    offsets: Vec<u32>,
    duration: Time,
    easing: Value,
}

impl Clock {
    fn parse(keys: &Keys, mut tokens: SplitWhitespace<'_>, fps: (u32, u32)) -> Result<Self> {
        let duration = Time::parse(tokens.next().context("animation duration missing")?, fps)?;
        ensure!(duration.0 > 0, "expected positive duration");
        let rest = tokens.collect::<String>();
        let easing = easing(if rest.is_empty() { "ease" } else { &rest })?;
        for k in keys.values().flat_map(Props::keys) {
            ensure!(
                matches!(
                    k.as_str(),
                    "grid-template-columns"
                        | "grid-template-rows"
                        | "gap"
                        | "padding"
                        | "width"
                        | "height"
                        | "flex-grow"
                        | "transform"
                        | "opacity"
                        | "left"
                        | "top"
                ),
                "unsupported animated property {k}"
            );
        }
        Ok(Self {
            offsets: keys.keys().copied().collect(),
            duration,
            easing,
        })
    }

    fn matches(&self, other: &Self) -> bool {
        self.offsets == other.offsets
            && self.easing == other.easing
            && !self.duration.before(other.duration)
            && !other.duration.before(self.duration)
    }
}

// Rectangles of siblings depend on one another. Recompute the full tree at
// shared stops, then let the compositor interpolate the resulting edges.
impl Document {
    fn animation<'a>(&self, raw: &'a str) -> Result<(&Keys, SplitWhitespace<'a>)> {
        let mut tokens = raw.split_whitespace();
        let name = tokens.next().context("missing animation name")?;
        let keys = self
            .keys
            .get(name)
            .with_context(|| format!("unknown animation {name}"))?;
        Ok((keys, tokens))
    }

    fn visit_clock(&self, n: &Node, fps: (u32, u32), clock: &mut Option<Clock>) -> Result<()> {
        if let Some(raw) = n.style.get("animation") {
            let next = self
                .animation(raw)
                .and_then(|(keys, tokens)| Clock::parse(keys, tokens, fps))
                .with_context(|| n.location.clone())?;
            if let Some(first) = clock {
                ensure!(
                    first.matches(&next),
                    "{}: animations must share duration, easing and keyframe offsets",
                    n.location
                );
            } else {
                *clock = Some(next);
            }
        }
        for child in &n.children {
            self.visit_clock(child, fps, clock)?;
        }
        Ok(())
    }

    pub fn steps(&self, fps: (u32, u32)) -> Result<Vec<Step>> {
        let mut clock = None;
        self.visit_clock(&self.root, fps, &mut clock)?;
        let Some(clock) = clock else {
            return Ok(vec![Step {
                progress: 0,
                pts: json!(0),
                easing: Value::Null,
            }]);
        };
        clock
            .offsets
            .into_iter()
            .map(|progress| {
                Ok(Step {
                    progress,
                    pts: clock
                        .duration
                        .at_percent(progress)
                        .context("invalid keyframe time")?
                        .as_json(),
                    easing: clock.easing.clone(),
                })
            })
            .collect()
    }

    pub fn properties<'a>(&self, n: &'a Node, k: u32) -> Result<Cow<'a, Props>> {
        let Some(raw) = n.style.get("animation") else {
            return Ok(Cow::Borrowed(&n.style));
        };
        let (keys, _) = self.animation(raw)?;
        let mut props = n.style.clone();
        props.remove("animation");
        props.extend(keys.get(&k).context("keyframe not found")?.clone());
        Ok(Cow::Owned(props))
    }
}

pub fn track(steps: &[Step], values: impl Iterator<Item = Value>) -> Value {
    let values: Vec<_> = values.collect();
    if let [first, rest @ ..] = values.as_slice()
        && rest.iter().all(|v| v == first)
    {
        return first.clone();
    }
    Value::Array(
        values
            .into_iter()
            .zip(steps)
            .enumerate()
            .map(|(i, (value, step))| {
                let mut k = json!({"pts":step.pts,"value":value});
                if i + 1 < steps.len() {
                    k["easing"] = step.easing.clone();
                }
                k
            })
            .collect(),
    )
}
