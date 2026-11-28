use serde_json::Value;

/// One step of a path: an object key or an array index.
#[derive(Debug, PartialEq, Eq)]
pub enum Segment {
    Key(String),
    Index(usize),
}

/// Parses paths like `data.items[0].id` or `[0].name`.
///
/// Keys are separated by dots, array indexes go in square brackets.
/// There are no filters, wildcards, or escaping: keys cannot contain `.` or `[`.
pub fn parse(path: &str) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    for part in path.split('.') {
        parse_part(part, &mut segments)?;
    }
    Ok(segments)
}

fn parse_part(part: &str, out: &mut Vec<Segment>) -> Result<(), String> {
    let (key, mut rest) = part
        .find('[')
        .map_or((part, ""), |i| (&part[..i], &part[i..]));
    if key.is_empty() && rest.is_empty() {
        return Err("empty segment".to_owned());
    }
    if !key.is_empty() {
        out.push(Segment::Key(key.to_owned()));
    }
    while !rest.is_empty() {
        let (index, remaining) = parse_index(rest)?;
        out.push(Segment::Index(index));
        rest = remaining;
    }
    Ok(())
}

/// Reads `[n]` from the start of the text. Returns the index and the remaining text.
fn parse_index(text: &str) -> Result<(usize, &str), String> {
    let inner = text
        .strip_prefix('[')
        .ok_or_else(|| format!("unexpected `{text}`"))?;
    let end = inner.find(']').ok_or_else(|| "missing `]`".to_owned())?;
    let digits = &inner[..end];
    let index = digits
        .parse()
        .map_err(|_| format!("`{digits}` is not an index"))?;
    Ok((index, &inner[end + 1..]))
}

/// Follows the segments through the value. `None` when any step is missing.
pub fn lookup<'a>(value: &'a Value, segments: &[Segment]) -> Option<&'a Value> {
    segments
        .iter()
        .try_fold(value, |current, segment| match segment {
            Segment::Key(key) => current.get(key.as_str()),
            Segment::Index(index) => current.get(*index),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn key(name: &str) -> Segment {
        Segment::Key(name.to_owned())
    }

    #[test]
    fn parses_keys_and_indexes() {
        let expected = vec![key("data"), key("items"), Segment::Index(0), key("id")];
        assert_eq!(parse("data.items[0].id").unwrap(), expected);
    }

    #[test]
    fn parses_leading_and_chained_indexes() {
        let expected = vec![Segment::Index(1), Segment::Index(2), key("a")];
        assert_eq!(parse("[1][2].a").unwrap(), expected);
    }

    #[test]
    fn rejects_malformed_paths() {
        for path in ["", "a..b", "a.", "a[", "a[x]", "a[-1]", "a[0]b", "a[0"] {
            assert!(parse(path).is_err(), "`{path}` must be rejected");
        }
    }

    #[test]
    fn finds_nested_values() {
        let value = json!({"data": {"items": [{"id": 7}]}});
        let found = lookup(&value, &parse("data.items[0].id").unwrap());
        assert_eq!(found, Some(&json!(7)));
    }

    #[test]
    fn missing_key_or_index_gives_none() {
        let value = json!({"items": [1]});
        assert_eq!(lookup(&value, &parse("nope").unwrap()), None);
        assert_eq!(lookup(&value, &parse("items[5]").unwrap()), None);
    }

    #[test]
    fn wrong_type_on_the_way_gives_none() {
        let value = json!({"a": 1});
        assert_eq!(lookup(&value, &parse("a.b").unwrap()), None);
        assert_eq!(lookup(&value, &parse("a[0]").unwrap()), None);
    }
}
