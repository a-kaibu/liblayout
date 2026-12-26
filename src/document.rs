use crate::{Canvas, limits};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

pub type Props = BTreeMap<String, String>;
pub type Keys = Vec<(u32, Props)>;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Node {
    pub input: Option<String>,
    pub text: Option<String>,
    pub style: Props,
    pub children: Vec<Node>,
    pub start: Option<String>,
    pub stop: Option<String>,
    pub seek: Option<String>,
    #[serde(skip)]
    pub location: String,
}

pub struct Document {
    pub root: Node,
    pub keys: BTreeMap<String, Keys>,
    pub inputs: Vec<String>,
    pub videos: usize,
}

impl Document {
    pub fn parse(source: &str, canvas: Canvas) -> Result<Self> {
        ensure!(source.len() <= 1_048_576, "scene exceeds 1 MiB");
        let s = source.trim_start_matches('\u{feff}').trim();
        limits::check_source(s)?;
        let mut sheet = Sheet::default();
        let mut root = if s.starts_with('{') {
            serde_json::from_str(s).context("invalid scene JSON")?
        } else {
            let wrapped = format!("<layout-document>{s}</layout-document>");
            let doc = roxmltree::Document::parse_with_options(
                &wrapped,
                roxmltree::ParsingOptions {
                    nodes_limit: 1024,
                    allow_dtd: false,
                    ..Default::default()
                },
            )
            .context("expected a well-formed HTML fragment with quoted attributes")?;
            let mut root = None;
            for node in doc.root_element().children().filter(|n| !n.is_comment()) {
                if node.is_text() && node.text().unwrap_or("").trim().is_empty() {
                    continue;
                }
                if node.has_tag_name("style") {
                    ensure!(
                        node.attributes().len() == 0 && node.first_element_child().is_none(),
                        "invalid <style>"
                    );
                    let css = strip_comments(node.text().unwrap_or(""))?;
                    sheet.parse(&css, canvas, 0)?;
                } else {
                    ensure!(
                        node.is_element() && root.is_none(),
                        "expected one root element"
                    );
                    root = Some(node);
                }
            }
            sheet.element(root.context("missing root")?, 0, &mut 0)?
        };
        let mut names = HashSet::new();
        let mut video = Vec::new();
        let mut text = Vec::new();
        root.validate("root", 0, &mut names, &mut video, &mut text, &mut 0)?;
        let videos = video.len();
        ensure!(videos > 0, "scene needs at least one video");
        video.extend(text);
        ensure!(video.len() <= limits::LAYERS, "maximum 64 layers");
        Ok(Self {
            root,
            keys: sheet.keys,
            inputs: video,
            videos,
        })
    }
}

impl Node {
    fn validate(
        &mut self,
        path: &str,
        depth: usize,
        names: &mut HashSet<String>,
        video: &mut Vec<String>,
        text: &mut Vec<String>,
        count: &mut usize,
    ) -> Result<()> {
        *count += 1;
        ensure!(
            depth < limits::DEPTH && *count <= 256,
            "scene exceeds 12 levels or 256 nodes"
        );
        if self.location.is_empty() {
            self.location = path.to_owned();
        }
        let loc = &self.location;
        limits::props(&self.style).with_context(|| loc.clone())?;
        for time in [&self.start, &self.stop, &self.seek].into_iter().flatten() {
            ensure!(time.len() <= 32, "{loc}: invalid timestamp length");
        }
        if let Some(name) = &self.input {
            ensure!(
                !name.is_empty()
                    && name.len() <= 64
                    && name
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c)),
                "{loc}: invalid input name"
            );
            ensure!(names.insert(name.clone()), "{loc}: duplicate input {name}");
            ensure!(
                self.children.is_empty(),
                "{loc}: a layer cannot have children"
            );
            if let Some(t) = &self.text {
                ensure!(
                    !t.trim().is_empty() && t.len() <= 4096 && !t.contains('\0'),
                    "{loc}: expected 1..4096 bytes of text"
                );
                ensure!(self.seek.is_none(), "{loc}: seek requires video");
                text.push(name.clone());
            } else {
                video.push(name.clone());
            }
        } else {
            ensure!(
                self.text.is_none() && !self.children.is_empty(),
                "{loc}: expected children or an input"
            );
            ensure!(
                self.start.is_none() && self.stop.is_none() && self.seek.is_none(),
                "{loc}: time attributes require a layer"
            );
        }
        for (i, n) in self.children.iter_mut().enumerate() {
            n.validate(
                &format!("{path}.children[{i}]"),
                depth + 1,
                names,
                video,
                text,
                count,
            )?;
        }
        Ok(())
    }
}

fn strip_comments(mut s: &str) -> Result<String> {
    let mut out = String::new();
    while let Some((a, b)) = s.split_once("/*") {
        out.push_str(a);
        out.push(' ');
        s = b.split_once("*/").context("unclosed CSS comment")?.1;
    }
    out.push_str(s);
    Ok(out)
}

fn declarations(s: &str) -> Result<Props> {
    let mut props = Props::new();
    for item in s.split(';').map(str::trim).filter(|x| !x.is_empty()) {
        let (key, value) = item
            .split_once(':')
            .with_context(|| format!("invalid declaration {item:?}"))?;
        ensure!(
            !value.trim().is_empty() && !value.contains(['{', '}']),
            "invalid value for {key}"
        );
        ensure!(
            props.len() < 48 && key.len() <= 64 && value.len() <= 2048,
            "declaration limit"
        );
        props.insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
    }
    limits::props(&props)?;
    Ok(props)
}

fn blocks(mut s: &str) -> Result<Vec<(&str, &str)>> {
    let mut out = Vec::new();
    while !s.trim().is_empty() {
        let (head, body) = s.split_once('{').context("expected CSS block")?;
        let mut level = 1;
        let end = body
            .char_indices()
            .find_map(|(i, c)| {
                match c {
                    '{' => level += 1,
                    '}' => level -= 1,
                    _ => {}
                }
                (level == 0).then_some(i)
            })
            .context("unclosed CSS block")?;
        ensure!(out.len() < 512 && head.len() <= 1024, "CSS block limit");
        out.push((head.trim(), &body[..end]));
        s = &body[end + 1..];
    }
    Ok(out)
}

#[derive(Default)]
struct Sheet {
    expanded: usize,
    rules: Vec<(String, Props)>,
    keys: BTreeMap<String, Keys>,
}

impl Sheet {
    fn parse(&mut self, css: &str, c: Canvas, depth: usize) -> Result<()> {
        ensure!(depth < 4, "too many nested media rules");
        for (head, body) in blocks(css)? {
            if let Some(query) = head.strip_prefix("@media") {
                let applies = match query.split_whitespace().collect::<String>().as_str() {
                    "(orientation:portrait)" => c.height >= c.width,
                    "(orientation:landscape)" => c.width > c.height,
                    _ => bail!("unsupported media query {head}"),
                };
                if applies {
                    self.parse(body, c, depth + 1)?;
                }
            } else if let Some(name) = head.strip_prefix("@keyframes ") {
                ensure!(self.keys.len() < 32 && name.len() <= 64, "animation limit");
                let mut keys = Keys::new();
                for (k, decls) in blocks(body)? {
                    let pct = match k {
                        "from" => 0,
                        "to" => 100,
                        _ => k
                            .strip_suffix('%')
                            .context("expected keyframe percentage")?
                            .parse()?,
                    };
                    ensure!(pct <= 100, "keyframe percentage out of range");
                    keys.push((pct, declarations(decls)?));
                }
                keys.sort_by_key(|k| k.0);
                ensure!(
                    (2..=64).contains(&keys.len())
                        && keys[0].0 == 0
                        && keys.last().unwrap().0 == 100
                        && keys.windows(2).all(|p| p[0].0 < p[1].0),
                    "{head}: need unique keyframes from 0% to 100%"
                );
                ensure!(
                    self.keys.insert(name.trim().into(), keys).is_none(),
                    "duplicate {head}"
                );
            } else {
                let props = declarations(body).with_context(|| head.to_owned())?;
                let cost = limits::props(&props)?;
                for selector in head.split(',').map(str::trim) {
                    let ident = selector.strip_prefix(['#', '.']).unwrap_or(selector);
                    ensure!(
                        selector == "*"
                            || (!ident.is_empty()
                                && ident
                                    .bytes()
                                    .all(|ch| ch.is_ascii_alphanumeric() || b"_-".contains(&ch))),
                        "unsupported selector {selector:?}"
                    );
                    ensure!(self.rules.len() < 512, "too many selectors");
                    self.expanded += cost;
                    ensure!(
                        self.expanded <= limits::DOC_BYTES && selector.len() <= 65,
                        "selector expansion limit"
                    );
                    self.rules.push((selector.into(), props.clone()));
                }
            }
        }
        Ok(())
    }

    fn element(&self, n: roxmltree::Node, depth: usize, budget: &mut usize) -> Result<Node> {
        *budget += 1;
        ensure!(
            depth < limits::DEPTH && *budget <= 256,
            "too many nested elements"
        );
        let tag = n.tag_name().name();
        ensure!(
            tag.len() <= 32 && n.tag_name().namespace().is_none(),
            "invalid tag"
        );
        let pos = n.document().text_pos_at(n.range().start);
        let location = format!("<{tag}> {pos}");
        let label = matches!(tag, "h1" | "h2" | "p" | "span" | "text");
        let leaf = tag == "video" || label;
        ensure!(
            leaf || matches!(tag, "div" | "section" | "main"),
            "{location}: unsupported element"
        );
        for a in n.attributes() {
            let key = a.name();
            ensure!(
                a.namespace().is_none()
                    && a.value().len() <= if key == "style" { 8192 } else { 256 },
                "{location}: invalid attribute"
            );
            ensure!(
                matches!(key, "id" | "class" | "style")
                    || leaf && matches!(key, "input" | "start" | "stop" | "seek"),
                "{location}: unexpected attribute {key}"
            );
        }
        let mut style = Props::new();
        let attr = |key: &str| n.attribute(key).map(str::to_string);
        let classes = attr("class").unwrap_or_default();
        let mut work = 0;
        for priority in 0..4 {
            for (selector, props) in &self.rules {
                let matches = match priority {
                    0 => selector == "*",
                    1 => selector == tag,
                    2 => selector
                        .strip_prefix('.')
                        .is_some_and(|s| classes.split_whitespace().any(|x| x == s)),
                    _ => selector
                        .strip_prefix('#')
                        .is_some_and(|s| n.attribute("id") == Some(s)),
                };
                if matches {
                    work += limits::props(props)?;
                    ensure!(work <= 16384, "{location}: too many matching rules");
                    style.extend(props.clone());
                }
            }
        }
        if let Some(inline) = attr("style") {
            style.extend(declarations(&inline).with_context(|| location.clone())?);
        }
        let mut children = Vec::new();
        let mut content = String::new();
        for child in n.children() {
            if child.is_element() {
                ensure!(!leaf, "{location}: layer must be a leaf");
                children.push(self.element(child, depth + 1, budget)?);
            } else if child.is_text() {
                content.push_str(child.text().unwrap_or(""));
            }
        }
        ensure!(
            label || content.trim().is_empty(),
            "{location}: put text inside <p>"
        );
        let input = if label {
            Some(
                attr("input")
                    .or_else(|| attr("id"))
                    .unwrap_or_else(|| format!("text_{}", n.range().start)),
            )
        } else if leaf {
            Some(attr("input").with_context(|| format!("{location}: missing input"))?)
        } else {
            None
        };
        Ok(Node {
            location,
            input,
            text: label.then(|| content.trim().to_owned()),
            style,
            children,
            start: attr("start"),
            stop: attr("stop"),
            seek: attr("seek"),
        })
    }
}
