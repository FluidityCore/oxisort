//! The part of XPath that RimWorld patches use, evaluated over the mods'
//! definition files so a patch can be checked before the game runs. Syntax
//! outside that part is reported as unsupported rather than guessed at.

use roxmltree::Node;

/// What a step selects among a node's children.
#[derive(Debug, Clone, PartialEq)]
enum Test {
    Name(String),
    Any,
    Text,
    Attribute(String),
    Parent,
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Child(String),
    Attribute(String),
    Text,
}

#[derive(Debug, Clone, PartialEq)]
enum Predicate {
    Position(usize),
    Exists(Value),
    Equals(Value, String, bool),
    Contains(Value, String),
    Not(Box<Predicate>),
    And(Vec<Predicate>),
    Or(Vec<Predicate>),
}

#[derive(Debug, Clone, PartialEq)]
struct Step {
    descendant: bool,
    test: Test,
    predicates: Vec<Predicate>,
}

/// Why a path can't be evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathError {
    Invalid(String),
    Unsupported(String),
}

/// A parsed path, ready to evaluate against many documents.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    steps: Vec<Step>,
}

impl Path {
    pub fn parse(text: &str) -> Result<Path, PathError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(PathError::Invalid("the path is empty".into()));
        }
        if text.contains('|') {
            return Err(PathError::Unsupported("unions with |".into()));
        }
        let mut steps = Vec::new();
        for (descendant, raw) in split_steps(text)? {
            steps.push(parse_step(descendant, raw)?);
        }
        Ok(Path { steps })
    }

    /// How many nodes the path selects in the document under `root`.
    pub fn count(&self, root: Node) -> usize {
        let mut current = vec![root];
        for step in &self.steps {
            current = apply(step, &current);
            if current.is_empty() {
                return 0;
            }
        }
        current.len()
    }
}

/// Splits on `/` outside quotes and brackets; each step says if `//` led to it.
fn split_steps(text: &str) -> Result<Vec<(bool, &str)>, PathError> {
    let mut steps = Vec::new();
    let (mut depth, mut quote, mut start, mut descendant) = (0usize, None, 0, false);
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '[') => depth += 1,
            (None, ']') => depth = depth.saturating_sub(1),
            (None, '/') if depth == 0 => {
                push_step(&mut steps, &text[start..i], descendant)?;
                descendant = bytes.get(i + 1) == Some(&b'/');
                i += usize::from(descendant);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if quote.is_some() || depth != 0 {
        return Err(PathError::Invalid("unbalanced quotes or brackets".into()));
    }
    push_step(&mut steps, &text[start..], descendant)?;
    Ok(steps)
}

fn push_step<'a>(
    steps: &mut Vec<(bool, &'a str)>,
    raw: &'a str,
    descendant: bool,
) -> Result<(), PathError> {
    if raw.trim().is_empty() {
        // A leading `/` (or `//`) has nothing before it; elsewhere it's a mistake.
        return if steps.is_empty() && !descendant {
            Ok(())
        } else {
            Err(PathError::Invalid("an empty step".into()))
        };
    }
    steps.push((descendant, raw.trim()));
    Ok(())
}

fn parse_step(descendant: bool, raw: &str) -> Result<Step, PathError> {
    let (name, predicates) = match raw.find('[') {
        Some(at) => (&raw[..at], &raw[at..]),
        None => (raw, ""),
    };
    let test = parse_test(name.trim())?;
    let predicates = split_predicates(predicates)?
        .into_iter()
        .map(parse_predicate)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Step {
        descendant,
        test,
        predicates,
    })
}

fn parse_test(name: &str) -> Result<Test, PathError> {
    match name {
        "*" => Ok(Test::Any),
        "text()" => Ok(Test::Text),
        ".." => Ok(Test::Parent),
        _ if name.starts_with('@') => Ok(Test::Attribute(name[1..].to_string())),
        _ if name.contains("::") || name.contains('(') || name == "." => {
            Err(PathError::Unsupported(format!("the step {name}")))
        }
        _ if is_name(name) => Ok(Test::Name(name.to_string())),
        _ => Err(PathError::Invalid(format!("the step {name}"))),
    }
}

fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
}

/// Splits `[a][b]` into `a` and `b`, honoring nested brackets and quotes.
fn split_predicates(text: &str) -> Result<Vec<&str>, PathError> {
    let mut parts = Vec::new();
    let (mut depth, mut quote, mut start) = (0usize, None, 0);
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '[') => {
                if depth == 0 {
                    start = i + 1;
                }
                depth += 1;
            }
            (None, ']') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    parts.push(text[start..i].trim());
                }
            }
            (None, _) if depth == 0 && !c.is_whitespace() => {
                return Err(PathError::Invalid(format!("text after a step: {text}")));
            }
            _ => {}
        }
    }
    Ok(parts)
}

fn parse_predicate(text: &str) -> Result<Predicate, PathError> {
    if let Some(parts) = split_keyword(text, " or ") {
        return parts
            .into_iter()
            .map(parse_predicate)
            .collect::<Result<_, _>>()
            .map(Predicate::Or);
    }
    if let Some(parts) = split_keyword(text, " and ") {
        return parts
            .into_iter()
            .map(parse_predicate)
            .collect::<Result<_, _>>()
            .map(Predicate::And);
    }
    if let Some(inner) = call_args(text, "not") {
        return parse_predicate(inner).map(|inner| Predicate::Not(Box::new(inner)));
    }
    if let Some(inner) = call_args(text, "contains") {
        return parse_contains(inner);
    }
    if let Ok(position) = text.parse::<usize>() {
        return Ok(Predicate::Position(position));
    }
    parse_comparison(text)
}

/// Splits on `keyword` outside quotes and parentheses, or `None` if it isn't there.
fn split_keyword<'a>(text: &'a str, keyword: &str) -> Option<Vec<&'a str>> {
    let mut parts = Vec::new();
    let (mut depth, mut quote, mut start) = (0usize, None, 0);
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth = depth.saturating_sub(1),
            (None, _) if depth == 0 && text[i..].starts_with(keyword) && i >= start => {
                parts.push(text[start..i].trim());
                start = i + keyword.len();
            }
            _ => {}
        }
    }
    (!parts.is_empty()).then(|| {
        parts.push(text[start..].trim());
        parts
    })
}

/// The arguments of `name(...)` when `text` is exactly that call.
fn call_args<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(name)?.trim_start().strip_prefix('(')?;
    rest.strip_suffix(')')
}

fn parse_contains(args: &str) -> Result<Predicate, PathError> {
    let (value, literal) = args
        .split_once(',')
        .ok_or_else(|| PathError::Invalid(format!("contains({args})")))?;
    Ok(Predicate::Contains(
        parse_value(value.trim())?,
        parse_literal(literal.trim())?,
    ))
}

fn parse_comparison(text: &str) -> Result<Predicate, PathError> {
    let (left, right, equal) = match text.split_once("!=") {
        Some((left, right)) => (left, Some(right), false),
        None => match text.split_once('=') {
            Some((left, right)) => (left, Some(right), true),
            None => (text, None, true),
        },
    };
    let value = parse_value(left.trim())?;
    match right {
        Some(right) => Ok(Predicate::Equals(
            value,
            parse_literal(right.trim())?,
            equal,
        )),
        None => Ok(Predicate::Exists(value)),
    }
}

fn parse_value(text: &str) -> Result<Value, PathError> {
    match text {
        "text()" | "." => Ok(Value::Text),
        _ if text.starts_with('@') && is_name(&text[1..]) => Ok(Value::Attribute(text[1..].into())),
        _ if is_name(text) => Ok(Value::Child(text.into())),
        _ => Err(PathError::Unsupported(format!("the condition {text}"))),
    }
}

fn parse_literal(text: &str) -> Result<String, PathError> {
    let quoted = (text.starts_with('"') && text.ends_with('"'))
        || (text.starts_with('\'') && text.ends_with('\''));
    if quoted && text.len() >= 2 {
        Ok(text[1..text.len() - 1].to_string())
    } else if text.parse::<f64>().is_ok() {
        Ok(text.to_string())
    } else {
        Err(PathError::Unsupported(format!("the value {text}")))
    }
}

fn apply<'a, 'i>(step: &Step, context: &[Node<'a, 'i>]) -> Vec<Node<'a, 'i>> {
    let mut found = Vec::new();
    for node in context {
        let candidates = candidates(step, *node);
        let kept = filter(&step.predicates, candidates);
        for node in kept {
            if !found.contains(&node) {
                found.push(node);
            }
        }
    }
    found
}

fn candidates<'a, 'i>(step: &Step, node: Node<'a, 'i>) -> Vec<Node<'a, 'i>> {
    if step.test == Test::Parent {
        return node.parent().into_iter().collect();
    }
    if let Test::Attribute(name) = &step.test {
        // An attribute isn't a node here: a matching element stands for it.
        return node
            .has_attribute(name.as_str())
            .then_some(node)
            .into_iter()
            .collect();
    }
    let pool: Vec<Node> = if step.descendant {
        node.descendants().skip(1).collect()
    } else {
        node.children().collect()
    };
    pool.into_iter()
        .filter(|child| matches_test(&step.test, *child))
        .collect()
}

fn matches_test(test: &Test, node: Node) -> bool {
    match test {
        Test::Name(name) => node.is_element() && node.tag_name().name() == name,
        Test::Any => node.is_element(),
        Test::Text => node.is_text(),
        Test::Attribute(_) | Test::Parent => false,
    }
}

fn filter<'a, 'i>(predicates: &[Predicate], mut nodes: Vec<Node<'a, 'i>>) -> Vec<Node<'a, 'i>> {
    for predicate in predicates {
        nodes = nodes
            .iter()
            .enumerate()
            .filter(|(index, node)| holds(predicate, **node, index + 1))
            .map(|(_, node)| *node)
            .collect();
    }
    nodes
}

fn holds(predicate: &Predicate, node: Node, position: usize) -> bool {
    match predicate {
        Predicate::Position(wanted) => position == *wanted,
        Predicate::Exists(value) => !values(value, node).is_empty(),
        Predicate::Equals(value, literal, equal) => values(value, node)
            .iter()
            .any(|text| (text.trim() == literal) == *equal),
        Predicate::Contains(value, literal) => values(value, node)
            .iter()
            .any(|text| text.contains(literal.as_str())),
        Predicate::Not(inner) => !holds(inner, node, position),
        Predicate::And(all) => all.iter().all(|inner| holds(inner, node, position)),
        Predicate::Or(any) => any.iter().any(|inner| holds(inner, node, position)),
    }
}

fn values(value: &Value, node: Node) -> Vec<String> {
    match value {
        Value::Text => vec![text_of(node)],
        Value::Attribute(name) => node
            .attribute(name.as_str())
            .map(String::from)
            .into_iter()
            .collect(),
        Value::Child(name) => node
            .children()
            .filter(|child| child.is_element() && child.tag_name().name() == name)
            .map(text_of)
            .collect(),
    }
}

fn text_of(node: Node) -> String {
    node.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect()
}

#[cfg(test)]
#[path = "xpath_tests.rs"]
mod tests;
