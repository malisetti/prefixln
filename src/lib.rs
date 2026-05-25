#![forbid(unsafe_code)]

use chrono::{Local, Utc};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrefixOpts {
    pub tag: Option<String>,
    pub no_time: bool,
    pub utc: bool,
}

pub fn format_line(s: &str, opts: &PrefixOpts) -> String {
    let mut out = String::new();

    if !opts.no_time {
        let ts = if opts.utc {
            Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
        } else {
            Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
        };
        out.push_str(&ts);
        if let Some(ref tag) = opts.tag {
            out.push(' ');
            out.push('[');
            out.push_str(tag);
            out.push(']');
            out.push(' ');
        } else {
            out.push_str("  ");
        }
    } else if let Some(ref tag) = opts.tag {
        out.push('[');
        out.push_str(tag);
        out.push_str("] ");
    }

    out.push_str(s);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_time_with_tag() {
        let opts = PrefixOpts {
            tag: Some("worker".into()),
            no_time: true,
            utc: false,
        };
        assert_eq!(format_line("line", &opts), "[worker] line");
    }

    #[test]
    fn no_time_without_tag_is_plain_line() {
        let opts = PrefixOpts {
            tag: None,
            no_time: true,
            utc: false,
        };
        assert_eq!(format_line("line", &opts), "line");
    }
}
