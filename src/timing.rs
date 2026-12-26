use crate::document::{Document, Node, Props};
use crate::time_math::{Time, UnitError, decimal_scale};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

impl Time {
    pub fn parse(raw: &str, fps: (u32, u32)) -> Result<Self> {
        ensure!(
            raw.len() <= 32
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
                p.len() == 4
                    && p.iter().all(|n| (0.0..=1.0).contains(n))
                    && (0.0..=1.0).contains(&p[0])
                    && (0.0..=1.0).contains(&p[2]),
                "invalid cubic-bezier"
            );
            Ok(json!(p))
        }
    }
}

// Rectangles of siblings depend on one another. Recompute the full tree at
// shared stops, then let the compositor interpolate the resulting edges.
impl Document {
    pub fn steps(&self, fps: (u32, u32)) -> Result<Vec<Step>> {
        fn visit(
            doc: &Document,
            n: &Node,
            clock: &mut Option<(Vec<u32>, Time, Value)>,
            fps: (u32, u32),
        ) -> Result<()> {
            if let Some(anim) = n.style.get("animation") {
                let mut tokens = anim.split_whitespace();
                let name = tokens.next().context("missing animation name")?;
                let keys = doc
                    .keys
                    .get(name)
                    .with_context(|| format!("{}: unknown animation {name}", n.location))?;
                let duration =
                    Time::parse(tokens.next().context("animation duration missing")?, fps)?;
                ensure!(duration.0 > 0, "expected positive duration");
                let rest = tokens.collect::<String>();
                let curve = easing(if rest.is_empty() { "ease" } else { &rest })?;
                let offsets = keys.iter().map(|k| k.0).collect::<Vec<_>>();
                for (_, props) in keys {
                    for k in props.keys() {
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
                            "{}: unsupported animated property {k}",
                            n.location
                        );
                    }
                }
                if let Some((os, d, e)) = clock {
                    ensure!(
                        os == &offsets
                            && !d.before(duration)
                            && !duration.before(*d)
                            && *e == curve,
                        "{}: animations must share duration, easing and keyframe offsets",
                        n.location
                    );
                } else {
                    *clock = Some((offsets, duration, curve));
                }
            }
            for child in &n.children {
                visit(doc, child, clock, fps)?;
            }
            Ok(())
        }
        let mut clock = None;
        visit(self, &self.root, &mut clock, fps)?;
        let Some((offsets, d, curve)) = clock else {
            return Ok(vec![Step {
                progress: 0,
                pts: json!(0),
                easing: Value::Null,
            }]);
        };
        offsets
            .into_iter()
            .map(|pct| {
                Ok(Step {
                    progress: pct,
                    pts: d
                        .at_percent(pct)
                        .context("invalid keyframe time")?
                        .as_json(),
                    easing: curve.clone(),
                })
            })
            .collect()
    }

    pub fn properties(&self, n: &Node, k: u32) -> Result<Props> {
        let mut props = n.style.clone();
        if let Some(anim) = props.remove("animation") {
            let Some((_, values)) = self.keys[anim.split_whitespace().next().unwrap()]
                .iter()
                .find(|v| v.0 == k)
            else {
                bail!("keyframe not found")
            };
            props.extend(values.clone());
        }
        Ok(props)
    }
}

pub fn track(steps: &[Step], values: Vec<Value>) -> Value {
    if values.iter().all(|v| v == &values[0]) {
        return values[0].clone();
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
