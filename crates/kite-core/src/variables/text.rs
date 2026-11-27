use super::{VariableError, Variables};

/// Replaces every `{{name}}` in `text` with the value of `name`.
///
/// - Spaces around the name are allowed: `{{ name }}`.
/// - One pass only: a value that contains `{{other}}` is not expanded again.
/// - Anything that is not a well-formed placeholder stays as literal text.
/// - An unknown variable is an error that names it.
pub fn resolve(text: &str, vars: &Variables) -> Result<String, VariableError> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some((name, length)) = parse_placeholder(after) {
            out.push_str(lookup(vars, name)?);
            rest = &after[length..];
        } else {
            out.push('{');
            rest = &rest[start + 1..];
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Reads `name}}` from the text after `{{`. Returns the name and the bytes consumed.
fn parse_placeholder(after: &str) -> Option<(&str, usize)> {
    let end = after.find("}}")?;
    let name = after[..end].trim();
    is_valid_name(name).then_some((name, end + 2))
}

fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || "_-.".contains(c))
}

fn lookup<'a>(vars: &'a Variables, name: &str) -> Result<&'a str, VariableError> {
    vars.get(name)
        .map(String::as_str)
        .ok_or_else(|| VariableError::Undefined(name.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> Variables {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn replaces_defined_variable() {
        let v = vars(&[("base_url", "http://x")]);
        assert_eq!(resolve("{{base_url}}/users", &v).unwrap(), "http://x/users");
    }

    #[test]
    fn replaces_several_and_repeated_placeholders() {
        let v = vars(&[("a", "1"), ("b", "2")]);
        assert_eq!(resolve("{{a}}-{{b}}-{{a}}", &v).unwrap(), "1-2-1");
    }

    #[test]
    fn allows_spaces_inside_braces() {
        let v = vars(&[("a", "1")]);
        assert_eq!(resolve("{{ a }}", &v).unwrap(), "1");
    }

    #[test]
    fn undefined_variable_is_an_error_with_its_name() {
        let result = resolve("{{missing}}", &vars(&[("a", "1")]));
        assert_eq!(result, Err(VariableError::Undefined("missing".to_owned())));
    }

    #[test]
    fn empty_environment_only_fails_when_a_placeholder_is_used() {
        let empty = Variables::new();
        assert_eq!(resolve("http://x", &empty).unwrap(), "http://x");
        assert!(resolve("{{a}}", &empty).is_err());
    }

    #[test]
    fn does_not_expand_values_again() {
        let v = vars(&[("a", "{{b}}"), ("b", "x")]);
        assert_eq!(resolve("{{a}}", &v).unwrap(), "{{b}}");
    }

    #[test]
    fn malformed_placeholders_stay_literal() {
        let empty = Variables::new();
        for text in ["{{name", "{{}}", "{{na me}}", "{{\"a\":1}}", "}}{{", ""] {
            assert_eq!(resolve(text, &empty).unwrap(), text);
        }
    }

    #[test]
    fn extra_braces_around_a_placeholder_are_kept() {
        let v = vars(&[("a", "v")]);
        assert_eq!(resolve("{{{a}}}", &v).unwrap(), "{v}");
    }
}
