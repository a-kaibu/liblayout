use crate::{Canvas, limits};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashSet},
    rc::Rc,
};

pub type Props = BTreeMap<String, String>;
pub type Keys = BTreeMap<u32, Props>;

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
    pub work: limits::Work,
}

impl Document {
    pub fn parse(source: &str, canvas: Canvas) -> Result<Self> {
        let s = limits::check_source(source)?;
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
            // Stable order preserves the last declaration within each specificity.
            sheet.rules.sort_by_key(|rule| rule.kind);
            sheet.element(root.context("missing root")?, 0, &mut 0)?
        };
        let mut validation = Validation::default();
        root.validate("root", 0, &mut validation)?;
        let mut inputs = validation.inputs;
        let videos = inputs.len();
        ensure!(videos > 0, "scene needs at least one video");
        inputs.extend(validation.text);
        ensure!(
            inputs.len() <= limits::LAYERS,
            "maximum {} layers",
            limits::LAYERS
        );
        Ok(Self {
            root,
            keys: sheet.keys,
            inputs,
            videos,
            work: validation.work,
        })
    }
}

#[derive(Default)]
struct Validation {
    names: HashSet<String>,
    inputs: Vec<String>,
    text: Vec<String>,
    work: limits::Work,
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}

impl Node {
    fn validate(&mut self, path: &str, depth: usize, state: &mut Validation) -> Result<()> {
        if self.location.is_empty() {
            self.location = path.to_owned();
        }
        let loc = &self.location;
        state
            .work
            .record(self, depth)
            .with_context(|| loc.clone())?;
        for time in [&self.start, &self.stop, &self.seek].into_iter().flatten() {
            ensure!(
                time.len() <= limits::TIME_BYTES,
                "{loc}: invalid timestamp length"
            );
        }
        if let Some(name) = &self.input {
            ensure!(
                name.len() <= 64 && identifier(name),
                "{loc}: invalid input name"
            );
            ensure!(
                state.names.insert(name.clone()),
                "{loc}: duplicate input {name}"
            );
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
                state.text.push(name.clone());
            } else {
                state.inputs.push(name.clone());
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
            n.validate(&format!("{path}.children[{i}]"), depth + 1, state)?;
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

fn declarations(s: &str) -> Result<(Props, usize)> {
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
            props.len() < limits::DECLARATIONS
                && key.len() <= limits::KEY_BYTES
                && value.len() <= limits::VALUE_BYTES,
            "declaration limit"
        );
        props.insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
    }
    let cost = limits::props(&props)?;
    Ok((props, cost))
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Specificity {
    Universal,
    Tag,
    Class,
    Id,
}

struct Rule {
    kind: Specificity,
    ident: String,
    props: Rc<Props>,
    cost: usize,
}

#[derive(Default)]
struct Sheet {
    expanded: usize,
    rules: Vec<Rule>,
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
                    ensure!(keys.len() < 64, "{head}: too many keyframes");
                    ensure!(
                        keys.insert(pct, declarations(decls)?.0).is_none(),
                        "{head}: duplicate keyframe at {pct}%"
                    );
                }
                ensure!(
                    keys.contains_key(&0) && keys.contains_key(&100),
                    "{head}: need unique keyframes from 0% to 100%"
                );
                ensure!(
                    self.keys.insert(name.trim().into(), keys).is_none(),
                    "duplicate {head}"
                );
            } else {
                let (props, cost) = declarations(body).with_context(|| head.to_owned())?;
                let props = Rc::new(props);
                for selector in head.split(',').map(str::trim) {
                    use Specificity::*;
                    let (kind, ident) = if selector == "*" {
                        (Universal, selector)
                    } else if let Some(class) = selector.strip_prefix('.') {
                        (Class, class)
                    } else if let Some(id) = selector.strip_prefix('#') {
                        (Id, id)
                    } else {
                        (Tag, selector)
                    };
                    ensure!(
                        kind == Universal || identifier(ident),
                        "unsupported selector {selector:?}"
                    );
                    ensure!(self.rules.len() < 512, "too many selectors");
                    self.expanded += cost;
                    ensure!(
                        self.expanded <= limits::DOC_BYTES && selector.len() <= 65,
                        "selector expansion limit"
                    );
                    self.rules.push(Rule {
                        kind,
                        ident: ident.into(),
                        props: props.clone(),
                        cost,
                    });
                }
            }
        }
        Ok(())
    }

    fn element(&self, n: roxmltree::Node, depth: usize, budget: &mut usize) -> Result<Node> {
        *budget += 1;
        // Bound recursion while constructing the tree, before common validation.
        limits::check_tree(depth, *budget)?;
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
        let classes = n.attribute("class").unwrap_or_default();
        let mut work = 0;
        for rule in &self.rules {
            let matches = match rule.kind {
                Specificity::Universal => true,
                Specificity::Class => classes.split_whitespace().any(|s| s == rule.ident),
                Specificity::Id => n.attribute("id") == Some(&rule.ident),
                Specificity::Tag => rule.ident == tag,
            };
            if matches {
                work += rule.cost;
                ensure!(work <= 16384, "{location}: too many matching rules");
                style.extend(rule.props.as_ref().clone());
            }
        }
        if let Some(inline) = n.attribute("style") {
            style.extend(declarations(inline).with_context(|| location.clone())?.0);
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
